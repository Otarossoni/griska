//! Keys that start, pause and stop a recording or a dictation from any program.
//!
//! On X11 and on Windows, the app asks for the keys. On Wayland, the desktop owns them, and the app
//! reaches it in `portal.rs`. Where neither works, the user can give the keys of the system to
//! `griska --record`, `griska --pause` and `griska --dictate`.

#[cfg(target_os = "linux")]
mod kde;
#[cfg(target_os = "linux")]
mod portal;
mod trigger;

use std::{
    ffi::OsStr,
    sync::{
        atomic::{AtomicBool, Ordering},
        Mutex, PoisonError,
    },
    time::{Duration, Instant},
};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

use crate::{
    commands,
    i18n::{fill, tr},
    tray,
};
use trigger::Trigger;

/// Pressed again before it, the keys do nothing: what they started has not appeared yet.
const REPEAT_TIME: Duration = Duration::from_millis(700);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Action {
    /// Starts a recording or, during one, stops it.
    Record,
    /// Pauses the recording or the dictation in progress or, while paused, resumes it.
    Pause,
    /// Starts a dictation or, during one, finishes it.
    Dictate,
}

impl Action {
    const ALL: [Action; 3] = [Action::Record, Action::Pause, Action::Dictate];

    /// What is asked of a second instance of the app, which hands it to the first.
    fn from_args<T: AsRef<OsStr>>(args: impl IntoIterator<Item = T>) -> Option<Self> {
        args.into_iter()
            .find_map(|arg| match arg.as_ref().to_str() {
                Some("--record") => Some(Self::Record),
                Some("--pause") => Some(Self::Pause),
                Some("--dictate") => Some(Self::Dictate),
                _ => None,
            })
    }
}

/// One value for each action.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct PerAction<T> {
    record: T,
    pause: T,
    dictate: T,
}

impl<T> PerAction<T> {
    fn get(&self, action: Action) -> &T {
        match action {
            Action::Record => &self.record,
            Action::Pause => &self.pause,
            Action::Dictate => &self.dictate,
        }
    }

    fn get_mut(&mut self, action: Action) -> &mut T {
        match action {
            Action::Record => &mut self.record,
            Action::Pause => &mut self.pause,
            Action::Dictate => &mut self.dictate,
        }
    }
}

type Triggers = PerAction<Option<Trigger>>;

impl Triggers {
    /// Whether another action has the same keys.
    fn is_repeated(&self, action: Action) -> bool {
        let wanted = self.get(action);
        wanted.is_some()
            && Action::ALL
                .into_iter()
                .any(|other| other != action && self.get(other) == wanted)
    }
}

/// Who decides the keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Support {
    /// The app.
    App,
    /// The app, but the system asks the user to confirm each change.
    #[cfg(target_os = "linux")]
    Prompt,
    /// Only the system.
    #[cfg(target_os = "linux")]
    System,
    /// Nobody: there are no global shortcuts for apps here.
    #[cfg(target_os = "linux")]
    None,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
struct Keys {
    /// As the system calls them. `None` without any.
    label: Option<String>,
    /// Why they do not work.
    problem: Option<String>,
}

/// Why the keys did not change.
#[derive(Debug)]
enum Failure {
    /// The user said no to the system, and does not have to be told.
    #[cfg(target_os = "linux")]
    Declined,
    /// A text for the user.
    Because(String),
}

struct Shortcuts {
    keys: Mutex<PerAction<Keys>>,
    /// Only for the keys that the app asks for itself.
    registered: Mutex<Triggers>,
    /// The user is choosing new keys, and the old ones must not start anything.
    is_capturing: AtomicBool,
    last: Mutex<Option<Instant>>,
    #[cfg(target_os = "linux")]
    portal: Option<portal::Portal>,
}

/// Whether the desktop owns the keys. The window may be on X11 there, as in the AppImage.
#[cfg(target_os = "linux")]
fn is_wayland() -> bool {
    std::env::var_os("WAYLAND_DISPLAY").is_some_and(|name| !name.is_empty())
        || std::env::var("XDG_SESSION_TYPE").is_ok_and(|kind| kind == "wayland")
}

pub fn setup(app: &AppHandle) -> tauri::Result<()> {
    #[cfg(target_os = "linux")]
    let portal = is_wayland().then(|| portal::Portal::start(app.clone()));
    #[cfg(target_os = "linux")]
    let is_direct = portal.is_none();
    #[cfg(not(target_os = "linux"))]
    let is_direct = true;
    app.manage(Shortcuts {
        keys: Mutex::default(),
        registered: Mutex::default(),
        is_capturing: AtomicBool::new(false),
        last: Mutex::default(),
        #[cfg(target_os = "linux")]
        portal,
    });
    if is_direct {
        // Without a screen to ask, the app still works.
        if let Err(error) = app.plugin(tauri_plugin_global_shortcut::Builder::new().build()) {
            eprintln!("Could not prepare the global shortcuts: {error}");
        }
    }

    let settings = commands::load_settings(app);
    if settings.shortcuts {
        let triggers = Triggers {
            record: parse(settings.record_shortcut),
            pause: parse(settings.pause_shortcut),
            dictate: parse(settings.dictate_shortcut),
        };
        #[cfg(target_os = "linux")]
        if let Some(portal) = &app.state::<Shortcuts>().portal {
            if commands::has_no_settings(app) {
                turn_on_first(app.clone(), triggers);
            } else {
                portal.restore(triggers);
            }
            return Ok(());
        }
        for action in Action::ALL {
            let wanted = triggers.get(action).clone();
            // Said in the settings. The keys may be free the next time.
            if let Err(Failure::Because(problem)) = register(app, action, wanted) {
                set_keys(
                    app,
                    action,
                    Keys {
                        label: None,
                        problem: Some(problem),
                    },
                );
            }
        }
    }
    Ok(())
}

/// In a new installation the desktop does not know the keys yet, and `restore` would take that as the
/// user having removed them. Without waiting, because the desktop may ask the user.
#[cfg(target_os = "linux")]
fn turn_on_first(app: AppHandle, triggers: Triggers) {
    std::thread::spawn(move || {
        let Some(portal) = &app.state::<Shortcuts>().portal else {
            return;
        };
        let result = portal.turn_on(triggers);
        if let Err(failure) = &result {
            eprintln!("Could not turn on the first shortcuts: {failure:?}");
        }
        commands::save_first_settings(&app, result.is_ok());
    });
}

/// What is not valid counts as no keys, as in a file edited by hand.
fn parse(text: Option<String>) -> Option<Trigger> {
    text.and_then(|text| text.parse().ok())
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Does what a second instance was opened for. Returns whether there was something to do.
pub fn run_args(app: &AppHandle, args: &[String]) -> bool {
    let action = Action::from_args(args);
    if let Some(action) = action {
        activate(app, action);
    }
    action.is_some()
}

/// The keys were pressed. From any thread.
fn activate(app: &AppHandle, action: Action) {
    let shortcuts = app.state::<Shortcuts>();
    if shortcuts.is_capturing.load(Ordering::Relaxed) {
        let _ = app.emit_to("main", "shortcut-pressed", action);
        return;
    }
    let now = Instant::now();
    let last = lock(&shortcuts.last).replace(now);
    if last.is_some_and(|last| now - last < REPEAT_TIME) {
        return;
    }
    let current = app.clone();
    let _ = app.run_on_main_thread(move || run(&current, action));
}

fn run(app: &AppHandle, action: Action) {
    let is_recording = commands::is_recording(app);
    let is_dictating = commands::is_dictating(app);
    match action {
        Action::Record if is_dictating => refuse(app, tr().recording_while_dictating),
        Action::Dictate if is_recording => refuse(app, tr().dictation_while_recording),
        // Starting or stopping.
        _ if commands::is_changing(app) => {}
        Action::Pause if !is_recording && !is_dictating => {}
        Action::Record => tray::start_or_stop(app),
        Action::Pause => tray::pause_or_resume(app),
        Action::Dictate => tray::start_or_finish_dictation(app),
    }
}

/// Without bringing the window: what is in progress goes on, and matters more.
fn refuse(app: &AppHandle, message: &str) {
    let _ = app.emit_to("main", "notice", message);
    let _ = app.emit_to(crate::pill::LABEL, "pill-failed", message);
}

#[cfg(target_os = "linux")]
fn keys(app: &AppHandle, action: Action) -> Keys {
    lock(&app.state::<Shortcuts>().keys).get(action).clone()
}

fn set_keys(app: &AppHandle, action: Action, keys: Keys) {
    let shortcuts = app.state::<Shortcuts>();
    let all = {
        let mut all = lock(&shortcuts.keys);
        *all.get_mut(action) = keys;
        all.clone()
    };
    let _ = app.emit_to("main", "shortcuts-changed", all);
}

/// Asks for the new keys before giving the old ones back, which stay if it fails.
fn register(app: &AppHandle, action: Action, wanted: Option<Trigger>) -> Result<(), Failure> {
    let shortcuts = app.state::<Shortcuts>();
    let mut registered = lock(&shortcuts.registered);
    if *registered.get(action) != wanted {
        let manager = app
            .try_state::<tauri_plugin_global_shortcut::GlobalShortcut<tauri::Wry>>()
            .map(|_| app.global_shortcut())
            .ok_or_else(|| Failure::Because(tr().shortcuts_not_available.to_owned()))?;
        if let Some(trigger) = &wanted {
            manager
                .on_shortcut(trigger.hotkey().as_str(), move |app, _, event| {
                    if event.state == ShortcutState::Pressed {
                        activate(app, action);
                    }
                })
                .map_err(|error| {
                    eprintln!("Could not register {trigger}: {error}");
                    Failure::Because(fill(
                        tr().shortcut_in_use,
                        &[("shortcut", &trigger.label())],
                    ))
                })?;
        }
        if let Some(trigger) = registered.get_mut(action).take() {
            let _ = manager.unregister(trigger.hotkey().as_str());
        }
        registered.get_mut(action).clone_from(&wanted);
    }
    drop(registered);
    let label = wanted.map(|trigger| trigger.label());
    set_keys(
        app,
        action,
        Keys {
            label,
            problem: None,
        },
    );
    Ok(())
}

/// The answer to the interface: whether the keys changed. An error is a text for the user.
fn answer(result: Result<(), Failure>) -> Result<bool, String> {
    match result {
        Ok(()) => Ok(true),
        #[cfg(target_os = "linux")]
        Err(Failure::Declined) => Ok(false),
        Err(Failure::Because(message)) => Err(message),
    }
}

#[derive(Serialize)]
pub struct Overview {
    support: Support,
    keys: PerAction<Keys>,
}

#[tauri::command(async)]
pub fn get_shortcuts(app: AppHandle) -> Overview {
    let shortcuts = app.state::<Shortcuts>();
    #[cfg(target_os = "linux")]
    let support = match &shortcuts.portal {
        Some(portal) => portal.support(),
        None => Support::App,
    };
    #[cfg(not(target_os = "linux"))]
    let support = Support::App;
    let keys = lock(&shortcuts.keys).clone();
    Overview { support, keys }
}

/// The interface saves the choice, once this returns `true`. It may wait for the user to answer the
/// system.
#[tauri::command(async)]
pub fn turn_shortcuts_on(
    app: AppHandle,
    record: Option<String>,
    pause: Option<String>,
    dictate: Option<String>,
) -> Result<bool, String> {
    let triggers = Triggers {
        record: parse(record),
        pause: parse(pause),
        dictate: parse(dictate),
    };
    #[cfg(target_os = "linux")]
    if let Some(portal) = &app.state::<Shortcuts>().portal {
        return answer(portal.turn_on(triggers));
    }
    let mut result = Ok(());
    for action in Action::ALL {
        // One may work without the others.
        if let Err(Failure::Because(problem)) = register(&app, action, triggers.get(action).clone())
        {
            let keys = Keys {
                label: None,
                problem: Some(problem.clone()),
            };
            set_keys(&app, action, keys);
            result = Err(problem);
        }
    }
    // The problem is next to the keys.
    let has_any = Action::ALL.iter().any(|action| {
        lock(&app.state::<Shortcuts>().registered)
            .get(*action)
            .is_some()
    });
    result
        .map(|()| true)
        .or_else(|problem| if has_any { Ok(true) } else { Err(problem) })
}

#[tauri::command(async)]
pub fn turn_shortcuts_off(app: AppHandle) {
    #[cfg(target_os = "linux")]
    if let Some(portal) = &app.state::<Shortcuts>().portal {
        portal.turn_off();
        return;
    }
    for action in Action::ALL {
        let _ = register(&app, action, None);
    }
}

/// `None` leaves the action without keys. Returns as `turn_shortcuts_on`.
#[tauri::command(async)]
pub fn change_shortcut(
    app: AppHandle,
    action: Action,
    trigger: Option<String>,
) -> Result<bool, String> {
    let wanted = match trigger {
        Some(text) => Some(
            text.parse::<Trigger>()
                .map_err(|()| trigger::name_modifiers(tr().shortcut_not_allowed))?,
        ),
        None => None,
    };
    #[cfg(target_os = "linux")]
    if let Some(portal) = &app.state::<Shortcuts>().portal {
        return answer(portal.change(action, wanted));
    }
    let mut triggers = lock(&app.state::<Shortcuts>().registered).clone();
    triggers.get_mut(action).clone_from(&wanted);
    if triggers.is_repeated(action) {
        return Err(tr().shortcut_repeated.to_owned());
    }
    answer(register(&app, action, wanted))
}

/// While `true`, the keys already chosen only tell the interface that they were pressed.
#[tauri::command]
pub fn capture_shortcut(app: AppHandle, is_capturing: bool) {
    app.state::<Shortcuts>()
        .is_capturing
        .store(is_capturing, Ordering::Relaxed);
}

/// Opens the place of the system where the keys are chosen.
#[tauri::command(async)]
pub fn configure_shortcuts(app: AppHandle) {
    #[cfg(target_os = "linux")]
    if let Some(portal) = &app.state::<Shortcuts>().portal {
        portal.configure();
    }
    #[cfg(not(target_os = "linux"))]
    let _ = app;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_second_instance_says_what_it_was_opened_for() {
        assert_eq!(
            Action::from_args(["griska", "--record"]),
            Some(Action::Record)
        );
        assert_eq!(
            Action::from_args(["griska", "--pause"]),
            Some(Action::Pause)
        );
        assert_eq!(
            Action::from_args(["griska", "--dictate"]),
            Some(Action::Dictate)
        );
        assert_eq!(Action::from_args(["griska", "--hidden"]), None);
    }

    #[test]
    fn finds_the_same_keys_in_any_other_action() {
        let keys = |text: &str| parse(Some(text.to_owned()));
        let triggers = Triggers {
            record: keys("Meta+Alt+G"),
            pause: None,
            dictate: keys("Meta+Alt+G"),
        };
        assert!(triggers.is_repeated(Action::Record) && triggers.is_repeated(Action::Dictate));
        assert!(!triggers.is_repeated(Action::Pause));
        assert!(!Triggers::default().is_repeated(Action::Record));
    }
}
