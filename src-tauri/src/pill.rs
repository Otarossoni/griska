//! Small window in a corner of the screen, which shows the recording or the dictation in progress
//! while the main window is out of sight.

use std::{
    sync::{Mutex, PoisonError},
    time::{Duration, Instant},
};

use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

use crate::{commands, settings::PillPosition, tray};

const LABEL: &str = "pill";

/// Of the window, with room for the pill lying or standing. The rest is transparent.
const WIDTH: f64 = 480.0;
const HEIGHT: f64 = 320.0;

/// Around the pill, for its shadow. None on the side of the screen that it touches.
#[cfg(not(target_os = "linux"))]
const MARGIN: f64 = 20.0;

/// How long it stays after the end, to say that the recording was saved.
const LINGER: Duration = Duration::from_secs(3);

/// How the desktop lets the window stay in a corner, above the others.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Placement {
    /// The window chooses its position.
    Window,
    /// Wayland, with a protocol made for panels.
    #[cfg(target_os = "linux")]
    Layer,
    /// Wayland without that protocol, as in GNOME. The window would open anywhere.
    #[cfg(target_os = "linux")]
    Unsupported,
}

struct Pill {
    placement: Placement,
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    /// Wayland does not say that a window is minimized, so the app remembers that it asked.
    is_main_minimized: bool,
    was_busy: bool,
    lingers_until: Option<Instant>,
    is_creating: bool,
}

/// Where the pill is in its window, in logical pixels.
#[derive(Clone, Copy, serde::Deserialize)]
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub struct Area {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

/// Must run on the main thread, before anything else here.
pub fn setup(app: &AppHandle) {
    app.manage(Pill {
        placement: placement(),
        state: Mutex::default(),
    });
}

#[cfg(not(target_os = "linux"))]
fn placement() -> Placement {
    Placement::Window
}

#[cfg(target_os = "linux")]
fn placement() -> Placement {
    use gtk::{gdk, prelude::*};

    let is_wayland = gdk::Display::default().is_some_and(|display| display.backend().is_wayland());
    if !is_wayland {
        Placement::Window
    } else if layer_shell::is_supported() {
        Placement::Layer
    } else {
        Placement::Unsupported
    }
}

fn is_supported(app: &AppHandle) -> bool {
    match app.state::<Pill>().placement {
        Placement::Window => true,
        #[cfg(target_os = "linux")]
        Placement::Layer => true,
        #[cfg(target_os = "linux")]
        Placement::Unsupported => false,
    }
}

fn with_state<T>(app: &AppHandle, change: impl FnOnce(&mut State) -> T) -> T {
    let pill = app.state::<Pill>();
    let mut state = pill.state.lock().unwrap_or_else(PoisonError::into_inner);
    change(&mut state)
}

/// Shows or hides the pill. Must be called when a recording or a dictation starts or ends, when
/// the main window comes or goes, and when the settings change.
pub fn refresh(app: &AppHandle) {
    let current = app.clone();
    // Without waiting: the caller may hold something that the main thread is waiting for.
    let _ = app.run_on_main_thread(move || update(&current));
}

fn update(app: &AppHandle) {
    let is_busy = commands::is_recording(app) || commands::is_dictating(app);
    let has_just_ended = with_state(app, |state| {
        let has_just_ended = state.was_busy && !is_busy;
        state.was_busy = is_busy;
        if is_busy {
            state.lingers_until = None;
        } else if has_just_ended {
            state.lingers_until = Some(Instant::now() + LINGER);
        }
        has_just_ended
    });
    if has_just_ended {
        let app = app.clone();
        std::thread::spawn(move || {
            std::thread::sleep(LINGER);
            refresh(&app);
        });
    }

    let is_lingering = with_state(app, |state| {
        state.lingers_until.is_some_and(|end| Instant::now() < end)
    });
    let position = commands::pill_position(app)
        .filter(|_| (is_busy || is_lingering) && is_supported(app) && is_main_out_of_sight(app));
    // It exists a little before it is ready. Shown then, it would be a common window, in the middle
    // of the screen.
    let is_creating = with_state(app, |state| state.is_creating);
    let window = app.get_webview_window(LABEL).filter(|_| !is_creating);
    match (position, window) {
        (Some(position), Some(window)) => show(app, &window, position),
        // Nothing to show by the time it was ready.
        (Some(_), None) if is_busy => create(app),
        (None, Some(window)) => {
            let _ = window.hide();
            // It may come back with the pointer elsewhere.
            set_pointer_inside(app, false);
        }
        _ => {}
    }
}

fn is_main_out_of_sight(app: &AppHandle) -> bool {
    app.get_webview_window("main").is_some_and(|window| {
        !window.is_visible().unwrap_or(true)
            || window.is_minimized().unwrap_or(false)
            || with_state(app, |state| state.is_main_minimized)
    })
}

/// Only when first needed, because it takes memory. Not on the main thread: on Windows, it would
/// wait for itself.
fn create(app: &AppHandle) {
    if with_state(app, |state| std::mem::replace(&mut state.is_creating, true)) {
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        let window = WebviewWindowBuilder::new(&app, LABEL, WebviewUrl::default())
            .title("Griska")
            .inner_size(WIDTH, HEIGHT)
            .decorations(false)
            .transparent(true)
            .shadow(false)
            .always_on_top(true)
            .visible_on_all_workspaces(true)
            .skip_taskbar(true)
            .focused(false)
            .focusable(false)
            .visible(false)
            .build();
        let window = match window {
            Ok(window) => window,
            Err(error) => {
                eprintln!("Could not create the pill: {error}");
                with_state(&app, |state| state.is_creating = false);
                return;
            }
        };
        let current = app.clone();
        let _ = app.run_on_main_thread(move || {
            #[cfg(target_os = "linux")]
            if let Ok(window) = window.gtk_window() {
                if current.state::<Pill>().placement == Placement::Layer {
                    layer_shell::init(&window);
                }
                follow_pointer(&current, &window);
            }
            #[cfg(not(target_os = "linux"))]
            drop(window);
            with_state(&current, |state| state.is_creating = false);
            update(&current);
        });
    });
}

/// Opens or closes the controls.
fn set_pointer_inside(app: &AppHandle, is_inside: bool) {
    let _ = app.emit_to(LABEL, "pill-pointer", is_inside);
}

/// The page does not notice a pointer that leaves the pill, because it is still inside the
/// transparent part of the window. Then, it does not notice it coming back either.
#[cfg(target_os = "linux")]
fn follow_pointer(app: &AppHandle, window: &gtk::ApplicationWindow) {
    use gtk::{gdk::NotifyType, glib::Propagation, prelude::*};

    // Going between the window and the page inside it is neither entering nor leaving.
    let entered = app.clone();
    window.connect_enter_notify_event(move |_, event| {
        if event.detail() != NotifyType::Inferior {
            set_pointer_inside(&entered, true);
        }
        Propagation::Proceed
    });
    let left = app.clone();
    window.connect_leave_notify_event(move |_, event| {
        if event.detail() != NotifyType::Inferior {
            set_pointer_inside(&left, false);
        }
        Propagation::Proceed
    });
}

fn show(app: &AppHandle, window: &WebviewWindow, position: PillPosition) {
    #[cfg(target_os = "linux")]
    if app.state::<Pill>().placement == Placement::Layer {
        if let Ok(window) = window.gtk_window() {
            layer_shell::place(&window, position);
        }
        let _ = window.show();
        return;
    }
    place(app, window, position);
    let _ = window.show();
}

/// Puts the window in its corner of the main screen, without covering the taskbar.
fn place(app: &AppHandle, window: &WebviewWindow, position: PillPosition) {
    let (Ok(Some(monitor)), Ok(size)) = (app.primary_monitor(), window.outer_size()) else {
        return;
    };
    let area = monitor.work_area();
    let free_width = area.size.width.saturating_sub(size.width) as i32;
    let free_height = area.size.height.saturating_sub(size.height) as i32;
    let place = |is_start: bool, is_end: bool, free: i32| match (is_start, is_end) {
        (true, _) => 0,
        (_, true) => free,
        _ => free / 2,
    };
    let x = place(position.is_left(), position.is_right(), free_width);
    let y = place(position.is_top(), position.is_bottom(), free_height);
    let _ = window.set_position(tauri::PhysicalPosition::new(
        area.position.x + x,
        area.position.y + y,
    ));
}

/// Whether this desktop can show the pill.
#[tauri::command]
pub fn is_pill_supported(app: AppHandle) -> bool {
    is_supported(&app)
}

/// Lets the clicks around the pill reach what is behind it. Called by the pill when its size
/// changes.
#[tauri::command]
pub fn set_pill_area(app: AppHandle, area: Area) {
    let current = app.clone();
    let _ = app.run_on_main_thread(move || {
        let Some(window) = current.get_webview_window(LABEL) else {
            return;
        };
        #[cfg(target_os = "linux")]
        if let Ok(window) = window.gtk_window() {
            use gtk::{cairo, prelude::*};

            let region = cairo::Region::create_rectangle(&cairo::RectangleInt::new(
                area.x.floor() as i32,
                area.y.floor() as i32,
                area.width.ceil() as i32,
                area.height.ceil() as i32,
            ));
            window.input_shape_combine_region(Some(&region));
        }
        // The window cannot have a hole for the clicks, so it follows the size of the pill.
        #[cfg(not(target_os = "linux"))]
        {
            if let Some(position) = commands::pill_position(&current) {
                let touches_side = matches!(position, PillPosition::Left | PillPosition::Right);
                let margins = if touches_side { 1.0 } else { 2.0 };
                let _ = window.set_size(tauri::LogicalSize::new(
                    area.width + margins * MARGIN,
                    area.height + 2.0 * MARGIN,
                ));
                place(&current, &window, position);
            }
        }
    });
}

/// Called by the pill when it has nothing to say after the end. Something that has just started
/// keeps it.
#[tauri::command]
pub fn dismiss_pill(app: AppHandle) {
    with_state(&app, |state| state.lingers_until = None);
    refresh(&app);
}

#[tauri::command]
pub fn show_window(app: AppHandle) {
    let current = app.clone();
    let _ = app.run_on_main_thread(move || tray::show_window(&current));
}

#[tauri::command]
pub fn minimize_window(app: AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        if window.minimize().is_ok() {
            set_main_minimized(&app, true);
        }
    }
}

/// Must be called with `false` when the main window is back in sight.
pub fn set_main_minimized(app: &AppHandle, is_minimized: bool) {
    with_state(app, |state| state.is_main_minimized = is_minimized);
    refresh(app);
}

/// The few functions used from gtk-layer-shell. Loaded while running, so that the app still opens
/// where the library is missing.
#[cfg(target_os = "linux")]
mod layer_shell {
    use std::{
        ffi::{c_char, c_int, c_void},
        sync::OnceLock,
    };

    use gtk::prelude::*;
    use libloading::Library;

    use crate::settings::PillPosition;

    const LAYER_OVERLAY: c_int = 3;
    const KEYBOARD_NONE: c_int = 0;
    const LEFT: c_int = 0;
    const RIGHT: c_int = 1;
    const TOP: c_int = 2;
    const BOTTOM: c_int = 3;

    type Window = *mut c_void;

    struct LayerShell {
        is_supported: unsafe extern "C" fn() -> c_int,
        init_for_window: unsafe extern "C" fn(Window),
        set_namespace: unsafe extern "C" fn(Window, *const c_char),
        set_layer: unsafe extern "C" fn(Window, c_int),
        set_keyboard_mode: unsafe extern "C" fn(Window, c_int),
        set_anchor: unsafe extern "C" fn(Window, c_int, c_int),
        /// Keeps the functions above in memory.
        _library: Library,
    }

    /// `None` without the library.
    fn load() -> Option<&'static LayerShell> {
        static LOADED: OnceLock<Option<LayerShell>> = OnceLock::new();
        LOADED
            .get_or_init(|| {
                // SAFETY: the types are those of gtk-layer-shell.h, the same in every 0.x version.
                unsafe {
                    let library = Library::new("libgtk-layer-shell.so.0").ok()?;
                    Some(LayerShell {
                        is_supported: *library.get(b"gtk_layer_is_supported\0").ok()?,
                        init_for_window: *library.get(b"gtk_layer_init_for_window\0").ok()?,
                        set_namespace: *library.get(b"gtk_layer_set_namespace\0").ok()?,
                        set_layer: *library.get(b"gtk_layer_set_layer\0").ok()?,
                        set_keyboard_mode: *library.get(b"gtk_layer_set_keyboard_mode\0").ok()?,
                        set_anchor: *library.get(b"gtk_layer_set_anchor\0").ok()?,
                        _library: library,
                    })
                }
            })
            .as_ref()
    }

    fn pointer(window: &gtk::ApplicationWindow) -> Window {
        window.as_ptr().cast()
    }

    /// Must run on the main thread, like the others.
    pub fn is_supported() -> bool {
        // SAFETY: GTK is already initialized, by Tauri.
        load().is_some_and(|shell| unsafe { (shell.is_supported)() } != 0)
    }

    /// Must run before the window is first shown.
    pub fn init(window: &gtk::ApplicationWindow) {
        let Some(shell) = load() else { return };
        // SAFETY: the window is alive, and the library copies the name.
        unsafe {
            (shell.init_for_window)(pointer(window));
            // KWin takes the kind of the window from this name. It would open a common one with a
            // zoom, and the pill would come from away from the edge.
            (shell.set_namespace)(pointer(window), c"dock".as_ptr());
            (shell.set_layer)(pointer(window), LAYER_OVERLAY);
            (shell.set_keyboard_mode)(pointer(window), KEYBOARD_NONE);
        }
        window.set_size_request(super::WIDTH as i32, super::HEIGHT as i32);
    }

    /// An edge without its opposite pulls the window. Without either, it stays in the middle.
    pub fn place(window: &gtk::ApplicationWindow, position: PillPosition) {
        let Some(shell) = load() else { return };
        let anchors = [
            (LEFT, position.is_left()),
            (RIGHT, position.is_right()),
            (TOP, position.is_top()),
            (BOTTOM, position.is_bottom()),
        ];
        for (edge, is_anchored) in anchors {
            // SAFETY: the window is alive.
            unsafe { (shell.set_anchor)(pointer(window), edge, is_anchored.into()) };
        }
    }
}
