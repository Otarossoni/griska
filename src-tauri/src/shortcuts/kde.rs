//! The service of KDE that keeps the global shortcuts.
//!
//! The portal only takes the keys that the app prefers the first time. From then on, the app
//! changes them here, as the settings of KDE do, and the portal follows.

use zbus::Connection;

use super::{portal::APP_ID, trigger::Trigger, Failure};
use crate::i18n::{fill, tr};

const SERVICE: &str = "org.kde.kglobalaccel";
const PATH: &str = "/kglobalaccel";
const INTERFACE: &str = "org.kde.KGlobalAccel";

/// Up to four keys pressed one after the other. The app only uses the first.
type Sequence = (Vec<i32>,);
type Owner = (
    String,
    String,
    String,
    String,
    String,
    String,
    Vec<i32>,
    Vec<i32>,
);

/// Fails if another action has the keys.
pub async fn change(
    connection: &Connection,
    id: &str,
    wanted: Option<&Trigger>,
) -> Result<(), Failure> {
    let failed = |error: zbus::Error| {
        Failure::Because(fill(tr().shortcut_not_changed, &[("error", &error)]))
    };
    let sequences: Vec<Sequence> = wanted.iter().map(|trigger| sequence(trigger)).collect();
    if let Some(trigger) = wanted {
        let owners = owners(connection, sequence(trigger))
            .await
            .map_err(failed)?;
        for (action, action_name, component, component_name, ..) in owners {
            if component != APP_ID {
                return Err(Failure::Because(taken(
                    &trigger.label(),
                    &action_name,
                    &component_name,
                )));
            }
            if action != id {
                return Err(Failure::Because(tr().shortcut_repeated.to_owned()));
            }
        }
    }
    // The names are only for new actions, and this one exists.
    let action = vec![APP_ID, id, "", ""];
    connection
        .call_method(
            Some(SERVICE),
            PATH,
            Some(INTERFACE),
            "setForeignShortcutKeys",
            &(&action, &sequences),
        )
        .await
        .map_err(failed)?;
    // It does not say when it ignores the change.
    let current = keys_of(connection, &action).await.map_err(failed)?;
    if current
        .iter()
        .filter(|(keys,)| keys.first().is_some_and(|key| *key != 0))
        .eq(&sequences)
    {
        Ok(())
    } else {
        Err(Failure::Because(tr().shortcut_refused.to_owned()))
    }
}

/// Why the keys of an action do not work. The dialog of the portal accepts those that another
/// program has, which keeps receiving them. `label` is how the desktop calls them.
pub async fn conflict(connection: &Connection, id: &str, label: &str) -> Option<String> {
    let keys = keys_of(connection, &[APP_ID, id, "", ""]).await.ok()?;
    let used = keys
        .into_iter()
        .find(|(keys,)| keys.first().is_some_and(|key| *key != 0))?;
    of_others(&owners(connection, used).await.ok()?, label)
}

/// Who has the keys that the app would like, as a text for the user.
pub async fn taken_by_others(connection: &Connection, wanted: &Trigger) -> Option<String> {
    let owners = owners(connection, sequence(wanted)).await.ok()?;
    of_others(&owners, &wanted.label())
}

fn of_others(owners: &[Owner], label: &str) -> Option<String> {
    owners
        .iter()
        .find(|(_, _, component, ..)| component != APP_ID)
        .map(|(_, action, _, program, ..)| taken(label, action, program))
}

fn taken(label: &str, action: &str, program: &str) -> String {
    fill(
        tr().shortcut_taken,
        &[
            ("shortcut", &label),
            ("action", &action),
            ("program", &program),
        ],
    )
}

async fn owners(connection: &Connection, keys: Sequence) -> zbus::Result<Vec<Owner>> {
    /// The keys exactly, and not others that begin or end with them.
    const EQUAL: (i32,) = (0,);
    connection
        .call_method(
            Some(SERVICE),
            PATH,
            Some(INTERFACE),
            "globalShortcutsByKey",
            &(keys, EQUAL),
        )
        .await?
        .body()
        .deserialize()
}

async fn keys_of(connection: &Connection, action: &[&str]) -> zbus::Result<Vec<Sequence>> {
    connection
        .call_method(
            Some(SERVICE),
            PATH,
            Some(INTERFACE),
            "shortcutKeys",
            &(action,),
        )
        .await?
        .body()
        .deserialize()
}

fn sequence(trigger: &Trigger) -> Sequence {
    (vec![trigger.qt(), 0, 0, 0],)
}
