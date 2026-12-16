use std::{
    io,
    path::{Path, PathBuf},
};

use serde::Serialize;
use tauri::{AppHandle, Manager};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiskUsage {
    total_bytes: u64,
    /// Space this user can actually write to, which excludes reserved blocks.
    available_bytes: u64,
}

/// Directory that decides which disk is measured.
///
/// Recordings have no configurable location yet, so this is the app data
/// directory. Once that setting exists, only this function has to change.
pub fn storage_dir(app: &AppHandle) -> tauri::Result<PathBuf> {
    app.path().app_local_data_dir()
}

/// Measures the disk that holds `path`, even if `path` was not created yet.
fn disk_usage(path: &Path) -> io::Result<DiskUsage> {
    let existing = path
        .ancestors()
        .find(|ancestor| ancestor.exists())
        .ok_or_else(|| io::Error::from(io::ErrorKind::NotFound))?;

    Ok(DiskUsage {
        total_bytes: fs4::total_space(existing)?,
        available_bytes: fs4::available_space(existing)?,
    })
}

/// Space left on the disk that holds `path`, even if `path` was not created yet.
pub fn available_bytes(path: &Path) -> io::Result<u64> {
    disk_usage(path).map(|usage| usage.available_bytes)
}

#[tauri::command(async)]
pub fn get_disk_usage(app: AppHandle) -> Result<DiskUsage, String> {
    let dir = storage_dir(&app).map_err(|error| error.to_string())?;
    disk_usage(&dir).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn measures_an_existing_directory() {
        let usage = disk_usage(&std::env::temp_dir()).unwrap();

        assert!(usage.total_bytes > 0);
        assert!(usage.available_bytes <= usage.total_bytes);
    }

    #[test]
    fn falls_back_to_the_closest_existing_directory() {
        let parent = std::env::temp_dir();
        let missing = parent.join("griska-missing").join("recordings");

        let usage = disk_usage(&missing).unwrap();

        assert_eq!(usage.total_bytes, disk_usage(&parent).unwrap().total_bytes);
    }

    #[test]
    fn fails_when_no_ancestor_exists() {
        assert!(disk_usage(Path::new("")).is_err());
    }
}
