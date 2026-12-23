use std::{
    fmt, fs, io,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, PoisonError},
};

use chrono::{DateTime, Datelike, Local, NaiveDateTime, TimeZone, Timelike};
use serde::{Deserialize, Serialize};

use crate::i18n::{self, fill, format_time, tr};
use crate::{
    export::{copy_audio, copy_file},
    json_file,
    settings::AudioFormat,
    summary::Summary,
    transcription::transcript::Transcript,
};

const METADATA_FILE: &str = "metadata.json";
const TRANSCRIPT_FILE: &str = "transcript.json";
const SUMMARY_FILE: &str = "summary.json";
const WAVEFORMS_FILE: &str = "waveforms.json";
const METADATA_VERSION: u32 = 1;
/// Added to the folder of a recording being deleted. Ids cannot contain it, so the folder
/// leaves the list.
const DELETING_SUFFIX: &str = ".griska-deleting";
/// Added to the folder of a recording being imported. Keeps it out of the list in the same way.
const IMPORTING_SUFFIX: &str = ".griska-importing";
const MAX_TITLE_CHARS: usize = 120;
const ID_FORMAT: &str = "%Y-%m-%dT%H-%M-%S";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RecordingState {
    Recording,
    /// Final WAV files exist and will be replaced by FLAC.
    Converting,
    Ready,
    /// The audio could not be read. Its files are kept.
    Failed,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TranscriptionState {
    #[default]
    None,
    /// Requested. Resumes when the app opens, if it was interrupted.
    Pending,
    Done,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TrackKind {
    Microphone,
    System,
}

impl TrackKind {
    pub fn file_stem(self) -> &'static str {
        match self {
            Self::Microphone => "microphone",
            Self::System => "system",
        }
    }
}

/// Amplitudes of a track, kept because finding them means reading all its audio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TrackPeaks {
    pub kind: TrackKind,
    /// Length of the track. Another length means another audio. The same in WAV and in FLAC.
    pub frames: u64,
    /// From 0 to 1, not normalized.
    pub peaks: Vec<f32>,
}

/// What of a recording becomes a note in Obsidian. Each one has its own.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NoteKind {
    Transcript,
    Summary,
}

/// A note of a recording in Obsidian. See `obsidian.rs`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "lowercase")]
pub enum ObsidianNote {
    /// Not sent yet, because the vault could not be reached.
    Pending,
    Sent {
        vault: PathBuf,
        /// Relative to the vault.
        note: PathBuf,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Track {
    pub kind: TrackKind,
    /// File name inside the folder of the recording.
    pub file: String,
    pub device_name: String,
    /// Whether the user ever turned it off while recording. Missing in older recordings.
    #[serde(default)]
    pub was_muted: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Metadata {
    pub version: u32,
    pub id: String,
    pub title: String,
    /// RFC 3339, with the local offset.
    pub recorded_at: String,
    pub duration_seconds: f64,
    pub format: AudioFormat,
    pub state: RecordingState,
    /// Whether the app closed unexpectedly while recording.
    pub recovered: bool,
    pub tracks: Vec<Track>,
    /// Texts in pt-BR, ready to be shown.
    pub warnings: Vec<String>,
    /// Normalized amplitudes, from 0 to 1.
    pub waveform: Vec<f32>,
    /// Missing in recordings made before transcriptions existed.
    #[serde(default)]
    pub transcription: TranscriptionState,
    /// Times that the pending transcription started and the app did not close normally.
    #[serde(default)]
    pub transcription_attempts: u32,
    /// The note of the transcript. `None` when it was never sent.
    #[serde(default)]
    pub obsidian: Option<ObsidianNote>,
    /// The note of the summary. `None` when it was never sent.
    #[serde(default)]
    pub obsidian_summary: Option<ObsidianNote>,
}

impl Metadata {
    pub fn note(&self, kind: NoteKind) -> Option<&ObsidianNote> {
        match kind {
            NoteKind::Transcript => self.obsidian.as_ref(),
            NoteKind::Summary => self.obsidian_summary.as_ref(),
        }
    }

    pub fn note_mut(&mut self, kind: NoteKind) -> &mut Option<ObsidianNote> {
        match kind {
            NoteKind::Transcript => &mut self.obsidian,
            NoteKind::Summary => &mut self.obsidian_summary,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordingSummary {
    #[serde(flatten)]
    pub metadata: Metadata,
    pub size_bytes: u64,
}

#[derive(Debug)]
pub enum LibraryError {
    NotFound,
    /// The metadata cannot be understood.
    Damaged,
    EmptyTitle,
    Busy,
    /// Left the list, but some files are still on disk.
    DeletionPending,
    Io(io::Error),
}

impl fmt::Display for LibraryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound => f.write_str(tr().recording_not_found),
            Self::Damaged => f.write_str(tr().recording_corrupted),
            Self::EmptyTitle => f.write_str(tr().empty_title),
            Self::Busy => f.write_str(tr().recording_busy),
            Self::DeletionPending => f.write_str(tr().deletion_pending),
            Self::Io(error) => f.write_str(&fill(tr().recording_not_accessed, &[("error", error)])),
        }
    }
}

impl From<io::Error> for LibraryError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

/// Recordings on disk, one folder each. The folders are the only source of truth.
#[derive(Debug, Clone)]
pub struct Library {
    root: PathBuf,
    /// Serializes changes, since renaming and converting may happen together.
    write_lock: Arc<Mutex<()>>,
}

impl Library {
    pub fn new(root: PathBuf) -> Self {
        Self {
            root,
            write_lock: Arc::default(),
        }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The title comes from `title_pattern`, as in `title_for`.
    pub fn create(
        &self,
        now: DateTime<Local>,
        format: AudioFormat,
        title_pattern: &str,
    ) -> Result<Metadata, LibraryError> {
        fs::create_dir_all(&self.root)?;

        let base = now.format(ID_FORMAT).to_string();
        let mut id = base.clone();
        let mut attempt = 1;
        while let Err(error) = fs::create_dir(self.root.join(&id)) {
            if error.kind() != io::ErrorKind::AlreadyExists {
                return Err(error.into());
            }
            attempt += 1;
            id = format!("{base}-{attempt}");
        }

        let metadata = Metadata {
            state: RecordingState::Recording,
            format,
            title: title_for(title_pattern, now),
            ..blank_metadata(&id, now)
        };
        json_file::write(&self.root.join(&id).join(METADATA_FILE), &metadata)?;
        Ok(metadata)
    }

    /// Folder of an existing recording. Ids come from the interface, so anything that
    /// could point outside the library is refused.
    pub fn dir(&self, id: &str) -> Result<PathBuf, LibraryError> {
        let dir = self.root.join(id);
        if is_valid_id(id) && dir.is_dir() {
            Ok(dir)
        } else {
            Err(LibraryError::NotFound)
        }
    }

    pub fn load(&self, id: &str) -> Result<Metadata, LibraryError> {
        json_file::read(&self.dir(id)?.join(METADATA_FILE)).map_err(|error| match error.kind() {
            io::ErrorKind::NotFound => LibraryError::NotFound,
            io::ErrorKind::InvalidData | io::ErrorKind::UnexpectedEof => {
                eprintln!("Could not read the metadata of {id}: {error}");
                LibraryError::Damaged
            }
            _ => error.into(),
        })
    }

    pub fn update(
        &self,
        id: &str,
        change: impl FnOnce(&mut Metadata),
    ) -> Result<Metadata, LibraryError> {
        let _guard = self.lock();
        self.update_locked(id, change)
    }

    /// The caller must hold the lock.
    fn update_locked(
        &self,
        id: &str,
        change: impl FnOnce(&mut Metadata),
    ) -> Result<Metadata, LibraryError> {
        let mut metadata = self.load(id)?;
        change(&mut metadata);
        json_file::write(&self.dir(id)?.join(METADATA_FILE), &metadata)?;
        Ok(metadata)
    }

    /// Holds the lock throughout, so that a recording deleted meanwhile does not come back.
    pub fn save_transcript(&self, id: &str, transcript: &Transcript) -> Result<(), LibraryError> {
        let _guard = self.lock();
        json_file::write(&self.dir(id)?.join(TRANSCRIPT_FILE), transcript)?;
        self.update_locked(id, |metadata| {
            metadata.transcription = TranscriptionState::Done;
            metadata.transcription_attempts = 0;
        })?;
        Ok(())
    }

    /// A missing or damaged transcript leaves the recording ready to be transcribed again.
    pub fn load_transcript(&self, id: &str) -> Result<Transcript, LibraryError> {
        let _guard = self.lock();
        json_file::read(&self.dir(id)?.join(TRANSCRIPT_FILE)).map_err(|error| {
            let is_lost = matches!(
                error.kind(),
                io::ErrorKind::NotFound | io::ErrorKind::InvalidData | io::ErrorKind::UnexpectedEof
            );
            if is_lost {
                let result = self.update_locked(id, |metadata| {
                    if metadata.transcription == TranscriptionState::Done {
                        metadata.transcription = TranscriptionState::None;
                    }
                });
                if let Err(error) = result {
                    eprintln!("Could not update {id}: {error}");
                }
            }
            error.into()
        })
    }

    /// Holds the lock throughout, so that a recording deleted meanwhile does not come back.
    pub fn save_summary(&self, id: &str, summary: &Summary) -> Result<(), LibraryError> {
        let _guard = self.lock();
        self.load(id)?;
        json_file::write(&self.dir(id)?.join(SUMMARY_FILE), summary)?;
        Ok(())
    }

    /// `None` when there is none. A damaged one can only be made again.
    pub fn load_summary(&self, id: &str) -> Option<Summary> {
        let _guard = self.lock();
        let file = self.dir(id).ok()?.join(SUMMARY_FILE);
        match json_file::read(&file) {
            Ok(summary) => Some(summary),
            Err(error) => {
                if error.kind() != io::ErrorKind::NotFound {
                    eprintln!("Could not read {}: {error}", file.display());
                }
                None
            }
        }
    }

    /// Holds the lock throughout, so that a recording deleted meanwhile does not come back.
    pub fn save_waveforms(&self, id: &str, waveforms: &[TrackPeaks]) -> Result<(), LibraryError> {
        let _guard = self.lock();
        self.load(id)?;
        json_file::write(&self.dir(id)?.join(WAVEFORMS_FILE), &waveforms)?;
        Ok(())
    }

    /// Empty when there are none or they are damaged. They can be found again from the audio.
    pub fn load_waveforms(&self, id: &str) -> Vec<TrackPeaks> {
        let _guard = self.lock();
        let Ok(dir) = self.dir(id) else {
            return Vec::new();
        };
        let file = dir.join(WAVEFORMS_FILE);
        json_file::read(&file).unwrap_or_else(|error| {
            if error.kind() != io::ErrorKind::NotFound {
                eprintln!("Could not read {}: {error}", file.display());
            }
            Vec::new()
        })
    }

    /// Newest first. Folders that are not recordings are ignored.
    pub fn list(&self) -> Vec<RecordingSummary> {
        let Ok(entries) = fs::read_dir(&self.root) else {
            return Vec::new();
        };

        let mut recordings: Vec<_> = entries
            .filter_map(|entry| self.summarize(entry.ok()?.file_name().to_str()?))
            .collect();
        recordings.sort_by(|a, b| b.metadata.id.cmp(&a.metadata.id));
        recordings
    }

    /// Returns the title as it was saved.
    pub fn rename(&self, id: &str, title: &str) -> Result<String, LibraryError> {
        self.dir(id)?;
        let title = shorten_title(title);
        if title.is_empty() {
            return Err(LibraryError::EmptyTitle);
        }
        Ok(self.update(id, |metadata| metadata.title = title)?.title)
    }

    /// The folder is renamed first, so that an incomplete deletion can be finished by
    /// `finish_deletions`.
    pub fn delete(&self, id: &str) -> Result<(), LibraryError> {
        let _guard = self.lock();
        let summary = self.summarize(id).ok_or(LibraryError::NotFound)?;
        match summary.metadata.state {
            RecordingState::Recording | RecordingState::Converting => Err(LibraryError::Busy),
            RecordingState::Ready | RecordingState::Failed => self.remove_locked(id),
        }
    }

    /// The caller must hold the lock.
    fn remove_locked(&self, id: &str) -> Result<(), LibraryError> {
        let marked = self.root.join(format!("{id}{DELETING_SUFFIX}"));
        fs::rename(self.dir(id)?, &marked)?;
        fs::remove_dir_all(&marked).map_err(|error| {
            eprintln!("Could not delete {}: {error}", marked.display());
            LibraryError::DeletionPending
        })
    }

    /// Copies the JSON files of a recording, without a change happening in between.
    pub fn copy_data(&self, id: &str, target: &Path) -> Result<(), LibraryError> {
        let _guard = self.lock();
        let dir = self.dir(id)?;
        for file in [TRANSCRIPT_FILE, SUMMARY_FILE] {
            if dir.join(file).is_file() {
                copy_file(&dir.join(file), &target.join(file))?;
            }
        }
        copy_file(&dir.join(METADATA_FILE), &target.join(METADATA_FILE))?;
        Ok(())
    }

    /// Whether a recording of a backup is already here, even if it was renamed or transcribed.
    pub fn has(&self, recording: &RecordingSummary) -> bool {
        self.free_id(recording).is_none()
    }

    /// The id for a recording of a backup. `None` when it is already here. Another recording may
    /// have the same id, if it started at the same second in another computer.
    fn free_id(&self, recording: &RecordingSummary) -> Option<String> {
        let Metadata {
            id,
            recorded_at,
            duration_seconds,
            ..
        } = &recording.metadata;
        let mut candidate = id.clone();
        let mut attempt = 1;
        while self.root.join(&candidate).exists() {
            // Damaged metadata has nothing to compare. The id has to be enough.
            let is_same = is_damaged(&recording.metadata)
                || self.summarize(&candidate).is_some_and(|existing| {
                    existing.metadata.recorded_at == *recorded_at
                        && (existing.metadata.duration_seconds - duration_seconds).abs() < 0.01
                });
            if is_same {
                return None;
            }
            attempt += 1;
            candidate = format!("{id}-{attempt}");
        }
        Some(candidate)
    }

    /// Brings a recording of `backup`. `false` when it is already here.
    pub fn import(
        &self,
        backup: &Library,
        recording: &RecordingSummary,
    ) -> Result<bool, LibraryError> {
        if self.has(recording) {
            return Ok(false);
        }
        let metadata = &recording.metadata;
        let source = backup.dir(&metadata.id)?;
        // The backup may come from anywhere, and these names are used as paths.
        let is_valid = metadata.tracks.iter().all(|track| {
            Path::new(&track.file).file_name() == Some(track.file.as_ref())
                && (metadata.state == RecordingState::Failed || source.join(&track.file).is_file())
        });
        if !is_valid {
            return Err(LibraryError::Damaged);
        }

        fs::create_dir_all(&self.root)?;
        let partial = self.root.join(format!("{}{IMPORTING_SUFFIX}", metadata.id));
        fs::create_dir(&partial)?;
        let result = copy_audio(&source, &partial)
            .map_err(LibraryError::from)
            .and_then(|()| backup.copy_data(&metadata.id, &partial))
            .and_then(|()| self.adopt(&partial, recording));
        if !matches!(result, Ok(true)) {
            let _ = fs::remove_dir_all(&partial);
        }
        result
    }

    /// Puts a folder already copied in the list.
    fn adopt(&self, partial: &Path, recording: &RecordingSummary) -> Result<bool, LibraryError> {
        let _guard = self.lock();
        let Some(id) = self.free_id(recording) else {
            return Ok(false);
        };
        if !is_damaged(&recording.metadata) {
            let mut metadata = Metadata {
                id: id.clone(),
                ..recording.metadata.clone()
            };
            // It was requested in the other computer.
            if metadata.transcription == TranscriptionState::Pending {
                metadata.transcription = TranscriptionState::None;
            }
            metadata.transcription_attempts = 0;
            // The vault is in the other computer.
            metadata.obsidian = None;
            metadata.obsidian_summary = None;
            json_file::write(&partial.join(METADATA_FILE), &metadata)?;
        }
        fs::rename(partial, self.root.join(id))?;
        Ok(true)
    }

    /// Removes what `delete` could not, and what an interrupted `import` left. Only touches folders
    /// that they marked.
    pub fn finish_deletions(&self) {
        let _guard = self.lock();
        for entry in fs::read_dir(&self.root).into_iter().flatten().flatten() {
            let name = entry.file_name();
            let is_marked = name
                .to_str()
                .and_then(|name| {
                    name.strip_suffix(DELETING_SUFFIX)
                        .or_else(|| name.strip_suffix(IMPORTING_SUFFIX))
                })
                .is_some_and(is_valid_id);
            if is_marked && entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                if let Err(error) = fs::remove_dir_all(entry.path()) {
                    eprintln!("Could not delete {}: {error}", entry.path().display());
                }
            }
        }
    }

    /// Removes a recording that failed to start or that the user gave up, whatever its state.
    pub fn discard(&self, id: &str) -> Result<(), LibraryError> {
        let _guard = self.lock();
        self.remove_locked(id)
    }

    /// Removes what interrupted writes left behind. Takes the lock because a change in
    /// progress has a temporary file too, so it must not be called from inside `update`.
    pub fn remove_temporary_files(&self, id: &str) -> Result<(), LibraryError> {
        let _guard = self.lock();
        for entry in fs::read_dir(self.dir(id)?)? {
            let path = entry?.path();
            if path.extension().is_some_and(|extension| extension == "tmp") && path.is_file() {
                fs::remove_file(path)?;
            }
        }
        Ok(())
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, ()> {
        self.write_lock
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// `None` when there is no recording in the folder. Damaged metadata gives a failed
    /// recording, so that its audio stays visible to the user.
    fn summarize(&self, id: &str) -> Option<RecordingSummary> {
        let dir = self.dir(id).ok()?;
        let path = dir.join(METADATA_FILE);
        if !path.is_file() {
            return None;
        }

        let metadata = match json_file::read::<Metadata>(&path) {
            Ok(metadata) => Metadata {
                id: id.to_owned(),
                ..metadata
            },
            Err(_) => Metadata {
                warnings: vec![tr().recording_data_damaged.to_owned()],
                ..blank_metadata(id, date_from_id(id))
            },
        };
        Some(RecordingSummary {
            metadata,
            size_bytes: audio_size(&dir),
        })
    }
}

/// Whether `summarize` had to make it up. A recording that only lost its audio keeps its duration
/// or its tracks.
fn is_damaged(metadata: &Metadata) -> bool {
    metadata.state == RecordingState::Failed
        && metadata.tracks.is_empty()
        && metadata.duration_seconds == 0.0
}

fn blank_metadata(id: &str, date: DateTime<Local>) -> Metadata {
    Metadata {
        version: METADATA_VERSION,
        id: id.to_owned(),
        title: title_for("", date),
        recorded_at: date.to_rfc3339(),
        duration_seconds: 0.0,
        format: AudioFormat::default(),
        state: RecordingState::Failed,
        recovered: false,
        tracks: Vec::new(),
        warnings: Vec::new(),
        waveform: Vec::new(),
        transcription: TranscriptionState::None,
        transcription_attempts: 0,
        obsidian: None,
        obsidian_summary: None,
    }
}

/// Title of a recording that started at `date`. Takes `{date}` and `{time}`, and anything else stays
/// as it is. An empty pattern gives the default title.
pub fn title_for(pattern: &str, date: DateTime<Local>) -> String {
    let pattern = match pattern.trim() {
        "" => tr().default_title,
        pattern => pattern,
    };
    let title = fill(
        pattern,
        &[("date", &title_date(date)), ("time", &title_time(date))],
    );
    shorten_title(&title)
}

/// In the language of the moment. A title does not change with it afterwards.
pub fn title_date(date: DateTime<Local>) -> String {
    let texts = tr();
    fill(
        texts.date,
        &[
            ("day", &date.day()),
            ("month", &texts.months[date.month0() as usize]),
        ],
    )
}

/// In the clock of the moment, as for the date.
pub fn title_time(date: DateTime<Local>) -> String {
    format_time(i18n::clock(), date.hour(), date.minute())
}

fn shorten_title(title: &str) -> String {
    title.trim().chars().take(MAX_TITLE_CHARS).collect()
}

fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .bytes()
            .all(|byte| byte.is_ascii_digit() || byte == b'T' || byte == b'-')
}

/// The id starts with the local date and time of the recording.
fn date_from_id(id: &str) -> DateTime<Local> {
    id.get(..19)
        .and_then(|date| NaiveDateTime::parse_from_str(date, ID_FORMAT).ok())
        .and_then(|date| Local.from_local_datetime(&date).earliest())
        .unwrap_or_default()
}

/// Size of everything but the JSON files, which are not worth counting.
fn audio_size(dir: &Path) -> u64 {
    fs::read_dir(dir)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .filter(|entry| {
            entry
                .path()
                .extension()
                .is_none_or(|extension| extension != "json")
        })
        .filter_map(|entry| entry.metadata().ok())
        .map(|metadata| metadata.len())
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        summary::{Content, Provider},
        transcription::transcript::Line,
    };

    fn library() -> (tempfile::TempDir, Library) {
        let dir = tempfile::tempdir().unwrap();
        let library = Library::new(dir.path().join("recordings"));
        (dir, library)
    }

    fn at(day: u32, second: u32) -> DateTime<Local> {
        Local
            .with_ymd_and_hms(2026, 12, day, 14, 30, second)
            .unwrap()
    }

    fn create_ready(library: &Library, now: DateTime<Local>) -> String {
        let id = library.create(now, AudioFormat::Flac, "").unwrap().id;
        library
            .update(&id, |metadata| metadata.state = RecordingState::Ready)
            .unwrap();
        id
    }

    #[test]
    fn creates_folder_and_title() {
        let (_dir, library) = library();
        let metadata = library.create(at(16, 5), AudioFormat::Flac, "").unwrap();

        assert_eq!(metadata.id, "2026-12-16T14-30-05");
        assert_eq!(metadata.title, "Gravação 16 dez, 14:30");
        assert_eq!(metadata.state, RecordingState::Recording);
        assert_eq!(library.load(&metadata.id).unwrap(), metadata);
    }

    #[test]
    fn titles_follow_the_pattern() {
        let title = |pattern: &str| title_for(pattern, at(18, 5));

        assert_eq!(title("Reunião {date} {time}"), "Reunião 18 dez 14:30");
        assert_eq!(title("{time} {time}"), "14:30 14:30");
        assert_eq!(title("  Daily  "), "Daily");
        assert_eq!(title("{dat} {day}"), "{dat} {day}");
        for empty in ["", "   "] {
            assert_eq!(title(empty), "Gravação 18 dez, 14:30");
        }
        assert_eq!(title(&"ã".repeat(200)), "ã".repeat(120));
    }

    #[test]
    fn a_new_recording_uses_the_pattern() {
        let (_dir, library) = library();
        let id = library
            .create(at(16, 5), AudioFormat::Flac, "Daily {date}")
            .unwrap()
            .id;

        assert_eq!(library.load(&id).unwrap().title, "Daily 16 dez");
    }

    #[test]
    fn same_second_gets_a_suffix() {
        let (_dir, library) = library();
        library.create(at(16, 5), AudioFormat::Flac, "").unwrap();
        let second = library.create(at(16, 5), AudioFormat::Flac, "").unwrap();

        assert_eq!(second.id, "2026-12-16T14-30-05-2");
    }

    #[test]
    fn rejects_ids_outside_the_library() {
        let (dir, library) = library();
        create_ready(&library, at(16, 5));
        fs::create_dir(dir.path().join("x")).unwrap();

        for id in ["", "..", "../x", "a/b", "a\\b", "/etc", "C:x"] {
            assert!(matches!(library.dir(id), Err(LibraryError::NotFound)));
            assert!(matches!(
                library.rename(id, "New"),
                Err(LibraryError::NotFound)
            ));
            assert!(matches!(library.delete(id), Err(LibraryError::NotFound)));
        }
        assert!(dir.path().join("x").exists());
    }

    #[test]
    fn list_is_empty_without_a_folder() {
        let (_dir, library) = library();
        assert!(library.list().is_empty());
    }

    #[test]
    fn lists_newest_first_with_size() {
        let (_dir, library) = library();
        let older = create_ready(&library, at(15, 0));
        let newer = create_ready(&library, at(16, 0));
        fs::write(library.dir(&older).unwrap().join("system.wav"), [0; 1000]).unwrap();

        let list = library.list();

        assert_eq!(list[0].metadata.id, newer);
        assert_eq!(list[1].metadata.id, older);
        assert_eq!(list[1].size_bytes, 1000);
    }

    #[test]
    fn list_ignores_foreign_entries() {
        let (_dir, library) = library();
        let id = create_ready(&library, at(16, 5));
        fs::write(library.root().join("notes.txt"), "x").unwrap();
        fs::create_dir(library.root().join("my folder")).unwrap();
        fs::create_dir(library.root().join("2026-01-01T00-00-00")).unwrap();

        let list = library.list();

        assert_eq!(list.len(), 1);
        assert_eq!(list[0].metadata.id, id);
    }

    #[test]
    fn unreadable_metadata_is_listed_as_failed() {
        let (_dir, library) = library();
        let id = create_ready(&library, at(16, 5));
        let path = library.dir(&id).unwrap().join(METADATA_FILE);
        fs::write(&path, "{oops").unwrap();

        let list = library.list();

        assert_eq!(list[0].metadata.id, id);
        assert_eq!(list[0].metadata.state, RecordingState::Failed);
        assert_eq!(list[0].metadata.title, "Gravação 16 dez, 14:30");
        for content in ["{oops", "", "{}"] {
            fs::write(&path, content).unwrap();
            assert!(matches!(library.load(&id), Err(LibraryError::Damaged)));
            assert!(matches!(
                library.rename(&id, "New"),
                Err(LibraryError::Damaged)
            ));
            assert_eq!(fs::read_to_string(&path).unwrap(), content);
        }
        library.delete(&id).unwrap();
        assert!(library.list().is_empty());
    }

    #[test]
    fn rename_trims_and_rejects_blank() {
        let (_dir, library) = library();
        let id = create_ready(&library, at(16, 5));

        library.rename(&id, "  Daily 🎉 ").unwrap();
        assert!(matches!(
            library.rename(&id, "   "),
            Err(LibraryError::EmptyTitle)
        ));

        assert_eq!(library.load(&id).unwrap().title, "Daily 🎉");
    }

    #[test]
    fn rename_limits_length() {
        let (_dir, library) = library();
        let id = create_ready(&library, at(16, 5));

        library.rename(&id, &"ã".repeat(500)).unwrap();

        assert_eq!(library.load(&id).unwrap().title, "ã".repeat(120));
    }

    #[test]
    fn delete_refuses_busy_recordings() {
        let (_dir, library) = library();
        let id = create_ready(&library, at(16, 5));

        for state in [RecordingState::Recording, RecordingState::Converting] {
            library
                .update(&id, |metadata| metadata.state = state)
                .unwrap();
            assert!(matches!(library.delete(&id), Err(LibraryError::Busy)));
        }
        for state in [RecordingState::Ready, RecordingState::Failed] {
            let id = create_ready(&library, at(17, 0));
            library
                .update(&id, |metadata| metadata.state = state)
                .unwrap();
            let dir = library.dir(&id).unwrap();
            library.delete(&id).unwrap();
            assert!(!dir.exists());
        }
    }

    #[test]
    fn discard_removes_a_busy_recording() {
        let (_dir, library) = library();
        let id = library.create(at(16, 5), AudioFormat::Flac, "").unwrap().id;
        library.discard(&id).unwrap();
        assert!(library.list().is_empty());
    }

    fn transcript() -> Transcript {
        Transcript {
            version: 1,
            model: "model".to_owned(),
            lines: vec![Line {
                kind: TrackKind::System,
                start: 1.5,
                end: 2.0,
                text: "Olá.".to_owned(),
            }],
        }
    }

    #[test]
    fn old_metadata_has_no_transcription_nor_notes() {
        let (_dir, library) = library();
        let id = create_ready(&library, at(16, 5));
        let path = library.dir(&id).unwrap().join(METADATA_FILE);
        let mut old: serde_json::Value = json_file::read(&path).unwrap();
        for name in ["transcription", "obsidian", "obsidianSummary"] {
            assert!(
                old.as_object_mut().unwrap().remove(name).is_some(),
                "{name}"
            );
        }
        json_file::write(&path, &old).unwrap();

        let metadata = &library.list()[0].metadata;

        assert_eq!(metadata.state, RecordingState::Ready);
        assert_eq!(metadata.transcription, TranscriptionState::None);
        assert_eq!(metadata.obsidian_summary, None);
    }

    #[test]
    fn saving_a_transcript_marks_it_done() {
        let (_dir, library) = library();
        let id = create_ready(&library, at(16, 5));

        library.save_transcript(&id, &transcript()).unwrap();

        assert_eq!(library.load_transcript(&id).unwrap(), transcript());
        assert_eq!(
            library.load(&id).unwrap().transcription,
            TranscriptionState::Done
        );
    }

    #[test]
    fn transcript_does_not_revive_a_deleted_recording() {
        let (_dir, library) = library();
        let id = create_ready(&library, at(16, 5));
        library.delete(&id).unwrap();

        assert!(matches!(
            library.save_transcript(&id, &transcript()),
            Err(LibraryError::NotFound)
        ));
        assert!(!library.root().join(&id).exists());
    }

    #[test]
    fn transcript_is_not_counted_as_audio() {
        let (_dir, library) = library();
        let id = create_ready(&library, at(16, 5));
        fs::write(library.dir(&id).unwrap().join("system.wav"), [0; 1000]).unwrap();

        library.save_transcript(&id, &transcript()).unwrap();

        assert_eq!(library.list()[0].size_bytes, 1000);
    }

    #[test]
    fn damaged_transcript_can_be_redone() {
        let (_dir, library) = library();
        let id = create_ready(&library, at(16, 5));
        let path = library.dir(&id).unwrap().join(TRANSCRIPT_FILE);
        let breakages: [fn(&Path); 3] = [
            |path| fs::write(path, "{oops").unwrap(),
            |path| fs::write(path, "").unwrap(),
            |path| fs::remove_file(path).unwrap(),
        ];

        for damage in breakages {
            library.save_transcript(&id, &transcript()).unwrap();
            damage(&path);

            assert!(library.load_transcript(&id).is_err());
            let metadata = library.load(&id).unwrap();
            assert_eq!(metadata.transcription, TranscriptionState::None);
        }
    }

    fn summary() -> Summary {
        Summary {
            version: 1,
            provider: Provider::OpenAi,
            model: "test".into(),
            created_at: "2026-12-22T10:00:00-03:00".into(),
            content: Content {
                overview: "Texto.".into(),
                sections: vec![],
            },
        }
    }

    #[test]
    fn keeps_the_summary_next_to_the_transcript() {
        let (_dir, library) = library();
        let id = create_ready(&library, at(16, 5));
        assert_eq!(library.load_summary(&id), None);

        library.save_summary(&id, &summary()).unwrap();

        assert_eq!(library.load_summary(&id), Some(summary()));
    }

    #[test]
    fn a_damaged_summary_is_as_none() {
        let (_dir, library) = library();
        let id = create_ready(&library, at(16, 5));
        fs::write(library.dir(&id).unwrap().join("summary.json"), "{").unwrap();

        assert_eq!(library.load_summary(&id), None);
    }

    #[test]
    fn waveforms_do_not_bring_a_deleted_recording_back() {
        let (_dir, library) = library();
        let id = create_ready(&library, at(16, 5));
        library.delete(&id).unwrap();

        assert!(library.save_waveforms(&id, &[]).is_err());

        assert!(!library.root().join(&id).exists());
    }

    #[test]
    fn the_size_leaves_out_every_json_file() {
        let (_dir, library) = library();
        let id = create_ready(&library, at(16, 5));
        fs::write(library.dir(&id).unwrap().join("system.wav"), [0; 1000]).unwrap();
        library.save_summary(&id, &summary()).unwrap();
        let waveforms = [TrackPeaks {
            kind: TrackKind::System,
            frames: 1,
            peaks: vec![0.5],
        }];
        library.save_waveforms(&id, &waveforms).unwrap();

        assert_eq!(library.load_waveforms(&id), waveforms);
        assert_eq!(library.list()[0].size_bytes, 1000);
    }

    #[test]
    fn a_summary_does_not_bring_a_deleted_recording_back() {
        let (_dir, library) = library();
        let id = create_ready(&library, at(16, 5));
        library.delete(&id).unwrap();

        assert!(library.save_summary(&id, &summary()).is_err());

        assert!(!library.root().join(&id).exists());
    }
}
