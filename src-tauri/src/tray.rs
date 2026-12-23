//! Icon next to the clock, which keeps the app within reach while its window is hidden.

use std::sync::{Mutex, PoisonError};
#[cfg(target_os = "linux")]
use std::{
    sync::atomic::{AtomicU32, Ordering},
    time::Duration,
};

#[cfg(target_os = "linux")]
use tauri::Emitter;
use tauri::{
    image::Image,
    menu::{IsMenuItem, Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Manager, WebviewWindow, Wry,
};

use crate::{commands, i18n::tr, library::TrackKind, pill};

const TRAY_ID: &str = "griska";
const RECORD_ID: &str = "record";
const PAUSE_ID: &str = "pause";
const MICROPHONE_ID: &str = "microphone";
const SYSTEM_ID: &str = "system";
const DICTATE_ID: &str = "dictate";
const OPEN_ID: &str = "open";
const SETTINGS_ID: &str = "settings";
const QUIT_ID: &str = "quit";

/// Menu items whose text follows what the app is doing and its language. `None` while there is no
/// icon.
#[derive(Default)]
struct Items(Mutex<Option<MenuItems>>);

struct MenuItems {
    /// Starts a recording or, during one, stops it.
    record: MenuItem<Wry>,
    /// Pauses a recording or a dictation or, while paused, resumes it.
    pause: MenuItem<Wry>,
    /// Turn a source of the recording off or on again.
    microphone: MenuItem<Wry>,
    system: MenuItem<Wry>,
    /// Starts a dictation or, during one, finishes it.
    dictate: MenuItem<Wry>,
    separator: PredefinedMenuItem<Wry>,
    open: MenuItem<Wry>,
    settings: MenuItem<Wry>,
    quit: MenuItem<Wry>,
    in_menu: InMenu,
}

/// The items that are only in the menu while they are of use.
#[derive(Clone, Copy, Default, PartialEq)]
struct InMenu {
    pause: bool,
    microphone: bool,
    system: bool,
}

impl MenuItems {
    fn menu(&self, app: &AppHandle) -> tauri::Result<Menu<Wry>> {
        let mut items: Vec<&dyn IsMenuItem<Wry>> = vec![&self.record];
        if self.in_menu.pause {
            items.push(&self.pause);
        }
        if self.in_menu.microphone {
            items.push(&self.microphone);
        }
        if self.in_menu.system {
            items.push(&self.system);
        }
        items.extend([
            &self.dictate as &dyn IsMenuItem<Wry>,
            &self.separator,
            &self.open,
            &self.settings,
            &self.quit,
        ]);
        Menu::with_items(app, &items)
    }
}

/// Shows or removes the icon. Must run on the main thread.
pub fn set_visible(app: &AppHandle, visible: bool) {
    if visible == exists(app) {
        return;
    }
    if visible {
        if let Err(error) = create(app) {
            eprintln!("Could not create the tray icon: {error}");
        }
    } else {
        app.remove_tray_by_id(TRAY_ID);
        items(app, |items| *items = None);
    }
}

fn items(app: &AppHandle, change: impl FnOnce(&mut Option<MenuItems>)) {
    app.manage(Items::default());
    let state = app.state::<Items>();
    change(&mut state.0.lock().unwrap_or_else(PoisonError::into_inner));
}

/// Tells what is in progress, with the colors of the pill. The dot also grows, because the one of the
/// idle icon is already red. Generated from tray-icon.svg and tray-icon-busy.svg.
fn icon(app: &AppHandle) -> Image<'static> {
    if commands::is_recording_paused(app) || commands::is_dictation_paused(app) {
        tauri::include_image!("icons/tray-paused.png")
    } else if commands::is_recording(app) {
        tauri::include_image!("icons/tray-recording.png")
    } else if commands::is_dictating(app) {
        tauri::include_image!("icons/tray-dictating.png")
    } else {
        tauri::include_image!("icons/tray.png")
    }
}

/// Fails on a desktop that has no place for the icon.
fn create(app: &AppHandle) -> tauri::Result<()> {
    let texts = tr();
    let record = MenuItem::with_id(app, RECORD_ID, texts.tray_new_recording, true, None::<&str>)?;
    let pause = MenuItem::with_id(
        app,
        PAUSE_ID,
        texts.tray_pause_recording,
        true,
        None::<&str>,
    )?;
    let microphone = MenuItem::with_id(
        app,
        MICROPHONE_ID,
        texts.tray_mute_microphone,
        true,
        None::<&str>,
    )?;
    let system = MenuItem::with_id(app, SYSTEM_ID, texts.tray_mute_system, true, None::<&str>)?;
    let dictate = MenuItem::with_id(
        app,
        DICTATE_ID,
        texts.tray_new_dictation,
        true,
        None::<&str>,
    )?;
    let separator = PredefinedMenuItem::separator(app)?;
    let open = MenuItem::with_id(app, OPEN_ID, texts.tray_open, true, None::<&str>)?;
    let settings = MenuItem::with_id(app, SETTINGS_ID, texts.tray_settings, true, None::<&str>)?;
    let quit = MenuItem::with_id(app, QUIT_ID, texts.tray_quit, true, None::<&str>)?;
    let created = MenuItems {
        record,
        pause,
        microphone,
        system,
        dictate,
        separator,
        open,
        settings,
        quit,
        in_menu: InMenu::default(),
    };
    let mut tray = TrayIconBuilder::with_id(TRAY_ID)
        .icon(icon(app))
        .menu(&created.menu(app)?)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            RECORD_ID => start_or_stop(app),
            PAUSE_ID => pause_or_resume(app),
            MICROPHONE_ID => {
                commands::toggle_source_in_background(app, TrackKind::Microphone);
            }
            SYSTEM_ID => commands::toggle_source_in_background(app, TrackKind::System),
            DICTATE_ID => start_or_finish_dictation(app),
            OPEN_ID => show_window(app),
            SETTINGS_ID => commands::open_settings(app),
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
    // Linux shows the title when hovering, and macOS writes it beside the icon, all the time.
    if cfg!(target_os = "linux") {
        tray = tray.title("Griska");
    } else {
        tray = tray.tooltip("Griska");
    }
    tray.build(app)?;
    items(app, |items| *items = Some(created));
    refresh(app);
    Ok(())
}

/// Makes the menu match what the app is doing. Must be called when a recording or a dictation
/// starts, pauses or ends, and when the language changes.
pub fn refresh(app: &AppHandle) {
    let current = app.clone();
    // Without waiting: the caller may hold something that the main thread is waiting for.
    let _ = app.run_on_main_thread(move || {
        items(&current, |items| {
            if let Some(items) = items {
                update(&current, items);
            }
        });
    });
}

fn update(app: &AppHandle, items: &mut MenuItems) {
    let microphone_muted = commands::is_source_muted(app, TrackKind::Microphone);
    let system_muted = commands::is_source_muted(app, TrackKind::System);
    let in_menu = InMenu {
        pause: commands::is_recording(app) || commands::is_dictating(app),
        microphone: microphone_muted.is_some(),
        system: system_muted.is_some(),
    };
    // Only when needed, because it may close a menu that is open.
    if in_menu != items.in_menu {
        items.in_menu = in_menu;
        if let (Some(tray), Ok(menu)) = (app.tray_by_id(TRAY_ID), items.menu(app)) {
            let _ = tray.set_menu(Some(menu));
        }
    }
    let MenuItems {
        record,
        pause,
        microphone,
        system,
        dictate,
        open,
        settings,
        quit,
        ..
    } = items;
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        let _ = tray.set_icon(Some(icon(app)));
    }
    let texts = tr();
    let is_recording = commands::is_recording(app);
    let is_dictating = commands::is_dictating(app);
    let _ = record.set_text(if is_recording {
        texts.tray_stop_recording
    } else {
        texts.tray_new_recording
    });
    // Recording would end the dictation.
    let _ = record.set_enabled(!is_dictating);
    let is_finishing = commands::is_dictation_finishing(app);
    let _ = pause.set_text(
        match (
            is_dictating,
            commands::is_recording_paused(app) || commands::is_dictation_paused(app),
        ) {
            (true, true) => texts.tray_resume_dictation,
            (true, false) => texts.tray_pause_dictation,
            (false, true) => texts.tray_resume_recording,
            (false, false) => texts.tray_pause_recording,
        },
    );
    let _ = pause.set_enabled(!is_finishing);
    let _ = microphone.set_text(if microphone_muted == Some(true) {
        texts.tray_unmute_microphone
    } else {
        texts.tray_mute_microphone
    });
    let _ = system.set_text(if system_muted == Some(true) {
        texts.tray_unmute_system
    } else {
        texts.tray_mute_system
    });
    let _ = dictate.set_text(if is_dictating {
        texts.tray_finish_dictation
    } else {
        texts.tray_new_dictation
    });
    // The microphone is in use by the recording.
    let _ = dictate.set_enabled(!is_recording && !is_finishing);
    let _ = open.set_text(texts.tray_open);
    let _ = settings.set_text(texts.tray_settings);
    let _ = quit.set_text(texts.tray_quit);
}

/// Must run on the main thread. Also for the shortcuts, as `start_or_finish_dictation`.
pub fn start_or_stop(app: &AppHandle) {
    if commands::is_recording(app) {
        if commands::confirm_stop(app) {
            // The question is in the window.
            show_window(app);
        } else {
            pill::expect_recording(app);
            commands::stop_recording_in_background(app);
        }
    } else {
        // Without the window, as from the pill. The icon tells that it started.
        commands::request_recording(app);
    }
}

pub fn pause_or_resume(app: &AppHandle) {
    if commands::is_dictating(app) {
        commands::toggle_dictation_pause_in_background(app);
    } else {
        commands::toggle_pause_in_background(app);
    }
}

pub fn start_or_finish_dictation(app: &AppHandle) {
    if commands::is_dictating(app) {
        commands::finish_dictation_from(app);
    } else {
        commands::request_dictation(app);
    }
}

/// Without the icon, a hidden window could not be brought back from the screen.
pub fn exists(app: &AppHandle) -> bool {
    app.tray_by_id(TRAY_ID).is_some()
}

/// Brings the window to the front, even if it is minimized or behind others.
pub fn show_window(app: &AppHandle) {
    #[cfg(target_os = "linux")]
    restore_content(app);
    if let Some(window) = app.get_webview_window("main") {
        // Wayland ignores an app that asks to restore or focus its window, but a window that has
        // just appeared comes to the front.
        if cfg!(target_os = "linux") && !window.is_focused().unwrap_or(false) {
            let _ = window.hide();
        }
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
        pill::set_main_minimized(app, false);
    }
}

/// From any thread.
pub fn show_window_later(app: &AppHandle) {
    let current = app.clone();
    let _ = app.run_on_main_thread(move || show_window(&current));
}

/// The app goes on from the icon.
pub fn hide_window(app: &AppHandle) {
    commands::pause_player(app);
    commands::stop_device_test_in_background(app);
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        if let Some(window) = handle.get_webview_window("main") {
            hide_without_trace(&handle, &window);
        }
    });
}

/// Changes when the window starts to leave and when it is asked to show, which cancels the leaving.
#[cfg(target_os = "linux")]
static LEAVING: AtomicU32 = AtomicU32::new(0);

/// The desktop may animate the last picture of a window that closes, and it leaves an outline of
/// this one, which is transparent around its corners. So the page animates itself, and the last
/// picture is empty.
#[cfg(target_os = "linux")]
fn hide_without_trace(app: &AppHandle, window: &WebviewWindow) {
    use gtk::prelude::WidgetExt;

    /// The same as `DURATION_MS` in `window-leaving.ts`.
    const LEAVING_TIME: Duration = Duration::from_millis(130);
    /// Enough to draw the empty picture, and too short to notice.
    const DRAWING_TIME: Duration = Duration::from_millis(50);

    let Ok(content) = window.default_vbox() else {
        let _ = window.hide();
        pill::refresh(app);
        return;
    };
    let leaving = LEAVING.fetch_add(1, Ordering::Relaxed) + 1;
    let is_cancelled = move || LEAVING.load(Ordering::Relaxed) != leaving;
    let _ = app.emit_to("main", "window-leaving", true);
    let app = app.clone();
    let window = window.clone();
    glib::timeout_add_local_once(LEAVING_TIME, move || {
        if is_cancelled() {
            return;
        }
        content.set_opacity(0.0);
        glib::timeout_add_local_once(DRAWING_TIME, move || {
            if is_cancelled() {
                return;
            }
            let _ = window.hide();
            content.set_opacity(1.0);
            let _ = app.emit_to("main", "window-leaving", false);
            pill::refresh(&app);
        });
    });
}

#[cfg(not(target_os = "linux"))]
fn hide_without_trace(app: &AppHandle, window: &WebviewWindow) {
    let _ = window.hide();
    pill::refresh(app);
}

/// Cancels a leaving that has not ended.
#[cfg(target_os = "linux")]
fn restore_content(app: &AppHandle) {
    use gtk::prelude::WidgetExt;

    LEAVING.fetch_add(1, Ordering::Relaxed);
    let _ = app.emit_to("main", "window-leaving", false);
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        if let Some(Ok(content)) = handle
            .get_webview_window("main")
            .map(|window| window.default_vbox())
        {
            content.set_opacity(1.0);
        }
    });
}

pub fn quit_app(app: &AppHandle) {
    if commands::confirm_close(app) {
        // The question is in the window.
        show_window(app);
    } else {
        app.exit(0);
    }
}
