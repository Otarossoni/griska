//! The PulseAudio client of `cpal` sends an empty cookie when it finds none, and older PipeWire
//! servers, such as the 1.0 of Ubuntu 24.04, refuse it: the app then sees no device at all. It
//! also looks only in the home folder, and not in `XDG_CONFIG_HOME`, where libpulse keeps it.

use std::{
    fs, io,
    io::{Read, Write},
    os::unix::fs::OpenOptionsExt,
    path::{Path, PathBuf},
};

/// As in libpulse.
const COOKIE_LEN: usize = 256;

/// Where the cookie is, after creating it if there was none. `None` when the client of `cpal`
/// finds it by itself.
fn resolve(
    pulse_cookie: Option<&str>,
    home: &Path,
    config_home: Option<&Path>,
) -> io::Result<Option<PathBuf>> {
    let found_by_client = pulse_cookie.is_some_and(|path| Path::new(path).exists())
        || home.join(".config/pulse/cookie").exists()
        || home.join(".pulse-cookie").exists();
    if found_by_client {
        return Ok(None);
    }
    let path = config_home
        .map(Path::to_path_buf)
        .unwrap_or_else(|| home.join(".config"))
        .join("pulse/cookie");
    if !path.exists() {
        create(&path)?;
    }
    let is_default = path == home.join(".config/pulse/cookie");
    Ok((!is_default).then_some(path))
}

/// Random, and only readable by the user, as libpulse makes it.
fn create(path: &Path) -> io::Result<()> {
    let mut cookie = [0u8; COOKIE_LEN];
    fs::File::open("/dev/urandom")?.read_exact(&mut cookie)?;
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)?
        .write_all(&cookie)
}

/// Must be called before any thread starts, because it may set `PULSE_COOKIE`.
pub fn ensure() {
    #[allow(deprecated)]
    let Some(home) = std::env::home_dir() else {
        return;
    };
    let pulse_cookie = std::env::var("PULSE_COOKIE").ok();
    let config_home = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute());
    match resolve(pulse_cookie.as_deref(), &home, config_home.as_deref()) {
        Ok(Some(path)) => std::env::set_var("PULSE_COOKIE", path),
        Ok(None) => {}
        Err(error) => eprintln!("Could not prepare the PulseAudio cookie: {error}"),
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt;

    use super::*;

    #[test]
    fn leaves_a_cookie_that_the_client_finds() {
        let home = tempfile::tempdir().unwrap();
        fs::write(home.path().join(".pulse-cookie"), [1; COOKIE_LEN]).unwrap();

        assert_eq!(resolve(None, home.path(), None).unwrap(), None);
        assert!(!home.path().join(".config/pulse/cookie").exists());
    }

    #[test]
    fn points_to_the_cookie_of_libpulse_in_xdg_config_home() {
        let home = tempfile::tempdir().unwrap();
        let config = tempfile::tempdir().unwrap();
        let cookie = config.path().join("pulse/cookie");
        fs::create_dir_all(cookie.parent().unwrap()).unwrap();
        fs::write(&cookie, [7; COOKIE_LEN]).unwrap();

        let resolved = resolve(None, home.path(), Some(config.path())).unwrap();
        assert_eq!(resolved, Some(cookie.clone()));
        assert_eq!(fs::read(&cookie).unwrap(), vec![7; COOKIE_LEN]);
    }

    #[test]
    fn creates_one_where_libpulse_would() {
        let home = tempfile::tempdir().unwrap();

        assert_eq!(resolve(None, home.path(), None).unwrap(), None);
        let cookie = home.path().join(".config/pulse/cookie");
        assert_eq!(fs::read(&cookie).unwrap().len(), COOKIE_LEN);
        let mode = fs::metadata(&cookie).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
    }

    #[test]
    fn ignores_a_pulse_cookie_that_does_not_exist() {
        let home = tempfile::tempdir().unwrap();

        resolve(Some("/nowhere/cookie"), home.path(), None).unwrap();
        assert!(home.path().join(".config/pulse/cookie").exists());
    }
}
