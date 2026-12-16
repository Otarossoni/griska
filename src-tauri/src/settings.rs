use std::{io, path::Path};

use serde::{Deserialize, Serialize};

use crate::json_file;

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

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    /// Final format of the next recordings.
    pub audio_format: AudioFormat,
    pub transcription: TranscriptionMode,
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
        };

        save(&path, &settings).unwrap();

        assert_eq!(load(&path), settings);
        assert_eq!(path.parent().unwrap().read_dir().unwrap().count(), 1);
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
}
