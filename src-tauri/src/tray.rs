//! Icon next to the clock, which keeps the app within reach while its window is hidden.

use tauri::{
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Manager, Wry,
};

use crate::commands;

const TRAY_ID: &str = "griska";
const RECORD_ID: &str = "record";
const OPEN_ID: &str = "open";
const QUIT_ID: &str = "quit";

/// Starts a recording or, during one, stops it.
struct RecordItem(MenuItem<Wry>);

/// Fails on a desktop that has no place for the icon.
pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let record = MenuItem::with_id(app, RECORD_ID, "Nova gravação", true, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let open = MenuItem::with_id(app, OPEN_ID, "Abrir o Griska", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, QUIT_ID, "Sair", true, None::<&str>)?;
    let mut tray = TrayIconBuilder::with_id(TRAY_ID)
        // Generated from tray-icon.svg.
        .icon(tauri::include_image!("icons/tray.png"))
        .title("Griska")
        .menu(&Menu::with_items(
            app,
            &[&record, &separator, &open, &quit],
        )?)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            RECORD_ID => start_or_stop(app),
            OPEN_ID => show_window(app),
            QUIT_ID => quit_app(app),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_window(tray.app_handle());
            }
        });
    // Linux shows the title when hovering, and would repeat the name.
    if cfg!(target_os = "windows") {
        tray = tray.tooltip("Griska");
    }
    tray.build(app)?;
    app.manage(RecordItem(record));
    Ok(())
}

/// Makes the menu match what the app is doing. Must be called when a recording or a dictation
/// starts or ends.
pub fn refresh(app: &AppHandle) {
    let current = app.clone();
    // Without waiting: the caller may hold something that the main thread is waiting for.
    let _ = app.run_on_main_thread(move || {
        let Some(item) = current.try_state::<RecordItem>() else {
            return;
        };
        let is_recording = commands::is_recording(&current);
        let _ = item.0.set_text(if is_recording {
            "Parar gravação"
        } else {
            "Nova gravação"
        });
        // Recording would end the dictation.
        let _ = item.0.set_enabled(!commands::is_dictating(&current));
    });
}

fn start_or_stop(app: &AppHandle) {
    if commands::is_recording(app) {
        commands::stop_recording_in_background(app);
    } else {
        show_window(app);
        commands::request_recording(app);
    }
}

/// Without the icon, a hidden window could not be brought back from the screen.
pub fn exists(app: &AppHandle) -> bool {
    app.tray_by_id(TRAY_ID).is_some()
}

/// Brings the window to the front, even if it is minimized or behind others.
pub fn show_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        // Wayland ignores an app that asks to restore or focus its window, but a window that has
        // just appeared comes to the front.
        if cfg!(target_os = "linux") && !window.is_focused().unwrap_or(false) {
            let _ = window.hide();
        }
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

fn quit_app(app: &AppHandle) {
    if commands::confirm_close(app) {
        // The question is in the window.
        show_window(app);
    } else {
        app.exit(0);
    }
}
