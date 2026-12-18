//! Opening with the system, out of sight.

use std::{ffi::OsStr, time::Duration};

use tauri::{plugin::TauriPlugin, AppHandle, Manager, Wry};
use tauri_plugin_autostart::ManagerExt;

use crate::{
    commands,
    i18n::{fill, tr},
    tray,
};

/// Passed by the system when it opens the app.
const HIDDEN_ARG: &str = "--hidden";

/// Right after the login, the place of the tray icon may take a while to exist.
const TRAY_ATTEMPTS: u32 = 30;
const TRAY_INTERVAL: Duration = Duration::from_millis(500);

pub fn plugin() -> TauriPlugin<Wry> {
    tauri_plugin_autostart::Builder::new()
        .arg(HIDDEN_ARG)
        .build()
}

pub fn is_hidden<T: AsRef<OsStr>>(args: impl IntoIterator<Item = T>) -> bool {
    args.into_iter().any(|arg| arg.as_ref() == HIDDEN_ARG)
}

/// The window is created hidden, so that it does not flash when the system opens the app.
pub fn open_window(app: &AppHandle) {
    if !is_hidden(std::env::args_os()) {
        if let Some(window) = app.get_webview_window("main") {
            let _ = window.show();
            let _ = window.set_focus();
        }
    } else if !commands::wants_tray(app) {
        show_minimized(app);
    } else if !tray::exists(app) {
        wait_for_tray(app.clone());
    }
}

/// Without the icon, the app would be running with no way to reach it.
fn wait_for_tray(app: AppHandle) {
    std::thread::spawn(move || {
        for attempt in 1..=TRAY_ATTEMPTS {
            std::thread::sleep(TRAY_INTERVAL);
            let current = app.clone();
            let _ = app.run_on_main_thread(move || {
                tray::set_visible(&current, commands::wants_tray(&current));
                if attempt == TRAY_ATTEMPTS && !tray::exists(&current) {
                    show_minimized(&current);
                }
            });
            if tray::exists(&app) {
                return;
            }
        }
    });
}

/// Leaves alone a window that the user has already opened.
fn show_minimized(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        if !window.is_visible().unwrap_or(false) {
            let _ = window.show();
            let _ = window.minimize();
        }
    }
}

/// Asks the system, where the user can also change it. `None` during development, when the system
/// would open a build that does not work alone.
#[tauri::command(async)]
pub fn get_startup(app: AppHandle) -> Option<bool> {
    if tauri::is_dev() {
        return None;
    }
    match app.autolaunch().is_enabled() {
        Ok(enabled) => Some(enabled),
        Err(error) => {
            eprintln!("Could not read whether the app opens with the system: {error}");
            Some(false)
        }
    }
}

#[tauri::command(async)]
pub fn set_startup(app: AppHandle, enabled: bool) -> Result<(), String> {
    if tauri::is_dev() {
        return Ok(());
    }
    let startup = app.autolaunch();
    if enabled {
        startup.enable()
    } else {
        startup.disable()
    }
    .map_err(|error| fill(tr().startup_not_changed, &[("error", &error)]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_system_opens_the_app_hidden() {
        assert!(is_hidden(["/usr/bin/griska", "--hidden"]));
        assert!(!is_hidden(["/usr/bin/griska"]));
        assert!(!is_hidden(["/home/me/--hidden/griska"]));
    }
}
