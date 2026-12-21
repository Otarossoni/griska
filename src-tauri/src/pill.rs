//! Small window in a corner of the screen, which shows the recording or the dictation in progress
//! while the main window is out of sight. The user can also keep it there always, to start from it.

use std::{
    sync::{Mutex, PoisonError},
    time::{Duration, Instant},
};

use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

use crate::{
    commands,
    settings::{PillMode, PillPosition},
    tray,
};

pub const LABEL: &str = "pill";

/// Of the window, with room for the pill lying or standing. The rest is transparent, and lets the
/// clicks through.
#[cfg(target_os = "linux")]
const WINDOW: (f64, f64) = (480.0, 400.0);
/// Elsewhere a window takes every click, so it is as small as the pill. The page tells its size.
#[cfg(not(target_os = "linux"))]
const WINDOW: (f64, f64) = (SMALLEST, SMALLEST);

/// Around the pill, except on the side of the screen that it touches. On Linux it is inside the
/// window, as in `Pill.tsx`.
const MARGIN: f64 = 20.0;

/// The side of the smallest pill, until the page tells its size.
const SMALLEST: f64 = 36.0;

/// The longest that it stays after the end. The page dismisses it earlier, once it was read.
const LINGER: Duration = Duration::from_secs(30);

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
    /// The system minimized it, or it is in another desktop. Only known on Wayland, and while
    /// `is_watching`.
    is_main_suspended: bool,
    #[cfg(target_os = "linux")]
    is_watching: bool,
    was_busy: bool,
    /// Where the main window was when the last recording or dictation ended.
    ended_out_of_sight: bool,
    lingers_until: Option<Instant>,
    is_creating: bool,
    is_pointer_inside: bool,
    /// The window must show the recording that is ending.
    opens_recording: bool,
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
        // Before `watch_main`, which forgets that the system minimized it.
        let is_out_of_sight = is_main_out_of_sight(app);
        with_state(app, |state| state.ended_out_of_sight = is_out_of_sight);
        let app = app.clone();
        std::thread::spawn(move || {
            std::thread::sleep(LINGER);
            refresh(&app);
        });
    }

    let settings = commands::load_settings(app);
    let is_permanent = settings.pill_mode == PillMode::Always;
    #[cfg(target_os = "linux")]
    watch_main(app, is_busy);

    let is_lingering = with_state(app, |state| {
        state.lingers_until.is_some_and(|end| Instant::now() < end)
    });
    let is_wanted = match settings.pill_mode {
        PillMode::Always => true,
        PillMode::Busy => (is_busy || is_lingering) && is_main_out_of_sight(app),
        PillMode::Off => false,
    };
    let position = (is_wanted && is_supported(app)).then_some(settings.pill_position);
    // It exists a little before it is ready. Shown then, it would be a common window, in the middle
    // of the screen.
    let is_creating = with_state(app, |state| state.is_creating);
    let window = app.get_webview_window(LABEL).filter(|_| !is_creating);
    match (position, window) {
        (Some(position), Some(window)) => show(app, &window, position),
        // Nothing to show by the time it was ready.
        (Some(_), None) if is_busy || is_permanent => create(app),
        (None, Some(window)) => {
            let _ = window.hide();
            // It may come back with the pointer elsewhere.
            set_pointer_inside(app, false);
        }
        _ => {}
    }
}

/// Whether the pill shows what is in progress and how it ended, when the main window is out of
/// sight.
pub fn is_in_use(app: &AppHandle, mode: PillMode) -> bool {
    mode != PillMode::Off && is_supported(app)
}

/// Whether the main window was out of sight when the last recording ended.
pub fn ended_out_of_sight(app: &AppHandle) -> bool {
    with_state(app, |state| state.ended_out_of_sight)
}

pub fn is_main_out_of_sight(app: &AppHandle) -> bool {
    app.get_webview_window("main").is_some_and(|window| {
        !window.is_visible().unwrap_or(true)
            || window.is_minimized().unwrap_or(false)
            || with_state(app, |state| {
                state.is_main_minimized || state.is_main_suspended
            })
    })
}

/// Notices when the system minimizes the main window, which Wayland does not say: the window stops
/// being asked for pictures.
#[cfg(target_os = "linux")]
fn watch_main(app: &AppHandle, is_needed: bool) {
    const INTERVAL: Duration = Duration::from_millis(200);
    /// The answer takes one picture of the screen, so this is far from a slow one.
    const LONGEST_ANSWER: Duration = Duration::from_millis(600);

    let is_wanted = is_needed && app.state::<Pill>().placement == Placement::Layer;
    let must_start = with_state(app, |state| {
        let must_start = is_wanted && !state.is_watching;
        state.is_watching = is_wanted;
        must_start
    });
    if !is_wanted {
        frames::forget();
        with_state(app, |state| state.is_main_suspended = false);
    }
    if !must_start {
        return;
    }
    let app = app.clone();
    gtk::glib::timeout_add_local(INTERVAL, move || {
        use gtk::glib::ControlFlow;

        if !with_state(&app, |state| state.is_watching) {
            return ControlFlow::Break;
        }
        let Some(window) = app.get_webview_window("main") else {
            return ControlFlow::Break;
        };
        // Hiding it destroys what was asked.
        if !window.is_visible().unwrap_or(false) {
            frames::forget();
            set_main_suspended(&app, false);
        } else if let Some(waited) = frames::waiting() {
            if waited > LONGEST_ANSWER {
                set_main_suspended(&app, true);
            }
        } else if !window.is_focused().unwrap_or(true) {
            if let Ok(window) = window.gtk_window() {
                frames::ask(&app, &window);
            }
        }
        ControlFlow::Continue
    });
}

#[cfg(target_os = "linux")]
fn set_main_suspended(app: &AppHandle, is_suspended: bool) {
    let was_suspended = with_state(app, |state| {
        std::mem::replace(&mut state.is_main_suspended, is_suspended)
    });
    if was_suspended != is_suspended {
        refresh(app);
    }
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
            .inner_size(WINDOW.0, WINDOW.1)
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
                let position = commands::load_settings(&current).pill_position;
                accept_pointer(&window, first_area(position));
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
    with_state(app, |state| state.is_pointer_inside = is_inside);
    let _ = app.emit_to(LABEL, "pill-pointer", is_inside);
}

/// For the page to ask once it loads: the pointer may have entered before.
#[tauri::command]
pub fn is_pointer_on_pill(app: AppHandle) -> bool {
    with_state(&app, |state| state.is_pointer_inside)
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
    let gap = if cfg!(target_os = "linux") {
        0
    } else {
        (MARGIN * monitor.scale_factor()).round() as i32
    };
    let (x, y) = corner(position, (free_width, free_height), gap);
    let _ = window.set_position(tauri::PhysicalPosition::new(
        area.position.x + x,
        area.position.y + y,
    ));
}

/// How far the window is from the left and from the top, given the space around it.
fn corner(position: PillPosition, (width, height): (i32, i32), gap: i32) -> (i32, i32) {
    let place = |is_start: bool, is_end: bool, free: i32, gap: i32| match (is_start, is_end) {
        (true, _) => gap,
        (_, true) => free - gap,
        _ => free / 2,
    };
    let side_gap = if touches_side(position) { 0 } else { gap };
    (
        place(position.is_left(), position.is_right(), width, side_gap),
        place(position.is_top(), position.is_bottom(), height, gap),
    )
}

fn touches_side(position: PillPosition) -> bool {
    matches!(position, PillPosition::Left | PillPosition::Right)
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
            accept_pointer(&window, area);
        }
        // The window cannot have a hole for the clicks, so it follows the size of the pill.
        #[cfg(not(target_os = "linux"))]
        {
            let settings = commands::load_settings(&current);
            if settings.pill_mode != PillMode::Off {
                // Rounded up, or the edge of the pill could be cut.
                let _ = window.set_size(tauri::LogicalSize::new(
                    area.width.ceil(),
                    area.height.ceil(),
                ));
                place(&current, &window, settings.pill_position);
            }
        }
    });
}

/// Everything outside the area goes to what is behind the window.
#[cfg(target_os = "linux")]
fn accept_pointer(window: &gtk::ApplicationWindow, area: Area) {
    use gtk::{cairo, prelude::*};

    let region = cairo::Region::create_rectangle(&cairo::RectangleInt::new(
        area.x.floor() as i32,
        area.y.floor() as i32,
        area.width.ceil() as i32,
        area.height.ceil() as i32,
    ));
    window.input_shape_combine_region(Some(&region));
}

/// Where the smallest pill will be. Until the page loads and tells its size, the window would take
/// the clicks of everything around it.
#[cfg(target_os = "linux")]
fn first_area(position: PillPosition) -> Area {
    let place = |is_start: bool, is_end: bool, length: f64, margin: f64| match (is_start, is_end) {
        (true, _) => margin,
        (_, true) => length - margin - SMALLEST,
        _ => (length - SMALLEST) / 2.0,
    };
    let margin = if touches_side(position) { 0.0 } else { MARGIN };
    Area {
        x: place(position.is_left(), position.is_right(), WINDOW.0, margin),
        y: place(position.is_top(), position.is_bottom(), WINDOW.1, MARGIN),
        width: SMALLEST,
        height: SMALLEST,
    }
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
    tray::show_window_later(&app);
}

/// The main window starts it without appearing, because it knows the chosen devices.
#[tauri::command]
pub fn record_from_pill(app: AppHandle) {
    commands::request_recording(&app);
}

#[tauri::command]
pub fn dictate_from_pill(app: AppHandle) {
    commands::request_dictation(&app);
}

/// Returns once the recording is saved.
#[tauri::command(async)]
pub fn stop_recording_from_pill(app: AppHandle) {
    expect_recording(&app);
    commands::stop_recording_now(&app);
}

#[tauri::command(async)]
pub fn finish_dictation_from_pill(app: AppHandle) {
    commands::finish_dictation_from(&app);
}

/// Shows what the pill has just said that was saved.
#[tauri::command]
pub fn open_recording_from_pill(app: AppHandle, id: &str) {
    commands::open_recording(&app, id);
}

#[tauri::command]
pub fn open_dictation_from_pill(app: AppHandle) {
    commands::open_dictation(&app);
}

/// Must be called before the pill, the tray or a shortcut stops a recording. A window in sight stays as it is,
/// because the user may be reading something there.
pub fn expect_recording(app: &AppHandle) {
    let opens_recording = commands::load_settings(app).opens_recording && is_main_out_of_sight(app);
    with_state(app, |state| state.opens_recording = opens_recording);
}

/// Whether the window must show the recording that has just ended. Only says it once.
pub fn takes_recording(app: &AppHandle) -> bool {
    with_state(app, |state| std::mem::take(&mut state.opens_recording))
}

/// Must be called when another recording starts. The last one may have been discarded.
pub fn forget_recording(app: &AppHandle) {
    with_state(app, |state| state.opens_recording = false);
}

/// Says in the pill why something failed or, without the pill, brings the window, which says it
/// too.
#[tauri::command]
pub fn show_failure(app: AppHandle, message: String) {
    let _ = app.emit_to(LABEL, "pill-failed", message);
    let current = app.clone();
    let _ = app.run_on_main_thread(move || {
        let is_pill_visible = current
            .get_webview_window(LABEL)
            .is_some_and(|window| window.is_visible().unwrap_or(false));
        let is_main_focused = current
            .get_webview_window("main")
            .is_some_and(|window| window.is_focused().unwrap_or(false));
        if !is_pill_visible && !is_main_focused {
            tray::show_window(&current);
        }
    });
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
    let current = app.clone();
    let _ = app.run_on_main_thread(move || {
        // What was asked before may never be answered, if the window was hidden to come back.
        #[cfg(target_os = "linux")]
        frames::forget();
        with_state(&current, |state| state.is_main_suspended = false);
        update(&current);
    });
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
        window.set_size_request(super::WINDOW.0 as i32, super::WINDOW.1 as i32);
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

/// Asks the compositor when it is time to draw the window again. It only answers for a window in
/// sight. GTK asks too, but keeps the answer to itself.
#[cfg(target_os = "linux")]
mod frames {
    use std::{
        cell::Cell,
        ffi::c_void,
        ptr::{null, null_mut},
        sync::OnceLock,
        time::{Duration, Instant},
    };

    use gtk::prelude::*;
    use libloading::Library;
    use tauri::AppHandle;

    // Positions of the requests in the `wl_surface` interface.
    const FRAME: u32 = 3;
    const COMMIT: u32 = 6;

    type Proxy = *mut c_void;
    type Done = unsafe extern "C" fn(*mut c_void, Proxy, u32);

    struct Wayland {
        surface_of: unsafe extern "C" fn(*mut c_void) -> Proxy,
        version: unsafe extern "C" fn(Proxy) -> u32,
        request: unsafe extern "C" fn(Proxy, u32, *const c_void, u32, u32, ...) -> Proxy,
        listen: unsafe extern "C" fn(Proxy, *const Done, *mut c_void) -> i32,
        destroy: unsafe extern "C" fn(Proxy),
        /// Address of `wl_callback_interface`.
        callback_interface: usize,
        /// Keep the functions above in memory.
        _libraries: [Library; 2],
    }

    /// The answer that is missing, and since when. Everything here runs on the main thread.
    #[derive(Clone, Copy)]
    struct Question {
        callback: Proxy,
        asked_at: Instant,
    }

    thread_local! {
        static QUESTION: Cell<Option<Question>> = const { Cell::new(None) };
    }

    static APP: OnceLock<AppHandle> = OnceLock::new();
    static LISTENER: Done = done;

    fn load() -> Option<&'static Wayland> {
        static LOADED: OnceLock<Option<Wayland>> = OnceLock::new();
        LOADED
            .get_or_init(|| {
                // SAFETY: GTK already uses both libraries, and the types are those of their
                // stable headers.
                unsafe {
                    let gdk = Library::new("libgdk-3.so.0").ok()?;
                    let client = Library::new("libwayland-client.so.0").ok()?;
                    Some(Wayland {
                        surface_of: *gdk.get(b"gdk_wayland_window_get_wl_surface\0").ok()?,
                        version: *client.get(b"wl_proxy_get_version\0").ok()?,
                        request: *client.get(b"wl_proxy_marshal_flags\0").ok()?,
                        listen: *client.get(b"wl_proxy_add_listener\0").ok()?,
                        destroy: *client.get(b"wl_proxy_destroy\0").ok()?,
                        callback_interface: *client
                            .get::<*const c_void>(b"wl_callback_interface\0")
                            .ok()? as usize,
                        _libraries: [gdk, client],
                    })
                }
            })
            .as_ref()
    }

    /// How long the answer has been missing. `None` when nothing was asked.
    pub fn waiting() -> Option<Duration> {
        QUESTION.get().map(|question| question.asked_at.elapsed())
    }

    /// Must not be called while waiting.
    pub fn ask(app: &AppHandle, window: &gtk::ApplicationWindow) {
        let (Some(wayland), Some(window)) = (load(), window.window()) else {
            return;
        };
        APP.get_or_init(|| app.clone());
        // SAFETY: the window is alive and is of Wayland, and the arguments are those of the two
        // requests. Nothing else is drawing it, because that happens on this same thread.
        unsafe {
            let surface = (wayland.surface_of)(window.as_ptr().cast());
            if surface.is_null() {
                return;
            }
            let version = (wayland.version)(surface);
            let interface = wayland.callback_interface as *const c_void;
            let no_id: *mut c_void = null_mut();
            let callback = (wayland.request)(surface, FRAME, interface, version, 0, no_id);
            if callback.is_null() {
                return;
            }
            (wayland.listen)(callback, &LISTENER, null_mut());
            (wayland.request)(surface, COMMIT, null(), version, 0);
            QUESTION.set(Some(Question {
                callback,
                asked_at: Instant::now(),
            }));
        }
    }

    /// Gives up on the answer.
    pub fn forget() {
        if let (Some(question), Some(wayland)) = (QUESTION.take(), load()) {
            // SAFETY: it is only destroyed here or in `done`, and both take it first.
            unsafe { (wayland.destroy)(question.callback) };
        }
    }

    unsafe extern "C" fn done(_: *mut c_void, _: Proxy, _: u32) {
        forget();
        if let Some(app) = APP.get() {
            super::set_main_suspended(app, false);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_a_gap_except_on_the_side_that_it_touches() {
        let at = |position| corner(position, (1000, 600), 20);
        assert_eq!(at(PillPosition::TopLeft), (20, 20));
        assert_eq!(at(PillPosition::Bottom), (500, 580));
        assert_eq!(at(PillPosition::BottomRight), (980, 580));
        assert_eq!(at(PillPosition::Left), (0, 300));
        assert_eq!(at(PillPosition::Right), (1000, 300));
    }
}
