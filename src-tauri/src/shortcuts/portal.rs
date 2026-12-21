//! Global shortcuts on Wayland, where the desktop owns them and the app asks for them through
//! `org.freedesktop.portal.GlobalShortcuts`.
//!
//! One task does it all, in order. Each time that the app binds its shortcuts, it opens another
//! connection: a session can only be bound once, and closing the connection ends it.

use std::{
    future::Future,
    pin::{pin, Pin},
    sync::{mpsc, OnceLock},
    time::Duration,
};

use ashpd::desktop::{
    global_shortcuts::{ConfigureShortcutsOptions, GlobalShortcuts, NewShortcut, Shortcut},
    ResponseError, Session,
};
use futures_util::{
    future::{select, Either},
    stream::{pending, select_all, Stream, StreamExt},
};
use tauri::{
    async_runtime::{self, channel, Receiver, Sender},
    AppHandle,
};
use zbus::{fdo::DBusProxy, message::Type, Connection, MatchRule, MessageStream};

use super::{activate, kde, keys, set_keys, Action, Failure, Keys, PerAction, Support, Triggers};
use crate::i18n::{fill, tr};

/// Of linux/com.otarossoni.griska.desktop, which the portal requires. Once users have chosen their
/// keys, it must not change: the desktop keeps them under this name.
pub const APP_ID: &str = "com.otarossoni.griska";

const PORTAL: &str = "org.freedesktop.portal.Desktop";

/// Right after the login, or when the portal restarts, the desktop may not be ready.
const ATTEMPTS: u32 = 6;
const FIRST_WAIT: Duration = Duration::from_secs(1);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Desktop {
    /// The keys change without asking, in `kde.rs`.
    Kde,
    /// It asks the user about each shortcut that it does not know. A change is a new shortcut.
    Gnome,
    /// As Hyprland, which ignores the keys that the app prefers.
    Other,
}

impl Desktop {
    fn current() -> Self {
        let names = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();
        let is = |name: &str| names.split(':').any(|part| part.eq_ignore_ascii_case(name));
        if is("KDE") {
            Self::Kde
        } else if is("GNOME") {
            Self::Gnome
        } else {
            Self::Other
        }
    }

    fn support(self) -> Support {
        match self {
            Self::Kde => Support::App,
            Self::Gnome => Support::Prompt,
            Self::Other => Support::System,
        }
    }

    /// How the desktop knows the shortcut.
    fn id(self, action: Action, triggers: &Triggers) -> String {
        let name = match action {
            Action::Record => "record",
            Action::Pause => "pause",
            Action::Dictate => "dictate",
        };
        match (self, triggers.get(action)) {
            (Self::Gnome, Some(trigger)) => format!("{name}:{trigger}"),
            _ => name.to_owned(),
        }
    }
}

fn action_of(id: &str) -> Option<Action> {
    match id.split(':').next()? {
        "record" => Some(Action::Record),
        "pause" => Some(Action::Pause),
        "dictate" => Some(Action::Dictate),
        _ => None,
    }
}

type Answer = mpsc::Sender<Result<(), Failure>>;

enum Order {
    TurnOn(Triggers, Answer),
    /// Without asking the user anything that they have already answered.
    Restore {
        triggers: Triggers,
        attempt: u32,
    },
    TurnOff(Answer),
    Change(Action, Option<super::Trigger>, Answer),
    Configure,
}

pub struct Portal {
    orders: Sender<Order>,
    support: OnceLock<Support>,
}

impl Portal {
    pub fn start(app: AppHandle) -> Self {
        let (orders, received) = channel(16);
        let retries = orders.clone();
        // Its own thread, because the commands that wait for it hold those of the runtime.
        std::thread::spawn(move || async_runtime::block_on(work(app, retries, received)));
        Self {
            orders,
            support: OnceLock::new(),
        }
    }

    /// Waits for the desktop the first time.
    pub fn support(&self) -> Support {
        if let Some(support) = self.support.get() {
            return *support;
        }
        match wait_for(open()) {
            Ok(_) => *self.support.get_or_init(|| Desktop::current().support()),
            Err(error) => {
                eprintln!("No global shortcuts here: {error}");
                Support::None
            }
        }
    }

    pub fn restore(&self, triggers: Triggers) {
        self.send(Order::Restore {
            triggers,
            attempt: 0,
        });
    }

    pub fn turn_on(&self, triggers: Triggers) -> Result<(), Failure> {
        self.ask(|answer| Order::TurnOn(triggers, answer))
    }

    pub fn turn_off(&self) {
        let _ = self.ask(Order::TurnOff);
    }

    pub fn change(&self, action: Action, wanted: Option<super::Trigger>) -> Result<(), Failure> {
        self.ask(|answer| Order::Change(action, wanted, answer))
    }

    pub fn configure(&self) {
        self.send(Order::Configure);
    }

    fn send(&self, order: Order) {
        let _ = wait_for(self.orders.send(order));
    }

    fn ask(&self, order: impl FnOnce(Answer) -> Order) -> Result<(), Failure> {
        let (answer, answered) = mpsc::channel();
        self.send(order(answer));
        answered
            .recv()
            .unwrap_or_else(|_| Err(Failure::Because(tr().shortcuts_not_available.to_owned())))
    }
}

/// Also from a thread of the runtime, as those of the commands, which cannot wait by itself.
fn wait_for<F>(future: F) -> F::Output
where
    F: Future + Send,
    F::Output: Send,
{
    std::thread::scope(|scope| {
        scope
            .spawn(|| async_runtime::block_on(future))
            .join()
            .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
    })
}

enum Event {
    Pressed(String),
    Changed(Vec<Shortcut>),
    /// The portal is gone, or ended the session.
    Lost,
}

/// The shortcuts in use.
struct Bound {
    connection: Connection,
    portal: GlobalShortcuts,
    session: Session<GlobalShortcuts>,
}

type Events = Pin<Box<dyn Stream<Item = Event> + Send>>;

async fn work(app: AppHandle, orders: Sender<Order>, mut received: Receiver<Order>) {
    let desktop = Desktop::current();
    let mut bound: Option<Bound> = None;
    // Apart, because the streams cannot be shared while waiting.
    let mut events: Events = pending().boxed();
    let mut wanted = Triggers::default();
    loop {
        let next = {
            let order = pin!(received.recv());
            match select(order, events.next()).await {
                Either::Left((order, _)) => Either::Left(order),
                Either::Right((event, _)) => Either::Right(event.unwrap_or(Event::Lost)),
            }
        };
        match next {
            Either::Right(Event::Pressed(id)) => {
                if let Some(action) = action_of(&id) {
                    activate(&app, action);
                }
            }
            Either::Right(Event::Changed(shortcuts)) => {
                show(&app, desktop, &shortcuts);
                if let Some(bound) = &bound {
                    show_conflicts(&app, desktop, &bound.connection).await;
                }
            }
            Either::Right(Event::Lost) => {
                (bound, events) = (None, pending().boxed());
                retry_later(&orders, wanted.clone(), 0);
            }
            Either::Left(None) => return,
            Either::Left(Some(Order::TurnOn(triggers, answer))) => {
                (bound, events) = (None, pending().boxed());
                let result = bind(&app, desktop, &triggers, true).await;
                let _ = answer.send(result.map(|(new, its_events)| {
                    (bound, events) = (Some(new), its_events);
                    wanted = triggers;
                }));
            }
            Either::Left(Some(Order::Restore { triggers, attempt })) => {
                // The user may have changed something in the meantime.
                if bound.is_some() || (attempt > 0 && triggers != wanted) {
                    continue;
                }
                wanted = triggers;
                match bind(&app, desktop, &wanted, false).await {
                    Ok((new, its_events)) => (bound, events) = (Some(new), its_events),
                    Err(_) if attempt + 1 < ATTEMPTS => {
                        retry_later(&orders, wanted.clone(), attempt + 1);
                    }
                    Err(failure) => {
                        let problem = match failure {
                            Failure::Declined => tr().shortcut_refused.to_owned(),
                            Failure::Because(problem) => problem,
                        };
                        for action in Action::ALL {
                            let label = wanted.get(action).as_ref().map(|trigger| trigger.label());
                            let problem = Some(problem.clone());
                            set_keys(&app, action, Keys { label, problem });
                        }
                    }
                }
            }
            Either::Left(Some(Order::TurnOff(answer))) => {
                events = pending().boxed();
                if let Some(bound) = bound.take() {
                    let _ = bound.session.close().await;
                }
                wanted = Triggers::default();
                for action in Action::ALL {
                    set_keys(&app, action, Keys::default());
                }
                let _ = answer.send(Ok(()));
            }
            Either::Left(Some(Order::Change(action, trigger, answer))) => {
                let mut triggers = wanted.clone();
                triggers.get_mut(action).clone_from(&trigger);
                let result = match &bound {
                    _ if triggers.is_repeated(action) => {
                        Err(Failure::Because(tr().shortcut_repeated.to_owned()))
                    }
                    Some(bound) if desktop == Desktop::Kde => {
                        let id = desktop.id(action, &triggers);
                        kde::change(&bound.connection, &id, trigger.as_ref()).await
                    }
                    _ => {
                        (bound, events) = (None, pending().boxed());
                        match bind(&app, desktop, &triggers, true).await {
                            Ok((new, its_events)) => {
                                (bound, events) = (Some(new), its_events);
                                Ok(())
                            }
                            Err(failure) => {
                                // The desktop already knows these, and does not ask again.
                                match bind(&app, desktop, &wanted, false).await {
                                    Ok((old, its_events)) => {
                                        (bound, events) = (Some(old), its_events);
                                    }
                                    Err(_) => retry_later(&orders, wanted.clone(), 1),
                                }
                                Err(failure)
                            }
                        }
                    }
                };
                if result.is_ok() {
                    if desktop == Desktop::Kde {
                        let label = trigger.map(|trigger| trigger.label());
                        set_keys(
                            &app,
                            action,
                            Keys {
                                label,
                                problem: None,
                            },
                        );
                    }
                    wanted = triggers;
                }
                let _ = answer.send(result);
            }
            Either::Left(Some(Order::Configure)) => {
                if let Some(bound) = &bound {
                    let result = bound
                        .portal
                        .configure_shortcuts(
                            &bound.session,
                            None,
                            ConfigureShortcutsOptions::default(),
                        )
                        .await;
                    if let Err(error) = result {
                        eprintln!("Could not open the shortcuts of the system: {error}");
                    }
                }
            }
        }
    }
}

fn retry_later(orders: &Sender<Order>, triggers: Triggers, attempt: u32) {
    let orders = orders.clone();
    std::thread::spawn(move || {
        std::thread::sleep(FIRST_WAIT * 2_u32.pow(attempt));
        let _ = async_runtime::block_on(orders.send(Order::Restore { triggers, attempt }));
    });
}

/// Fails where the desktop has no global shortcuts, or does not know the app.
async fn open() -> ashpd::Result<(Connection, GlobalShortcuts)> {
    let connection = Connection::session().await?;
    ashpd::register_host_app_with_connection(connection.clone(), APP_ID.parse()?).await?;
    let portal = GlobalShortcuts::with_connection(connection.clone()).await?;
    if portal.version() == 0 {
        return Err(zbus::Error::InterfaceNotFound.into());
    }
    Ok((connection, portal))
}

/// Gives the shortcuts to the desktop, which may ask the user about those that it does not know.
async fn bind(
    app: &AppHandle,
    desktop: Desktop,
    triggers: &Triggers,
    is_asked: bool,
) -> Result<(Bound, Events), Failure> {
    let failed = |error: ashpd::Error| match error {
        ashpd::Error::Response(ResponseError::Cancelled) => Failure::Declined,
        // As GNOME answers a no.
        ashpd::Error::Response(ResponseError::Other) => {
            Failure::Because(tr().shortcut_refused.to_owned())
        }
        error => Failure::Because(fill(tr().shortcut_not_changed, &[("error", &error)])),
    };
    let (connection, portal) = open().await.map_err(failed)?;
    let session = portal
        .create_session(Default::default())
        .await
        .map_err(failed)?;
    // Before binding, so that nothing is missed.
    let events = listen(&connection, &portal).await.map_err(failed)?;

    let known: Vec<Shortcut> = if desktop == Desktop::Kde {
        portal
            .list_shortcuts(&session, Default::default())
            .await
            .and_then(|request| request.response())
            .map_err(failed)?
            .shortcuts()
            .to_vec()
    } else {
        Vec::new()
    };
    let is_known = |id: &str| known.iter().any(|shortcut| shortcut.id() == id);

    // Without the keys of other programs, which would go on receiving them.
    let mut free = triggers.clone();
    let mut problems = PerAction::<Option<String>>::default();
    if desktop == Desktop::Kde {
        for action in Action::ALL {
            let is_settled = !is_asked && is_known(&desktop.id(action, triggers));
            let Some(trigger) = triggers.get(action).as_ref().filter(|_| !is_settled) else {
                continue;
            };
            if let Some(problem) = kde::taken_by_others(&connection, trigger).await {
                *problems.get_mut(action) = Some(problem);
                *free.get_mut(action) = None;
            }
        }
    }

    let mut asked = Vec::new();
    for action in Action::ALL {
        let trigger = free.get(action);
        // The portal of KDE keeps an action without keys, to give it some later.
        if trigger.is_none() && desktop != Desktop::Kde {
            continue;
        }
        let description = match action {
            Action::Record => tr().shortcut_record,
            Action::Pause => tr().shortcut_pause,
            Action::Dictate => tr().shortcut_dictate,
        };
        let preferred = trigger.as_ref().map(|trigger| trigger.portal());
        asked.push(
            NewShortcut::new(desktop.id(action, triggers), description)
                .preferred_trigger(preferred.as_deref()),
        );
    }
    // The user removed them in the settings of the system, and did not ask for them again. With
    // only some of them, the others came with a new version, and the desktop asks about those.
    let is_forgotten = desktop == Desktop::Kde && !is_asked && known.is_empty();
    if is_forgotten {
        return Err(Failure::Because(tr().shortcut_refused.to_owned()));
    }
    if !asked.is_empty() {
        let answer = portal
            .bind_shortcuts(&session, &asked, None, Default::default())
            .await
            .and_then(|request| request.response())
            .map_err(failed)?;
        show(app, desktop, answer.shortcuts());
        show_conflicts(app, desktop, &connection).await;
    } else {
        show(app, desktop, &[]);
    }

    // KDE does not ask again about what it knows, not even after a no.
    if desktop == Desktop::Kde && is_asked {
        for action in Action::ALL {
            let id = desktop.id(action, triggers);
            if !is_known(&id) {
                continue;
            }
            let trigger = free.get(action).as_ref();
            let label = trigger.map(|trigger| trigger.label());
            let problem = match kde::change(&connection, &id, trigger).await {
                Err(Failure::Because(problem)) => Some(problem),
                _ => None,
            };
            set_keys(app, action, Keys { label, problem });
        }
    }
    for action in Action::ALL {
        // The user may have chosen others in the dialog.
        if problems.get(action).is_some() && keys(app, action).label.is_none() {
            let problem = problems.get_mut(action).take();
            set_keys(
                app,
                action,
                Keys {
                    label: None,
                    problem,
                },
            );
        }
    }
    let bound = Bound {
        connection,
        portal,
        session,
    };
    Ok((bound, events))
}

async fn listen(connection: &Connection, portal: &GlobalShortcuts) -> ashpd::Result<Events> {
    let pressed = portal
        .receive_activated()
        .await?
        .map(|pressed| Event::Pressed(pressed.shortcut_id().to_owned()));
    let changed = portal
        .receive_shortcuts_changed()
        .await?
        .map(|changed| Event::Changed(changed.shortcuts().to_vec()));
    let rule = MatchRule::builder()
        .msg_type(Type::Signal)
        .interface("org.freedesktop.portal.Session")?
        .member("Closed")?
        .build();
    let closed = MessageStream::for_match_rule(rule, connection, None)
        .await?
        .map(|_| Event::Lost);
    let owner = DBusProxy::new(connection)
        .await?
        .receive_name_owner_changed_with_args(&[(0, PORTAL)])
        .await?
        .map(|_| Event::Lost);
    Ok(Box::pin(select_all([
        pressed.boxed(),
        changed.boxed(),
        closed.boxed(),
        owner.boxed(),
    ])))
}

/// Tells the interface the keys that the desktop has, which are the ones that work.
fn show(app: &AppHandle, desktop: Desktop, shortcuts: &[Shortcut]) {
    for action in Action::ALL {
        let label = shortcuts
            .iter()
            .find(|shortcut| action_of(shortcut.id()) == Some(action))
            .map(|shortcut| label_of(desktop, shortcut.trigger_description()))
            .filter(|label| !label.is_empty());
        // Still without keys, for the same reason.
        let problem = keys(app, action).problem.filter(|_| label.is_none());
        set_keys(app, action, Keys { label, problem });
    }
}

/// After `show`. The other desktops do not say who has the keys.
async fn show_conflicts(app: &AppHandle, desktop: Desktop, connection: &Connection) {
    if desktop != Desktop::Kde {
        return;
    }
    for action in Action::ALL {
        let Some(label) = keys(app, action).label else {
            continue;
        };
        let id = desktop.id(action, &Triggers::default());
        if let Some(problem) = kde::conflict(connection, &id, &label).await {
            let keys = Keys {
                label: Some(label),
                problem: Some(problem),
            };
            set_keys(app, action, keys);
        }
    }
}

/// GNOME writes a sentence, as in `Press <Super><Alt>r`.
fn label_of(desktop: Desktop, description: &str) -> String {
    let keys = description
        .find('<')
        .filter(|_| desktop == Desktop::Gnome)
        .and_then(|start| description[start..].split_whitespace().next());
    let Some(keys) = keys else {
        return description.to_owned();
    };
    keys.split(['<', '>'])
        .filter(|part| !part.is_empty())
        .map(|part| match part.to_ascii_lowercase().as_str() {
            "super" => "Meta".to_owned(),
            "control" | "ctrl" | "primary" => "Ctrl".to_owned(),
            lower => lower[..1].to_ascii_uppercase() + &part[1..],
        })
        .collect::<Vec<_>>()
        .join("+")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_sentence_of_gnome() {
        let label = |text| label_of(Desktop::Gnome, text);
        assert_eq!(label("Press <Super><Alt>r"), "Meta+Alt+R");
        assert_eq!(label("Pressione <ctrl><shift>F9"), "Ctrl+Shift+F9");
        assert_eq!(label("Press F9"), "Press F9");
        assert_eq!(label_of(Desktop::Kde, "Meta+Alt+R"), "Meta+Alt+R");
    }

    #[test]
    fn only_gnome_gets_a_new_shortcut_for_new_keys() {
        let triggers = Triggers {
            record: "Meta+Alt+R".parse().ok(),
            pause: None,
            dictate: None,
        };
        assert_eq!(
            Desktop::Gnome.id(Action::Record, &triggers),
            "record:Meta+Alt+R"
        );
        assert_eq!(Desktop::Kde.id(Action::Record, &triggers), "record");
        assert_eq!(action_of("record:Meta+Alt+R"), Some(Action::Record));
        assert_eq!(action_of("dictate"), Some(Action::Dictate));
    }
}
