//! The window of the welcome, smaller than the one of the app.

use std::{thread::sleep, time::Duration};

use tauri::{AppHandle, Emitter, LogicalSize, Manager, WebviewWindow};

use crate::{commands, pill};

const SIZE: LogicalSize<f64> = LogicalSize::new(440.0, 540.0);

/// More than `DURATION_MS` in `window-leaving.ts`, so that the last picture is empty.
const LEAVING_TIME: Duration = Duration::from_millis(180);
/// For the page to change while nobody sees it.
const CHANGING_TIME: Duration = Duration::from_millis(100);
/// For the page to fill the new size, which it may only know once the window is shown.
const FILLING_TIME: Duration = Duration::from_millis(150);

/// Before the window is shown for the first time.
pub fn prepare_window(app: &AppHandle) {
    if commands::load_settings(app).onboarded {
        return;
    }
    if let Some(window) = app.get_webview_window("main") {
        // The same limits instead of `set_resizable`, with which GTK chooses the size by itself.
        let _ = window.set_min_size(Some(SIZE));
        let _ = window.set_max_size(Some(SIZE));
        let _ = window.set_size(SIZE);
        let _ = window.center();
    }
}

/// Changes the window of the welcome for the one of the app. Out of sight, because a window that
/// grows shows its content being rearranged.
pub fn open_app(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        let _ = app.emit_to("main", "window-leaving", true);
        sleep(LEAVING_TIME);
        on_window(&app, |app, window| {
            let _ = window.hide();
            restore_size(app, window);
        });
        let _ = app.emit_to("main", "onboarding-closed", ());
        sleep(CHANGING_TIME);
        on_window(&app, |_, window| {
            let _ = window.show();
            let _ = window.set_focus();
        });
        sleep(FILLING_TIME);
        on_window(&app, |app, window| {
            // Only now is the new size known. The window is still empty.
            let _ = window.center();
            let _ = app.emit_to("main", "window-entering", ());
            pill::refresh(app);
        });
    });
}

fn on_window(app: &AppHandle, change: impl FnOnce(&AppHandle, &WebviewWindow) + Send + 'static) {
    let current = app.clone();
    let _ = app.run_on_main_thread(move || {
        if let Some(window) = current.get_webview_window("main") {
            change(&current, &window);
        }
    });
}

fn restore_size(app: &AppHandle, window: &WebviewWindow) {
    let windows = &app.config().app.windows;
    let Some(config) = windows.iter().find(|config| config.label == "main") else {
        return;
    };
    let min_size = config
        .min_width
        .zip(config.min_height)
        .map(|(width, height)| LogicalSize::new(width, height));
    let _ = window.set_max_size(None::<LogicalSize<f64>>);
    let _ = window.set_min_size(min_size);
    let wanted = LogicalSize::new(config.width, config.height);
    let _ = window.set_size(fit(wanted, screen_size(window)));
}

fn screen_size(window: &WebviewWindow) -> Option<LogicalSize<f64>> {
    let monitor = window.current_monitor().ok()??;
    Some(monitor.work_area().size.to_logical(monitor.scale_factor()))
}

fn fit(wanted: LogicalSize<f64>, screen: Option<LogicalSize<f64>>) -> LogicalSize<f64> {
    screen.map_or(wanted, |screen| {
        LogicalSize::new(
            wanted.width.min(screen.width),
            wanted.height.min(screen.height),
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_never_goes_beyond_the_screen() {
        let wanted = LogicalSize::new(1440.0, 900.0);
        let small = LogicalSize::new(1366.0, 728.0);
        assert_eq!(fit(wanted, Some(small)), small);
        assert_eq!(fit(wanted, Some(LogicalSize::new(1920.0, 1040.0))), wanted);
        assert_eq!(fit(wanted, None), wanted);
    }
}
