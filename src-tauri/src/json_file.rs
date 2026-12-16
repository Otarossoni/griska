use std::{
    fs::{self, File},
    io::{self, BufReader, Write},
    path::Path,
};

use serde::{de::DeserializeOwned, Serialize};

pub fn read<T: DeserializeOwned>(path: &Path) -> io::Result<T> {
    Ok(serde_json::from_reader(BufReader::new(File::open(path)?))?)
}

/// Replaces the file in one step, so that a crash never leaves it half written.
pub fn write<T: Serialize>(path: &Path, value: &T) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    let mut temporary = path.as_os_str().to_owned();
    temporary.push(".tmp");

    let mut file = File::create(&temporary)?;
    file.write_all(&serde_json::to_vec_pretty(value)?)?;
    file.sync_all()?;
    fs::rename(&temporary, path)
}
