use std::{
    collections::BTreeMap,
    io,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};

use crate::{
    i18n::{Clock, Language},
    json_file,
    summary::Provider,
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
    Manual,
    /// Starts as soon as the audio of a new recording is final.
    #[default]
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
    #[default]
    Always,
    /// While something is in progress and the window is out of sight.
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
    BottomRight,
    /// In the middle of the side, touching it.
    Left,
    #[default]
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
    /// Whether the system notifies when a recording starts and when it is saved, if nothing on the
    /// screen says so. One that stops by itself always notifies.
    pub notifies_recording: bool,
    /// Whether keys start, pause and stop a recording or a dictation from any program.
    pub shortcuts: bool,
    /// As in `Meta+Alt+R`. `None` for no keys. On Wayland, the desktop has the last word.
    pub record_shortcut: Option<String>,
    /// For the recording or the dictation in progress.
    pub pause_shortcut: Option<String>,
    pub dictate_shortcut: Option<String>,
    /// Where the transcripts and the summaries become notes. `None` when Obsidian is not connected.
    pub obsidian_vault: Option<PathBuf>,
    /// Inside the vault, and never the vault itself.
    pub obsidian_folder: String,
    /// Markdown file that the notes of the transcripts follow. `None` for the ones of the app.
    pub obsidian_template: Option<PathBuf>,
    /// Whether a transcript is sent as soon as it is ready.
    pub obsidian_auto: bool,
    /// As `obsidian_template`, for the summaries.
    pub obsidian_summary_template: Option<PathBuf>,
    /// Whether a summary is sent as soon as it is ready. Has nothing to do with the transcripts.
    pub obsidian_summary_auto: bool,
    /// Who writes the summaries. `None` when no one is connected. The key is not here, but in the
    /// vault of the system.
    pub summary_provider: Option<Provider>,
    /// Always chosen by the user, because models come and go.
    pub summary_model: Option<String>,
    /// The last one used with each provider that was left for another, to offer it again.
    pub summary_models: BTreeMap<Provider, String>,
    /// Whether a summary is made as soon as a transcript is ready. Each one costs money.
    pub summary_auto: bool,
    /// Whether the welcome of a new installation is over. A file from before it existed belongs to
    /// someone who already knows the app.
    #[serde(default = "already")]
    pub onboarded: bool,
}

fn already() -> bool {
    true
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
            confirm_stop: true,
            pill_mode: PillMode::default(),
            pill_position: PillPosition::default(),
            opens_recording: true,
            notifies_recording: true,
            shortcuts: true,
            record_shortcut: Some(default_shortcut('G')),
            pause_shortcut: Some(default_shortcut('P')),
            dictate_shortcut: Some(default_shortcut('D')),
            obsidian_vault: None,
            obsidian_folder: "Griska".to_owned(),
            obsidian_template: None,
            obsidian_auto: true,
            obsidian_summary_template: None,
            obsidian_summary_auto: false,
            summary_provider: None,
            summary_model: None,
            summary_models: BTreeMap::new(),
            summary_auto: false,
            onboarded: false,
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
            notifies_recording: false,
            shortcuts: true,
            record_shortcut: Some("Ctrl+Alt+F9".to_owned()),
            pause_shortcut: Some("F8".to_owned()),
            dictate_shortcut: None,
            obsidian_vault: Some("/notes".into()),
            obsidian_folder: "Work/Meetings".to_owned(),
            obsidian_template: Some("/notes/T/Meeting.md".into()),
            obsidian_auto: false,
            obsidian_summary_template: Some("/notes/T/Summary.md".into()),
            obsidian_summary_auto: true,
            summary_provider: Some(Provider::OpenAi),
            summary_model: Some("m-1".to_owned()),
            summary_models: BTreeMap::from([(Provider::OpenRouter, "a/m-2".to_owned())]),
            summary_auto: true,
            onboarded: true,
        };

        save(&path, &settings).unwrap();

        assert_eq!(load(&path), settings);
        assert_eq!(path.parent().unwrap().read_dir().unwrap().count(), 1);
    }

    #[test]
    fn what_is_not_in_the_file_follows_the_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        std::fs::write(&path, r#"{"audioFormat":"wav","confirmStop":false}"#).unwrap();

        let expected = Settings {
            audio_format: AudioFormat::Wav,
            confirm_stop: false,
            onboarded: true,
            ..Settings::default()
        };
        assert_eq!(load(&path), expected);
    }

    #[test]
    fn starts_with_everything_within_reach() {
        let keys = |letter: char| Some(format!("Meta+Ctrl+Alt+{letter}"));
        let expected = Settings {
            audio_format: AudioFormat::Flac,
            transcription: TranscriptionMode::Automatic,
            tray: true,
            on_close: CloseAction::Tray,
            theme: Theme::System,
            language: None,
            clock: Clock::System,
            microphone_id: None,
            system_id: None,
            capture_system: true,
            title_pattern: String::new(),
            confirm_stop: true,
            pill_mode: PillMode::Always,
            pill_position: PillPosition::Right,
            opens_recording: true,
            notifies_recording: true,
            shortcuts: true,
            record_shortcut: keys('G'),
            pause_shortcut: keys('P'),
            dictate_shortcut: keys('D'),
            obsidian_vault: None,
            obsidian_folder: "Griska".to_owned(),
            obsidian_template: None,
            obsidian_auto: true,
            obsidian_summary_template: None,
            obsidian_summary_auto: false,
            summary_provider: None,
            summary_model: None,
            summary_models: BTreeMap::new(),
            summary_auto: false,
            onboarded: false,
        };
        assert_eq!(Settings::default(), expected);
    }

    #[test]
    fn an_old_file_has_no_summaries() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        std::fs::write(&path, r#"{"obsidianAuto":false}"#).unwrap();

        let settings = load(&path);

        assert_eq!(settings.summary_provider, None);
        assert_eq!(settings.summary_model, None);
        assert!(settings.summary_models.is_empty());
        assert!(!settings.summary_auto);
    }

    #[test]
    fn who_sends_transcripts_does_not_start_to_send_summaries() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        std::fs::write(&path, r#"{"obsidianVault":"/v","obsidianAuto":true}"#).unwrap();

        let settings = load(&path);

        assert!(settings.obsidian_auto);
        assert!(!settings.obsidian_summary_auto);
        assert_eq!(settings.obsidian_summary_template, None);
    }
}
