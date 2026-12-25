//! A private copy of the user's cookies.txt for each download.
//!
//! yt-dlp writes its cookie jar back to the file it was given. Several downloads
//! sharing the user's own file could overwrite each other or leave it cut short
//! when one is stopped, and the sign-in in it would be lost.

use std::{
    fs,
    path::{Path, PathBuf},
};

use uuid::Uuid;

use crate::models::AppSettings;

const FOLDER: &str = "cookie-copies";

/// Deletes the copy when the download that used it ends.
pub struct CookieCopy(PathBuf);

impl Drop for CookieCopy {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

/// Points `settings` at a fresh copy of the chosen cookies.txt, if there is one.
/// Keep the returned guard for as long as a process may read the copy.
pub fn isolate(settings: &mut AppSettings, app_data: &Path) -> Result<Option<CookieCopy>, String> {
    let Some(original) = settings
        .cookie_file
        .as_deref()
        .filter(|path| settings.cookie_mode == "file" && !path.trim().is_empty())
    else {
        return Ok(None);
    };
    let unreadable = |error: std::io::Error| {
        format!("The cookies.txt file chosen in Settings could not be read: {error}")
    };
    let folder = app_data.join(FOLDER);
    fs::create_dir_all(&folder).map_err(unreadable)?;
    let copy = CookieCopy(folder.join(format!("{}.txt", Uuid::new_v4().simple())));
    // Not fs::copy: that would carry a read-only attribute over to the copy.
    fs::write(&copy.0, fs::read(original).map_err(unreadable)?).map_err(unreadable)?;
    settings.cookie_file = Some(copy.0.to_string_lossy().into_owned());
    Ok(Some(copy))
}

/// Removes copies left behind by a crash.
pub fn clean_up(app_data: &Path) {
    let _ = fs::remove_dir_all(app_data.join(FOLDER));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn downloads_never_get_the_original_cookie_file() {
        let root = std::env::temp_dir().join(format!("neku-cookies-{}", Uuid::new_v4()));
        fs::create_dir_all(&root).unwrap();
        let original = root.join("cookies.txt");
        fs::write(&original, "session").unwrap();
        let mut settings = AppSettings::defaults("/home/test");
        assert!(isolate(&mut settings, &root).unwrap().is_none());

        settings.cookie_mode = "file".into();
        settings.cookie_file = Some(original.to_string_lossy().into_owned());
        let guard = isolate(&mut settings, &root).unwrap().unwrap();
        let copy = PathBuf::from(settings.cookie_file.clone().unwrap());
        assert_ne!(copy, original);
        fs::write(&copy, "").unwrap();
        assert_eq!(fs::read_to_string(&original).unwrap(), "session");
        drop(guard);
        assert!(!copy.exists());
        fs::remove_dir_all(root).unwrap();
    }
}
