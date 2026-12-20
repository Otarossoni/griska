use std::{io, path::Path};

use serde::{Deserialize, Serialize};

use crate::{
    corrections::Correction,
    i18n::{Clock, Language},
    json_file,
};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AudioFormat {
    #[default]
    Flac,
    Wav,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TranscriptionMode {
    #[default]
    Manual,
    /// Starts as soon as the audio of a new recording is final.
    Automatic,
}

/// What closing the window does while the tray icon is shown. Without the icon, it quits.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CloseAction {
    /// Hides the window. The app goes on from the tray icon.
    #[default]
    Tray,
    Quit,
    /// The interface asks which of the other two.
    Ask,
}

/// Applied by the interface.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    /// Darker than `Dark`.
    Obsidian,
    Dark,
    /// A little lighter than `Dark`.
    Graphite,
    Light,
    /// Follows the operating system, between `Dark` and `Light`.
    #[default]
    System,
}

/// When the pill is on the screen.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PillMode {
    /// Also with nothing in progress, to start from it.
    Always,
    /// While something is in progress and the window is out of sight.
    #[default]
    Busy,
    Off,
}

/// Where the pill is on the screen.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PillPosition {
    TopLeft,
    Top,
    TopRight,
    BottomLeft,
    Bottom,
    #[default]
    BottomRight,
    /// In the middle of the side, touching it.
    Left,
    Right,
}

impl PillPosition {
    pub fn is_top(self) -> bool {
        matches!(self, Self::TopLeft | Self::Top | Self::TopRight)
    }

    pub fn is_bottom(self) -> bool {
        matches!(self, Self::BottomLeft | Self::Bottom | Self::BottomRight)
    }

    pub fn is_left(self) -> bool {
        matches!(self, Self::TopLeft | Self::Left | Self::BottomLeft)
    }

    pub fn is_right(self) -> bool {
        matches!(self, Self::TopRight | Self::Right | Self::BottomRight)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    /// Final format of the next recordings.
    pub audio_format: AudioFormat,
    pub transcription: TranscriptionMode,
    /// Shows the icon next to the clock.
    pub tray: bool,
    pub on_close: CloseAction,
    pub theme: Theme,
    /// Of the interface. `None` follows the operating system.
    pub language: Option<Language>,
    /// Of the times on the screen and in the titles of new recordings.
    pub clock: Clock,
    /// `None` follows the default of the system, as for the output.
    pub microphone_id: Option<String>,
    /// Output whose sound is recorded.
    pub system_id: Option<String>,
    /// Whether recordings include the sound of the computer.
    pub capture_system: bool,
    /// Title of the next recordings, with `{date}` and `{time}`. Empty follows the default one, in
    /// the language of the interface.
    pub title_pattern: String,
    /// Whether the user must confirm before a recording stops.
    pub confirm_stop: bool,
    pub pill_mode: PillMode,
    pub pill_position: PillPosition,
    /// Shows a recording in the window when the pill, the tray or a shortcut ends it out of sight.
    pub opens_recording: bool,
    /// Whether keys start, pause and stop a recording or a dictation from any program.
    pub shortcuts: bool,
    /// As in `Meta+Alt+R`. `None` for no keys. On Wayland, the desktop has the last word.
    pub record_shortcut: Option<String>,
    /// For the recording or the dictation in progress.
    pub pause_shortcut: Option<String>,
    pub dictate_shortcut: Option<String>,
    /// Words that the model gets wrong, replaced in new dictations and transcripts.
    pub corrections: Vec<Correction>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            audio_format: AudioFormat::default(),
            transcription: TranscriptionMode::default(),
            tray: true,
            on_close: CloseAction::default(),
            theme: Theme::default(),
            language: None,
            clock: Clock::default(),
            microphone_id: None,
            system_id: None,
            capture_system: true,
            title_pattern: String::new(),
            confirm_stop: false,
            pill_mode: PillMode::default(),
            pill_position: PillPosition::default(),
            opens_recording: true,
            shortcuts: false,
            record_shortcut: Some(default_shortcut('G')),
            pause_shortcut: Some(default_shortcut('P')),
            dictate_shortcut: Some(default_shortcut('D')),
            corrections: Vec::new(),
        }
    }
}

/// With three modifiers, because the desktops use many of the letters with two: in KDE, `Meta+Alt+P`
/// moves the focus. One that is taken is left out when the shortcuts are turned on.
fn default_shortcut(letter: char) -> String {
    format!("Meta+Ctrl+Alt+{letter}")
}

/// A missing or invalid file means the default settings.
pub fn load(path: &Path) -> Settings {
    json_file::read(path).unwrap_or_default()
}

pub fn save(path: &Path, settings: &Settings) -> io::Result<()> {
    json_file::write(path, settings)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_file_uses_flac() {
        let dir = tempfile::tempdir().unwrap();
        let settings = load(&dir.path().join("settings.json"));
        assert_eq!(settings.audio_format, AudioFormat::Flac);
    }

    #[test]
    fn invalid_file_uses_flac() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        std::fs::write(&path, "{oops").unwrap();
        assert_eq!(load(&path).audio_format, AudioFormat::Flac);
    }

    #[test]
    fn round_trips_wav() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("new").join("settings.json");
        let settings = Settings {
            audio_format: AudioFormat::Wav,
            transcription: TranscriptionMode::Automatic,
            tray: false,
            on_close: CloseAction::Ask,
            theme: Theme::Obsidian,
            language: Some(Language::En),
            clock: Clock::TwelveHour,
            microphone_id: Some("mic".to_owned()),
            system_id: Some("out".to_owned()),
            capture_system: false,
            title_pattern: "Daily {date}".to_owned(),
            confirm_stop: true,
            pill_mode: PillMode::Always,
            pill_position: PillPosition::Right,
            opens_recording: false,
            shortcuts: true,
            record_shortcut: Some("Ctrl+Alt+F9".to_owned()),
            pause_shortcut: Some("F8".to_owned()),
            dictate_shortcut: None,
            corrections: vec![Correction {
                from: "Grisca".to_owned(),
                to: "Griska".to_owned(),
            }],
        };

        save(&path, &settings).unwrap();

        assert_eq!(load(&path), settings);
        assert_eq!(path.parent().unwrap().read_dir().unwrap().count(), 1);
    }

    #[test]
    fn old_settings_have_no_corrections() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        std::fs::write(&path, r#"{"audioFormat":"wav"}"#).unwrap();

        assert!(load(&path).corrections.is_empty());
    }

    #[test]
    fn a_correction_without_a_side_keeps_the_other_settings() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        std::fs::write(
            &path,
            r#"{"audioFormat":"wav","corrections":[{"from":"Grisca"}]}"#,
        )
        .unwrap();

        let settings = load(&path);

        assert_eq!(settings.audio_format, AudioFormat::Wav);
        assert_eq!(settings.corrections[0].from, "Grisca");
        assert_eq!(settings.corrections[0].to, "");
    }

    #[test]
    fn old_settings_are_manual() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        std::fs::write(&path, r#"{"audioFormat":"wav"}"#).unwrap();

        let settings = load(&path);

        assert_eq!(settings.audio_format, AudioFormat::Wav);
        assert_eq!(settings.transcription, TranscriptionMode::Manual);
    }

    #[test]
    fn old_settings_capture_the_system_from_the_default_devices() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        std::fs::write(&path, r#"{"audioFormat":"wav"}"#).unwrap();

        let settings = load(&path);

        assert!(settings.capture_system);
        assert_eq!((settings.microphone_id, settings.system_id), (None, None));
    }

    #[test]
    fn old_settings_keep_the_title_and_stop_at_once() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        std::fs::write(&path, r#"{"audioFormat":"wav"}"#).unwrap();

        let settings = load(&path);

        assert_eq!(settings.title_pattern, "");
        assert!(!settings.confirm_stop);
    }

    #[test]
    fn old_settings_keep_the_tray() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        std::fs::write(&path, r#"{"audioFormat":"wav","transcription":"manual"}"#).unwrap();

        let settings = load(&path);

        assert!(settings.tray);
        assert_eq!(settings.pill_mode, PillMode::Busy);
        assert_eq!(settings.pill_position, PillPosition::BottomRight);
        assert!(settings.opens_recording);
        assert!(!settings.shortcuts);
        assert!(settings.pause_shortcut.is_some());
        assert!(settings.record_shortcut.is_some() && settings.dictate_shortcut.is_some());
        assert_eq!(settings.on_close, CloseAction::Tray);
        assert_eq!(settings.theme, Theme::System);
        assert_eq!(settings.language, None);
        assert_eq!(settings.clock, Clock::System);
    }
}
