//! One recording in progress, independent from real devices and from the real clock.

use std::{
    io,
    path::PathBuf,
    time::{Duration, Instant},
};

use serde::Serialize;

use super::{
    clock::Clock,
    track::{waveform, waveform_from_peaks, TrackWriter},
};
use crate::i18n::tr;
use crate::{
    commands::WAVEFORM_BARS as TRACK_BARS,
    library::{Library, LibraryError, RecordingState, Track, TrackKind, TrackPeaks},
    recovery::WAVEFORM_BARS,
    settings::AudioFormat,
    wav::BYTES_PER_SECOND,
};

pub const MIN_FREE_TO_START: u64 = 1024 * 1024 * 1024;
pub const MIN_FREE_TO_CONTINUE: u64 = 500 * 1024 * 1024;
/// Shorter recordings may end before a device sends anything.
pub const MIN_DURATION_TO_JUDGE_SILENCE: Duration = Duration::from_secs(1);
/// From here on, the waveform comes from the peaks found while recording, and not from the files.
/// These are read in an instant when they are shorter, and show more detail.
const MIN_DURATION_FOR_PEAKS: Duration = Duration::from_secs(60);
/// A longer WAV would go beyond the 4 GB its header can describe.
pub const MAX_DURATION: Duration = Duration::from_secs(12 * 60 * 60);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StopReason {
    User,
    /// The user does not want the recording.
    Discarded,
    LowDisk,
    MaxDuration,
    AllSourcesLost,
    WriteFailed,
}

impl StopReason {
    /// Text for the user. `None` when stopping was their choice.
    pub fn message(self) -> Option<&'static str> {
        match self {
            Self::User | Self::Discarded => None,
            Self::LowDisk => Some(tr().stopped_low_disk),
            Self::MaxDuration => Some(tr().stopped_max_duration),
            Self::AllSourcesLost => Some(tr().stopped_devices_lost),
            Self::WriteFailed => Some(tr().stopped_write_failed),
        }
    }
}

/// Text for the user about a track with nothing but zeros.
pub fn silence_message(kind: TrackKind, is_macos: bool) -> Option<&'static str> {
    match kind {
        TrackKind::Microphone => Some(tr().microphone_silent),
        // Zeros are normal when nothing plays. On macOS, they may also mean a missing permission.
        TrackKind::System => is_macos.then_some(tr().system_audio_silent),
    }
}

/// An audio source that was opened successfully.
#[derive(Debug, Clone)]
pub struct Source {
    pub kind: TrackKind,
    pub device_name: String,
    pub sample_rate: u32,
    pub channels: u16,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceStatus {
    pub kind: TrackKind,
    pub device_name: String,
    pub is_lost: bool,
    /// Turned off by the user. Its track goes on in silence.
    pub is_muted: bool,
}

/// Peaks since the previous report, from 0 to 1. `None` when the source is not recorded.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Levels {
    pub microphone: Option<f32>,
    pub system: Option<f32>,
}

pub fn limit_reached(elapsed: Duration, free_bytes: Option<u64>) -> Option<StopReason> {
    if elapsed >= MAX_DURATION {
        Some(StopReason::MaxDuration)
    } else if free_bytes.is_some_and(|free| free < MIN_FREE_TO_CONTINUE) {
        Some(StopReason::LowDisk)
    } else {
        None
    }
}

pub struct Session {
    library: Library,
    id: String,
    tracks: Vec<SessionTrack>,
    has_gaps: bool,
}

struct SessionTrack {
    status: SourceStatus,
    path: PathBuf,
    writer: TrackWriter,
    sample_rate: u32,
    channels: usize,
    /// Stands still while the source is turned off.
    heard: Clock,
    /// Whether it was ever turned off.
    was_muted: bool,
}

impl SessionTrack {
    /// Where the last part of a block of audio begins, up to this duration.
    fn last_from(&self, samples: &[f32], duration: Duration) -> usize {
        let frames = (duration.as_secs_f64() * f64::from(self.sample_rate)) as usize;
        samples
            .len()
            .saturating_sub(frames.saturating_mul(self.channels))
    }
}

impl Session {
    /// Creates the files of a recording that already exists in the library.
    pub fn create(library: Library, id: &str, sources: &[Source]) -> Result<Self, LibraryError> {
        let dir = library.dir(id)?;
        let mut tracks = Vec::new();
        let mut saved = Vec::new();

        for source in sources {
            let file = format!("{}.wav", source.kind.file_stem());
            let path = dir.join(&file);
            tracks.push(SessionTrack {
                status: SourceStatus {
                    kind: source.kind,
                    device_name: source.device_name.clone(),
                    is_lost: false,
                    is_muted: false,
                },
                writer: TrackWriter::create(&path, source.sample_rate, source.channels)?,
                path,
                sample_rate: source.sample_rate,
                channels: usize::from(source.channels),
                heard: Clock::new(Instant::now()),
                was_muted: false,
            });
            saved.push(Track {
                kind: source.kind,
                file,
                device_name: source.device_name.clone(),
                was_muted: false,
            });
        }

        // Saved up front, so that the audio can be recovered if the app is killed.
        library.update(id, |metadata| metadata.tracks = saved)?;
        Ok(Self {
            library,
            id: id.to_owned(),
            tracks,
            has_gaps: false,
        })
    }

    /// How fast the files grow, while not paused. A lost source keeps growing, with silence.
    pub fn bytes_per_second(&self) -> u64 {
        self.tracks.len() as u64 * BYTES_PER_SECOND
    }

    pub fn sources(&self) -> Vec<SourceStatus> {
        self.tracks
            .iter()
            .map(|track| track.status.clone())
            .collect()
    }

    pub fn audio(&mut self, kind: TrackKind, samples: &[f32], end: Duration) -> io::Result<()> {
        match self.track(kind) {
            Some(track) if !track.status.is_lost => track.writer.push(samples, end),
            _ => Ok(()),
        }
    }

    /// The end of a block of audio, up to this duration.
    pub fn last<'a>(
        &mut self,
        kind: TrackKind,
        samples: &'a [f32],
        duration: Duration,
    ) -> &'a [f32] {
        match self.track(kind) {
            Some(track) => &samples[track.last_from(samples, duration)..],
            None => samples,
        }
    }

    /// Turns a source off or on again. Does nothing if it is not recorded or was lost.
    pub fn set_muted(&mut self, kind: TrackKind, muted: bool, at: Instant) {
        let Some(track) = self.track(kind).filter(|track| !track.status.is_lost) else {
            return;
        };
        track.status.is_muted = muted;
        if !muted {
            track.heard.resume(at);
            return;
        }
        track.heard.pause(at);
        if std::mem::replace(&mut track.was_muted, true) {
            return;
        }
        // Only matters if the app is killed, so failing to save it is not worth stopping.
        let _ = self.library.update(&self.id, |metadata| {
            for track in &mut metadata.tracks {
                track.was_muted |= track.kind == kind;
            }
        });
    }

    /// Replaces with zeros what was heard while the source was turned off, even if it only arrives
    /// now. `at` is when the last frame was captured.
    pub fn silence_muted(&mut self, kind: TrackKind, samples: &mut [f32], at: Instant) {
        let Some(track) = self.track(kind).filter(|track| track.was_muted) else {
            return;
        };
        let end = if track.heard.includes(at) {
            // The block may have begun while it was off.
            track.last_from(samples, track.heard.stretch(at))
        } else {
            samples.len()
        };
        samples[..end].fill(0.0);
    }

    /// Returns the text for the user, or `None` if the source was already lost.
    pub fn lose(&mut self, kind: TrackKind) -> Option<&'static str> {
        let track = self.track(kind)?;
        if std::mem::replace(&mut track.status.is_lost, true) {
            return None;
        }
        let message = match kind {
            TrackKind::Microphone => tr().microphone_lost,
            TrackKind::System => tr().system_audio_lost,
        };
        // Only explains what the user will hear, so failing to save it is not worth stopping.
        let _ = self.library.update(&self.id, |metadata| {
            // Once is enough for a source that comes and goes.
            if !metadata.warnings.iter().any(|warning| warning == message) {
                metadata.warnings.push(message.to_owned());
            }
        });
        Some(message)
    }

    /// Records a lost source again. It stays turned off if it was. Returns the text for the user, or
    /// `None` if the source was not lost.
    pub fn restore(&mut self, source: &Source) -> io::Result<Option<&'static str>> {
        let Some(track) = self.track(source.kind).filter(|track| track.status.is_lost) else {
            return Ok(None);
        };
        track
            .writer
            .change_input(source.sample_rate, source.channels)?;
        track.sample_rate = source.sample_rate;
        track.channels = usize::from(source.channels);
        track.status.is_lost = false;
        Ok(Some(match source.kind {
            TrackKind::Microphone => tr().microphone_returned,
            TrackKind::System => tr().system_audio_returned,
        }))
    }

    /// Audio was dropped. Returns the text for the user, or `None` if already explained.
    pub fn drop_audio(&mut self) -> Option<&'static str> {
        if std::mem::replace(&mut self.has_gaps, true) {
            return None;
        }
        let message = tr().audio_dropped;
        // As in `lose`, not worth stopping for.
        let _ = self.library.update(&self.id, |metadata| {
            metadata.warnings.push(message.to_owned())
        });
        Some(message)
    }

    pub fn all_lost(&self) -> bool {
        self.tracks.iter().all(|track| track.status.is_lost)
    }

    pub fn tick(&mut self, now: Duration) -> io::Result<()> {
        self.tracks
            .iter_mut()
            .try_for_each(|track| track.writer.tick(now))
    }

    pub fn flush(&mut self) -> io::Result<()> {
        self.tracks
            .iter_mut()
            .try_for_each(|track| track.writer.flush())
    }

    pub fn take_levels(&mut self) -> Levels {
        let mut level = |kind| self.track(kind).map(|track| track.writer.take_level());
        Levels {
            microphone: level(TrackKind::Microphone),
            system: level(TrackKind::System),
        }
    }

    /// Closes the files and publishes the recording in the library.
    pub fn finish(self, total: Duration, reason: StopReason) -> Result<(), LibraryError> {
        let mut paths = Vec::new();
        let mut kinds = Vec::new();
        let mut peaks = Vec::new();
        let mut silent = Vec::new();
        for track in self.tracks {
            // The loss of a source was already explained, and the user knows of what they turned off.
            if total >= MIN_DURATION_TO_JUDGE_SILENCE
                && !track.status.is_lost
                && !track.was_muted
                && !track.writer.has_sound()
            {
                silent.extend(silence_message(
                    track.status.kind,
                    cfg!(target_os = "macos"),
                ));
            }
            peaks.push(track.writer.finish(total)?);
            kinds.push(track.status.kind);
            paths.push(track.path);
        }
        let has_peaks = total >= MIN_DURATION_FOR_PEAKS;
        let waveform = if has_peaks {
            waveform_from_peaks(&peaks, WAVEFORM_BARS)
        } else {
            waveform(&paths, WAVEFORM_BARS)?
        };

        self.library.update(&self.id, |metadata| {
            metadata.duration_seconds = total.as_secs_f64();
            metadata.waveform = waveform;
            metadata
                .warnings
                .extend(silent.into_iter().map(str::to_owned));
            metadata
                .warnings
                .extend(reason.message().map(str::to_owned));
            metadata.state = match metadata.format {
                AudioFormat::Flac => RecordingState::Converting,
                AudioFormat::Wav => RecordingState::Ready,
            };
        })?;

        if has_peaks {
            let tracks: Vec<_> = kinds
                .into_iter()
                .zip(&peaks)
                .map(|(kind, peaks)| TrackPeaks {
                    kind,
                    frames: peaks.frames(),
                    peaks: peaks
                        .bars(TRACK_BARS)
                        .into_iter()
                        .map(|peak| f32::from(peak) / 32_768.0)
                        .collect(),
                })
                .collect();
            // Only spares work when the recording is opened, so it must not fail because of this.
            if let Err(error) = self.library.save_waveforms(&self.id, &tracks) {
                eprintln!("Could not save the waveforms of {}: {error}", self.id);
            }
        }
        Ok(())
    }

    fn track(&mut self, kind: TrackKind) -> Option<&mut SessionTrack> {
        self.tracks
            .iter_mut()
            .find(|track| track.status.kind == kind)
    }
}

#[cfg(test)]
mod tests {
    use chrono::Local;

    use super::*;
    use crate::{player::TrackReader, wav::test_support::read};

    const SECOND: usize = 48_000;

    fn source(kind: TrackKind) -> Source {
        Source {
            kind,
            device_name: "Device".to_owned(),
            sample_rate: 48_000,
            channels: 1,
        }
    }

    fn session(
        format: AudioFormat,
        kinds: &[TrackKind],
    ) -> (tempfile::TempDir, Library, String, Session) {
        let dir = tempfile::tempdir().unwrap();
        let library = Library::new(dir.path().join("recordings"));
        let id = library.create(Local::now(), format, "").unwrap().id;
        let sources: Vec<_> = kinds.iter().copied().map(source).collect();
        let session = Session::create(library.clone(), &id, &sources).unwrap();
        (dir, library, id, session)
    }

    const BOTH: [TrackKind; 2] = [TrackKind::Microphone, TrackKind::System];

    #[test]
    fn records_two_tracks_of_equal_length() {
        let (_dir, library, id, mut session) = session(AudioFormat::Flac, &BOTH);
        for second in 1..=2 {
            let end = Duration::from_secs(second);
            session
                .audio(TrackKind::Microphone, &vec![0.5; SECOND], end)
                .unwrap();
            if second == 1 {
                session
                    .audio(TrackKind::System, &vec![0.25; SECOND], end)
                    .unwrap();
            }
        }
        assert_eq!(
            session.take_levels(),
            Levels {
                microphone: Some(0.5),
                system: Some(0.25)
            }
        );
        session
            .finish(Duration::from_secs(2), StopReason::User)
            .unwrap();

        let metadata = library.load(&id).unwrap();
        let folder = library.dir(&id).unwrap();
        assert_eq!(metadata.state, RecordingState::Converting);
        assert_eq!(metadata.duration_seconds, 2.0);
        assert_eq!(metadata.waveform, [1.0; 34]);
        assert!(metadata.warnings.is_empty());
        assert_eq!(metadata.tracks.len(), 2);
        for track in &metadata.tracks {
            assert_eq!(read(&folder.join(&track.file)).len(), 2 * SECOND);
        }
    }

    #[test]
    fn keeps_whole_frames_of_the_end_of_a_block() {
        let dir = tempfile::tempdir().unwrap();
        let library = Library::new(dir.path().join("recordings"));
        let id = library
            .create(Local::now(), AudioFormat::Wav, "")
            .unwrap()
            .id;
        let stereo = Source {
            sample_rate: 1_000,
            channels: 2,
            ..source(TrackKind::Microphone)
        };
        let mut session = Session::create(library, &id, &[stereo]).unwrap();
        let block = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
        let mut last = |micros| {
            let duration = Duration::from_micros(micros);
            session.last(TrackKind::Microphone, &block, duration).len()
        };
        assert_eq!([last(0), last(2_500), last(60_000)], [0, 4, 6]);
    }

    /// 61 seconds, with the system louder and only in the last ones.
    fn long_session() -> (tempfile::TempDir, Library, String, Session) {
        let (dir, library, id, mut session) = session(AudioFormat::Wav, &BOTH);
        for second in 1..=61 {
            let end = Duration::from_secs(second);
            let system = if second > 40 { 0.5 } else { 0.0 };
            session
                .audio(TrackKind::Microphone, &[0.25; SECOND], end)
                .unwrap();
            session
                .audio(TrackKind::System, &[system; SECOND], end)
                .unwrap();
        }
        (dir, library, id, session)
    }

    #[test]
    fn a_long_recording_keeps_the_peaks_of_its_tracks() {
        let (_dir, library, id, session) = long_session();
        let end = Duration::from_secs(61);
        session.finish(end, StopReason::User).unwrap();

        let waveform = library.load(&id).unwrap().waveform;
        assert_eq!(waveform.len(), 34);
        assert_eq!((waveform[0], waveform[33]), (0.5, 1.0));

        let folder = library.dir(&id).unwrap();
        let saved = library.load_waveforms(&id);
        assert_eq!(saved.len(), 2);
        for (track, kind) in saved.iter().zip(BOTH) {
            let path = folder.join(format!("{}.wav", kind.file_stem()));
            let mut reader = TrackReader::open(&path).unwrap();
            assert_eq!((track.kind, track.frames), (kind, reader.length()));
            // What opening the recording would find, but for the bars next to a change.
            let read = reader.peaks(TRACK_BARS).unwrap();
            assert_eq!(track.peaks.len(), read.len());
            let different = track.peaks.iter().zip(&read).filter(|(a, b)| a != b);
            assert!(different.count() <= 1);
        }
    }

    #[test]
    fn a_recording_does_not_need_its_peaks() {
        let (_dir, library, id, session) = long_session();
        // Makes saving them fail.
        std::fs::create_dir(library.dir(&id).unwrap().join("waveforms.json.tmp")).unwrap();
        let end = Duration::from_secs(61);
        session.finish(end, StopReason::User).unwrap();

        let metadata = library.load(&id).unwrap();
        assert_eq!(metadata.state, RecordingState::Ready);
        assert_eq!(metadata.waveform.len(), 34);
        assert!(library.load_waveforms(&id).is_empty());
    }

    #[test]
    fn lists_tracks_from_the_start() {
        let (_dir, library, id, _session) = session(AudioFormat::Wav, &BOTH);
        // Recovery depends on this if the app is killed.
        let files: Vec<_> = library
            .load(&id)
            .unwrap()
            .tracks
            .into_iter()
            .map(|track| track.file)
            .collect();
        assert_eq!(files, ["microphone.wav", "system.wav"]);
    }

    #[test]
    fn lost_source_becomes_silence() {
        let (_dir, library, id, mut session) = session(AudioFormat::Wav, &BOTH);
        let two = Duration::from_secs(2);
        for kind in BOTH {
            session.audio(kind, &vec![0.5; 2 * SECOND], two).unwrap();
        }

        assert!(session.lose(TrackKind::System).is_some());
        assert!(session.lose(TrackKind::System).is_none());
        assert!(!session.all_lost());
        assert!(session.sources()[1].is_lost);
        let five = Duration::from_secs(5);
        for kind in BOTH {
            // The system may keep sending audio from another device. It must be ignored.
            session.audio(kind, &vec![0.5; 3 * SECOND], five).unwrap();
        }
        session.finish(five, StopReason::User).unwrap();

        let metadata = library.load(&id).unwrap();
        let folder = library.dir(&id).unwrap();
        assert_eq!(metadata.state, RecordingState::Ready);
        assert_eq!(metadata.warnings.len(), 1);
        let microphone = read(&folder.join("microphone.wav"));
        let system = read(&folder.join("system.wav"));
        assert_eq!((microphone.len(), system.len()), (5 * SECOND, 5 * SECOND));
        assert!(microphone.iter().all(|sample| *sample != 0));
        assert!(system[2 * SECOND..].iter().all(|sample| *sample == 0));
    }

    #[test]
    fn a_source_that_returns_is_recorded_in_its_place() {
        let (_dir, library, id, mut session) = session(AudioFormat::Wav, &BOTH);
        let system = TrackKind::System;
        let seconds = Duration::from_secs;
        session.audio(system, &[0.5; SECOND], seconds(1)).unwrap();
        assert!(session.restore(&source(system)).unwrap().is_none());

        session.lose(system);
        session.tick(seconds(3)).unwrap();
        let stereo = Source {
            sample_rate: 24_000,
            channels: 2,
            ..source(system)
        };
        let message = session.restore(&stereo).unwrap();
        assert_eq!(message, Some(tr().system_audio_returned));
        assert!(!session.sources()[1].is_lost);
        for block in 1..=100 {
            let end = seconds(3) + Duration::from_millis(block * 20);
            session.audio(system, &[0.5; 960], end).unwrap();
        }
        // It explains itself only once in the recording.
        session.lose(system);
        session.finish(seconds(5), StopReason::User).unwrap();

        let metadata = library.load(&id).unwrap();
        let lost = metadata.warnings.iter();
        assert_eq!(lost.filter(|it| *it == tr().system_audio_lost).count(), 1);
        let samples = read(&library.dir(&id).unwrap().join("system.wav"));
        assert_eq!(samples.len(), 5 * SECOND);
        assert!(samples[..SECOND].iter().all(|sample| *sample != 0));
        // The resampler has a short ramp around the edge.
        let edge = SECOND / 10;
        let is_silent = |range: &[i16]| range.iter().all(|sample| *sample == 0);
        assert!(is_silent(&samples[SECOND..3 * SECOND - edge]));
        assert!(samples[3 * SECOND + edge..5 * SECOND - edge]
            .iter()
            .all(|sample| (16_000..17_000).contains(sample)));
    }

    #[test]
    fn a_source_turned_off_returns_turned_off() {
        let (_dir, _library, _id, mut session) = session(AudioFormat::Wav, &BOTH);
        let system = TrackKind::System;
        let now = Instant::now();
        session.set_muted(system, true, now);
        session.lose(system);
        session.restore(&source(system)).unwrap();
        assert!(session.sources()[1].is_muted);
        let mut samples = [0.5; 10];
        session.silence_muted(system, &mut samples, now + Duration::from_secs(1));
        assert_eq!(samples, [0.0; 10]);
    }

    #[test]
    fn knows_when_every_source_is_lost() {
        let (_dir, _library, _id, mut session) = session(AudioFormat::Wav, &BOTH);
        session.lose(TrackKind::System);
        session.lose(TrackKind::Microphone);
        assert!(session.all_lost());
    }

    #[test]
    fn stops_on_low_disk() {
        let now = Duration::from_secs(60);
        assert_eq!(limit_reached(now, Some(500 * 1024 * 1024)), None);
        assert_eq!(
            limit_reached(now, Some(500 * 1024 * 1024 - 1)),
            Some(StopReason::LowDisk)
        );
        assert_eq!(limit_reached(now, None), None);
    }

    #[test]
    fn stops_at_twelve_hours() {
        let limit = Duration::from_secs(43_200);
        assert_eq!(limit_reached(limit - Duration::from_millis(1), None), None);
        assert_eq!(limit_reached(limit, None), Some(StopReason::MaxDuration));
    }

    #[test]
    fn unplanned_stop_is_explained_in_the_recording() {
        let (_dir, library, id, mut session) = session(AudioFormat::Wav, &BOTH);
        let one = Duration::from_secs(1);
        for kind in BOTH {
            session.audio(kind, &vec![0.5; SECOND], one).unwrap();
        }
        session.finish(one, StopReason::LowDisk).unwrap();
        assert_eq!(
            library.load(&id).unwrap().warnings,
            ["A gravação parou porque o disco está quase cheio."]
        );
    }

    /// Records these samples for this long, and returns the warnings.
    fn warnings_after(
        kind: TrackKind,
        sample: f32,
        seconds: u64,
        prepare: impl FnOnce(&mut Session),
    ) -> Vec<String> {
        let (_dir, library, id, mut session) = session(AudioFormat::Wav, &[kind]);
        let end = Duration::from_secs(seconds);
        let samples = vec![sample; seconds as usize * SECOND];
        session.audio(kind, &samples, end).unwrap();
        prepare(&mut session);
        session.finish(end, StopReason::User).unwrap();
        library.load(&id).unwrap().warnings
    }

    #[test]
    fn digital_silence_of_the_microphone_is_explained() {
        let microphone = TrackKind::Microphone;
        assert_eq!(
            warnings_after(microphone, 0.0, 2, |_| {}),
            [tr().microphone_silent]
        );
        // Faint noise, as in a quiet room.
        assert!(warnings_after(microphone, 1e-7, 2, |_| {}).is_empty());
        // Too short to tell.
        assert!(warnings_after(microphone, 0.0, 0, |_| {}).is_empty());
        let lost = warnings_after(microphone, 0.0, 2, |session| {
            session.lose(microphone);
        });
        assert_eq!(lost, [tr().microphone_lost]);
    }

    #[test]
    fn digital_silence_of_the_computer_is_only_explained_on_macos() {
        let system = TrackKind::System;
        assert_eq!(silence_message(system, false), None);
        assert_eq!(
            silence_message(system, true),
            Some(tr().system_audio_silent)
        );
        let warnings = warnings_after(system, 0.0, 2, |_| {});
        assert_eq!(!warnings.is_empty(), cfg!(target_os = "macos"));
    }

    #[test]
    fn silences_what_was_heard_while_muted() {
        let microphone = TrackKind::Microphone;
        let (_dir, _library, _id, mut session) = session(AudioFormat::Wav, &[microphone]);
        let start = Instant::now();
        let at = |seconds: f64| start + Duration::from_secs_f64(seconds);
        session.set_muted(microphone, true, at(10.0));
        session.set_muted(microphone, false, at(20.0));
        let mut heard = |end: f64| {
            let mut samples = vec![0.5; SECOND];
            session.silence_muted(microphone, &mut samples, at(end));
            samples
        };

        // Still in the queue when it was turned off.
        assert!(heard(9.0).iter().all(|sample| *sample == 0.5));
        // Still in the queue when it was turned on.
        assert!(heard(15.0).iter().all(|sample| *sample == 0.0));
        let both = heard(20.25);
        assert!(both[..35_999].iter().all(|sample| *sample == 0.0));
        assert!(both[36_001..].iter().all(|sample| *sample == 0.5));
    }

    #[test]
    fn mutes_only_one_source() {
        let (_dir, _library, _id, mut session) = session(AudioFormat::Wav, &BOTH);
        let now = Instant::now();
        session.set_muted(TrackKind::Microphone, true, now);
        let mut samples = vec![0.5; SECOND];
        let later = now + Duration::from_secs(2);
        session.silence_muted(TrackKind::System, &mut samples, later);
        assert!(samples.iter().all(|sample| *sample == 0.5));
        let muted: Vec<_> = session.sources().iter().map(|it| it.is_muted).collect();
        assert_eq!(muted, [true, false]);
    }

    #[test]
    fn does_not_warn_of_a_microphone_turned_off() {
        let microphone = TrackKind::Microphone;
        let warnings = warnings_after(microphone, 0.0, 2, |session| {
            session.set_muted(microphone, true, Instant::now());
            session.set_muted(microphone, false, Instant::now());
        });
        assert!(warnings.is_empty());
    }

    #[test]
    fn saves_which_source_was_turned_off() {
        // Recovery depends on this if the app is killed.
        let (_dir, library, id, mut session) = session(AudioFormat::Wav, &BOTH);
        session.set_muted(TrackKind::Microphone, true, Instant::now());
        session.set_muted(TrackKind::Microphone, false, Instant::now());
        let tracks = library.load(&id).unwrap().tracks;
        let muted: Vec<_> = tracks.iter().map(|track| track.was_muted).collect();
        assert_eq!(muted, [true, false]);
    }

    #[test]
    fn ignores_a_lost_source() {
        let (_dir, _library, _id, mut session) = session(AudioFormat::Wav, &BOTH);
        session.lose(TrackKind::Microphone);
        session.set_muted(TrackKind::Microphone, true, Instant::now());
        assert!(!session.sources()[0].is_muted);
    }

    #[test]
    fn stop_without_audio_is_valid() {
        let (_dir, library, id, session) = session(AudioFormat::Wav, &BOTH);
        session.finish(Duration::ZERO, StopReason::User).unwrap();

        let metadata = library.load(&id).unwrap();
        assert_eq!(metadata.state, RecordingState::Ready);
        assert_eq!(metadata.duration_seconds, 0.0);
        assert_eq!(metadata.waveform, [0.0; 34]);
        let file = library.dir(&id).unwrap().join("system.wav");
        assert!(read(&file).is_empty());
    }
}
