//! Per-job working folders.
//!
//! Unfinished files never appear in the music folder under their final name.
//! Each job works in `<output>/.nekuloader/<job>`, on the same drive as the
//! output so that a finished track normally arrives with one atomic rename. Downloaders
//! only ever see this folder: yt-dlp takes a file with a matching name for its
//! own earlier download and would convert and delete a song of the user's.

use std::{
    fs,
    path::{Path, PathBuf},
};

const FOLDER: &str = ".nekuloader";
const RETRY_DELAY: std::time::Duration = std::time::Duration::from_millis(200);
const AUDIO: &[&str] = &["mp3", "flac", "opus", "m4a", "wav", "ogg"];

/// The working folder for a job. Short, because Windows tools stop at 260
/// characters for the whole path.
pub fn folder(output_dir: &Path, job_id: &str) -> PathBuf {
    let id: String = job_id
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .take(12)
        .collect();
    output_dir.join(FOLDER).join(id)
}

/// Creates the folder, dropping whatever an interrupted run left half-written.
/// Partial downloads stay, because yt-dlp continues them. A converted file does
/// not: a conversion that was cut short looks just like a finished one.
pub fn prepare(folder: &Path) -> Result<(), String> {
    create(folder)?;
    for file in files_below(folder) {
        if !is_resumable(&file) {
            let _ = fs::remove_file(file);
        }
    }
    Ok(())
}

fn create(folder: &Path) -> Result<(), String> {
    // Another job may be removing the shared parent at this very moment.
    fs::create_dir_all(folder)
        .or_else(|_| fs::create_dir_all(folder))
        .map_err(|error| format!("Cannot create a working folder in the output folder: {error}"))
}

/// [`prepare`] for SpotDL, which writes its tags last: a tagged file is known
/// to be complete and lets a resumed playlist skip that track.
pub fn prepare_tagged(folder: &Path) -> Result<(), String> {
    create(folder)?;
    for file in files_below(folder) {
        if !(is_audio(&file) && is_tagged(&file)) {
            let _ = fs::remove_file(file);
        }
    }
    Ok(())
}

/// SpotDL works in a folder of its own, because its finished tracks have their
/// final names and stay here until the run ends.
pub fn spotdl_folder(work: &Path) -> PathBuf {
    work.join("spotdl")
}

/// Brings tracks that SpotDL finished in an earlier run to the music folder.
pub fn rescue(work: &Path) -> Result<(), String> {
    // `<output>/.nekuloader/<job>`
    let Some(output_dir) = work.parent().and_then(Path::parent) else {
        return Ok(());
    };
    promote(&spotdl_folder(work), output_dir, true).map(|_| ())
}

/// Empties the folder after a failed attempt.
pub fn clear(folder: &Path) {
    let _ = fs::remove_dir_all(folder);
    let _ = fs::create_dir_all(folder);
}

/// Removes the job's folder, and the shared parent once no job uses it. Tracks
/// that SpotDL finished are saved first, and stay here if that fails.
pub fn discard(folder: &Path) {
    if let Err(error) = rescue(folder) {
        log::warn!("{error}");
        return;
    }
    // A helper that was just stopped may hold a file for a moment longer.
    for _ in 0..5 {
        if fs::remove_dir_all(folder).is_ok() || !folder.exists() {
            break;
        }
        std::thread::sleep(RETRY_DELAY);
    }
    if let Some(parent) = folder.parent() {
        // Fails, as intended, while another job still has a folder in it.
        let _ = fs::remove_dir(parent);
    }
}

/// Moves what SpotDL finished into the music folder, keeping sub-folders. With
/// `tagged_only`, untagged files are left behind because the run was cut short
/// and they may be incomplete.
pub fn promote(folder: &Path, output_dir: &Path, tagged_only: bool) -> Result<Vec<PathBuf>, String> {
    let mut moved = Vec::new();
    let mut failure = None;
    for file in files_below(folder) {
        let Ok(relative) = file.strip_prefix(folder) else {
            continue;
        };
        if !is_audio(&file) || is_intermediate(&file) || (tagged_only && !is_tagged(&file)) {
            continue;
        }
        // One stubborn file must not hold up the rest.
        match place(&file, &output_dir.join(relative), None) {
            Ok(path) => moved.push(path),
            Err(error) => failure = Some(error),
        }
    }
    match failure {
        Some(error) => Err(error),
        None => Ok(moved),
    }
}

/// Moves one finished track to `target` and returns where it ended up. An
/// existing file is never replaced: when it is the same recording it stays and
/// the new copy is dropped, otherwise the new track gets a number. `source` is
/// the page the track came from, when known.
pub fn place(file: &Path, target: &Path, source: Option<&str>) -> Result<PathBuf, String> {
    let failed = |error: std::io::Error| format!("Could not save {}: {error}", target.display());
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent).map_err(failed)?;
    }
    let mut free = target.to_path_buf();
    let mut number = 1;
    let mut attempt = 0;
    loop {
        match move_new(file, &free) {
            Ok(()) => return Ok(free),
            // Someone else's file, however recently it appeared.
            Err(_) if free.exists() => {
                if same_recording(file, &free, source) {
                    let _ = fs::remove_file(file);
                    return Ok(free);
                }
                number += 1;
                let stem = target.file_stem().unwrap_or_default().to_string_lossy();
                let extension = target.extension().unwrap_or_default().to_string_lossy();
                free = target.with_file_name(format!("{stem} ({number}).{extension}"));
            }
            // Antivirus programs and indexers open new files for a moment.
            Err(_) if attempt < 10 => {
                attempt += 1;
                std::thread::sleep(RETRY_DELAY);
            }
            Err(error) => return Err(failed(error)),
        }
    }
}

/// Moves a file, also to another drive, and fails when `target` exists.
/// `fs::rename` would replace it.
#[cfg(windows)]
fn move_new(file: &Path, target: &Path) -> std::io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::{MOVEFILE_COPY_ALLOWED, MoveFileExW};

    let wide = |path: &Path| -> std::io::Result<Vec<u16>> {
        let path = std::path::absolute(path)?.into_os_string();
        // The prefix switches the old limit of 260 characters off.
        let long = path.len() >= 240 && !path.to_string_lossy().starts_with(r"\\");
        let prefix = if long { r"\\?\" } else { "" };
        Ok(prefix.encode_utf16().chain(path.encode_wide()).chain(Some(0)).collect())
    };
    let (file, target) = (wide(file)?, wide(target)?);
    // SAFETY: both strings are zero-terminated and outlive the call.
    if unsafe { MoveFileExW(file.as_ptr(), target.as_ptr(), MOVEFILE_COPY_ALLOWED) } == 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}

#[cfg(not(windows))]
fn move_new(file: &Path, target: &Path) -> std::io::Result<()> {
    if let Err(error) = fs::hard_link(file, target) {
        if error.kind() == std::io::ErrorKind::AlreadyExists {
            return Err(error);
        }
        // Another drive, or a file system without hard links.
        let mut copy = fs::File::create_new(target)?;
        let copied = fs::File::open(file).and_then(|mut file| std::io::copy(&mut file, &mut copy));
        if let Err(error) = copied {
            let _ = fs::remove_file(target);
            return Err(error);
        }
    }
    fs::remove_file(file)
}

/// Finishes the artwork of a track while it is still in the working folder and
/// moves it into place. The kept thumbnail goes into WAV files, which yt-dlp
/// cannot do, and becomes `cover.jpg` in an album folder that has none.
pub fn deliver(
    file: &Path,
    target: &Path,
    album_folder: bool,
    source: Option<&str>,
) -> Result<PathBuf, String> {
    let image = file.with_extension("jpg");
    if image.is_file()
        && file.extension().is_some_and(|extension| extension == "wav")
        && let Ok(bytes) = fs::read(&image)
        && let Err(error) = crate::tagging::embed_cover(file, bytes)
    {
        log::warn!("Embedding artwork into a WAV file failed: {error}");
    }
    let placed = place(file, target, source)?;
    if image.is_file() {
        let cover = placed.with_file_name("cover.jpg");
        if !album_folder || move_new(&image, &cover).is_err() {
            let _ = fs::remove_file(&image);
        }
    }
    Ok(placed)
}

/// yt-dlp notes the source page in the tags. Files without it count as the same
/// when they carry the same name (the caller checked that) and length.
fn same_recording(new: &Path, existing: &Path, source: Option<&str>) -> bool {
    let known = crate::artwork::source_urls(existing);
    if let Some(source) = source
        && !known.is_empty()
    {
        return known.iter().any(|url| url == source);
    }
    let length = |path| crate::tagging::read_tags(path).and_then(|tags| tags.duration_seconds);
    match (length(new), length(existing)) {
        (Some(new), Some(existing)) => new > 0 && new.abs_diff(existing) <= 1,
        _ => false,
    }
}

fn is_tagged(path: &Path) -> bool {
    crate::tagging::read_tags(path).is_some_and(|tags| tags.title.is_some())
}

fn is_audio(path: &Path) -> bool {
    path.extension()
        .and_then(|value| value.to_str())
        .is_some_and(|value| AUDIO.contains(&value.to_ascii_lowercase().as_str()))
}

/// `song.temp.mp3` and `song.orig.mp3`, which FFmpeg steps write in between.
fn is_intermediate(path: &Path) -> bool {
    path.file_stem()
        .is_some_and(|stem| {
            let stem = stem.to_string_lossy();
            stem.ends_with(".temp") || stem.ends_with(".orig")
        })
}

/// `song.webm.part`, `song.webm.ytdl` and `song.webm.part-Frag12`.
fn is_resumable(path: &Path) -> bool {
    path.extension()
        .and_then(|value| value.to_str())
        .is_some_and(|value| value == "ytdl" || value == "part" || value.starts_with("part-Frag"))
}

fn files_below(folder: &Path) -> Vec<PathBuf> {
    let mut pending = vec![folder.to_path_buf()];
    let mut files = Vec::new();
    while let Some(directory) = pending.pop() {
        for entry in fs::read_dir(directory).into_iter().flatten().flatten() {
            match entry.file_type() {
                Ok(kind) if kind.is_dir() => pending.push(entry.path()),
                Ok(kind) if kind.is_file() => files.push(entry.path()),
                _ => {}
            }
        }
    }
    files
}

#[cfg(test)]
mod tests {
    use super::*;

    fn music_folder() -> PathBuf {
        let root = std::env::temp_dir().join(format!("neku-staging-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&root).unwrap();
        root
    }

    #[test]
    fn cleaning_up_never_touches_the_users_files() {
        let music = music_folder();
        // The old cleanup deleted all of these after a failed "X - Mr" match.
        for name in ["X - Mr.flac", "X - Mr.lrc", "X - Mr. Brightside.mp3"] {
            fs::write(music.join(name), b"mine").unwrap();
        }
        let work = folder(&music, "0b0e7a52-1111-2222-3333-444455556666");
        prepare(&work).unwrap();
        fs::write(work.join("X - Mr.webm.part"), b"x").unwrap();
        clear(&work);
        assert!(files_below(&work).is_empty());
        discard(&work);
        assert_eq!(fs::read_dir(&music).unwrap().count(), 3);
        fs::remove_dir_all(music).unwrap();
    }

    #[test]
    fn resuming_keeps_partial_downloads_but_not_cut_off_conversions() {
        let music = music_folder();
        let work = folder(&music, "job1");
        fs::create_dir_all(work.join("Album")).unwrap();
        for name in ["a.webm.part", "a.webm.ytdl", "a.webm.part-Frag3", "a.mp3", "a.temp.mp3", "a.jpg"] {
            fs::write(work.join("Album").join(name), b"x").unwrap();
        }
        prepare(&work).unwrap();
        let mut left: Vec<_> = files_below(&work)
            .iter()
            .map(|path| path.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        left.sort();
        assert_eq!(left, ["a.webm.part", "a.webm.part-Frag3", "a.webm.ytdl"]);
        fs::remove_dir_all(music).unwrap();
    }

    /// A silent WAV of the given length, optionally with the page it came from.
    fn wav(path: &Path, seconds: u32, source: Option<&str>) {
        let size = seconds * 8000;
        let mut bytes = Vec::new();
        bytes.extend(b"RIFF");
        bytes.extend((36 + size).to_le_bytes());
        bytes.extend(b"WAVEfmt ");
        bytes.extend(16_u32.to_le_bytes());
        for value in [1_u16, 1] {
            bytes.extend(value.to_le_bytes());
        }
        for value in [8000_u32, 8000] {
            bytes.extend(value.to_le_bytes());
        }
        for value in [1_u16, 8] {
            bytes.extend(value.to_le_bytes());
        }
        bytes.extend(b"data");
        bytes.extend(size.to_le_bytes());
        bytes.resize(bytes.len() + size as usize, 128);
        fs::write(path, bytes).unwrap();
        if let Some(source) = source {
            let tags = crate::tagging::CatalogTags {
                title: source.into(),
                artist: "A".into(),
                album: String::new(),
                album_artist: String::new(),
                track_number: None,
            };
            crate::tagging::write_catalog_tags(path, &tags).unwrap();
        }
    }

    #[test]
    fn promotion_keeps_folders_and_existing_files() {
        let music = music_folder();
        fs::create_dir_all(music.join("Альбом")).unwrap();
        fs::write(music.join("Альбом").join("old.mp3"), b"mine").unwrap();
        let work = folder(&music, "job2");
        fs::create_dir_all(work.join("Альбом")).unwrap();
        for name in ["old.mp3", "Песня.mp3", "Песня.temp.mp3", "notes.txt"] {
            fs::write(work.join("Альбом").join(name), b"new").unwrap();
        }

        // Nothing here has tags, so an interrupted run moves nothing.
        assert!(promote(&work, &music, true).unwrap().is_empty());
        let mut moved = promote(&work, &music, false).unwrap();
        moved.sort();
        assert_eq!(moved, [music.join("Альбом").join("old (2).mp3"), music.join("Альбом").join("Песня.mp3")]);
        assert_eq!(fs::read(music.join("Альбом").join("old.mp3")).unwrap(), b"mine");
        discard(&work);
        assert!(!music.join(FOLDER).exists());
        fs::remove_dir_all(music).unwrap();
    }

    #[test]
    fn a_song_with_the_same_name_is_kept_and_a_repeat_is_not_doubled() {
        let music = music_folder();
        let work = folder(&music, "job3");
        prepare(&work).unwrap();
        let target = music.join("Intro.wav");
        wav(&target, 3, Some("https://youtu.be/mine"));
        let original = fs::read(&target).unwrap();
        let new = work.join("Intro.wav");

        let other = Some("https://youtu.be/other");
        wav(&new, 3, other);
        assert_eq!(place(&new, &target, other).unwrap(), music.join("Intro (2).wav"));
        let other = Some("https://youtu.be/other");
        wav(&new, 3, other);
        assert_eq!(place(&new, &target, other).unwrap(), music.join("Intro (2).wav"));
        assert!(!new.exists());
        // Without a source page the length decides.
        wav(&new, 60, None);
        assert_eq!(place(&new, &target, None).unwrap(), music.join("Intro (3).wav"));
        assert_eq!(fs::read(&target).unwrap(), original);
        assert_eq!(fs::read_dir(&music).unwrap().count(), 4);
        fs::remove_dir_all(music).unwrap();
    }

    #[test]
    fn removing_a_job_saves_what_spotdl_finished() {
        let music = music_folder();
        let work = folder(&music, "job5");
        let spotdl = spotdl_folder(&work);
        prepare_tagged(&spotdl).unwrap();
        wav(&spotdl.join("done.wav"), 1, Some("https://youtu.be/done"));
        fs::write(spotdl.join("half.mp3"), b"x").unwrap();
        // Tagged as well, but under a working name.
        wav(&work.join("0-abc.wav"), 1, Some("https://youtu.be/abc"));
        discard(&work);
        let left: Vec<_> = fs::read_dir(&music).unwrap().flatten().map(|entry| entry.file_name()).collect();
        assert_eq!(left, ["done.wav"]);
        fs::remove_dir_all(music).unwrap();
    }

    #[test]
    fn a_wav_keeps_its_names_when_it_gets_a_cover() {
        use lofty::{
            config::WriteOptions,
            tag::{Accessor, Tag, TagExt, TagType},
        };
        let music = music_folder();
        let song = music.join("Song.wav");
        wav(&song, 1, None);
        // The way FFmpeg tags a WAV.
        let mut info = Tag::new(TagType::RiffInfo);
        info.set_title("Песня".into());
        info.set_artist("Neku".into());
        info.save_to_path(&song, WriteOptions::default()).unwrap();
        crate::tagging::embed_cover(&song, b"jpeg".to_vec()).unwrap();
        let tags = crate::tagging::read_tags(&song).unwrap();
        assert_eq!(tags.title.as_deref(), Some("Песня"));
        assert_eq!(tags.artist.as_deref(), Some("Neku"));
        assert!(tags.has_artwork);
        fs::remove_dir_all(music).unwrap();
    }

    #[test]
    fn moving_never_replaces_a_file() {
        let music = music_folder();
        let (new, existing) = (music.join("new.mp3"), music.join("Песня.mp3"));
        fs::write(&new, b"new").unwrap();
        fs::write(&existing, b"mine").unwrap();
        assert!(move_new(&new, &existing).is_err());
        assert_eq!(fs::read(&existing).unwrap(), b"mine");
        let long = music.join("d".repeat(120)).join("e".repeat(120));
        fs::create_dir_all(&long).unwrap();
        move_new(&new, &long.join("Песня.mp3")).unwrap();
        assert!(!new.exists());
        assert_eq!(fs::read(long.join("Песня.mp3")).unwrap(), b"new");
        fs::remove_dir_all(music).unwrap();
    }

    #[test]
    fn artwork_never_replaces_the_users_images() {
        let music = music_folder();
        let work = folder(&music, "job4");
        prepare(&work).unwrap();
        fs::write(music.join("Song.jpg"), b"mine").unwrap();
        for name in ["Song.mp3", "Song.jpg"] {
            fs::write(work.join(name), b"new").unwrap();
        }
        deliver(&work.join("Song.mp3"), &music.join("Song.mp3"), false, None).unwrap();
        assert_eq!(fs::read(music.join("Song.jpg")).unwrap(), b"mine");
        assert!(!music.join("cover.jpg").exists());
        for name in ["Next.mp3", "Next.jpg"] {
            fs::write(work.join(name), b"new").unwrap();
        }
        deliver(&work.join("Next.mp3"), &music.join("Album").join("Next.mp3"), true, None).unwrap();
        assert!(music.join("Album").join("cover.jpg").is_file());
        fs::remove_dir_all(music).unwrap();
    }

    #[test]
    fn one_job_does_not_remove_the_folder_of_another() {
        let music = music_folder();
        let (first, second) = (folder(&music, "aaa"), folder(&music, "bbb"));
        prepare(&first).unwrap();
        prepare(&second).unwrap();
        discard(&first);
        assert!(!first.exists());
        assert!(second.exists());
        fs::remove_dir_all(music).unwrap();
    }
}
