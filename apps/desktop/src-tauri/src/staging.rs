//! Per-job working folders.
//!
//! Unfinished files never appear in the music folder under their final name.
//! Each job works in `<output>/.nekuloader/<job>`, on the same drive as the
//! output so that a finished track arrives with one atomic rename. Cleaning up
//! after a failed attempt only ever touches this folder, never the user's
//! own files.

use std::{
    fs,
    path::{Path, PathBuf},
};

const FOLDER: &str = ".nekuloader";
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
    fs::create_dir_all(folder)
        .map_err(|error| format!("Cannot create a working folder in the output folder: {error}"))?;
    for file in files_below(folder) {
        if !is_resumable(&file) {
            let _ = fs::remove_file(file);
        }
    }
    Ok(())
}

/// [`prepare`] for SpotDL, which writes its tags last: a tagged file is known
/// to be complete and lets a resumed playlist skip that track.
pub fn prepare_tagged(folder: &Path) -> Result<(), String> {
    fs::create_dir_all(folder)
        .map_err(|error| format!("Cannot create a working folder in the output folder: {error}"))?;
    for file in files_below(folder) {
        if !(is_audio(&file) && is_tagged(&file)) {
            let _ = fs::remove_file(file);
        }
    }
    Ok(())
}

/// Empties the folder after a failed attempt.
pub fn clear(folder: &Path) {
    let _ = fs::remove_dir_all(folder);
    let _ = fs::create_dir_all(folder);
}

/// Removes the job's folder, and the shared parent once no job uses it.
pub fn discard(folder: &Path) {
    let _ = fs::remove_dir_all(folder);
    if let Some(parent) = folder.parent() {
        // Fails, as intended, while another job still has a folder in it.
        let _ = fs::remove_dir(parent);
    }
}

/// Moves finished audio into the music folder, keeping sub-folders. An existing
/// file is never replaced. With `tagged_only`, untagged files are left behind
/// because the run was cut short and they may be incomplete.
pub fn promote(folder: &Path, output_dir: &Path, tagged_only: bool) -> Vec<PathBuf> {
    let mut moved = Vec::new();
    for file in files_below(folder) {
        let Ok(relative) = file.strip_prefix(folder) else {
            continue;
        };
        if !is_audio(&file) || (tagged_only && !is_tagged(&file)) {
            continue;
        }
        let target = output_dir.join(relative);
        if target.exists() {
            continue;
        }
        if let Some(parent) = target.parent() {
            let _ = fs::create_dir_all(parent);
        }
        match fs::rename(&file, &target) {
            Ok(()) => moved.push(target),
            Err(error) => log::warn!("A finished track could not be moved into place: {error}"),
        }
    }
    moved
}

fn is_tagged(path: &Path) -> bool {
    crate::tagging::read_tags(path).is_some_and(|tags| tags.title.is_some())
}

fn is_audio(path: &Path) -> bool {
    path.extension()
        .and_then(|value| value.to_str())
        .is_some_and(|value| AUDIO.contains(&value.to_ascii_lowercase().as_str()))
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

    #[test]
    fn promotion_keeps_folders_and_existing_files() {
        let music = music_folder();
        fs::create_dir_all(music.join("Альбом")).unwrap();
        fs::write(music.join("Альбом").join("old.mp3"), b"mine").unwrap();
        let work = folder(&music, "job2");
        fs::create_dir_all(work.join("Альбом")).unwrap();
        fs::write(work.join("Альбом").join("old.mp3"), b"new").unwrap();
        fs::write(work.join("Альбом").join("Песня.mp3"), b"new").unwrap();
        fs::write(work.join("Альбом").join("notes.txt"), b"x").unwrap();

        // Nothing here has tags, so an interrupted run moves nothing.
        assert!(promote(&work, &music, true).is_empty());
        let moved = promote(&work, &music, false);
        assert_eq!(moved, [music.join("Альбом").join("Песня.mp3")]);
        assert_eq!(fs::read(music.join("Альбом").join("old.mp3")).unwrap(), b"mine");
        discard(&work);
        assert!(!music.join(FOLDER).exists());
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
