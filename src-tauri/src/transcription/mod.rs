//! Turns recordings into text, one at a time, in the background.

pub mod chunks;
pub mod engine;
pub mod model;
pub mod transcript;

use std::{
    collections::VecDeque,
    io,
    panic::{catch_unwind, AssertUnwindSafe},
    sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError},
    time::Duration,
};

use serde::Serialize;

use crate::i18n::{fill, tr};
use crate::{
    convert::with_retries,
    library::{Library, LibraryError, RecordingState, TrackKind, TranscriptionState},
    player::TrackReader,
};
use chunks::Chunks;
use engine::Engine;
use model::ModelError;
use transcript::{merge, Transcript, Word};

const TRANSCRIPT_VERSION: u32 = 1;
/// How often to check whether the recording in progress ended.
const PAUSE_INTERVAL: Duration = Duration::from_millis(500);
/// Crashes after which a transcription no longer resumes by itself.
const MAX_ATTEMPTS: u32 = 2;
const CANCEL_TIMEOUT: Duration = Duration::from_secs(10);
/// How long to wait before trying to download the model again.
const RETRY_INTERVAL: Duration = if cfg!(test) {
    Duration::from_millis(50)
} else {
    Duration::from_secs(30)
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Phase {
    /// Paused because there is a recording in progress.
    Waiting,
    Downloading,
    Transcribing,
}

/// The recording being transcribed.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Active {
    pub id: String,
    pub phase: Phase,
    /// Of the download, from 0 to 1.
    pub progress: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum DownloadStatus {
    Downloading,
    /// There is a recording in progress, and it may be of a call that needs the network.
    Paused,
    /// It failed, and will be tried again.
    Offline,
}

/// The model being downloaded, with or without a recording waiting for it.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct ModelDownload {
    pub status: DownloadStatus,
    /// From 0 to 1.
    pub progress: f64,
}

pub trait TranscriptionObserver: Send + Sync {
    fn state_changed(&self, active: Option<&Active>);
    /// `None` when there is nothing being downloaded.
    fn model_changed(&self, download: Option<&ModelDownload>);
    fn library_changed(&self);
    /// The transcript is saved. Must not take long, because the next ones wait.
    fn transcribed(&self, id: &str);
    fn notice(&self, message: &str);
}

/// Downloads the model if needed. Receives the same as `Prepare`.
pub type Download =
    Box<dyn Fn(&dyn Fn(f64), &dyn Fn() -> bool) -> Result<(), ModelError> + Send + Sync>;

/// Downloads the model if needed and loads it. Receives where to report the progress of the
/// download and whether to keep going, which may block while there is a recording.
pub type Prepare = Box<
    dyn Fn(&dyn Fn(f64), &dyn Fn() -> bool) -> Result<Box<dyn Engine>, ModelError> + Send + Sync,
>;

pub struct Transcriber {
    shared: Arc<Shared>,
}

struct Shared {
    library: Library,
    observer: Arc<dyn TranscriptionObserver>,
    download: Download,
    prepare: Prepare,
    repair: Box<dyn Fn() + Send + Sync>,
    is_recording: Box<dyn Fn() -> bool + Send + Sync>,
    state: Mutex<State>,
    changed: Condvar,
}

#[derive(Default)]
struct State {
    queue: VecDeque<String>,
    active: Option<Active>,
    /// Whether the active one must stop.
    is_cancelled: bool,
    model_download: Option<ModelDownload>,
    /// Whether to download the model again.
    wants_download: bool,
}

enum Failure {
    Cancelled,
    /// The model failed, for the given reason.
    Engine(String),
    /// Text for the user.
    Failed(String),
}

impl From<ModelError> for Failure {
    fn from(error: ModelError) -> Self {
        match error {
            ModelError::Cancelled => Self::Cancelled,
            error => Self::Failed(error.to_string()),
        }
    }
}

impl From<io::Error> for Failure {
    fn from(error: io::Error) -> Self {
        Self::Failed(fill(tr().recording_not_transcribed, &[("error", &error)]))
    }
}

impl From<LibraryError> for Failure {
    fn from(error: LibraryError) -> Self {
        match error {
            LibraryError::NotFound => Self::Cancelled,
            error => Self::Failed(error.to_string()),
        }
    }
}

impl Transcriber {
    /// Starts to download the model right away, so that it is ready when needed.
    /// `repair` is called when the model fails, to discard damaged files.
    pub fn new(
        library: Library,
        observer: Arc<dyn TranscriptionObserver>,
        download: Download,
        prepare: Prepare,
        repair: Box<dyn Fn() + Send + Sync>,
        is_recording: Box<dyn Fn() -> bool + Send + Sync>,
    ) -> Self {
        let shared = Arc::new(Shared {
            library,
            observer,
            download,
            prepare,
            repair,
            is_recording,
            state: Mutex::default(),
            changed: Condvar::new(),
        });
        let worker = shared.clone();
        std::thread::spawn(move || worker.run());
        Self { shared }
    }

    /// Puts a recording in the queue. Does nothing if it is already there or already done.
    pub fn request(&self, id: &str) -> Result<(), String> {
        let shared = &self.shared;
        // Held throughout, so that the worker cannot finish before it is marked as pending.
        let mut state = shared.lock();
        let metadata = shared.library.load(id).map_err(|error| error.to_string())?;
        match metadata.state {
            RecordingState::Ready => {}
            RecordingState::Recording | RecordingState::Converting => {
                return Err(LibraryError::Busy.to_string())
            }
            RecordingState::Failed => return Err(tr().recording_audio_unreadable.to_owned()),
        }
        if metadata.transcription == TranscriptionState::Done || state.includes(id) {
            return Ok(());
        }
        shared
            .library
            .update(id, |metadata| {
                metadata.transcription = TranscriptionState::Pending;
            })
            .map_err(|error| error.to_string())?;
        state.queue.push_back(id.to_owned());
        drop(state);
        shared.changed.notify_all();
        shared.observer.library_changed();
        Ok(())
    }

    /// Continues a transcription that was pending when the app closed, unless it seems to be
    /// what makes the app crash.
    pub fn resume(&self, id: &str) {
        let shared = &self.shared;
        let attempts = shared
            .library
            .load(id)
            .map_or(0, |metadata| metadata.transcription_attempts);
        if attempts >= MAX_ATTEMPTS {
            shared.forget(id);
            shared.observer.library_changed();
            shared.observer.notice(tr().transcription_interrupted);
        } else if let Err(error) = self.request(id) {
            eprintln!("Could not resume {id}: {error}");
        }
    }

    /// Must be called when the app closes, so that it does not look like a crash.
    pub fn close(&self) {
        if let Some(Active { id, .. }) = self.active() {
            self.shared.count_attempts(&id, |_| 0);
        }
    }

    /// Whether it is waiting or being transcribed.
    pub fn is_queued(&self, id: &str) -> bool {
        self.shared.lock().includes(id)
    }

    /// Returns once the audio of the recording is no longer in use.
    pub fn cancel(&self, id: &str) {
        let shared = &self.shared;
        let mut state = shared.lock();
        state.queue.retain(|queued| queued != id);
        if state.is_active(id) {
            state.is_cancelled = true;
            shared.changed.notify_all();
            drop(
                shared
                    .changed
                    .wait_timeout_while(state, CANCEL_TIMEOUT, |state| state.is_active(id))
                    .unwrap_or_else(PoisonError::into_inner),
            );
        } else {
            drop(state);
        }
        shared.forget(id);
    }

    pub fn active(&self) -> Option<Active> {
        self.shared.lock().active.clone()
    }

    /// Downloads the model again after an error that ended the attempts. Does nothing during a
    /// download.
    pub fn retry_download(&self) {
        let mut state = self.shared.lock();
        if state.model_download.is_none() {
            state.wants_download = true;
            drop(state);
            self.shared.changed.notify_all();
        }
    }

    pub fn model_download(&self) -> Option<ModelDownload> {
        self.shared.lock().model_download
    }
}

impl State {
    fn is_active(&self, id: &str) -> bool {
        self.active.as_ref().is_some_and(|active| active.id == id)
    }

    fn includes(&self, id: &str) -> bool {
        self.is_active(id) || self.queue.iter().any(|queued| queued == id)
    }
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn run(&self) {
        // Kept between recordings, but not while idle: it takes almost 2 GB.
        let mut engine = None;
        let mut can_download = true;
        loop {
            if can_download {
                can_download = self.download_model();
            }
            let Some(id) = self.next(&mut engine) else {
                can_download = true;
                continue;
            };
            self.count_attempts(&id, |attempts| attempts + 1);
            let result = catch_unwind(AssertUnwindSafe(|| self.transcribe(&id, &mut engine)))
                .unwrap_or_else(|_| Err(Failure::Engine("unexpected failure".to_owned())));
            if result.is_ok() {
                self.observer.transcribed(&id);
            }
            if let Err(failure) = result {
                engine = None;
                if !can_download {
                    self.set_model_download(|_| None);
                }
                self.forget(&id);
                match failure {
                    Failure::Cancelled => {}
                    Failure::Engine(error) => {
                        eprintln!("Could not transcribe {id}: {error}");
                        (self.repair)();
                        self.observer.notice(tr().transcription_failed);
                    }
                    Failure::Failed(message) => {
                        eprintln!("Could not transcribe {id}: {message}");
                        self.observer.notice(&message);
                    }
                }
            }
            // Before leaving the active state, so that the interface never sees a finished
            // recording as waiting.
            self.observer.library_changed();
            self.lock().active = None;
            self.changed.notify_all();
            self.observer.state_changed(None);
        }
    }

    /// Downloads the model while there is nothing to transcribe. A transcription continues the
    /// download by itself. Returns whether it makes sense to try again later.
    fn download_model(&self) -> bool {
        let progress = |progress| self.download_advanced(progress);
        self.lock().wants_download = false;
        loop {
            match (self.download)(&progress, &|| self.may_download()) {
                Ok(()) => {
                    self.set_model_download(|_| None);
                    return true;
                }
                Err(ModelError::Cancelled) => return true,
                Err(ModelError::Offline) => {
                    self.set_download_status(DownloadStatus::Offline);
                    let (state, _) = self
                        .changed
                        .wait_timeout_while(self.lock(), RETRY_INTERVAL, |state| {
                            state.queue.is_empty()
                        })
                        .unwrap_or_else(PoisonError::into_inner);
                    if !state.queue.is_empty() {
                        return true;
                    }
                }
                Err(error) => {
                    self.set_model_download(|_| None);
                    self.observer.notice(&error.to_string());
                    return false;
                }
            }
        }
    }

    /// Blocks while there is a recording in progress. Returns false if there is something to
    /// transcribe.
    fn may_download(&self) -> bool {
        loop {
            if !self.lock().queue.is_empty() {
                return false;
            }
            if !(self.is_recording)() {
                return true;
            }
            self.set_download_status(DownloadStatus::Paused);
            let state = self.lock();
            if state.queue.is_empty() {
                drop(
                    self.changed
                        .wait_timeout(state, PAUSE_INTERVAL)
                        .unwrap_or_else(PoisonError::into_inner),
                );
            }
        }
    }

    fn download_advanced(&self, progress: f64) {
        self.set_model_download(|current| match current {
            // Trying again from the same point does not mean that the network is back.
            Some(download)
                if download.status == DownloadStatus::Offline && progress <= download.progress =>
            {
                current
            }
            _ => Some(ModelDownload {
                status: DownloadStatus::Downloading,
                progress,
            }),
        });
    }

    fn set_download_status(&self, status: DownloadStatus) {
        self.set_model_download(|current| {
            let progress = current.map_or(0.0, |download| download.progress);
            Some(ModelDownload { status, progress })
        });
    }

    /// Only tells the interface when something changed.
    fn set_model_download(&self, next: impl Fn(Option<ModelDownload>) -> Option<ModelDownload>) {
        let mut state = self.lock();
        let download = next(state.model_download);
        if download == state.model_download {
            return;
        }
        state.model_download = download;
        drop(state);
        self.observer.model_changed(download.as_ref());
    }

    /// Waits for a recording and makes it the active one. `None` means that the model must be
    /// downloaded first.
    fn next(&self, engine: &mut Option<Box<dyn Engine>>) -> Option<String> {
        let mut state = self.lock();
        let id = loop {
            if let Some(id) = state.queue.pop_front() {
                break id;
            }
            *engine = None;
            if state.wants_download {
                return None;
            }
            state = self
                .changed
                .wait(state)
                .unwrap_or_else(PoisonError::into_inner);
        };
        state.is_cancelled = false;
        state.active = Some(Active {
            id: id.clone(),
            phase: Phase::Waiting,
            progress: 0.0,
        });
        Some(id)
    }

    fn transcribe(&self, id: &str, engine: &mut Option<Box<dyn Engine>>) -> Result<(), Failure> {
        // Before opening the audio, which must not stay open during a download.
        self.engine(engine)?;

        let dir = self.library.dir(id)?;
        let (mut microphone, mut system) = (Vec::new(), Vec::new());
        for track in self.library.load(id)?.tracks {
            let mut reader = TrackReader::open(&dir.join(&track.file))?;
            let mut chunks = Chunks::new(|out: &mut [f32]| reader.read(out))?;
            let mut words = Vec::new();
            while let Some(chunk) = chunks.next()? {
                if chunk.is_silent {
                    self.pause(engine)?;
                    continue;
                }
                let found = self
                    .engine(engine)?
                    .words(&chunk.samples)
                    .map_err(|error| Failure::Engine(error.to_string()))?;
                words.extend(
                    found
                        .into_iter()
                        .filter(|word| chunk.has_sound(word.start, word.end))
                        .map(|word| Word {
                            start: word.start + chunk.start,
                            end: word.end + chunk.start,
                            text: word.text,
                        }),
                );
            }
            match track.kind {
                TrackKind::Microphone => microphone = words,
                TrackKind::System => system = words,
            }
        }
        if self.lock().is_cancelled {
            return Err(Failure::Cancelled);
        }
        let transcript = Transcript {
            version: TRANSCRIPT_VERSION,
            model: model::NAME.to_owned(),
            lines: merge(&microphone, &system),
        };
        with_retries(id, || self.library.save_transcript(id, &transcript))?;
        Ok(())
    }

    /// Waits for the end of a recording in progress, and frees the memory meanwhile.
    fn pause(&self, engine: &mut Option<Box<dyn Engine>>) -> Result<(), Failure> {
        if (self.is_recording)() {
            *engine = None;
        }
        if self.wait_turn() {
            Ok(())
        } else {
            Err(Failure::Cancelled)
        }
    }

    /// The model, ready to use.
    fn engine<'a>(
        &self,
        engine: &'a mut Option<Box<dyn Engine>>,
    ) -> Result<&'a mut Box<dyn Engine>, Failure> {
        self.pause(engine)?;
        let prepared = match engine.take() {
            Some(prepared) => prepared,
            None => {
                self.enter(Phase::Transcribing, 0.0);
                let progress = |progress| {
                    self.enter(Phase::Downloading, progress);
                    self.download_advanced(progress);
                };
                let prepared = (self.prepare)(&progress, &|| self.wait_turn())?;
                self.set_model_download(|_| None);
                prepared
            }
        };
        self.enter(Phase::Transcribing, 0.0);
        Ok(engine.insert(prepared))
    }

    /// Blocks while there is a recording in progress. Returns false if cancelled.
    fn wait_turn(&self) -> bool {
        loop {
            if self.lock().is_cancelled {
                return false;
            }
            if !(self.is_recording)() {
                return true;
            }
            self.enter(Phase::Waiting, 0.0);
            if self.lock().model_download.is_some() {
                self.set_download_status(DownloadStatus::Paused);
            }
            let state = self.lock();
            if !state.is_cancelled {
                drop(
                    self.changed
                        .wait_timeout(state, PAUSE_INTERVAL)
                        .unwrap_or_else(PoisonError::into_inner),
                );
            }
        }
    }

    /// Only tells the interface when something changed.
    fn enter(&self, phase: Phase, progress: f64) {
        let mut state = self.lock();
        let Some(active) = &mut state.active else {
            return;
        };
        if active.phase == phase && active.progress == progress {
            return;
        }
        active.phase = phase;
        active.progress = progress;
        let active = active.clone();
        drop(state);
        self.observer.state_changed(Some(&active));
    }

    fn count_attempts(&self, id: &str, next: impl Fn(u32) -> u32) {
        let result = self.library.update(id, |metadata| {
            metadata.transcription_attempts = next(metadata.transcription_attempts);
        });
        if let Err(error) = result {
            eprintln!("Could not update {id}: {error}");
        }
    }

    /// Back to not transcribed, unless it finished.
    fn forget(&self, id: &str) {
        let is_pending = self
            .library
            .load(id)
            .is_ok_and(|metadata| metadata.transcription == TranscriptionState::Pending);
        if is_pending {
            let result = self.library.update(id, |metadata| {
                if metadata.transcription == TranscriptionState::Pending {
                    metadata.transcription = TranscriptionState::None;
                    metadata.transcription_attempts = 0;
                }
            });
            if let Err(error) = result {
                eprintln!("Could not update {id}: {error}");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::{
        sync::atomic::{AtomicBool, AtomicUsize, Ordering},
        time::Instant,
    };

    use chrono::Local;

    use super::*;
    use crate::{
        library::Track,
        settings::AudioFormat,
        transcription::transcript::{Line, Word},
        wav::test_support::write,
    };

    #[derive(Default)]
    struct Log {
        phases: Mutex<Vec<Option<Phase>>>,
        notices: Mutex<Vec<String>>,
        downloads: Mutex<Vec<Option<ModelDownload>>>,
        transcribed: Mutex<Vec<String>>,
    }

    impl TranscriptionObserver for Log {
        fn state_changed(&self, active: Option<&Active>) {
            let phase = active.map(|active| active.phase);
            self.phases.lock().unwrap().push(phase);
        }

        fn model_changed(&self, download: Option<&ModelDownload>) {
            self.downloads.lock().unwrap().push(download.copied());
        }

        fn library_changed(&self) {}

        fn transcribed(&self, id: &str) {
            self.transcribed.lock().unwrap().push(id.to_owned());
        }

        fn notice(&self, message: &str) {
            self.notices.lock().unwrap().push(message.to_owned());
        }
    }

    /// What the fake model does with each piece of audio.
    type Behavior = Arc<dyn Fn() -> io::Result<&'static str> + Send + Sync>;

    struct FakeEngine(Behavior);

    impl Engine for FakeEngine {
        fn words(&mut self, _: &[f32]) -> io::Result<Vec<Word>> {
            let text = (self.0)()?.to_owned();
            Ok(vec![Word {
                start: 0.5,
                end: 0.9,
                text,
            }])
        }
    }

    struct Setup {
        _temp: tempfile::TempDir,
        library: Library,
        log: Arc<Log>,
        is_recording: Arc<AtomicBool>,
        /// How many times it was checked whether there is a recording.
        checks: Arc<AtomicUsize>,
        repairs: Arc<AtomicUsize>,
        transcriber: Transcriber,
    }

    fn setup(behavior: impl Fn() -> io::Result<&'static str> + Send + Sync + 'static) -> Setup {
        setup_with_download(|_, _| Ok(()), behavior)
    }

    fn setup_with_download(
        download: impl Fn(&dyn Fn(f64), &dyn Fn() -> bool) -> Result<(), ModelError>
            + Send
            + Sync
            + 'static,
        behavior: impl Fn() -> io::Result<&'static str> + Send + Sync + 'static,
    ) -> Setup {
        let temp = tempfile::tempdir().unwrap();
        let library = Library::new(temp.path().join("recordings"));
        let log = Arc::new(Log::default());
        let is_recording = Arc::new(AtomicBool::new(false));
        let behavior: Behavior = Arc::new(behavior);
        let flag = is_recording.clone();
        let (checks, repairs) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)));
        let (check_counter, repair_counter) = (checks.clone(), repairs.clone());
        Setup {
            transcriber: Transcriber::new(
                library.clone(),
                log.clone(),
                Box::new(download),
                Box::new(move |progress, _| {
                    progress(1.0);
                    Ok(Box::new(FakeEngine(behavior.clone())))
                }),
                Box::new(move || {
                    repair_counter.fetch_add(1, Ordering::SeqCst);
                }),
                Box::new(move || {
                    check_counter.fetch_add(1, Ordering::SeqCst);
                    flag.load(Ordering::SeqCst)
                }),
            ),
            _temp: temp,
            library,
            log,
            is_recording,
            checks,
            repairs,
        }
    }

    impl Setup {
        /// A recording with one second in each track.
        fn recording(&self, state: RecordingState, sample: i16) -> String {
            self.recording_of(1, state, sample)
        }

        fn recording_of(&self, seconds: usize, state: RecordingState, sample: i16) -> String {
            let id = self
                .library
                .create(Local::now(), AudioFormat::Wav, "")
                .unwrap()
                .id;
            let dir = self.library.dir(&id).unwrap();
            self.library
                .update(&id, |metadata| {
                    metadata.state = state;
                    for kind in [TrackKind::Microphone, TrackKind::System] {
                        let file = format!("{}.wav", kind.file_stem());
                        write(&dir.join(&file), &vec![sample; seconds * 48_000]);
                        metadata.tracks.push(Track {
                            kind,
                            file,
                            device_name: "Device".to_owned(),
                            was_muted: false,
                        });
                    }
                })
                .unwrap();
            id
        }

        fn ready(&self) -> String {
            self.recording(RecordingState::Ready, 8_000)
        }

        fn transcription(&self, id: &str) -> TranscriptionState {
            self.library.load(id).unwrap().transcription
        }

        fn lines(&self, id: &str) -> Vec<Line> {
            self.library.load_transcript(id).unwrap().lines
        }

        fn wait_idle(&self) {
            wait_until(|| {
                let state = self.transcriber.shared.lock();
                state.active.is_none() && state.queue.is_empty()
            });
        }

        fn notices(&self) -> Vec<String> {
            self.log.notices.lock().unwrap().clone()
        }

        fn downloads(&self) -> Vec<Option<(DownloadStatus, f64)>> {
            let downloads = self.log.downloads.lock().unwrap();
            downloads
                .iter()
                .map(|download| download.map(|download| (download.status, download.progress)))
                .collect()
        }
    }

    fn wait_until(condition: impl Fn() -> bool) {
        let start = Instant::now();
        while !condition() {
            assert!(start.elapsed() < Duration::from_secs(10), "timed out");
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn transcribes_both_tracks() {
        let setup = setup(|| Ok("Oi."));
        let id = setup.ready();

        setup.transcriber.request(&id).unwrap();
        setup.wait_idle();

        assert_eq!(setup.transcription(&id), TranscriptionState::Done);
        let kinds: Vec<_> = setup.lines(&id).iter().map(|line| line.kind).collect();
        assert_eq!(kinds, [TrackKind::Microphone, TrackKind::System]);
        assert!(setup.notices().is_empty());
        let phases = setup.log.phases.lock().unwrap();
        assert!(phases.contains(&Some(Phase::Downloading)));
        assert!(phases.contains(&Some(Phase::Transcribing)));
    }

    #[test]
    fn ignores_repeated_requests() {
        let calls = Arc::new(AtomicUsize::new(0));
        let counter = calls.clone();
        let setup = setup(move || {
            counter.fetch_add(1, Ordering::SeqCst);
            std::thread::sleep(Duration::from_millis(50));
            Ok("Oi.")
        });
        let id = setup.ready();

        setup.transcriber.request(&id).unwrap();
        setup.transcriber.request(&id).unwrap();
        setup.wait_idle();
        setup.transcriber.request(&id).unwrap();
        setup.wait_idle();

        assert_eq!(calls.load(Ordering::SeqCst), 2, "one for each track");
        assert_eq!(setup.transcription(&id), TranscriptionState::Done);
    }

    #[test]
    fn refuses_a_recording_being_converted() {
        let setup = setup(|| Ok("Oi."));
        let id = setup.recording(RecordingState::Converting, 8_000);

        assert_eq!(
            setup.transcriber.request(&id),
            Err("Aguarde a gravação terminar de ser salva.".to_owned())
        );
        assert_eq!(setup.transcription(&id), TranscriptionState::None);
    }

    #[test]
    fn failure_does_not_stop_the_queue() {
        let calls = AtomicUsize::new(0);
        let setup = setup(move || match calls.fetch_add(1, Ordering::SeqCst) {
            0 => Err(io::Error::other("failed")),
            1 => panic!("expected by the test"),
            _ => Ok("Oi."),
        });
        let ids = [setup.ready(), setup.ready(), setup.ready()];

        for id in &ids {
            setup.transcriber.request(id).unwrap();
        }
        setup.wait_idle();

        let states = ids.each_ref().map(|id| setup.transcription(id));
        use TranscriptionState::{Done, None};
        assert_eq!(states, [None, None, Done]);
        assert_eq!(setup.notices().len(), 2);
        assert_eq!(*setup.log.transcribed.lock().unwrap(), ids[2..]);
        assert_eq!(setup.repairs.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn pauses_while_recording() {
        let setup = setup(|| Ok("Oi."));
        let id = setup.ready();
        setup.is_recording.store(true, Ordering::SeqCst);

        setup.transcriber.request(&id).unwrap();
        std::thread::sleep(Duration::from_millis(200));

        let active = setup.transcriber.active().unwrap();
        assert_eq!((active.id, active.phase), (id.clone(), Phase::Waiting));
        assert_eq!(setup.transcription(&id), TranscriptionState::Pending);

        setup.is_recording.store(false, Ordering::SeqCst);
        setup.wait_idle();
        assert_eq!(setup.transcription(&id), TranscriptionState::Done);
    }

    #[test]
    fn cancel_allows_deletion() {
        let setup = setup(|| {
            std::thread::sleep(Duration::from_millis(200));
            Ok("Oi.")
        });
        let (first, queued) = (setup.ready(), setup.ready());
        setup.transcriber.request(&first).unwrap();
        setup.transcriber.request(&queued).unwrap();
        wait_until(|| {
            let active = setup.transcriber.active();
            active.is_some_and(|active| active.phase == Phase::Transcribing)
        });

        setup.transcriber.cancel(&queued);
        setup.transcriber.cancel(&first);

        assert!(setup.transcriber.active().is_none());
        assert_eq!(setup.transcription(&first), TranscriptionState::None);
        assert_eq!(setup.transcription(&queued), TranscriptionState::None);
        setup.library.delete(&first).unwrap();
        std::thread::sleep(Duration::from_millis(300));
        assert!(!setup.library.root().join(&first).exists());
        assert!(setup.notices().is_empty());
    }

    #[test]
    fn silent_recording_is_done_without_lines() {
        let setup = setup(|| panic!("there is nothing to transcribe"));
        let id = setup.recording(RecordingState::Ready, 0);

        setup.transcriber.request(&id).unwrap();
        setup.wait_idle();

        assert_eq!(setup.transcription(&id), TranscriptionState::Done);
        assert!(setup.lines(&id).is_empty());
    }

    #[test]
    fn words_invented_in_silence_are_left_out() {
        // The model always hears a word at 0.5 s.
        let setup = setup(|| Ok("I'm not sure."));
        let id = setup.recording_of(5, RecordingState::Ready, 0);
        let dir = setup.library.dir(&id).unwrap();
        let mut samples = vec![0; 5 * 48_000];
        samples[3 * 48_000..].fill(8_000);
        write(&dir.join("microphone.wav"), &samples);

        setup.transcriber.request(&id).unwrap();
        setup.wait_idle();

        assert_eq!(setup.transcription(&id), TranscriptionState::Done);
        assert!(setup.lines(&id).is_empty());
    }

    #[test]
    fn silence_can_be_interrupted() {
        let setup = setup(|| panic!("there is nothing to transcribe"));
        let id = setup.recording_of(90, RecordingState::Ready, 0);

        setup.transcriber.request(&id).unwrap();
        setup.wait_idle();

        assert!(setup.checks.load(Ordering::SeqCst) >= 8);
    }

    #[test]
    fn survives_a_temporary_metadata_error() {
        let setup = setup(|| {
            std::thread::sleep(Duration::from_millis(200));
            Ok("Oi.")
        });
        let id = setup.ready();
        setup.transcriber.request(&id).unwrap();
        wait_until(|| {
            let active = setup.transcriber.active();
            active.is_some_and(|active| active.phase == Phase::Transcribing)
        });

        let blocker = setup.library.dir(&id).unwrap().join("metadata.json.tmp");
        std::fs::create_dir(&blocker).unwrap();
        std::thread::sleep(Duration::from_millis(600));
        std::fs::remove_dir(&blocker).unwrap();
        setup.wait_idle();

        assert_eq!(setup.transcription(&id), TranscriptionState::Done);
        assert!(setup.notices().is_empty());
    }

    #[test]
    fn only_the_queue_tells_what_is_waiting() {
        let setup = setup(|| Ok("Oi."));
        let id = setup.ready();
        setup.is_recording.store(true, Ordering::SeqCst);
        setup
            .library
            .update(&id, |metadata| {
                metadata.transcription = TranscriptionState::Pending;
            })
            .unwrap();

        assert!(!setup.transcriber.is_queued(&id));
        setup.transcriber.request(&id).unwrap();
        assert!(setup.transcriber.is_queued(&id));
    }

    #[test]
    fn gives_up_after_repeated_crashes() {
        let setup = setup(|| Ok("Oi."));
        let interrupted = |attempts| {
            let id = setup.ready();
            setup
                .library
                .update(&id, |metadata| {
                    metadata.transcription = TranscriptionState::Pending;
                    metadata.transcription_attempts = attempts;
                })
                .unwrap();
            id
        };
        let (once, twice) = (interrupted(1), interrupted(2));

        setup.transcriber.resume(&once);
        setup.transcriber.resume(&twice);
        setup.wait_idle();

        assert_eq!(setup.transcription(&once), TranscriptionState::Done);
        assert_eq!(setup.transcription(&twice), TranscriptionState::None);
        assert_eq!(setup.notices().len(), 1);
        for id in [once, twice] {
            let metadata = setup.library.load(&id).unwrap();
            assert_eq!(metadata.transcription_attempts, 0);
        }
    }

    #[test]
    fn closing_the_app_is_not_a_crash() {
        let setup = setup(|| {
            std::thread::sleep(Duration::from_millis(300));
            Ok("Oi.")
        });
        let id = setup.ready();
        let attempts = || setup.library.load(&id).unwrap().transcription_attempts;
        setup.transcriber.request(&id).unwrap();
        wait_until(|| attempts() == 1);

        setup.transcriber.close();

        assert_eq!(attempts(), 0);
        assert_eq!(setup.transcription(&id), TranscriptionState::Pending);
        setup.wait_idle();
    }

    use DownloadStatus::{Downloading, Offline, Paused};

    #[test]
    fn downloads_the_model_without_being_asked() {
        let setup = setup_with_download(
            |progress, _| {
                progress(0.5);
                progress(1.0);
                Ok(())
            },
            || Ok("Oi."),
        );

        wait_until(|| setup.downloads().last() == Some(&None));

        let expected = [Some((Downloading, 0.5)), Some((Downloading, 1.0)), None];
        assert_eq!(setup.downloads(), expected);
        assert_eq!(setup.transcriber.model_download(), None);
        assert!(setup.notices().is_empty());
    }

    #[test]
    fn retries_the_download_without_notices() {
        let calls = AtomicUsize::new(0);
        let setup = setup_with_download(
            move |progress, _| {
                progress(0.5);
                if calls.fetch_add(1, Ordering::SeqCst) < 2 {
                    return Err(ModelError::Offline);
                }
                progress(1.0);
                Ok(())
            },
            || Ok("Oi."),
        );

        wait_until(|| setup.downloads().last() == Some(&None));

        // Trying again is not progress, so it does not blink.
        let expected = [
            Some((Downloading, 0.5)),
            Some((Offline, 0.5)),
            Some((Downloading, 1.0)),
            None,
        ];
        assert_eq!(setup.downloads(), expected);
        assert!(setup.notices().is_empty());
    }

    #[test]
    fn does_not_insist_without_space() {
        let calls = Arc::new(AtomicUsize::new(0));
        let counter = calls.clone();
        let setup = setup_with_download(
            move |_, _| {
                counter.fetch_add(1, Ordering::SeqCst);
                Err(ModelError::NoSpace)
            },
            || Ok("Oi."),
        );

        // The transcription tries by itself, and goes on if there is space by then.
        let id = setup.ready();
        wait_until(|| setup.notices().len() == 1);
        setup.transcriber.request(&id).unwrap();
        setup.wait_idle();
        std::thread::sleep(RETRY_INTERVAL * 3);

        assert_eq!(setup.transcription(&id), TranscriptionState::Done);
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        assert_eq!(setup.notices().len(), 1);
        assert_eq!(setup.transcriber.model_download(), None);
    }

    #[test]
    fn retries_the_download_when_asked() {
        let calls = Arc::new(AtomicUsize::new(0));
        let counter = calls.clone();
        let setup = setup_with_download(
            move |progress, _| {
                if counter.fetch_add(1, Ordering::SeqCst) == 0 {
                    return Err(ModelError::NoSpace);
                }
                progress(1.0);
                Ok(())
            },
            || Ok("Oi."),
        );
        wait_until(|| setup.notices().len() == 1);

        setup.transcriber.retry_download();
        wait_until(|| setup.downloads() == [Some((Downloading, 1.0)), None]);

        assert_eq!(calls.load(Ordering::SeqCst), 2);
        assert_eq!(setup.notices().len(), 1);
    }

    #[test]
    fn retry_during_a_download_is_ignored() {
        let calls = Arc::new(AtomicUsize::new(0));
        let counter = calls.clone();
        let is_released = Arc::new(AtomicBool::new(false));
        let released = is_released.clone();
        let setup = setup_with_download(
            move |progress, _| {
                counter.fetch_add(1, Ordering::SeqCst);
                progress(0.5);
                wait_until(|| released.load(Ordering::SeqCst));
                Ok(())
            },
            || Ok("Oi."),
        );
        wait_until(|| setup.transcriber.model_download().is_some());

        setup.transcriber.retry_download();
        is_released.store(true, Ordering::SeqCst);
        wait_until(|| setup.downloads().last() == Some(&None));
        std::thread::sleep(RETRY_INTERVAL);

        assert_eq!(calls.load(Ordering::SeqCst), 1);
    }

    /// A download that only ends when interrupted.
    fn endless(progress: &dyn Fn(f64), keep_going: &dyn Fn() -> bool) -> Result<(), ModelError> {
        while keep_going() {
            progress(0.5);
            std::thread::sleep(Duration::from_millis(5));
        }
        Err(ModelError::Cancelled)
    }

    #[test]
    fn transcription_takes_over_the_download() {
        let setup = setup_with_download(endless, || Ok("Oi."));
        let id = setup.ready();
        wait_until(|| setup.transcriber.model_download().is_some());

        setup.transcriber.request(&id).unwrap();
        wait_until(|| setup.transcription(&id) == TranscriptionState::Done);

        assert!(setup.downloads().contains(&Some((Downloading, 1.0))));
        assert!(setup.notices().is_empty());
    }

    #[test]
    fn request_does_not_wait_for_the_next_try() {
        let setup = setup_with_download(|_, _| Err(ModelError::Offline), || Ok("Oi."));
        let id = setup.ready();
        wait_until(|| setup.downloads().last() == Some(&Some((Offline, 0.0))));

        setup.transcriber.request(&id).unwrap();

        wait_until(|| setup.transcription(&id) == TranscriptionState::Done);
    }

    #[test]
    fn download_pauses_while_recording() {
        let setup = setup_with_download(endless, || Ok("Oi."));
        let status = || setup.transcriber.model_download().map(|model| model.status);
        wait_until(|| status() == Some(Downloading));

        setup.is_recording.store(true, Ordering::SeqCst);
        wait_until(|| status() == Some(Paused));

        setup.is_recording.store(false, Ordering::SeqCst);
        wait_until(|| status() == Some(Downloading));
    }
}
