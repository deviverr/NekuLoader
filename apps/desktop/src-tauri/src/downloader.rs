use std::{
    collections::{HashSet, VecDeque},
    env,
    ffi::OsString,
    io::Write,
    path::{Path, PathBuf},
    process::Stdio,
    sync::Arc,
    time::Duration,
};

use chrono::Utc;
use serde_json::Value;
use tauri::{AppHandle, Emitter};
use tokio::{
    io::AsyncReadExt,
    process::Command,
    sync::{Mutex, mpsc},
    time::timeout,
};
use tokio_util::sync::CancellationToken;

use crate::{
    cookies,
    models::{
        AppSettings, DownloadJob, JobEvent, JobLogEvent, JobStatus, MediaKind, MediaPreview,
        Provider,
    },
    process::{self, terminate_tree},
    provider, resolver, staging,
    storage::Database,
    tagging,
    tooling::{self, Toolchain},
};

const SPOTDL_NOTE: &str =
    "SpotDL will match the Spotify metadata to an audio source when the job starts.";

pub async fn inspect_link(
    url: &str,
    app_data: &Path,
    settings: &AppSettings,
) -> Result<MediaPreview, String> {
    let detection = provider::detect_resolved(url).await?;
    if !detection.supported {
        return Err(detection.message);
    }

    let toolchain = tooling::discover(app_data);
    let uses_spotdl = detection.provider == Provider::Spotify && toolchain.spotdl.is_some();
    let catalog = match detection.provider {
        Provider::Deezer | Provider::AppleMusic | Provider::Spotify => {
            match resolver::fetch(&detection.normalized_url, &detection.provider).await {
                Ok(catalog) => Some(catalog),
                // SpotDL has its own way to the names, so this is only cosmetic.
                Err(_) if uses_spotdl => None,
                Err(error) => return Err(error),
            }
        }
        _ => None,
    };
    if let Some(catalog) = catalog {
        let warning = if uses_spotdl && toolchain.ffmpeg.is_some() {
            Some(SPOTDL_NOTE.into())
        } else if toolchain.yt_dlp.is_none() || toolchain.ffmpeg.is_none() {
            Some("yt-dlp and FFmpeg are required. Open Settings → Components to finish setup.".into())
        } else {
            Some(format!(
                "{} does not serve downloadable audio. Each track is matched by artist, title, and length to an accessible source; quality depends on that source.",
                detection.provider.label()
            ))
        };
        return Ok(MediaPreview {
            url: detection.normalized_url,
            title: catalog.title,
            artist: catalog.artist,
            album: String::new(),
            thumbnail: catalog.thumbnail,
            duration_seconds: (catalog.tracks.len() == 1)
                .then(|| catalog.tracks[0].duration_seconds)
                .flatten(),
            track_count: Some(catalog.tracks.len()),
            provider: detection.provider,
            media_kind: catalog.kind,
            extractor: None,
            warning,
        });
    }
    let uses_ytdlp = matches!(
        detection.provider,
        Provider::YouTube | Provider::YouTubeMusic | Provider::SoundCloud
    );
    if !uses_ytdlp || toolchain.yt_dlp.is_none() {
        let warning = match detection.provider {
            Provider::Spotify if toolchain.ffmpeg.is_none() => Some(
                "FFmpeg is required for Spotify downloads. Open Settings → Components to finish setup."
                    .into(),
            ),
            Provider::Spotify => Some(SPOTDL_NOTE.into()),
            _ if toolchain.yt_dlp.is_none() => Some(
                "yt-dlp is not installed yet. Open Settings → Components to finish setup."
                    .into(),
            ),
            _ => None,
        };
        return Ok(MediaPreview {
            url: detection.normalized_url,
            title: format!(
                "{} {}",
                detection.provider.label(),
                detection.media_kind.label()
            ),
            artist: "Ready to resolve when queued".into(),
            album: String::new(),
            thumbnail: None,
            duration_seconds: None,
            track_count: None,
            provider: detection.provider,
            media_kind: detection.media_kind,
            extractor: None,
            warning,
        });
    }

    let mut settings = settings.clone();
    let _cookies = cookies::isolate(&mut settings, app_data)?;
    let yt_dlp = toolchain.yt_dlp.as_deref().expect("checked above");
    let mut command = Command::new(yt_dlp);
    command.args([
        "--ignore-config",
        "--encoding",
        "utf-8",
        "--no-plugin-dirs",
        "--no-exec",
        "--no-update",
        "--skip-download",
        "--dump-single-json",
        EXTRACTORS[0],
        EXTRACTORS[1],
        "--no-warnings",
    ]);
    // Collections list their entries without resolving each one; a full
    // resolve of a large playlist would run into the inspection timeout.
    if matches!(detection.media_kind, MediaKind::Album | MediaKind::Playlist) {
        command.arg("--flat-playlist");
    } else {
        command.arg("--no-playlist");
    }
    command.args(cookie_args(&settings));
    if let Some((name, path)) = &toolchain.js_runtime {
        command
            .arg("--js-runtimes")
            .arg(format!("{name}:{}", path.to_string_lossy()));
    }
    command.arg("--").arg(&detection.normalized_url);
    command
        .env("PATH", managed_path(&toolchain, app_data)?)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let mut child = process::spawn(&mut command)
        .map_err(|error| format!("Could not start yt-dlp: {error}"))?;
    let stdout = match child.stdout.take() {
        Some(stdout) => stdout,
        None => {
            terminate_tree(&mut child).await;
            return Err("yt-dlp metadata output was unavailable".into());
        }
    };
    let stderr = match child.stderr.take() {
        Some(stderr) => stderr,
        None => {
            terminate_tree(&mut child).await;
            return Err("yt-dlp metadata error stream was unavailable".into());
        }
    };
    let stdout_task = tokio::spawn(read_bounded_complete(stdout, MAX_METADATA_OUTPUT_BYTES));
    let stderr_task = tokio::spawn(read_bounded_tail(stderr, MAX_CAPTURED_LOG_BYTES));

    let status = match timeout(METADATA_INSPECTION_TIMEOUT, child.wait()).await {
        Ok(Ok(status)) => status,
        Ok(Err(error)) => {
            terminate_tree(&mut child).await;
            let _ = stdout_task.await;
            let _ = stderr_task.await;
            return Err(format!("Could not wait for yt-dlp metadata: {error}"));
        }
        Err(_) => {
            terminate_tree(&mut child).await;
            let _ = stdout_task.await;
            let _ = stderr_task.await;
            return Err("Metadata inspection timed out after 45 seconds".into());
        }
    };
    let stdout = stdout_task
        .await
        .map_err(|error| format!("Could not collect yt-dlp metadata: {error}"))??;
    let stderr = stderr_task.await.unwrap_or_default();
    if !status.success() {
        return Err(friendly_error(&stderr));
    }
    let data: Value = serde_json::from_slice(&stdout)
        .map_err(|error| format!("The provider returned invalid metadata: {error}"))?;
    let track_count = data
        .get("playlist_count")
        .and_then(Value::as_u64)
        .map(|count| count as usize)
        .or_else(|| data.get("entries").and_then(Value::as_array).map(Vec::len));
    let media_kind = if track_count.unwrap_or(0) > 1 && detection.media_kind == MediaKind::Track {
        MediaKind::Playlist
    } else {
        detection.media_kind
    };
    Ok(MediaPreview {
        url: detection.normalized_url,
        title: string_field(&data, &["title", "track"]).unwrap_or_else(|| "Untitled media".into()),
        artist: preview_artist(&data).unwrap_or_else(|| "Unknown artist".into()),
        album: string_field(&data, &["album", "playlist_title"]).unwrap_or_default(),
        thumbnail: string_field(&data, &["thumbnail"]),
        duration_seconds: data
            .get("duration")
            .and_then(Value::as_f64)
            .map(|value| value.max(0.0) as u64),
        track_count,
        provider: detection.provider,
        media_kind,
        extractor: string_field(&data, &["extractor_key", "extractor"]),
        warning: None,
    })
}

pub async fn run_job(
    mut job: DownloadJob,
    database: Database,
    app: AppHandle,
    app_data: std::path::PathBuf,
    token: CancellationToken,
    paused: Arc<Mutex<bool>>,
) {
    let output_dir = PathBuf::from(&job.request.output_dir);
    let work = staging::folder(&output_dir, &job.id);
    let result = run_job_inner(&mut job, &work, &database, &app, &app_data, &token).await;
    // A paused job continues from its partial files; anything else is done
    // with them.
    if !(result.is_err() && *paused.lock().await) {
        staging::discard(&work);
    }
    // A retry skips what this job already delivered, unless it starts afresh.
    if token.is_cancelled() && !*paused.lock().await || matches!(&result, Ok(None)) {
        forget_delivered(&app_data, &job.id);
    }
    match result {
        Ok(note) => {
            #[cfg(windows)]
            if database.load_settings(AppSettings::defaults(&crate::home_directory()))
                .map(|settings| settings.custom_folder_icons).unwrap_or(false)
                && let Some(ffmpeg) = tooling::discover(&app_data).ffmpeg
                && let Err(error) = crate::folder_icons::update(Path::new(&job.request.output_dir), &ffmpeg).await
            {
                log::warn!("Album folder icon update failed: {error}");
                job.recent_log.push(format!("Folder icons: {error}"));
            }
            job.status = JobStatus::Completed;
            job.progress = 100.0;
            job.stage = note.unwrap_or_else(|| "Complete".into());
            job.speed.clear();
            job.eta.clear();
            job.updated_at = Utc::now();
            let _ = database.save_job(&job);
            let _ = database.add_history_job(&job);
            let _ = app.emit("job:update", JobEvent { job });
        }
        Err(error) => {
            let was_paused = *paused.lock().await;
            job.status = if was_paused {
                JobStatus::Paused
            } else if token.is_cancelled() {
                JobStatus::Cancelled
            } else {
                JobStatus::Failed
            };
            job.stage = if was_paused {
                "Paused"
            } else if token.is_cancelled() {
                "Cancelled"
            } else {
                "Failed"
            }
            .into();
            job.error = if was_paused || token.is_cancelled() {
                None
            } else {
                Some(error)
            };
            job.updated_at = Utc::now();
            let _ = database.save_job(&job);
            let _ = app.emit("job:update", JobEvent { job });
        }
    }
}

async fn run_job_inner(
    job: &mut DownloadJob,
    work: &Path,
    database: &Database,
    app: &AppHandle,
    app_data: &Path,
    token: &CancellationToken,
) -> Result<Option<String>, String> {
    // Re-detect at execution time instead of trusting the provider supplied by
    // the webview. This is the routing boundary that guarantees Spotify,
    // Apple Music, and Deezer URLs can never fall through to raw yt-dlp.
    let detection = provider::detect_resolved(&job.request.url).await?;
    job.request.url = detection.normalized_url;
    job.request.provider = detection.provider.clone();
    if detection.media_kind != MediaKind::Unknown {
        job.request.media_kind = detection.media_kind;
    }

    let tools = tooling::discover(app_data);
    let mut settings = database
        .load_settings(AppSettings::defaults(&crate::home_directory()))
        .unwrap_or_else(|_| AppSettings::defaults(&crate::home_directory()));
    let _cookies = cookies::isolate(&mut settings, app_data)?;
    std::fs::create_dir_all(&job.request.output_dir)
        .map_err(|error| format!("Cannot create output folder: {error}"))?;

    let backend = backend_for_provider(&job.request.provider)?;
    set_stage(job, database, app, JobStatus::Preparing, backend.preparing_stage())?;
    let output_dir = PathBuf::from(&job.request.output_dir);
    if backend == DownloadBackend::Catalog
        || (backend == DownloadBackend::SpotDl && tools.spotdl.is_none()) {
        // SpotDL may have been there when this job was started.
        staging::rescue(work)?;
        return run_catalog_job(job, work, database, app, app_data, token, &tools, &settings).await;
    }

    let collection = is_collection(job);
    let uses_spotdl = backend == DownloadBackend::SpotDl;
    let spotdl_work = staging::spotdl_folder(work);
    if uses_spotdl {
        staging::prepare_tagged(&spotdl_work)?;
    } else {
        staging::prepare(work)?;
    }
    let mut attempt = 0;
    let mut files = Vec::new();
    let outcome = loop {
        attempt += 1;
        let (command, backend) =
            build_download_command(job, work, &job.request.provider, &tools, app_data, &settings)?;
        let named = job.clone();
        let deliver = |report: Finished| {
            let target = output_dir.join(final_name(&named, &report));
            let placed = staging::deliver(&report.file, &target, collection, report.url().as_deref())?;
            remember_delivered(app_data, &named.id, &report);
            Ok(placed)
        };
        set_stage(job, database, app, JobStatus::Downloading, backend.running_stage())?;
        let mut item = (0_usize, 0_usize);
        let outcome = run_streaming(command, backend.label(), job, database, app, token, &mut files, deliver, |job, line| {
            if let Some(position) = parse_item(line) {
                item = position;
                job.stage = format!("Track {} of {}", position.0, position.1);
                return true;
            }
            let Some((percent, speed, eta)) = parse_progress(line) else {
                return false;
            };
            let (index, total) = item;
            job.progress = if total > 1 && index > 0 {
                ((index - 1) as f64 + percent / 100.0) / total as f64 * 100.0
            } else {
                percent
            }
            .min(99.9);
            job.speed = speed;
            job.eta = eta;
            let converting = percent >= 99.5 && total <= 1;
            job.status = if converting { JobStatus::Converting } else { JobStatus::Downloading };
            if total <= 1 {
                job.stage = if converting { "Converting and tagging" } else { "Downloading" }.into();
            }
            true
        })
        .await;
        let outcome = outcome?;
        if attempt >= 2 || outcome.success || !is_transient_refusal(&outcome.tail) {
            break outcome;
        }
        retry_pause(job, database, app, token).await?;
    };

    if uses_spotdl {
        files = staging::promote(&spotdl_work, &output_dir, !outcome.success)?;
    }
    remember_output(job, files.first());
    // SpotDL also ends well when it found nothing, and badly after saving it.
    let saved = if uses_spotdl { files.len() } else { outcome.produced };
    let complete = outcome.success && outcome.errors == 0;
    if uses_spotdl && saved > 0 && (complete || !collection) || !uses_spotdl && complete {
        return Ok(None);
    }
    // A collection with some unavailable entries (removed, region-locked,
    // private) still delivered the rest; report it instead of failing it all.
    if collection && saved > 0 {
        job.unavailable_tracks = outcome.errors.max(1);
        return Ok(Some(format!(
            "Complete · {} unavailable",
            outcome.errors.max(1)
        )));
    }
    if uses_spotdl {
        set_stage(job, database, app, JobStatus::Preparing, "SpotDL failed; trying public catalog matching")?;
        return run_catalog_job(job, work, database, app, app_data, token, &tools, &settings).await;
    }
    Err(friendly_error(&outcome.tail))
}

/// A finished track as yt-dlp described it with [`file_report`].
struct Finished {
    file: PathBuf,
    info: Value,
}

impl Finished {
    /// Only the name of the file counts. The rest of the path is known, and a
    /// report must not be able to point anywhere else.
    fn parse(work: &Path, report: &str) -> Option<Self> {
        let info: Value = serde_json::from_str(report).ok()?;
        let name = info.get("filepath")?.as_str()?.rsplit(['/', '\\']).next()?;
        if name.is_empty() || name == ".." {
            return None;
        }
        Some(Self { file: work.join(name), info })
    }

    fn text(&self, keys: &[&str]) -> Option<&str> {
        keys.iter()
            .filter_map(|key| self.info.get(key)?.as_str())
            .find(|text| !text.trim().is_empty())
    }

    fn url(&self) -> Option<String> {
        self.text(&["webpage_url"]).map(str::to_string)
    }
}

/// Where a track belongs, relative to the output folder.
fn final_name(job: &DownloadJob, report: &Finished) -> PathBuf {
    let output = Path::new(&job.request.output_dir);
    let title = report.text(&["title", "track"]).unwrap_or(&job.title);
    let extension = report
        .file
        .extension()
        .map(|value| value.to_string_lossy().into_owned())
        .unwrap_or_else(|| output_extension(&job.request.format).into());
    if !is_collection(job) {
        let name = readable_file_name(title, name_limit(output).min(120));
        return format!("{name}.{extension}").into();
    }
    let album = report.text(&["playlist_title", "album"]).unwrap_or(&job.title);
    let folder = PathBuf::from(readable_file_name(album, 60));
    let number = ["playlist_index", "track_number"]
        .iter()
        .find_map(|key| report.info.get(key)?.as_u64())
        .filter(|_| job.request.track_numbers);
    let name = match number {
        Some(number) => format!("{number:03} - {title}"),
        None => title.to_string(),
    };
    let name = readable_file_name(&name, name_limit(&output.join(&folder)).min(86));
    folder.join(format!("{name}.{extension}"))
}

/// Forbidden characters become their look-alikes, as yt-dlp itself does it, so
/// that names stay readable and match what earlier versions wrote.
fn readable_file_name(raw: &str, limit: usize) -> String {
    let replaced: String = raw
        .chars()
        .map(|c| match c {
            '/' => '\u{29F8}',
            '\\' => '\u{29F9}',
            ':' | '*' | '?' | '"' | '<' | '>' | '|' => {
                char::from_u32(c as u32 + 0xFEE0).unwrap_or('_')
            }
            c if c.is_control() => ' ',
            c => c,
        })
        .collect();
    sanitize_file_name(&replaced, limit)
}

/// Whether a file of the right name is also the right recording, by the same
/// tolerance the search uses. Unknown lengths do not count against it.
fn has_length(file: &Path, expected: Option<u64>) -> bool {
    let actual = tagging::read_tags(file).and_then(|tags| tags.duration_seconds);
    match (actual, expected.filter(|seconds| *seconds > 0)) {
        (Some(actual), Some(expected)) => actual.abs_diff(expected) <= 15,
        _ => true,
    }
}

fn remember_output(job: &mut DownloadJob, file: Option<&PathBuf>) {
    if job.output_path.is_none() {
        job.output_path = file.map(|path| path.to_string_lossy().into_owned());
    }
}

fn set_stage(
    job: &mut DownloadJob,
    database: &Database,
    app: &AppHandle,
    status: JobStatus,
    stage: &str,
) -> Result<(), String> {
    job.status = status;
    job.stage = stage.into();
    job.updated_at = Utc::now();
    database.save_job(job)?;
    app.emit("job:update", JobEvent { job: job.clone() })
        .map_err(|error| error.to_string())
}

/// Lines kept on the job record for the queue terminal on a cold load.
const RECENT_LOG_LINES: usize = 200;
const FLUSH_INTERVAL: Duration = Duration::from_millis(250);

struct StreamOutcome {
    success: bool,
    /// Last stderr lines, for error reporting.
    tail: String,
    /// Files the downloader finished writing.
    produced: usize,
    /// `ERROR:` lines seen.
    errors: usize,
}

/// Runs a downloader process, streaming stdout and stderr into the job log
/// and handing stdout lines to `on_stdout`, which returns true when it changed
/// the job. Paths of finished tracks are added to `files` as they arrive, so
/// they are known even when the run is stopped; `deliver` handles each one first. Database writes and events are throttled to [`FLUSH_INTERVAL`].
#[allow(clippy::too_many_arguments)]
async fn run_streaming<R: tauri::Runtime, T, D, F>(
    mut command: Command,
    label: &str,
    job: &mut DownloadJob,
    database: &Database,
    app: &AppHandle<R>,
    token: &CancellationToken,
    files: &mut Vec<T>,
    deliver: D,
    mut on_stdout: F,
) -> Result<StreamOutcome, String>
where
    D: Fn(Finished) -> Result<T, String>,
    F: FnMut(&mut DownloadJob, &str) -> bool,
{
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let marker = file_marker(&job.id);
    let work = command
        .as_std()
        .get_current_dir()
        .map(Path::to_path_buf)
        .unwrap_or_default();
    let mut child = process::spawn(&mut command)
        .map_err(|error| format!("Could not start {label}: {error}"))?;
    let (Some(stdout), Some(stderr)) = (child.stdout.take(), child.stderr.take()) else {
        terminate_tree(&mut child).await;
        return Err("Downloader output was unavailable".into());
    };

    let (sender, mut receiver) = mpsc::channel::<(bool, String)>(512);
    tokio::spawn(process::forward_lines(stdout, false, sender.clone()));
    tokio::spawn(process::forward_lines(stderr, true, sender));

    let mut tail = VecDeque::<String>::new();
    let invocation = std::iter::once(command.as_std().get_program())
        .chain(command.as_std().get_args())
        .map(|part| {
            let text = part.to_string_lossy();
            if text.contains(' ') { format!("\"{text}\"") } else { text.into_owned() }
        })
        .collect::<Vec<_>>()
        .join(" ");
    let mut pending_log = vec![redact_home(&format!("$ {invocation}"))];
    let mut dirty = false;
    let mut last_flush = std::time::Instant::now();
    let mut produced = 0;
    let mut errors = 0;

    loop {
        tokio::select! {
            _ = token.cancelled() => {
                terminate_tree(&mut child).await;
                // A track that was finished just before still counts.
                while let Ok(Some((is_stderr, line))) =
                    timeout(Duration::from_secs(1), receiver.recv()).await
                {
                    if !is_stderr
                        && let Some(report) = line.strip_prefix(&marker)
                        && let Some(report) = Finished::parse(&work, report)
                    {
                        files.push(deliver(report)?);
                    }
                }
                return Err("Download stopped".into());
            }
            message = receiver.recv() => {
                let Some((is_stderr, line)) = message else { break };
                if line.is_empty() {
                    continue;
                }
                let is_progress = !is_stderr && line.starts_with(PROGRESS_MARKER);
                if !is_stderr && on_stdout(job, &line) {
                    dirty = true;
                }
                if !is_stderr && let Some(report) = line.strip_prefix(&marker) {
                    let delivered = Finished::parse(&work, report)
                        .ok_or_else(|| "The downloader did not say where it saved the track".to_string())
                        .and_then(&deliver);
                    match delivered {
                        Ok(file) => files.push(file),
                        Err(error) => {
                            terminate_tree(&mut child).await;
                            return Err(error);
                        }
                    }
                    produced += 1;
                    continue;
                }
                if line.contains("has already been recorded in the archive") {
                    produced += 1;
                }
                if line.starts_with("ERROR:") {
                    errors += 1;
                }
                if is_stderr {
                    tail.push_back(line.clone());
                    if tail.len() > 40 {
                        tail.pop_front();
                    }
                }
                if !is_progress {
                    pending_log.push(redact_home(&line));
                }
                if last_flush.elapsed() >= FLUSH_INTERVAL {
                    flush(job, database, app, &mut pending_log, &mut dirty);
                    last_flush = std::time::Instant::now();
                }
            }
        }
    }
    flush(job, database, app, &mut pending_log, &mut dirty);

    let status = tokio::select! {
        _ = token.cancelled() => {
            terminate_tree(&mut child).await;
            return Err("Download stopped".into());
        }
        status = child.wait() => status.map_err(|error| error.to_string())?,
    };
    Ok(StreamOutcome {
        // 101 is yt-dlp's "--max-downloads reached", which is the goal.
        success: status.success() || status.code() == Some(101),
        tail: tail.into_iter().collect::<Vec<_>>().join("\n"),
        produced,
        errors,
    })
}

fn flush<R: tauri::Runtime>(
    job: &mut DownloadJob,
    database: &Database,
    app: &AppHandle<R>,
    pending_log: &mut Vec<String>,
    dirty: &mut bool,
) {
    if !pending_log.is_empty() {
        job.recent_log.extend(pending_log.iter().cloned());
        let overflow = job.recent_log.len().saturating_sub(RECENT_LOG_LINES);
        job.recent_log.drain(..overflow);
        let _ = app.emit(
            "job:log",
            JobLogEvent {
                job_id: job.id.clone(),
                lines: std::mem::take(pending_log),
            },
        );
        *dirty = true;
    }
    if *dirty {
        job.updated_at = Utc::now();
        let _ = database.save_job(job);
        let _ = app.emit("job:update", JobEvent { job: job.clone() });
        *dirty = false;
    }
}

fn redact_home(line: &str) -> String {
    let home = crate::home_directory();
    if Path::new(&home).is_absolute() {
        line.replace(&home, "~")
    } else {
        line.to_string()
    }
}

/// `[download] Downloading item 3 of 12` → (3, 12).
fn parse_item(line: &str) -> Option<(usize, usize)> {
    let rest = line.strip_prefix("[download] Downloading item ")?;
    let (index, total) = rest.split_once(" of ")?;
    Some((index.trim().parse().ok()?, total.trim().parse().ok()?))
}

/// Downloads a Deezer or Apple Music link: catalog metadata, then one search
/// per track, then catalog tags written over the match.
#[allow(clippy::too_many_arguments)]
async fn run_catalog_job(
    job: &mut DownloadJob,
    work: &Path,
    database: &Database,
    app: &AppHandle,
    app_data: &Path,
    token: &CancellationToken,
    tools: &Toolchain,
    settings: &AppSettings,
) -> Result<Option<String>, String> {
    let yt_dlp = tools
        .yt_dlp
        .clone()
        .ok_or_else(|| "yt-dlp is missing. Open Settings → Components.".to_string())?;
    let ffmpeg = tools
        .ffmpeg
        .clone()
        .ok_or_else(|| "FFmpeg is missing. Open Settings → Components.".to_string())?;

    set_stage(job, database, app, JobStatus::Preparing, "Reading catalog")?;
    let catalog = resolver::fetch(&job.request.url, &job.request.provider).await?;
    if catalog.tracks.is_empty() {
        return Err("The catalog returned no tracks for this link".into());
    }
    if job.title.is_empty() || job.title == "Resolving media" || job.request.provider == Provider::Spotify {
        job.title = catalog.title.clone();
        job.artist = catalog.artist.clone();
    }
    let collection = matches!(catalog.kind, MediaKind::Album | MediaKind::Playlist);
    staging::prepare(work)?;
    let folder = if collection {
        Path::new(&job.request.output_dir).join(sanitize_file_name(&catalog.title, 80))
    } else {
        PathBuf::from(&job.request.output_dir)
    };
    std::fs::create_dir_all(&folder).map_err(|error| format!("Cannot create folder: {error}"))?;
    let extension = output_extension(&job.request.format).to_string();
    let total = catalog.tracks.len();
    let path_env = managed_path(tools, app_data)?;
    let mut missing = Vec::<String>::new();
    let mut last_failure = String::new();
    let name_limit = name_limit(&folder);
    // Two different tracks of one list may carry the same name.
    let mut used = HashSet::<String>::new();

    for (index, track) in catalog.tracks.iter().enumerate() {
        if token.is_cancelled() {
            return Err("Download stopped".into());
        }
        let position = track.track_number.unwrap_or(index as u32 + 1);
        let base = if collection && job.request.track_numbers {
            format!("{position:02} - {} - {}", track.artist, track.title)
        } else {
            format!("{} - {}", track.artist, track.title)
        };
        let base = sanitize_file_name(&base, name_limit);
        let target = folder.join(format!("{base}.{extension}"));
        job.stage = format!("Track {} of {total}: {}", index + 1, track.title);
        job.progress = index as f64 / total as f64 * 100.0;
        set_stage(job, database, app, JobStatus::Downloading, &job.stage.clone())?;
        // Windows and macOS do not tell "Intro" from "INTRO".
        let key = base.to_lowercase();
        if !used.contains(&key) && target.is_file() && has_length(&target, track.duration_seconds) {
            used.insert(key);
            remember_output(job, Some(&target));
            continue;
        }

        // Never silently relax a known catalog duration: an unrelated live
        // version or remix must not be tagged as the requested recording.
        let mut attempts = VecDeque::from([(track.duration_seconds.filter(|d| *d > 0), false)]);
        let mut finished = Vec::<Finished>::new();
        while let Some((duration, retried)) = attempts.pop_front() {
            let mut command = Command::new(&yt_dlp);
            command.env("PATH", &path_env);
            command.args(cookie_args(settings));
            command.args([
                "--ignore-config",
                "--encoding",
                "utf-8",
                "--no-plugin-dirs",
                "--no-exec",
                "--no-update",
                EXTRACTORS[0],
                EXTRACTORS[1],
                "--no-playlist",
                "--windows-filenames",
                "--socket-timeout",
                "30",
                "--retries",
                "5",
                "--max-downloads",
                "1",
                "-x",
                "--audio-format",
                &job.request.format,
                "--audio-quality",
                &job.request.quality,
                "--newline",
                "--progress-template",
                PROGRESS_TEMPLATE,
            ]);
            command
                .arg("--ffmpeg-location")
                .arg(ffmpeg.parent().unwrap_or(Path::new(".")));
            if let Some((name, path)) = &tools.js_runtime {
                command
                    .arg("--js-runtimes")
                    .arg(format!("{name}:{}", path.to_string_lossy()));
            }
            if job.request.embed_metadata {
                command.arg("--embed-metadata");
            }
            if job.request.embed_artwork {
                command.args(artwork_args(&job.request.format));
            }
            let query = if let Some(duration) = duration {
                command.arg("--match-filter").arg(format!(
                    "duration >= {} & duration <= {}",
                    duration.saturating_sub(15),
                    duration + 15
                ));
                format!("ytsearch5:{}", track.search_query())
            } else {
                format!("ytsearch1:{}", track.search_query())
            };
            command.args(["--progress", "--no-quiet", "--print", &file_report(&job.id)]);
            // Catalog names never reach yt-dlp: it would replace `$NAME`, `%NAME%`
            // and a leading `~` in them. The file gets its real name afterwards.
            command
                .current_dir(work)
                .arg("-o")
                .arg(format!("{index}-%(id)s.%(ext)s"))
                .arg("--")
                .arg(query);

            let slice = 100.0 / total as f64;
            let offset = index as f64 * slice;
            let outcome = run_streaming(command, "yt-dlp", job, database, app, token, &mut finished, Ok, |job, line| {
                let Some((percent, speed, eta)) = parse_progress(line) else {
                    return false;
                };
                job.progress = (offset + percent / 100.0 * slice).min(99.9);
                job.speed = speed;
                job.eta = eta;
                true
            })
            .await?;
            if finished.last().is_some_and(|report| report.file.is_file()) {
                break;
            }
            finished.clear();
            staging::clear(work);
            if !outcome.tail.trim().is_empty() {
                last_failure = outcome.tail.clone();
            }
            if outcome.tail.contains("Sign in to confirm") {
                return Err(friendly_error(&outcome.tail));
            }
            if !retried && is_transient_refusal(&outcome.tail) {
                retry_pause(job, database, app, token).await?;
                attempts.push_front((duration, true));
            }
        }

        let Some(report) = finished.pop() else {
            missing.push(track.search_query());
            continue;
        };
        if job.request.embed_metadata {
            let tags = tagging::CatalogTags {
                title: track.title.clone(),
                artist: track.artist.clone(),
                album: if track.album.is_empty() && collection {
                    catalog.title.clone()
                } else {
                    track.album.clone()
                },
                album_artist: if catalog.kind == MediaKind::Album {
                    catalog.artist.clone()
                } else {
                    String::new()
                },
                track_number: (catalog.kind == MediaKind::Album).then_some(position),
            };
            let path = report.file.clone();
            if let Ok(Err(error)) =
                tokio::task::spawn_blocking(move || tagging::write_catalog_tags(&path, &tags)).await
            {
                log::warn!("Tagging a finished track failed: {error}");
            }
        }
        let placed = staging::deliver(&report.file, &target, collection, report.url().as_deref())?;
        remember_output(job, Some(&placed));
        used.insert(key);
    }

    if missing.len() == total {
        return Err(if last_failure.contains("ERROR:") {
            friendly_error(&last_failure)
        } else {
            "No matching audio was found for any track in this link".into()
        });
    }
    if missing.is_empty() {
        Ok(None)
    } else {
        job.unavailable_tracks = missing.len();
        job.recent_log.push(format!("Not found: {}", missing.join("; ")));
        Ok(Some(format!("Complete · {} not found", missing.len())))
    }
}

/// Square-crops thumbnails (YouTube serves album art letterboxed in a 16:9
/// frame) and keeps them on disk for [`staging::deliver`]. WAV cannot take an
/// embedded picture from yt-dlp, so it is embedded afterwards instead.
fn artwork_args(format: &str) -> Vec<&'static str> {
    let mut args = vec![
        "--write-thumbnail",
        "--convert-thumbnails",
        "jpg",
        "--ppa",
        "ThumbnailsConvertor+ffmpeg_o:-c:v mjpeg -qmin 1 -qscale:v 2 -vf crop=\"'if(gt(ih,iw),iw,ih)':'if(gt(iw,ih),ih,iw)'\"",
        "-o",
        "pl_thumbnail:",
    ];
    if format != "wav" {
        args.insert(0, "--embed-thumbnail");
    }
    args
}

/// YouTube intermittently refuses media requests with 403 even for a healthy
/// toolchain; one delayed retry clears most of them.
fn is_transient_refusal(tail: &str) -> bool {
    let lowered = tail.to_ascii_lowercase();
    lowered.contains("http error 403") || lowered.contains("403: forbidden")
}

async fn retry_pause(
    job: &mut DownloadJob,
    database: &Database,
    app: &AppHandle,
    token: &CancellationToken,
) -> Result<(), String> {
    job.recent_log.push("Source refused the request (HTTP 403); retrying in 3 s".into());
    set_stage(job, database, app, JobStatus::Downloading, "Retrying")?;
    tokio::select! {
        _ = token.cancelled() => Err("Download stopped".into()),
        _ = tokio::time::sleep(Duration::from_secs(3)) => Ok(()),
    }
}

/// Many Windows programs reject paths over 260 characters.
fn name_limit(folder: &Path) -> usize {
    let length = folder.to_string_lossy().chars().count();
    235_usize.saturating_sub(length).clamp(40, 150)
}

fn output_extension(format: &str) -> &str {
    match format {
        "alac" => "m4a",
        "vorbis" => "ogg",
        other => other,
    }
}

/// Makes a single path component that is valid on Windows, macOS, and Linux.
fn sanitize_file_name(raw: &str, limit: usize) -> String {
    let cleaned: String = raw
        .chars()
        .map(|c| match c {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '_',
            c if c.is_control() => '_',
            c => c,
        })
        .collect();
    // Elsewhere a name may have 255 bytes, not characters.
    let mut bytes = if cfg!(windows) { usize::MAX } else { 230 };
    let shortened: String = cleaned
        .trim()
        .chars()
        .take(limit)
        .take_while(|c| {
            let fits = c.len_utf8() <= bytes;
            bytes = bytes.saturating_sub(c.len_utf8());
            fits
        })
        .collect();
    // Trim after shortening: Windows drops a trailing dot or space silently.
    let mut name = shortened.trim_end_matches(['.', ' ']).to_string();
    if name.is_empty() {
        name = "Untitled".into();
    }
    let stem = name.split('.').next().unwrap_or_default().to_ascii_uppercase();
    let reserved = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || ((stem.starts_with("COM") || stem.starts_with("LPT"))
            && stem.len() == 4
            && stem.as_bytes()[3].is_ascii_digit());
    if reserved {
        name.insert(0, '_');
    }
    name
}

/// Turns the downloader's last error lines into something a user can act on.
fn friendly_error(tail: &str) -> String {
    let lowered = tail.to_ascii_lowercase();
    if lowered.contains("sign in to confirm") || lowered.contains("not a bot") {
        return "YouTube asked for a sign-in check. In Settings → General, choose a browser to read cookies from (Firefox is the most reliable) or a cookies.txt file, then retry.".into();
    }
    if lowered.contains("http error 429") || lowered.contains("too many requests") {
        return "The source is rate-limiting this connection (HTTP 429). Wait a few minutes or lower parallel downloads, then retry.".into();
    }
    if lowered.contains("http error 403") || lowered.contains("403: forbidden") {
        return "The source refused the download (HTTP 403). Update components in Settings → Components, then retry.".into();
    }
    if lowered.contains("private video") || lowered.contains("this video is private") {
        return "This item is private.".into();
    }
    if lowered.contains("not available in your country") || lowered.contains("geo") && lowered.contains("restrict") {
        return "This item is not available in your region.".into();
    }
    if lowered.contains("video unavailable") || lowered.contains("has been removed") {
        return "This item is unavailable or was removed by the uploader.".into();
    }
    if lowered.contains("ffmpeg") && lowered.contains("not found") {
        return "FFmpeg is missing. Open Settings → Components.".into();
    }
    if lowered.contains("could not copy") && lowered.contains("cookie")
        || lowered.contains("dpapi")
        || lowered.contains("failed to decrypt")
    {
        return "The browser's cookie database is locked or encrypted. Close the browser, or use Firefox or a cookies.txt file instead.".into();
    }
    if ["getaddrinfo", "failed to resolve", "timed out", "network is unreachable", "connection refused"]
        .iter()
        .any(|sign| lowered.contains(sign))
    {
        return "No internet connection, or the site is not responding.".into();
    }
    clean_error(tail)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DownloadBackend {
    YtDlp,
    SpotDl,
    /// Deezer and Apple Music: catalog metadata, then a search per track.
    Catalog,
}

impl DownloadBackend {
    fn label(self) -> &'static str {
        match self {
            Self::YtDlp | Self::Catalog => "yt-dlp",
            Self::SpotDl => "SpotDL",
        }
    }

    fn preparing_stage(self) -> &'static str {
        match self {
            Self::YtDlp => "Preparing tools",
            Self::SpotDl => "Preparing Spotify match",
            Self::Catalog => "Reading catalog",
        }
    }

    fn running_stage(self) -> &'static str {
        match self {
            Self::YtDlp => "Downloading",
            Self::SpotDl | Self::Catalog => "Matching and downloading",
        }
    }
}

fn backend_for_provider(provider: &Provider) -> Result<DownloadBackend, String> {
    match provider {
        Provider::YouTube | Provider::YouTubeMusic | Provider::SoundCloud => {
            Ok(DownloadBackend::YtDlp)
        }
        Provider::Spotify => Ok(DownloadBackend::SpotDl),
        Provider::Deezer | Provider::AppleMusic => Ok(DownloadBackend::Catalog),
        Provider::Unknown => Err("This source is not supported yet".into()),
    }
}

/// Browsers yt-dlp can read a cookie jar from. Anything else is rejected rather
/// than passed through, so a stored setting can never inject a flag.
const COOKIE_BROWSERS: &[&str] = &[
    "brave", "chrome", "chromium", "edge", "firefox", "opera", "safari", "vivaldi", "whale",
];

/// Cookie arguments for yt-dlp.
///
/// YouTube now answers a large share of anonymous requests with "Sign in to
/// confirm you're not a bot", and cookies are the only supported way through.
/// This stays opt-in: reading a browser's cookie jar is sensitive, so nothing
/// happens unless the user picked a source in Settings.
fn cookie_args(settings: &AppSettings) -> Vec<OsString> {
    match settings.cookie_mode.as_str() {
        "browser" => {
            let browser = settings.cookie_browser.to_ascii_lowercase();
            if !COOKIE_BROWSERS.contains(&browser.as_str()) {
                return Vec::new();
            }
            vec![OsString::from("--cookies-from-browser"), OsString::from(browser)]
        }
        "file" => match settings.cookie_file.as_deref() {
            Some(path) if !path.trim().is_empty() => {
                vec![OsString::from("--cookies"), OsString::from(path)]
            }
            _ => Vec::new(),
        },
        _ => Vec::new(),
    }
}

fn build_download_command(
    job: &DownloadJob,
    work: &Path,
    provider: &Provider,
    tools: &Toolchain,
    app_data: &Path,
    settings: &AppSettings,
) -> Result<(Command, DownloadBackend), String> {
    let backend = backend_for_provider(provider)?;
    let mut command = match backend {
        DownloadBackend::YtDlp => build_ytdlp_command(job, work, tools, app_data, settings)?,
        DownloadBackend::SpotDl => build_spotdl_command(job, work, tools, settings)?,
        DownloadBackend::Catalog => {
            return Err("Catalog providers are downloaded track by track".into());
        }
    };
    command.env("PATH", managed_path(tools, app_data)?);
    Ok((command, backend))
}

fn build_ytdlp_command(
    job: &DownloadJob,
    work: &Path,
    tools: &Toolchain,
    app_data: &Path,
    settings: &AppSettings,
) -> Result<Command, String> {
    let yt_dlp = tools
        .yt_dlp
        .as_deref()
        .ok_or_else(|| "yt-dlp is missing. Open Settings → Components.".to_string())?;
    let ffmpeg = tools
        .ffmpeg
        .as_deref()
        .ok_or_else(|| "FFmpeg is missing. Open Settings → Components.".to_string())?;
    let collection = is_collection(job);
    let ffmpeg_dir = ffmpeg.parent().unwrap_or(Path::new("."));

    let mut command = Command::new(yt_dlp);
    command.args(cookie_args(settings));
    command.args([
        "--ignore-config",
        "--encoding",
        "utf-8",
        "--no-plugin-dirs",
        "--no-exec",
        "--no-update",
        EXTRACTORS[0],
        EXTRACTORS[1],
        "--continue",
        "--windows-filenames",
        "--socket-timeout",
        "30",
        "--retries",
        "10",
        "--fragment-retries",
        "10",
    ]);
    // Delivered tracks leave the working folder, so a resumed or retried job
    // needs this list to skip them. It is this job's own: a shared one kept
    // skipping tracks the user had since deleted.
    // yt-dlp gets a copy, because it notes a track before the app has saved it.
    let delivered = std::fs::read(delivered_list(app_data, &job.id)).unwrap_or_default();
    std::fs::write(work.join("delivered.txt"), delivered)
        .map_err(|error| format!("Cannot create a working folder in the output folder: {error}"))?;
    command.args(["--download-archive", "delivered.txt"]);
    command.args([
        "-x",
        "--audio-format",
        &job.request.format,
        "--audio-quality",
        &job.request.quality,
    ]);
    command.arg("--ffmpeg-location").arg(ffmpeg_dir);
    if let Some((name, path)) = &tools.js_runtime {
        command
            .arg("--js-runtimes")
            .arg(format!("{name}:{}", path.to_string_lossy()));
    }
    if job.request.embed_metadata {
        command.arg("--embed-metadata");
    }
    if job.request.embed_artwork {
        command.args(artwork_args(&job.request.format));
    }
    command.args([
        "--newline",
        "--progress-template",
        PROGRESS_TEMPLATE,
    ]);
    command.args(["--progress", "--no-quiet", "--print", &file_report(&job.id)]);
    if collection {
        command.args(["--yes-playlist", "--ignore-errors"]);
        // Album order survives in players even without numbered filenames,
        // and YouTube Music's "Album - " playlist prefix stays out of folders.
        command.args([
            "--parse-metadata",
            "playlist_index:%(track_number)s",
            "--replace-in-metadata",
            "playlist_title",
            "^Album - ",
            "",
        ]);
    } else {
        command.arg("--no-playlist");
    }
    // The folder is where yt-dlp runs, not an argument, because it would expand
    // variables in an argument.
    command
        .current_dir(work)
        // Two tracks may share a title, so partial files go by their ID.
        .args(["-o", "%(extractor_key)s-%(id).80s.%(ext)s"])
        .arg("--")
        .arg(&job.request.url);
    Ok(command)
}

fn delivered_list(app_data: &Path, job_id: &str) -> PathBuf {
    let id: String = job_id.chars().filter(char::is_ascii_alphanumeric).collect();
    app_data.join("delivered").join(format!("{id}.txt"))
}

/// Notes a saved track in the format of yt-dlp's download archive.
fn remember_delivered(app_data: &Path, job_id: &str, report: &Finished) {
    let (Some(extractor), Some(id)) = (report.text(&["extractor_key"]), report.text(&["id"])) else {
        return;
    };
    let list = delivered_list(app_data, job_id);
    let written = list
        .parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| std::fs::OpenOptions::new().create(true).append(true).open(&list))
        .and_then(|mut file| writeln!(file, "{} {id}", extractor.to_lowercase()));
    if let Err(error) = written {
        log::warn!("Could not note a saved track: {error}");
    }
}

/// Lets the job download everything again.
pub fn forget_delivered(app_data: &Path, job_id: &str) {
    let _ = std::fs::remove_file(delivered_list(app_data, job_id));
}

fn build_spotdl_command(
    job: &DownloadJob,
    work: &Path,
    tools: &Toolchain,
    settings: &AppSettings,
) -> Result<Command, String> {
    let spotdl = tools.spotdl.as_deref().ok_or_else(|| {
        "SpotDL is required for Spotify downloads and was not found. Install SpotDL, then refresh Settings → Components."
            .to_string()
    })?;
    let ffmpeg = tools.ffmpeg.as_deref().ok_or_else(|| {
        "FFmpeg is required for Spotify downloads. Open Settings → Components.".to_string()
    })?;

    let mut command = Command::new(spotdl);
    // SpotDL cleans up every part of a full path and would save `.nekuloader`
    // as `nekuloader`, so it gets the folder as the place to run in.
    command.current_dir(staging::spotdl_folder(work)).args(spotdl_args(job, ffmpeg)?);
    // SpotDL understands an explicit cookie file only, not a browser jar.
    if settings.cookie_mode == "file"
        && let Some(path) = settings.cookie_file.as_deref().filter(|v| !v.trim().is_empty())
    {
        command.arg("--cookie-file").arg(path);
    }
    Ok(command)
}

fn spotdl_args(job: &DownloadJob, ffmpeg: &Path) -> Result<Vec<OsString>, String> {
    let format = spotdl_format(&job.request.format)?;
    let bitrate = spotdl_bitrate(format, &job.request.quality)?;
    let template = if is_collection(job) {
        if job.request.track_numbers && job.request.media_kind == MediaKind::Album {
            // SpotDL leaves the list position of album tracks empty.
            "{list-name}/{track-number} - {title}.{output-ext}"
        } else if job.request.track_numbers {
            "{list-name}/{list-position} - {title}.{output-ext}"
        } else {
            "{list-name}/{title}.{output-ext}"
        }
    } else {
        "{title}.{output-ext}"
    };
    let mut args = vec![
        OsString::from("download"),
        // SpotDL's parser requires the positional query immediately after the
        // operation. Detection guarantees this is a normalized http(s) URL,
        // so it cannot be mistaken for an option; it is never passed to a shell.
        OsString::from(&job.request.url),
        OsString::from("--format"),
        OsString::from(format),
        OsString::from("--bitrate"),
        OsString::from(bitrate),
        OsString::from("--ffmpeg"),
        ffmpeg.as_os_str().to_owned(),
        OsString::from("--yt-dlp-args"),
        OsString::from("--ignore-config --no-plugin-dirs --no-exec --no-update"),
        OsString::from("--output"),
        OsString::from(template),
        OsString::from("--overwrite"),
        OsString::from("skip"),
        OsString::from("--simple-tui"),
        OsString::from("--log-level"),
        OsString::from("INFO"),
    ];
    if !job.request.embed_artwork {
        args.push(OsString::from("--skip-album-art"));
    }
    Ok(args)
}

fn spotdl_format(format: &str) -> Result<&'static str, String> {
    match format {
        "mp3" => Ok("mp3"),
        "flac" => Ok("flac"),
        "opus" => Ok("opus"),
        "m4a" => Ok("m4a"),
        "wav" => Ok("wav"),
        "vorbis" => Ok("ogg"),
        "alac" => Err(
            "ALAC output is not supported for Spotify downloads. Choose FLAC or M4A instead."
                .into(),
        ),
        _ => Err(format!("{format} output is not supported by SpotDL")),
    }
}

fn spotdl_bitrate(format: &str, quality: &str) -> Result<String, String> {
    if matches!(format, "flac" | "wav") {
        return Ok("disable".into());
    }

    let normalized = quality.trim().to_ascii_lowercase();
    if matches!(
        normalized.as_str(),
        "auto" | "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9"
    ) {
        return Ok(normalized);
    }
    let number = normalized
        .strip_suffix("kbps")
        .or_else(|| normalized.strip_suffix('k'))
        .unwrap_or(&normalized)
        .parse::<u16>()
        .map_err(|_| "Choose a valid Spotify output quality".to_string())?;
    if !matches!(
        number,
        8 | 16 | 24 | 32 | 40 | 48 | 64 | 80 | 96 | 112 | 128 | 160 | 192 | 224 | 256 | 320
    ) {
        return Err("Choose a SpotDL bitrate from 8 to 320 kbps".into());
    }
    Ok(format!("{number}k"))
}

fn is_collection(job: &DownloadJob) -> bool {
    matches!(
        job.request.media_kind,
        MediaKind::Album | MediaKind::Playlist
    )
}

fn managed_path(tools: &Toolchain, app_data: &Path) -> Result<OsString, String> {
    let mut directories = Vec::<PathBuf>::new();
    for executable in [
        tools.spotdl.as_deref(),
        tools.yt_dlp.as_deref(),
        tools.ffmpeg.as_deref(),
        tools.ffprobe.as_deref(),
    ]
    .into_iter()
    .flatten()
    {
        if let Some(parent) = executable.parent() {
            push_unique_path(&mut directories, parent.to_path_buf());
        }
    }
    if let Some((_, executable)) = &tools.js_runtime
        && let Some(parent) = executable.parent()
    {
        push_unique_path(&mut directories, parent.to_path_buf());
    }
    push_unique_path(&mut directories, app_data.join("tools").join("current"));
    push_unique_path(&mut directories, app_data.join("tools").join("bin"));
    if let Some(existing) = env::var_os("PATH") {
        for directory in env::split_paths(&existing) {
            push_unique_path(&mut directories, directory);
        }
    }
    env::join_paths(directories)
        .map_err(|error| format!("Could not construct the downloader PATH: {error}"))
}

fn push_unique_path(paths: &mut Vec<PathBuf>, candidate: PathBuf) {
    if !paths.iter().any(|path| path == &candidate) {
        paths.push(candidate);
    }
}

const MAX_CAPTURED_LOG_BYTES: usize = 1024 * 1024;
const MAX_METADATA_OUTPUT_BYTES: usize = 16 * 1024 * 1024;
const METADATA_INSPECTION_TIMEOUT: Duration = Duration::from_secs(45);

async fn read_bounded_complete<R>(mut reader: R, limit: usize) -> Result<Vec<u8>, String>
where
    R: tokio::io::AsyncRead + Unpin,
{
    let mut output = Vec::with_capacity(limit.min(64 * 1024));
    let mut exceeded = false;
    let mut chunk = [0_u8; 8 * 1024];
    loop {
        let count = reader
            .read(&mut chunk)
            .await
            .map_err(|error| format!("Could not read provider metadata: {error}"))?;
        if count == 0 {
            break;
        }
        if !exceeded && output.len().saturating_add(count) <= limit {
            output.extend_from_slice(&chunk[..count]);
        } else {
            // Continue draining the pipe so the child cannot deadlock while it
            // exits, but do not retain an incomplete JSON document.
            exceeded = true;
        }
    }
    if exceeded {
        Err(format!(
            "Provider metadata exceeded the {} MiB safety limit",
            limit / (1024 * 1024)
        ))
    } else {
        Ok(output)
    }
}

async fn read_bounded_tail<R>(mut reader: R, limit: usize) -> String
where
    R: tokio::io::AsyncRead + Unpin,
{
    let mut tail = Vec::with_capacity(limit.min(16 * 1024));
    let mut chunk = [0_u8; 8 * 1024];
    loop {
        match reader.read(&mut chunk).await {
            Ok(0) | Err(_) => break,
            Ok(count) => append_bounded_tail(&mut tail, &chunk[..count], limit),
        }
    }
    String::from_utf8_lossy(&tail).into_owned()
}

fn append_bounded_tail(tail: &mut Vec<u8>, chunk: &[u8], limit: usize) {
    if limit == 0 {
        tail.clear();
        return;
    }
    if chunk.len() >= limit {
        tail.clear();
        tail.extend_from_slice(&chunk[chunk.len() - limit..]);
        return;
    }
    let retained = limit.saturating_sub(chunk.len()).min(tail.len());
    if retained < tail.len() {
        let start = tail.len() - retained;
        tail.copy_within(start.., 0);
        tail.truncate(retained);
    }
    tail.extend_from_slice(chunk);
}

/// The `download:` part of a progress template selects the progress type and is
/// not printed, so the printed line carries its own marker.
const PROGRESS_MARKER: &str = "neku-progress|";
/// Printed by yt-dlp with the final path once a track is completely done.
/// The job ID makes the marker unguessable: titles are printed too, and one
/// with a line break in it could otherwise pose as a report.
fn file_marker(job_id: &str) -> String {
    format!("neku-file-{job_id}|")
}

fn file_report(job_id: &str) -> String {
    format!(
        "after_move:{}%(.{{id,extractor_key,webpage_url,title,track,playlist_title,album,playlist_index,track_number,filepath}})j",
        file_marker(job_id)
    )
}
/// The generic extractor would follow a redirect to any address, including
/// ones inside the user's own network.
const EXTRACTORS: [&str; 2] = ["--use-extractors", "all,-generic"];
const PROGRESS_TEMPLATE: &str =
    "download:neku-progress|%(progress._percent_str)s|%(progress._speed_str)s|%(progress._eta_str)s";

fn parse_progress(line: &str) -> Option<(f64, String, String)> {
    let payload = line.trim_start().strip_prefix(PROGRESS_MARKER)?;
    let mut fields = payload.split('|');
    let percent = fields.next()?.trim().trim_end_matches('%').parse().ok()?;
    let speed = fields.next().unwrap_or_default().trim().to_string();
    let eta = fields.next().unwrap_or_default().trim().to_string();
    Some((percent, speed, eta))
}

fn preview_artist(data: &Value) -> Option<String> {
    string_field(data, &["artist", "uploader", "channel"]).or_else(|| {
        data.get("entries")?.as_array()?.iter().find_map(|entry| {
            string_field(entry, &["artist", "uploader", "channel"])
        })
    })
}

fn string_field(value: &Value, keys: &[&str]) -> Option<String> {
    keys.iter()
        .find_map(|key| value.get(*key).and_then(Value::as_str).filter(|text| !text.trim().is_empty()))
        .map(ToOwned::to_owned)
}

fn clean_error(raw: &str) -> String {
    let meaningful = raw
        .lines()
        .rev()
        .find(|line| !line.trim().is_empty())
        .unwrap_or("The downloader exited unexpectedly")
        .trim();
    redact_home(meaningful).chars().take(500).collect()
}

#[cfg(test)]
mod tests {
    #[cfg(unix)]
    #[tokio::test]
    async fn fake_downloader_streams_progress_errors_and_persistent_logs() {
        use std::os::unix::fs::PermissionsExt;
        let root = std::env::temp_dir().join(format!("neku-fake-ytdlp-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&root).unwrap();
        let executable = root.join("fake yt-dlp");
        let mut job = sample_spotify_job();
        let report = format!("{}{{\"filepath\":\"/music/test.mp3\"}}", super::file_marker(&job.id));
        std::fs::write(&executable, format!("#!/bin/sh\nprintf '%s\\n' 'neku-progress|42.0%|1 MiB/s|00:03' '{report}'\nprintf '%s\\n' 'ERROR: unavailable track' >&2\nexit 0\n")).unwrap();
        std::fs::set_permissions(&executable, std::fs::Permissions::from_mode(0o755)).unwrap();
        let db = super::Database::new(root.join("jobs.db")).unwrap();
        let app = tauri::test::mock_app();
        let mut files = Vec::new();
        let outcome = super::run_streaming(super::Command::new(&executable), "fake yt-dlp", &mut job,
            &db, app.handle(), &super::CancellationToken::new(), &mut files, |report| Ok(report.file), |job, line| {
                if let Some((percent, _, _)) = super::parse_progress(line) { job.progress = percent; true } else { false }
            }).await.unwrap();
        assert!(outcome.success); // yt-dlp can exit 0 despite an unavailable entry.
        assert_eq!(outcome.errors, 1);
        assert_eq!(outcome.produced, 1);
        assert_eq!(files, [std::path::PathBuf::from("test.mp3")]);
        assert_eq!(job.progress, 42.0);
        let saved = db.get_job(&job.id).unwrap().unwrap();
        assert!(saved.recent_log.iter().any(|line| line.contains("unavailable track")));
        assert!(!saved.recent_log.iter().any(|line| line.starts_with("neku-progress|")));
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn album_preview_uses_entry_artist_when_collection_metadata_is_blank() {
        let data = serde_json::json!({
            "artist": " ", "uploader": null,
            "entries": [null, {"channel": "Album artist"}]
        });
        assert_eq!(super::preview_artist(&data).as_deref(), Some("Album artist"));
        let data = serde_json::json!({"artist": "Catalog artist", "entries": [{"artist": "Other"}]});
        assert_eq!(super::preview_artist(&data).as_deref(), Some("Catalog artist"));
        assert_eq!(super::preview_artist(&serde_json::json!({"entries": [null]})), None);
    }

    #[test]
    fn old_saved_jobs_load_without_partial_completion_metadata() {
        let mut value = serde_json::to_value(sample_spotify_job()).unwrap();
        value.as_object_mut().unwrap().remove("unavailableTracks");
        let job: super::DownloadJob = serde_json::from_value(value).unwrap();
        assert_eq!(job.unavailable_tracks, 0);
    }
    use super::*;
    use crate::models::DownloadRequest;

    #[test]
    fn parses_structured_progress() {
        let parsed = parse_progress("neku-progress| 42.5%|3.2MiB/s|00:12").unwrap();
        assert_eq!(parsed.0, 42.5);
        assert_eq!(parsed.1, "3.2MiB/s");
        assert_eq!(parsed.2, "00:12");
    }

    #[test]
    fn bounded_log_capture_preserves_only_the_meaningful_tail() {
        let mut tail = Vec::new();
        append_bounded_tail(&mut tail, b"012345", 8);
        append_bounded_tail(&mut tail, b"6789", 8);
        assert_eq!(tail, b"23456789");

        append_bounded_tail(&mut tail, b"abcdefghijkl", 8);
        assert_eq!(tail, b"efghijkl");
    }

    #[tokio::test]
    async fn bounded_metadata_capture_rejects_incomplete_json() {
        assert_eq!(
            read_bounded_complete(&br#"{"ok":true}"#[..], 32)
                .await
                .unwrap(),
            br#"{"ok":true}"#
        );
        let error = read_bounded_complete(&b"0123456789"[..], 8)
            .await
            .unwrap_err();
        assert!(error.contains("safety limit"));
    }

    #[test]
    fn routes_only_direct_audio_providers_to_ytdlp() {
        for provider in [
            Provider::YouTube,
            Provider::YouTubeMusic,
            Provider::SoundCloud,
        ] {
            assert_eq!(
                backend_for_provider(&provider).unwrap(),
                DownloadBackend::YtDlp
            );
        }
        assert_eq!(
            backend_for_provider(&Provider::Spotify).unwrap(),
            DownloadBackend::SpotDl
        );
        assert_eq!(
            backend_for_provider(&Provider::AppleMusic).unwrap(),
            DownloadBackend::Catalog
        );
        assert_eq!(
            backend_for_provider(&Provider::Deezer).unwrap(),
            DownloadBackend::Catalog
        );
        assert!(backend_for_provider(&Provider::Unknown).is_err());
    }

    #[test]
    fn parses_playlist_position_and_sanitizes_names() {
        assert_eq!(parse_item("[download] Downloading item 3 of 12"), Some((3, 12)));
        assert_eq!(parse_item("[download] 50%"), None);
        assert_eq!(sanitize_file_name("AC/DC: Back in Black?", 150), "AC_DC_ Back in Black_");
        assert_eq!(sanitize_file_name("con", 150), "_con");
        assert_eq!(sanitize_file_name("  ...  ", 150), "Untitled");
        assert_eq!(output_extension("vorbis"), "ogg");
        assert!(friendly_error("ERROR: Sign in to confirm you're not a bot").contains("cookies"));
        assert!(friendly_error("ERROR: unable to download video data: HTTP Error 403: Forbidden").contains("403"));
    }

    #[test]
    fn shortened_names_do_not_end_in_a_dot_or_space() {
        assert_eq!(sanitize_file_name("Vol. 2", 5), "Vol");
        assert_eq!(sanitize_file_name("Привет мир", 6), "Привет");
        let limit = name_limit(&Path::new("C:/").join("m".repeat(120)));
        assert!(limit < 150);
        assert_eq!(name_limit(&Path::new("C:/").join("m".repeat(400))), 40);
    }

    #[test]
    fn unfinished_files_stay_out_of_the_music_folder() {
        let mut job = sample_spotify_job();
        job.request.provider = Provider::YouTube;
        let tools = Toolchain {
            yt_dlp: Some("yt-dlp".into()),
            ffmpeg: Some("/tools/ffmpeg".into()),
            ffprobe: None,
            spotdl: None,
            js_runtime: None,
        };
        let settings = AppSettings::defaults("/home/neku");
        let root = std::env::temp_dir().join(format!("neku-args-{}", uuid::Uuid::new_v4()));
        let (work, app_data) = (root.join("work"), root.join("data"));
        std::fs::create_dir_all(&work).unwrap();
        let command = build_ytdlp_command(&job, &work, &tools, &app_data, &settings).unwrap();
        let args: Vec<String> = command
            .as_std()
            .get_args()
            .map(|value| value.to_string_lossy().into_owned())
            .collect();
        assert_eq!(command.as_std().get_current_dir(), Some(work.as_path()));
        // It must not even know the music folder.
        assert!(!args.iter().any(|value| value.contains("/tmp/music")));
        assert_eq!(argument_value(&args, "--encoding"), Some("utf-8"));

        // Only a track that was really saved is skipped next time.
        let report = Finished::parse(&work, r#"{"filepath":"a.mp3","id":"abc","extractor_key":"Youtube"}"#).unwrap();
        remember_delivered(&app_data, &job.id, &report);
        build_ytdlp_command(&job, &work, &tools, &app_data, &settings).unwrap();
        assert_eq!(std::fs::read_to_string(work.join("delivered.txt")).unwrap().trim(), "youtube abc");
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn reports_name_tracks_and_cannot_point_outside_the_working_folder() {
        let work = Path::new("/music/.nekuloader/x");
        let parse = |report: &str| Finished::parse(work, report);
        assert_eq!(parse(r#"{"filepath":"C:\\Users\\Mine.mp3"}"#).unwrap().file, work.join("Mine.mp3"));
        assert_eq!(parse(r#"{"filepath":"../../Mine.mp3"}"#).unwrap().file, work.join("Mine.mp3"));
        assert!(parse(r#"{"filepath":".."}"#).is_none());
        assert!(parse("Mine.mp3").is_none());

        let mut job = sample_spotify_job();
        job.request.output_dir = "/music".into();
        job.request.media_kind = MediaKind::Track;
        let report = parse(r#"{"filepath":"Youtube-1.mp3","title":"AC/DC: Кто там?","playlist_title":"..","playlist_index":7}"#).unwrap();
        assert_eq!(final_name(&job, &report), Path::new("AC⧸DC： Кто там？.mp3"));
        job.request.media_kind = MediaKind::Playlist;
        job.request.track_numbers = true;
        assert_eq!(final_name(&job, &report), Path::new("Untitled").join("007 - AC⧸DC： Кто там？.mp3"));
        job.request.track_numbers = false;
        assert_eq!(final_name(&job, &report), Path::new("Untitled").join("AC⧸DC： Кто там？.mp3"));
    }

    #[test]
    fn maps_spotify_formats_and_rejects_alac() {
        assert_eq!(spotdl_format("vorbis").unwrap(), "ogg");
        assert_eq!(spotdl_format("flac").unwrap(), "flac");
        assert!(spotdl_format("alac").unwrap_err().contains("ALAC"));
        assert_eq!(spotdl_bitrate("ogg", "320").unwrap(), "320k");
        assert_eq!(spotdl_bitrate("opus", "256kbps").unwrap(), "256k");
        assert_eq!(spotdl_bitrate("flac", "0").unwrap(), "disable");
    }

    #[test]
    fn constructs_spotdl_argv_without_shell_interpolation() {
        let mut job = sample_spotify_job();
        job.request.output_dir = "/tmp/Neku music;safe".into();
        job.request.media_kind = MediaKind::Playlist;
        job.request.format = "vorbis".into();
        job.request.quality = "320".into();
        let ffmpeg = Path::new("/opt/Neku Tools/ffmpeg");

        let args = spotdl_args(&job, ffmpeg).unwrap();
        let args: Vec<String> = args
            .iter()
            .map(|argument| argument.to_string_lossy().into_owned())
            .collect();

        assert_eq!(args.first().map(String::as_str), Some("download"));
        assert_eq!(args.get(1), Some(&job.request.url));
        assert_eq!(argument_value(&args, "--format"), Some("ogg"));
        assert_eq!(argument_value(&args, "--bitrate"), Some("320k"));
        assert_eq!(
            argument_value(&args, "--ffmpeg"),
            Some("/opt/Neku Tools/ffmpeg")
        );
        assert_eq!(
            argument_value(&args, "--yt-dlp-args"),
            Some("--ignore-config --no-plugin-dirs --no-exec --no-update")
        );
        assert_eq!(
            argument_value(&args, "--output"),
            Some("{list-name}/{list-position} - {title}.{output-ext}")
        );
        job.request.media_kind = MediaKind::Album;
        let args = spotdl_args(&job, ffmpeg).unwrap();
        assert!(args.contains(&OsString::from("{list-name}/{track-number} - {title}.{output-ext}")));
        assert!(!args.iter().any(|argument| argument == "--audio-format"));
    }

    #[test]
    fn rejects_alac_before_constructing_a_spotify_command() {
        let mut job = sample_spotify_job();
        job.request.format = "alac".into();
        let error = spotdl_args(&job, Path::new("/tools/ffmpeg")).unwrap_err();
        assert!(error.contains("ALAC"));
    }

    fn argument_value<'a>(args: &'a [String], option: &str) -> Option<&'a str> {
        args.iter()
            .position(|argument| argument == option)
            .and_then(|index| args.get(index + 1))
            .map(String::as_str)
    }

    fn sample_spotify_job() -> DownloadJob {
        let now = Utc::now();
        DownloadJob {
            id: "spotify-test".into(),
            request: DownloadRequest {
                url: "https://open.spotify.com/track/abc?si=def&value=safe".into(),
                title: None,
                artist: None,
                provider: Provider::Spotify,
                media_kind: MediaKind::Track,
                format: "mp3".into(),
                quality: "320".into(),
                output_dir: "/tmp/music".into(),
                track_numbers: true,
                embed_metadata: true,
                embed_artwork: true,
            },
            title: "Test track".into(),
            artist: "Test artist".into(),
            status: JobStatus::Queued,
            progress: 0.0,
            speed: String::new(),
            eta: String::new(),
            stage: "Queued".into(),
            error: None,
            created_at: now,
            updated_at: now,
            recent_log: Vec::new(),
            unavailable_tracks: 0,
            output_path: None,
        }
    }
}
