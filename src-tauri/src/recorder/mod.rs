pub mod capture;
pub mod session;
pub mod track;

use std::{
    any::Any,
    io,
    panic::{catch_unwind, AssertUnwindSafe},
    path::Path,
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc::{self, Receiver, RecvTimeoutError, SyncSender},
        Arc, Mutex, PoisonError,
    },
    thread::JoinHandle,
    time::{Duration, Instant},
};

use chrono::Local;
use serde::Serialize;

use crate::i18n::tr;
use crate::{
    library::{Library, TrackKind},
    recovery,
    settings::AudioFormat,
};
use session::{
    limit_reached, Levels, Session, Source, SourceStatus, StopReason, MAX_DURATION,
    MIN_FREE_TO_START,
};

/// Blocks waiting to be written. At about 20 ms each, enough for a slow disk.
const QUEUE_BLOCKS: usize = 1_024;
const LEVELS_INTERVAL: Duration = Duration::from_millis(100);
const FLUSH_INTERVAL: Duration = Duration::from_secs(2);

pub enum SourceEvent {
    Audio {
        kind: TrackKind,
        /// Interleaved, as delivered by the device.
        samples: Vec<f32>,
        /// When the last frame arrived.
        at: Instant,
    },
    Lost {
        kind: TrackKind,
    },
}

/// What to record. `None` leaves the source out.
#[derive(Debug, Clone, Default)]
pub struct Request {
    pub microphone_id: Option<String>,
    pub system_id: Option<String>,
}

pub struct Opened {
    pub sources: Vec<Source>,
    /// Requested sources that could not be opened.
    pub failed: Vec<TrackKind>,
    /// Blocks of audio lost because the queue was full.
    pub dropped: Arc<AtomicU64>,
    /// Keeps the devices capturing until dropped.
    pub streams: Box<dyn Any>,
}

pub type OpenSources = dyn Fn(&Request, SyncSender<SourceEvent>) -> Opened + Send + Sync;
pub type FreeSpace = dyn Fn(&Path) -> io::Result<u64> + Send + Sync;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", tag = "status")]
pub enum RecorderState {
    Idle,
    #[serde(rename_all = "camelCase")]
    Recording {
        id: String,
        /// Unix time in milliseconds.
        started_at_ms: i64,
        sources: Vec<SourceStatus>,
    },
}

pub trait RecorderObserver: Send + Sync {
    fn state_changed(&self, state: &RecorderState);
    fn levels(&self, levels: &Levels);
    fn notice(&self, message: &str);
    fn finished(&self, id: &str);
}

pub struct Recorder {
    shared: Arc<Shared>,
    /// Held while starting and stopping, so that both are never concurrent.
    active: Mutex<Option<Active>>,
    /// Whether it is starting or stopping.
    is_changing: AtomicBool,
}

struct Shared {
    library: Library,
    observer: Arc<dyn RecorderObserver>,
    open: Box<OpenSources>,
    free_space: Box<FreeSpace>,
    state: Mutex<RecorderState>,
}

struct Active {
    stop: mpsc::Sender<()>,
    thread: JoinHandle<()>,
}

/// Marks a start or a stop, however it ends.
struct Changing<'a>(&'a AtomicBool);

impl<'a> Changing<'a> {
    fn new(flag: &'a AtomicBool) -> Self {
        flag.store(true, Ordering::SeqCst);
        Self(flag)
    }
}

impl Drop for Changing<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

impl Recorder {
    pub fn new(
        library: Library,
        observer: Arc<dyn RecorderObserver>,
        open: Box<OpenSources>,
        free_space: Box<FreeSpace>,
    ) -> Self {
        Self {
            shared: Arc::new(Shared {
                library,
                observer,
                open,
                free_space,
                state: Mutex::new(RecorderState::Idle),
            }),
            active: Mutex::new(None),
            is_changing: AtomicBool::new(false),
        }
    }

    pub fn state(&self) -> RecorderState {
        self.shared.state()
    }

    /// Whether recording, starting or stopping. Never waits.
    pub fn is_busy(&self) -> bool {
        self.is_changing.load(Ordering::SeqCst) || self.state() != RecorderState::Idle
    }

    /// Returns once audio is being recorded. The title comes from `title_pattern`, as in
    /// `library::title_for`. Errors are texts for the user.
    pub fn start(
        &self,
        request: Request,
        format: AudioFormat,
        title_pattern: &str,
    ) -> Result<(), String> {
        let mut active = self.lock_active();
        let _changing = Changing::new(&self.is_changing);
        if self.state() != RecorderState::Idle {
            return Err(tr().already_recording.to_owned());
        }

        let (stop, stopped) = mpsc::channel();
        let (ready, started) = mpsc::channel();
        let shared = self.shared.clone();
        let title_pattern = title_pattern.to_owned();
        // Audio streams cannot change threads on every system, so one thread owns them.
        let thread = std::thread::spawn(move || {
            let run = || shared.run(&request, format, &title_pattern, &ready, &stopped);
            if catch_unwind(AssertUnwindSafe(run)).is_err() {
                shared.clean_up_after_panic();
            }
        });

        started
            .recv()
            .unwrap_or_else(|_| Err(tr().recording_not_started.to_owned()))?;
        *active = Some(Active { stop, thread });
        Ok(())
    }

    /// Returns once the files are final. Does nothing when idle.
    pub fn stop(&self) {
        let mut active = self.lock_active();
        let _changing = Changing::new(&self.is_changing);
        if let Some(active) = active.take() {
            let _ = active.stop.send(());
            if active.thread.join().is_err() {
                eprintln!("The recording thread panicked while cleaning up");
            }
        }
    }

    fn lock_active(&self) -> std::sync::MutexGuard<'_, Option<Active>> {
        self.active.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Shared {
    fn state(&self) -> RecorderState {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn set_state(&self, state: RecorderState) {
        *self.state.lock().unwrap_or_else(PoisonError::into_inner) = state.clone();
        self.observer.state_changed(&state);
    }

    /// Free space where the recordings are, even before their folder exists.
    fn free_bytes(&self) -> Option<u64> {
        (self.free_space)(self.library.root()).ok()
    }

    /// The whole life of a recording.
    fn run(
        &self,
        request: &Request,
        format: AudioFormat,
        title_pattern: &str,
        ready: &mpsc::Sender<Result<(), String>>,
        stopped: &Receiver<()>,
    ) {
        let (sender, events) = mpsc::sync_channel(QUEUE_BLOCKS);
        let (id, mut session, opened) = match self.prepare(request, format, title_pattern, sender) {
            Ok(prepared) => prepared,
            Err(message) => {
                let _ = ready.send(Err(message));
                return;
            }
        };

        let start = Instant::now();
        let started_at_ms = Local::now().timestamp_millis();
        let publish = |session: &Session| {
            self.set_state(RecorderState::Recording {
                id: id.clone(),
                started_at_ms,
                sources: session.sources(),
            });
        };
        publish(&session);
        let _ = ready.send(Ok(()));
        for kind in &opened.failed {
            self.observer.notice(failed_source_message(*kind));
        }

        let dropped = &opened.dropped;
        let reason = self.record(&mut session, start, &events, stopped, dropped, &publish);

        let total = start.elapsed().min(MAX_DURATION);
        drop(opened.streams);
        for event in events.try_iter() {
            let _ = write_event(&mut session, event, start);
        }
        self.explain_dropped(&mut session, &opened.dropped);
        match opened.dropped.load(Ordering::Relaxed) {
            0 => {}
            count => eprintln!("{count} blocks of audio were dropped in {id}"),
        }
        if let Err(error) = session.finish(total, reason) {
            eprintln!("Could not finish {id}: {error}");
            // Only this one: others may be in the middle of a conversion.
            if let Err(error) = recovery::recover_one(&self.library, &id) {
                eprintln!("Could not recover {id}: {error}");
            }
        }

        if let Some(message) = reason.message() {
            self.observer.notice(message);
        }
        self.set_state(RecorderState::Idle);
        self.observer.finished(&id);
    }

    /// Ends the recording that `run` left behind. Its files are already closed.
    fn clean_up_after_panic(&self) {
        let RecorderState::Recording { id, .. } = self.state() else {
            return;
        };
        // Whatever caused the panic may happen again here, and the state must still change.
        let recover = || recovery::recover_one(&self.library, &id);
        match catch_unwind(AssertUnwindSafe(recover)) {
            Ok(Ok(_)) => {}
            Ok(Err(error)) => eprintln!("Could not recover {id}: {error}"),
            Err(_) => eprintln!("Could not recover {id}: panicked again"),
        }
        self.observer.notice(tr().stopped_internal_error);
        self.set_state(RecorderState::Idle);
        self.observer.finished(&id);
    }

    fn prepare(
        &self,
        request: &Request,
        format: AudioFormat,
        title_pattern: &str,
        events: SyncSender<SourceEvent>,
    ) -> Result<(String, Session, Opened), String> {
        if self
            .free_bytes()
            .is_some_and(|free| free < MIN_FREE_TO_START)
        {
            return Err(tr().low_disk_to_start.to_owned());
        }

        let opened = (self.open)(request, events);
        if opened.sources.is_empty() {
            return Err(tr().no_device_opened.to_owned());
        }

        let id = self
            .library
            .create(Local::now(), format, title_pattern)
            .map_err(|error| error.to_string())?
            .id;
        let session = self
            .library
            .update(&id, |metadata| {
                metadata.warnings = opened
                    .failed
                    .iter()
                    .map(|kind| failed_source_message(*kind).to_owned())
                    .collect();
            })
            .and_then(|_| Session::create(self.library.clone(), &id, &opened.sources));

        match session {
            Ok(session) => Ok((id, session, opened)),
            Err(error) => {
                let _ = self.library.discard(&id);
                Err(error.to_string())
            }
        }
    }

    fn explain_dropped(&self, session: &mut Session, dropped: &AtomicU64) {
        if dropped.load(Ordering::Relaxed) > 0 {
            if let Some(message) = session.drop_audio() {
                self.observer.notice(message);
            }
        }
    }

    fn record(
        &self,
        session: &mut Session,
        start: Instant,
        events: &Receiver<SourceEvent>,
        stopped: &Receiver<()>,
        dropped: &AtomicU64,
        publish: &dyn Fn(&Session),
    ) -> StopReason {
        let mut last_levels = start;
        let mut last_flush = start;
        // How far the queue was read. After a slow write it is behind the clock, and what is
        // still queued must not be replaced by silence.
        let mut read_until = start;

        loop {
            match events.recv_timeout(LEVELS_INTERVAL / 4) {
                Ok(SourceEvent::Lost { kind }) => {
                    if let Some(message) = session.lose(kind) {
                        publish(session);
                        if session.all_lost() {
                            return StopReason::AllSourcesLost;
                        }
                        self.observer.notice(message);
                    }
                }
                Ok(event) => {
                    if let SourceEvent::Audio { at, .. } = &event {
                        read_until = *at;
                    }
                    if let Err(error) = write_event(session, event, start) {
                        eprintln!("Could not write audio: {error}");
                        return StopReason::WriteFailed;
                    }
                }
                Err(RecvTimeoutError::Timeout) => read_until = Instant::now(),
                Err(RecvTimeoutError::Disconnected) => {
                    std::thread::sleep(LEVELS_INTERVAL / 4);
                    read_until = Instant::now();
                }
            }

            if stopped.try_recv() != Err(mpsc::TryRecvError::Empty) {
                return StopReason::User;
            }
            if last_levels.elapsed() >= LEVELS_INTERVAL {
                last_levels = Instant::now();
                self.observer.levels(&session.take_levels());
                self.explain_dropped(session, dropped);
            }
            if last_flush.elapsed() >= FLUSH_INTERVAL {
                last_flush = Instant::now();
                if let Some(reason) = limit_reached(start.elapsed(), self.free_bytes()) {
                    return reason;
                }
                if let Err(error) = session
                    .tick(read_until - start)
                    .and_then(|()| session.flush())
                {
                    eprintln!("Could not save audio: {error}");
                    return StopReason::WriteFailed;
                }
            }
        }
    }
}

fn write_event(session: &mut Session, event: SourceEvent, start: Instant) -> io::Result<()> {
    match event {
        // Audio from before the start belongs to nobody.
        SourceEvent::Audio { kind, samples, at } if at > start => {
            session.audio(kind, &samples, at - start)
        }
        _ => Ok(()),
    }
}

fn failed_source_message(kind: TrackKind) -> &'static str {
    match kind {
        TrackKind::Microphone => tr().microphone_not_recorded,
        TrackKind::System => tr().system_audio_not_recorded,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{library::RecordingState, wav::test_support::read};

    #[derive(Default)]
    struct Log {
        notices: Mutex<Vec<String>>,
        finished: Mutex<Vec<String>>,
        levels: Mutex<usize>,
        last_state: Mutex<Option<RecorderState>>,
    }

    impl RecorderObserver for Log {
        fn state_changed(&self, state: &RecorderState) {
            *self.last_state.lock().unwrap() = Some(state.clone());
        }
        fn levels(&self, _levels: &Levels) {
            *self.levels.lock().unwrap() += 1;
        }
        fn notice(&self, message: &str) {
            self.notices.lock().unwrap().push(message.to_owned());
        }
        fn finished(&self, id: &str) {
            self.finished.lock().unwrap().push(id.to_owned());
        }
    }

    struct Setup {
        _dir: tempfile::TempDir,
        library: Library,
        log: Arc<Log>,
        recorder: Recorder,
        events: Arc<Mutex<Option<SyncSender<SourceEvent>>>>,
        dropped: Arc<AtomicU64>,
    }

    fn setup(working: &'static [TrackKind], free: u64) -> Setup {
        let dir = tempfile::tempdir().unwrap();
        let library = Library::new(dir.path().join("recordings"));
        let log = Arc::new(Log::default());
        let events = Arc::new(Mutex::new(None));
        let sender = events.clone();
        let dropped = Arc::new(AtomicU64::new(0));
        let drops = dropped.clone();
        let open = move |_: &Request, events| {
            *sender.lock().unwrap() = Some(events);
            Opened {
                sources: working
                    .iter()
                    .map(|kind| Source {
                        kind: *kind,
                        device_name: "Device".to_owned(),
                        sample_rate: 48_000,
                        channels: 1,
                    })
                    .collect(),
                failed: [TrackKind::Microphone, TrackKind::System]
                    .into_iter()
                    .filter(|kind| !working.contains(kind))
                    .collect(),
                dropped: drops.clone(),
                streams: Box::new(()),
            }
        };
        Setup {
            recorder: Recorder::new(
                library.clone(),
                log.clone(),
                Box::new(open),
                Box::new(move |_| Ok(free)),
            ),
            _dir: dir,
            library,
            log,
            events,
            dropped,
        }
    }

    const BOTH: &[TrackKind] = &[TrackKind::Microphone, TrackKind::System];

    fn request() -> Request {
        Request {
            microphone_id: Some("mic".to_owned()),
            system_id: Some("out".to_owned()),
        }
    }

    fn wait_until(condition: impl Fn() -> bool) {
        let start = Instant::now();
        while !condition() {
            assert!(start.elapsed() < Duration::from_secs(5), "timed out");
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn records_until_stopped() {
        let setup = setup(BOTH, u64::MAX);
        setup
            .recorder
            .start(request(), AudioFormat::Wav, "")
            .unwrap();
        let RecorderState::Recording { id, sources, .. } = setup.recorder.state() else {
            panic!("not recording");
        };
        assert_eq!(sources.len(), 2);

        std::thread::sleep(Duration::from_millis(300));
        let events = setup.events.lock().unwrap().take().unwrap();
        events
            .send(SourceEvent::Audio {
                kind: TrackKind::Microphone,
                samples: vec![0.5; 4_800],
                at: Instant::now(),
            })
            .unwrap();
        setup.recorder.stop();

        assert_eq!(setup.recorder.state(), RecorderState::Idle);
        assert_eq!(
            *setup.log.finished.lock().unwrap(),
            std::slice::from_ref(&id)
        );
        assert!(*setup.log.levels.lock().unwrap() > 0);
        let metadata = setup.library.load(&id).unwrap();
        assert_eq!(metadata.state, RecordingState::Ready);
        assert!((0.3..2.0).contains(&metadata.duration_seconds));
        let audio = read(&setup.library.dir(&id).unwrap().join("microphone.wav"));
        assert!(audio.iter().filter(|sample| **sample != 0).count() >= 4_700);
    }

    #[test]
    fn a_slow_disk_does_not_lose_queued_audio() {
        let mut setup = setup(BOTH, u64::MAX);
        let calls = std::sync::atomic::AtomicUsize::new(0);
        Arc::get_mut(&mut setup.recorder.shared).unwrap().free_space = Box::new(move |_| {
            // The second call comes from the recording loop.
            if calls.fetch_add(1, std::sync::atomic::Ordering::Relaxed) == 1 {
                std::thread::sleep(Duration::from_millis(2_500));
            }
            Ok(u64::MAX)
        });
        setup
            .recorder
            .start(request(), AudioFormat::Wav, "")
            .unwrap();
        let events = setup.events.lock().unwrap().take().unwrap();
        for _ in 0..50 {
            std::thread::sleep(Duration::from_millis(100));
            events
                .send(SourceEvent::Audio {
                    kind: TrackKind::Microphone,
                    samples: vec![0.5; 4_800],
                    at: Instant::now(),
                })
                .unwrap();
        }
        setup.recorder.stop();

        let id = setup.library.list()[0].metadata.id.clone();
        let audio = read(&setup.library.dir(&id).unwrap().join("microphone.wav"));
        let heard = audio.iter().filter(|sample| **sample != 0).count();
        assert!(heard > 50 * 4_800 - 9_600, "{heard} of 240000");
    }

    #[test]
    fn a_panic_ends_the_recording_and_keeps_the_audio() {
        let mut setup = setup(BOTH, u64::MAX);
        let calls = std::sync::atomic::AtomicUsize::new(0);
        Arc::get_mut(&mut setup.recorder.shared).unwrap().free_space = Box::new(move |_| {
            // The second call comes from the recording loop.
            assert_ne!(calls.fetch_add(1, std::sync::atomic::Ordering::Relaxed), 1);
            Ok(u64::MAX)
        });
        setup
            .recorder
            .start(request(), AudioFormat::Wav, "")
            .unwrap();
        let id = setup.library.list()[0].metadata.id.clone();
        std::thread::sleep(Duration::from_millis(200));
        let events = setup.events.lock().unwrap().take().unwrap();
        events
            .send(SourceEvent::Audio {
                kind: TrackKind::Microphone,
                samples: vec![0.5; 4_800],
                at: Instant::now(),
            })
            .unwrap();

        // Nobody calls `stop`.
        wait_until(|| !setup.log.finished.lock().unwrap().is_empty());

        assert_eq!(setup.recorder.state(), RecorderState::Idle);
        assert_eq!(
            *setup.log.last_state.lock().unwrap(),
            Some(RecorderState::Idle)
        );
        assert_eq!(
            *setup.log.finished.lock().unwrap(),
            std::slice::from_ref(&id)
        );
        assert_eq!(
            *setup.log.notices.lock().unwrap(),
            ["A gravação parou por causa de um erro interno."]
        );
        let metadata = setup.library.load(&id).unwrap();
        assert_eq!(metadata.state, RecordingState::Ready);
        assert!(metadata.recovered);
        let audio = read(&setup.library.dir(&id).unwrap().join("microphone.wav"));
        assert!(audio.iter().filter(|sample| **sample != 0).count() >= 4_700);

        // The recorder is usable again.
        setup
            .recorder
            .start(request(), AudioFormat::Wav, "")
            .unwrap();
        setup.recorder.stop();
        assert_eq!(setup.library.list().len(), 2);
    }

    #[test]
    fn dropped_audio_is_explained_once() {
        let setup = setup(BOTH, u64::MAX);
        setup
            .recorder
            .start(request(), AudioFormat::Wav, "")
            .unwrap();
        setup.dropped.fetch_add(3, Ordering::Relaxed);
        wait_until(|| !setup.log.notices.lock().unwrap().is_empty());
        setup.dropped.fetch_add(2, Ordering::Relaxed);
        std::thread::sleep(Duration::from_millis(300));
        setup.recorder.stop();

        let notices = setup.log.notices.lock().unwrap();
        assert_eq!(notices.len(), 1);
        assert_eq!(setup.library.list()[0].metadata.warnings, *notices);
    }

    #[test]
    fn audio_dropped_right_before_stopping_is_explained() {
        let setup = setup(BOTH, u64::MAX);
        setup
            .recorder
            .start(request(), AudioFormat::Wav, "")
            .unwrap();
        setup.dropped.fetch_add(1, Ordering::Relaxed);
        setup.recorder.stop();

        let notices = setup.log.notices.lock().unwrap();
        assert_eq!(notices.len(), 1);
        assert_eq!(setup.library.list()[0].metadata.warnings, *notices);
    }

    #[test]
    fn asking_does_not_look_busy_to_others() {
        let setup = setup(&[TrackKind::Microphone], u64::MAX);
        std::thread::scope(|scope| {
            for _ in 0..4 {
                scope.spawn(|| {
                    for _ in 0..100_000 {
                        assert!(!setup.recorder.is_busy());
                    }
                });
            }
        });
    }

    #[test]
    fn is_busy_while_opening_devices() {
        let mut setup = setup(BOTH, u64::MAX);
        let (opening, entered) = mpsc::channel();
        let (release, released) = mpsc::channel::<()>();
        let sync = Mutex::new((opening, released));
        Arc::get_mut(&mut setup.recorder.shared).unwrap().open = Box::new(move |_, _| {
            let sync = sync.lock().unwrap();
            sync.0.send(()).unwrap();
            sync.1.recv().unwrap();
            Opened {
                sources: Vec::new(),
                failed: Vec::new(),
                dropped: Arc::default(),
                streams: Box::new(()),
            }
        });
        assert!(!setup.recorder.is_busy());
        std::thread::scope(|scope| {
            scope.spawn(|| setup.recorder.start(request(), AudioFormat::Wav, ""));
            entered.recv().unwrap();
            let is_busy = setup.recorder.is_busy();
            release.send(()).unwrap();
            assert!(is_busy);
        });
        assert!(!setup.recorder.is_busy());
    }

    #[test]
    fn second_start_fails() {
        let setup = setup(BOTH, u64::MAX);
        setup
            .recorder
            .start(request(), AudioFormat::Wav, "")
            .unwrap();
        assert_eq!(
            setup.recorder.start(request(), AudioFormat::Wav, ""),
            Err("Já existe uma gravação em andamento.".to_owned())
        );
        assert_eq!(setup.library.list().len(), 1);
        setup.recorder.stop();
        setup.recorder.stop();
    }

    #[test]
    fn refuses_to_start_below_one_gigabyte() {
        let setup = setup(BOTH, 1024 * 1024 * 1024 - 1);
        let error = setup
            .recorder
            .start(request(), AudioFormat::Wav, "")
            .unwrap_err();
        assert!(error.contains("1 GB"), "{error}");
        assert!(setup.library.list().is_empty());
    }

    #[test]
    fn failed_start_leaves_nothing() {
        let setup = setup(&[], u64::MAX);
        assert!(setup
            .recorder
            .start(request(), AudioFormat::Wav, "")
            .is_err());
        assert!(setup.library.list().is_empty());
        assert_eq!(setup.recorder.state(), RecorderState::Idle);
    }

    #[test]
    fn records_what_opens_and_explains_the_rest() {
        let setup = setup(&[TrackKind::Microphone], u64::MAX);
        setup
            .recorder
            .start(request(), AudioFormat::Wav, "")
            .unwrap();
        setup.recorder.stop();

        assert_eq!(setup.log.notices.lock().unwrap().len(), 1);
        let metadata = &setup.library.list()[0].metadata;
        assert_eq!(metadata.tracks.len(), 1);
        assert_eq!(metadata.warnings.len(), 1);
    }

    #[test]
    fn stops_when_every_source_is_lost() {
        let setup = setup(BOTH, u64::MAX);
        setup
            .recorder
            .start(request(), AudioFormat::Wav, "")
            .unwrap();
        let events = setup.events.lock().unwrap().take().unwrap();
        for kind in BOTH {
            events.send(SourceEvent::Lost { kind: *kind }).unwrap();
        }
        wait_until(|| setup.recorder.state() == RecorderState::Idle);
        assert_eq!(
            setup.library.list()[0].metadata.state,
            RecordingState::Ready
        );

        // The recorder is usable again without an explicit stop.
        setup
            .recorder
            .start(request(), AudioFormat::Wav, "")
            .unwrap();
        setup.recorder.stop();
        assert_eq!(setup.library.list().len(), 2);
    }
}
