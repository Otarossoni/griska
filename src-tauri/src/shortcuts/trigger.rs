//! The keys of a shortcut, and how each system writes them.

use std::{fmt, str::FromStr};

/// Saved as in `Meta+Alt+R`. The letter is the one written on the key, whatever the layout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trigger {
    meta: bool,
    ctrl: bool,
    alt: bool,
    shift: bool,
    key: Key,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Key {
    /// A capital letter or a digit.
    Character(char),
    /// From 1 to 24.
    Function(u8),
    /// Index in `NAMED`.
    Named(usize),
}

struct NamedKey {
    name: &'static str,
    /// In xkbcommon.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    keysym: &'static str,
    /// In Qt.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    qt: i32,
}

const fn named(name: &'static str, keysym: &'static str, qt: i32) -> NamedKey {
    NamedKey { name, keysym, qt }
}

/// The names that the interface sends, in src/lib/shortcut-keys.ts.
const NAMED: [NamedKey; 12] = [
    named("Space", "space", 0x20),
    named("Insert", "Insert", 0x0100_0006),
    named("Delete", "Delete", 0x0100_0007),
    named("Pause", "Pause", 0x0100_0008),
    named("Home", "Home", 0x0100_0010),
    named("End", "End", 0x0100_0011),
    named("Left", "Left", 0x0100_0012),
    named("Up", "Up", 0x0100_0013),
    named("Right", "Right", 0x0100_0014),
    named("Down", "Down", 0x0100_0015),
    named("PageUp", "Page_Up", 0x0100_0016),
    named("PageDown", "Page_Down", 0x0100_0017),
];

/// Names the modifiers of a text for the user as the keyboards of this system do.
pub fn name_modifiers(text: &str) -> String {
    if cfg!(target_os = "macos") {
        with_mac_symbols(text)
    } else {
        text.to_owned()
    }
}

fn with_mac_symbols(text: &str) -> String {
    [("Ctrl", "⌃"), ("Strg", "⌃"), ("Alt", "⌥"), ("Meta", "⌘")]
        .iter()
        .fold(text.to_owned(), |text, (name, symbol)| {
            text.replace(name, symbol)
        })
}

impl FromStr for Trigger {
    type Err = ();

    /// Refuses what would get in the way of typing, such as a letter alone.
    fn from_str(text: &str) -> Result<Self, ()> {
        let mut parts: Vec<_> = text.split('+').collect();
        let key = parse_key(parts.pop().ok_or(())?).ok_or(())?;
        let mut trigger = Self {
            meta: false,
            ctrl: false,
            alt: false,
            shift: false,
            key,
        };
        for part in parts {
            let modifier = match part {
                "Meta" => &mut trigger.meta,
                "Ctrl" => &mut trigger.ctrl,
                "Alt" => &mut trigger.alt,
                "Shift" => &mut trigger.shift,
                _ => return Err(()),
            };
            *modifier = true;
        }
        let is_safe = trigger.meta
            || trigger.ctrl
            || trigger.alt
            || matches!(trigger.key, Key::Function(_))
            || trigger.key == parse_key("Pause").ok_or(())?;
        // With Shift, a digit is another character, which changes with the layout.
        let is_digit = matches!(trigger.key, Key::Character('0'..='9'));
        if is_safe && !(is_digit && trigger.shift) {
            Ok(trigger)
        } else {
            Err(())
        }
    }
}

fn parse_key(name: &str) -> Option<Key> {
    let mut characters = name.chars();
    if let (Some(character @ ('A'..='Z' | '0'..='9')), None) =
        (characters.next(), characters.next())
    {
        return Some(Key::Character(character));
    }
    if let Some(number) = name.strip_prefix('F').and_then(|rest| rest.parse().ok()) {
        return (1..=24).contains(&number).then_some(Key::Function(number));
    }
    NAMED
        .iter()
        .position(|key| key.name == name)
        .map(Key::Named)
}

impl fmt::Display for Trigger {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.join(["Meta", "Ctrl", "Alt", "Shift"]))?;
        formatter.write_str(&self.key_name())
    }
}

impl Trigger {
    /// For the user.
    pub fn label(&self) -> String {
        if cfg!(target_os = "macos") {
            return self.mac_label();
        }
        let meta = if cfg!(windows) { "Win" } else { "Meta" };
        self.join([meta, "Ctrl", "Alt", "Shift"]) + &self.key_name()
    }

    /// As in the menus of macOS, in the order that Apple uses.
    fn mac_label(&self) -> String {
        [
            (self.ctrl, '⌃'),
            (self.alt, '⌥'),
            (self.shift, '⇧'),
            (self.meta, '⌘'),
        ]
        .into_iter()
        .filter(|(is_held, _)| *is_held)
        .map(|(_, symbol)| symbol)
        .collect::<String>()
            + &self.key_name()
    }

    /// For the library used on X11, on Windows and on macOS.
    pub fn hotkey(&self) -> String {
        self.join(["Super", "Ctrl", "Alt", "Shift"]) + &self.key_name()
    }

    /// For the portal, as in the XDG specification of shortcuts.
    #[cfg(target_os = "linux")]
    pub fn portal(&self) -> String {
        let key = match self.key {
            Key::Character(character) => character.to_ascii_lowercase().to_string(),
            Key::Function(number) => format!("F{number}"),
            Key::Named(index) => NAMED[index].keysym.to_owned(),
        };
        self.join(["LOGO", "CTRL", "ALT", "SHIFT"]) + &key
    }

    /// For KDE, as a key of Qt.
    #[cfg(target_os = "linux")]
    pub fn qt(&self) -> i32 {
        let key = match self.key {
            Key::Character(character) => character as i32,
            Key::Function(number) => 0x0100_0030 + i32::from(number) - 1,
            Key::Named(index) => NAMED[index].qt,
        };
        [
            (self.shift, 0x0200_0000),
            (self.ctrl, 0x0400_0000),
            (self.alt, 0x0800_0000),
            (self.meta, 0x1000_0000),
        ]
        .into_iter()
        .filter(|(is_held, _)| *is_held)
        .fold(key, |keys, (_, modifier)| keys | modifier)
    }

    fn key_name(&self) -> String {
        match self.key {
            Key::Character(character) => character.to_string(),
            Key::Function(number) => format!("F{number}"),
            Key::Named(index) => NAMED[index].name.to_owned(),
        }
    }

    /// The names of the held modifiers, each with a plus sign after it.
    fn join(&self, names: [&str; 4]) -> String {
        [self.meta, self.ctrl, self.alt, self.shift]
            .into_iter()
            .zip(names)
            .filter(|(is_held, _)| *is_held)
            .map(|(_, name)| format!("{name}+"))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn trigger(text: &str) -> Trigger {
        text.parse().unwrap()
    }

    #[test]
    fn writes_what_it_read() {
        for text in [
            "Meta+Alt+R",
            "Ctrl+Alt+Shift+F12",
            "Meta+PageUp",
            "F13",
            "Pause",
        ] {
            assert_eq!(trigger(text).to_string(), text);
        }
        assert_eq!(trigger("Shift+Alt+Meta+R").to_string(), "Meta+Alt+Shift+R");
    }

    #[test]
    fn follows_the_symbols_of_macos() {
        assert_eq!(trigger("Meta+Ctrl+Alt+G").mac_label(), "⌃⌥⌘G");
        assert_eq!(trigger("Meta+Shift+F5").mac_label(), "⇧⌘F5");
        assert_eq!(trigger("Pause").mac_label(), "Pause");
        assert_eq!(
            with_mac_symbols("Use Ctrl, Alt or Meta with a letter."),
            "Use ⌃, ⌥ or ⌘ with a letter."
        );
    }

    #[test]
    fn refuses_keys_used_to_type() {
        for text in [
            "R",
            "Shift+R",
            "Space",
            "Meta+",
            "Meta",
            "",
            "F25",
            "F0",
            "Hyper+R",
            "Meta+r",
            "Ctrl+Ç",
            "Ctrl+Shift+1",
        ] {
            assert!(text.parse::<Trigger>().is_err(), "{text}");
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn follows_the_names_of_the_portal_and_of_qt() {
        assert_eq!(trigger("Meta+Alt+R").portal(), "LOGO+ALT+r");
        assert_eq!(trigger("Ctrl+PageUp").portal(), "CTRL+Page_Up");
        // As KDE stores Meta+F.
        assert_eq!(trigger("Meta+F").qt(), 268_435_526);
        assert_eq!(trigger("F2").qt(), 0x0100_0031);
    }

    #[test]
    fn every_key_is_known_by_the_library() {
        use tauri_plugin_global_shortcut::Shortcut;

        let keys = NAMED.iter().map(|key| key.name.to_owned());
        let functions = (1..=24).map(|number| format!("F{number}"));
        for key in keys
            .chain(functions)
            .chain(["R".to_owned(), "7".to_owned()])
        {
            let hotkey = trigger(&format!("Meta+Ctrl+{key}")).hotkey();
            assert!(hotkey.parse::<Shortcut>().is_ok(), "{hotkey}");
        }
    }
}
