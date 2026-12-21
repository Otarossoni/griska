//! Notifications of the system about a recording, for when nothing else on the screen tells it.

use std::time::Duration;

use notify_rust::{Notification, NotificationResponse};
use tauri::{AppHandle, Manager};

use crate::{commands, export::format_duration, i18n::tr, pill, tray};

/// How long until it is known that the system had minimized the window. Only while recording does
/// the app find it out, and only on Wayland does it have to. See `watch_main` in `pill.rs`.
const SECOND_LOOK: Duration = Duration::from_millis(1_200);

#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    /// With the title.
    Started(String),
    Saved {
        id: String,
        title: String,
        seconds: f64,
    },
    /// The recording stopped by itself.
    Interrupted {
        /// `None` if nothing could be saved.
        id: Option<String>,
        message: &'static str,
    },
}

/// What the user can see.
#[derive(Debug, Clone, Copy)]
struct Situation {
    /// The choice in the settings.
    is_on: bool,
    has_pill: bool,
    is_main_out_of_sight: bool,
    is_main_focused: bool,
}

impl Event {
    fn is_wanted(&self, now: Situation) -> bool {
        match self {
            Self::Started(_) | Self::Saved { .. } => {
                now.is_on && now.is_main_out_of_sight && !now.has_pill
            }
            // Part of the meeting may be lost, and the window may be behind the one of the call.
            Self::Interrupted { .. } => !now.is_main_focused || now.is_main_out_of_sight,
        }
    }

    fn summary(&self) -> &'static str {
        match self {
            Self::Started(_) => tr().notification_started,
            Self::Saved { .. } => tr().notification_saved,
            Self::Interrupted { .. } => tr().notification_interrupted,
        }
    }

    fn body(&self) -> String {
        match self {
            Self::Started(title) => title.clone(),
            Self::Saved { title, seconds, .. } => {
                format!("{title} ({})", format_duration(*seconds))
            }
            Self::Interrupted { message, .. } => (*message).to_owned(),
        }
    }

    /// The recording that a click opens. Without one, it only brings the window.
    fn recording(&self) -> Option<&str> {
        match self {
            Self::Started(_) => None,
            Self::Saved { id, .. } => Some(id),
            Self::Interrupted { id, .. } => id.as_deref(),
        }
    }
}

/// Notifies if the user would not know otherwise. Never waits and never fails: the recording comes
/// first.
pub fn notify(app: &AppHandle, event: Event) {
    let current = app.clone();
    // Without waiting: the caller may hold something that the main thread is waiting for.
    let _ = app.run_on_main_thread(move || {
        let now = situation(&current, &event);
        if event.is_wanted(now) {
            show_later(&current, event);
        } else if cfg!(target_os = "linux")
            && matches!(event, Event::Started(_))
            && !now.is_main_focused
        {
            look_again(&current, event);
        }
    });
}

/// Must run on the main thread.
fn situation(app: &AppHandle, event: &Event) -> Situation {
    let settings = commands::load_settings(app);
    Situation {
        is_on: settings.notifies_recording,
        has_pill: pill::is_in_use(app, settings.pill_mode),
        is_main_out_of_sight: match event {
            Event::Started(_) => pill::is_main_out_of_sight(app),
            Event::Saved { .. } | Event::Interrupted { .. } => pill::ended_out_of_sight(app),
        },
        is_main_focused: app
            .get_webview_window("main")
            .is_some_and(|window| window.is_focused().unwrap_or(false)),
    }
}

fn look_again(app: &AppHandle, event: Event) {
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(SECOND_LOOK);
        let current = app.clone();
        let _ = app.run_on_main_thread(move || {
            let is_wanted = event.is_wanted(situation(&current, &event));
            if is_wanted && commands::is_recording(&current) {
                show_later(&current, event);
            }
        });
    });
}

/// In a thread of its own, which lives until the notification is clicked or closed.
fn show_later(app: &AppHandle, event: Event) {
    let app = app.clone();
    std::thread::spawn(move || {
        if let Err(error) = show(&app, &event) {
            eprintln!("Could not notify: {error}");
        }
    });
}

fn show(app: &AppHandle, event: &Event) -> notify_rust::error::Result<()> {
    let mut notification = Notification::new();
    notification.appname("Griska").summary(event.summary());
    #[cfg(target_os = "linux")]
    {
        use notify_rust::{Hint, Urgency};

        notification
            .body(&escape(&event.body()))
            .icon("griska")
            // The name and the icon come from the .desktop file of the packages.
            .hint(Hint::DesktopEntry("Griska".to_owned()))
            // A click anywhere on it.
            .action("default", tr().notification_open);
        if matches!(event, Event::Interrupted { .. }) {
            // It stays until it is seen.
            notification.urgency(Urgency::Critical);
        }
    }
    // Windows leaves an empty line where the subtitle would be.
    #[cfg(target_os = "windows")]
    notification.subtitle(&event.body());
    #[cfg(target_os = "macos")]
    notification.body(&event.body());
    // Only the installer registers this name. Windows shows nothing from an unknown one.
    #[cfg(target_os = "windows")]
    if !cfg!(debug_assertions) {
        notification.app_id(&app.config().identifier);
    }
    #[cfg(target_os = "macos")]
    if !cfg!(debug_assertions) {
        // It fails from the second time on, because it is already set.
        let _ = notify_rust::set_application(&app.config().identifier);
    }

    notification
        .show()?
        .wait_for_response(|response: &NotificationResponse| {
            if response.is_default_action() {
                open(app, event);
            }
        })
}

fn open(app: &AppHandle, event: &Event) {
    match event.recording() {
        // It may have been deleted since then.
        Some(id) if commands::has_recording(app, id) => commands::open_recording(app, id),
        _ => tray::show_window_later(app),
    }
}

/// The desktops read the text as HTML.
#[cfg(target_os = "linux")]
fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The window is hidden, and there is no pill.
    const AWAY: Situation = Situation {
        is_on: true,
        has_pill: false,
        is_main_out_of_sight: true,
        is_main_focused: false,
    };

    fn started() -> Event {
        Event::Started("Daily".to_owned())
    }

    fn saved() -> Event {
        Event::Saved {
            id: "1".to_owned(),
            title: "Daily".to_owned(),
            seconds: 65.0,
        }
    }

    fn interrupted() -> Event {
        Event::Interrupted {
            id: Some("1".to_owned()),
            message: "Full disk",
        }
    }

    #[test]
    fn everything_notifies_with_nothing_on_the_screen() {
        for event in [started(), saved(), interrupted()] {
            assert!(event.is_wanted(AWAY), "{event:?}");
        }
    }

    #[test]
    fn the_pill_already_tells_the_start_and_the_end() {
        let now = Situation {
            has_pill: true,
            ..AWAY
        };
        assert!(!started().is_wanted(now));
        assert!(!saved().is_wanted(now));
        assert!(interrupted().is_wanted(now));
    }

    #[test]
    fn turning_it_off_keeps_the_interruptions() {
        let now = Situation {
            is_on: false,
            ..AWAY
        };
        assert!(!started().is_wanted(now));
        assert!(!saved().is_wanted(now));
        assert!(interrupted().is_wanted(now));
    }

    #[test]
    fn a_window_behind_another_only_misses_the_interruptions() {
        let behind = Situation {
            is_main_out_of_sight: false,
            ..AWAY
        };
        assert!(!started().is_wanted(behind));
        assert!(!saved().is_wanted(behind));
        assert!(interrupted().is_wanted(behind));
    }

    #[test]
    fn nothing_notifies_with_the_window_in_use() {
        let now = Situation {
            is_main_out_of_sight: false,
            is_main_focused: true,
            ..AWAY
        };
        for event in [started(), saved(), interrupted()] {
            assert!(!event.is_wanted(now), "{event:?}");
        }
    }

    #[test]
    fn says_which_recording_and_how_long() {
        assert_eq!(started().body(), "Daily");
        assert_eq!(saved().body(), "Daily (1:05)");
        assert_eq!(interrupted().body(), "Full disk");
        assert_eq!(started().recording(), None);
        assert_eq!(saved().recording(), Some("1"));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_title_is_not_read_as_html() {
        assert_eq!(escape("Q&A <b>"), "Q&amp;A &lt;b&gt;");
    }
}
