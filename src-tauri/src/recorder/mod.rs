pub mod capture;
mod clock;
pub mod session;
pub mod track;

use std::{
    any::Any,
    io,
    panic::{catch_unwind, AssertUnwindSafe},
    path::Path,
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc::{self, Receiver, RecvTimeoutError, SyncSender, TryRecvError},
        Arc, Mutex, PoisonError,
    },
    thread::JoinHandle,
    time::{Duration, Instant},
};

use chrono::Local;
use clock::Clock;
use serde::Serialize;

use crate::i18n::tr;
use crate::{
    library::{Library, Metadata, TrackKind},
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
/// Sound reaches the app a little after it was heard. Resuming, or turning a source on again, waits
/// for this, so that the end of the pause is not recorded.
const DEVICE_DELAY: Duration = Duration::from_millis(50);
const FLUSH_INTERVAL: Duration = Duration::from_secs(2);

/// How long to record silence, without counting pauses, before giving up on lost devices. A headset
/// is often both sources, and may only have a bad cable. The text `devices_lost` says it too.
#[cfg(not(test))]
const LOST_PATIENCE: Duration = Duration::from_secs(60);
#[cfg(test)]
const LOST_PATIENCE: Duration = Duration::from_millis(300);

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
    /// A lost source is being captured again, maybe in another format.
    Returned(Source),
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
        title: String,
        /// Unix time in milliseconds.
        started_at_ms: i64,
        /// Time recorded until `since_ms` or, while paused, in total.
        recorded_ms: u64,
        /// Unix time in milliseconds. `None` while paused.
        since_ms: Option<i64>,
        sources: Vec<SourceStatus>,
        /// Final format. Until the end, the tracks are WAV.
        format: AudioFormat,
        /// How fast the files grow while recording.
        bytes_per_second: u64,
    },
}

pub trait RecorderObserver: Send + Sync {
    fn state_changed(&self, state: &RecorderState);
    fn levels(&self, levels: &Levels);
    fn notice(&self, message: &str);
    /// Once for each recording. Changes to it only reach `state_changed`.
    fn started(&self, title: &str);
    fn finished(&self, id: &str, ending: Ending);
}

/// Why a recording is over.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ending {
    Stopped,
    Discarded,
    /// It stopped by itself. The text for the user was already sent to `notice`.
    Interrupted(&'static str),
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
    commands: mpsc::Sender<Command>,
    thread: JoinHandle<()>,
}

/// What the user asks of a recording in progress.
enum Command {
    Pause(Instant),
    Resume(Instant),
    Rename(String),
    SetMuted(TrackKind, bool, Instant),
    Stop,
    /// Stops without keeping anything.
    Discard,
}

/// A recording in progress.
struct Live {
    id: String,
    title: String,
    started_at_ms: i64,
    clock: Clock,
    session: Session,
    format: AudioFormat,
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

    /// Whether starting or stopping. Never waits.
    pub fn is_changing(&self) -> bool {
        self.is_changing.load(Ordering::SeqCst)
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

        let (commands, received) = mpsc::channel();
        let (ready, started) = mpsc::channel();
        let shared = self.shared.clone();
        let title_pattern = title_pattern.to_owned();
        // Audio streams cannot change threads on every system, so one thread owns them.
        let thread = std::thread::spawn(move || {
            let run = || shared.run(&request, format, &title_pattern, &ready, &received);
            if catch_unwind(AssertUnwindSafe(run)).is_err() {
                shared.clean_up_after_panic();
            }
        });

        started
            .recv()
            .unwrap_or_else(|_| Err(tr().recording_not_started.to_owned()))?;
        *active = Some(Active { commands, thread });
        Ok(())
    }

    /// Returns once the files are final. Does nothing when idle.
    pub fn stop(&self) {
        self.end(Command::Stop);
    }

    /// Returns once nothing is left of the recording. Does nothing when idle.
    pub fn discard(&self) {
        self.end(Command::Discard);
    }

    /// The devices stay open, so that resuming is immediate and cannot fail. What they hear is
    /// thrown away.
    pub fn pause(&self) {
        self.send(Command::Pause(Instant::now()));
    }

    pub fn resume(&self) {
        self.send(Command::Resume(Instant::now()));
    }

    pub fn rename(&self, title: &str) {
        self.send(Command::Rename(title.to_owned()));
    }

    /// Turns a source off or on again. Its device stays open, as in a pause, and its track goes on in
    /// silence. Does nothing when idle.
    pub fn set_muted(&self, kind: TrackKind, muted: bool) {
        self.send(Command::SetMuted(kind, muted, Instant::now()));
    }

    /// Does nothing when idle.
    fn send(&self, command: Command) {
        if let Some(active) = self.lock_active().as_ref() {
            // It fails if the recording has just ended by itself.
            let _ = active.commands.send(command);
        }
    }

    fn end(&self, command: Command) {
        let mut active = self.lock_active();
        let _changing = Changing::new(&self.is_changing);
        if let Some(active) = active.take() {
            let _ = active.commands.send(command);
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
        commands: &Receiver<Command>,
    ) {
        let (sender, events) = mpsc::sync_channel(QUEUE_BLOCKS);
        let (mut live, opened) = match self.prepare(request, format, title_pattern, sender) {
            Ok(prepared) => prepared,
            Err(message) => {
                let _ = ready.send(Err(message));
                return;
            }
        };

        self.publish(&live);
        let _ = ready.send(Ok(()));
        self.observer.started(&live.title);
        for kind in &opened.failed {
            self.observer.notice(failed_source_message(*kind));
        }

        let dropped = &opened.dropped;
        let reason = self.record(&mut live, &events, commands, dropped);

        let total = live.clock.position(Instant::now()).min(MAX_DURATION);
        drop(opened.streams);
        if reason == StopReason::Discarded {
            self.discard(live);
            return;
        }
        for event in events.try_iter() {
            let _ = write_event(&mut live, event);
        }
        let Live {
            id, mut session, ..
        } = live;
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

        let ending = match reason.message() {
            Some(message) => {
                self.observer.notice(message);
                Ending::Interrupted(message)
            }
            None => Ending::Stopped,
        };
        self.set_state(RecorderState::Idle);
        self.observer.finished(&id, ending);
    }

    fn publish(&self, live: &Live) {
        let recorded = live.clock.position(Instant::now());
        self.set_state(RecorderState::Recording {
            id: live.id.clone(),
            title: live.title.clone(),
            started_at_ms: live.started_at_ms,
            recorded_ms: recorded.as_millis() as u64,
            since_ms: (!live.clock.is_paused()).then(|| Local::now().timestamp_millis()),
            sources: live.session.sources(),
            format: live.format,
            bytes_per_second: live.session.bytes_per_second(),
        });
    }

    fn discard(&self, live: Live) {
        let Live { id, session, .. } = live;
        // Windows does not delete open files.
        drop(session);
        if let Err(error) = self.library.discard(&id) {
            eprintln!("Could not discard {id}: {error}");
            self.observer.notice(&error.to_string());
            // If it is still there, the user must be able to see it and delete it.
            if self.library.dir(&id).is_ok() {
                if let Err(error) = recovery::recover_one(&self.library, &id) {
                    eprintln!("Could not recover {id}: {error}");
                }
            }
        }
        self.set_state(RecorderState::Idle);
        self.observer.finished(&id, Ending::Discarded);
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
        let message = tr().stopped_internal_error;
        self.observer.notice(message);
        self.set_state(RecorderState::Idle);
        self.observer.finished(&id, Ending::Interrupted(message));
    }

    fn prepare(
        &self,
        request: &Request,
        format: AudioFormat,
        title_pattern: &str,
        events: SyncSender<SourceEvent>,
    ) -> Result<(Live, Opened), String> {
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

        let Metadata { id, title, .. } = self
            .library
            .create(Local::now(), format, title_pattern)
            .map_err(|error| error.to_string())?;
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
            Ok(session) => {
                let live = Live {
                    id,
                    title,
                    started_at_ms: Local::now().timestamp_millis(),
                    clock: Clock::new(Instant::now()),
                    session,
                    format,
                };
                Ok((live, opened))
            }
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

    /// Does what the user asked since the last call. Returns a reason when it was to stop.
    fn obey(&self, live: &mut Live, commands: &Receiver<Command>) -> Option<StopReason> {
        loop {
            match commands.try_recv() {
                Ok(Command::Pause(at)) => live.clock.pause(at),
                Ok(Command::Resume(at)) => live.clock.resume(at + DEVICE_DELAY),
                Ok(Command::Rename(title)) => match self.library.rename(&live.id, &title) {
                    Ok(title) => live.title = title,
                    Err(error) => self.observer.notice(&error.to_string()),
                },
                Ok(Command::SetMuted(kind, muted, at)) => {
                    let at = if muted { at } else { at + DEVICE_DELAY };
                    live.session.set_muted(kind, muted, at);
                }
                Ok(Command::Discard) => return Some(StopReason::Discarded),
                Ok(Command::Stop) | Err(TryRecvError::Disconnected) => {
                    return Some(StopReason::User)
                }
                Err(TryRecvError::Empty) => return None,
            }
            self.publish(live);
        }
    }

    fn record(
        &self,
        live: &mut Live,
        events: &Receiver<SourceEvent>,
        commands: &Receiver<Command>,
        dropped: &AtomicU64,
    ) -> StopReason {
        let start = Instant::now();
        let mut last_levels = start;
        let mut last_flush = start;
        // How far the queue was read. After a slow write it is behind the clock, and what is
        // still queued must not be replaced by silence.
        let mut read_until = start;
        // Position in the recording when the last source was lost.
        let mut all_lost_at = None;

        loop {
            let event = events.recv_timeout(LEVELS_INTERVAL / 4);
            // Before writing, so that nothing heard after a pause is saved.
            let request = self.obey(live, commands);
            if request == Some(StopReason::Discarded) {
                return StopReason::Discarded;
            }
            match event {
                Ok(SourceEvent::Lost { kind }) => {
                    if let Some(message) = live.session.lose(kind) {
                        self.publish(live);
                        if live.session.all_lost() {
                            all_lost_at = Some(live.clock.position(Instant::now()));
                            self.observer.notice(tr().devices_lost);
                        } else {
                            self.observer.notice(message);
                        }
                    }
                }
                Ok(SourceEvent::Returned(source)) => match live.session.restore(&source) {
                    Ok(Some(message)) => {
                        all_lost_at = None;
                        self.publish(live);
                        self.observer.notice(message);
                    }
                    Ok(None) => {}
                    Err(error) => eprintln!("Could not record a device again: {error}"),
                },
                Ok(event) => {
                    if let SourceEvent::Audio { at, .. } = &event {
                        read_until = *at;
                    }
                    if let Err(error) = write_event(live, event) {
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

            if let Some(reason) = request {
                return reason;
            }
            if all_lost_at.is_some_and(|lost_at| {
                live.clock.position(Instant::now()) >= lost_at + LOST_PATIENCE
            }) {
                return StopReason::AllSourcesLost;
            }
            if last_levels.elapsed() >= LEVELS_INTERVAL {
                last_levels = Instant::now();
                if !live.clock.is_paused() {
                    self.observer.levels(&live.session.take_levels());
                }
                self.explain_dropped(&mut live.session, dropped);
            }
            if last_flush.elapsed() >= FLUSH_INTERVAL {
                last_flush = Instant::now();
                if let Some(reason) =
                    limit_reached(live.clock.position(last_flush), self.free_bytes())
                {
                    return reason;
                }
                if let Err(error) = live
                    .session
                    .tick(live.clock.position(read_until))
                    .and_then(|()| live.session.flush())
                {
                    eprintln!("Could not save audio: {error}");
                    return StopReason::WriteFailed;
                }
            }
        }
    }
}

fn write_event(live: &mut Live, event: SourceEvent) -> io::Result<()> {
    match event {
        // Audio from before the start or from a pause belongs to nobody.
        SourceEvent::Audio {
            kind,
            mut samples,
            at,
        } if live.clock.includes(at) => {
            live.session.silence_muted(kind, &mut samples, at);
            // The block may have begun during a pause.
            let samples = live.session.last(kind, &samples, live.clock.stretch(at));
            live.session.audio(kind, samples, live.clock.position(at))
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
        started: Mutex<Vec<String>>,
        finished: Mutex<Vec<String>>,
        endings: Mutex<Vec<Ending>>,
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
        fn started(&self, title: &str) {
            self.started.lock().unwrap().push(title.to_owned());
        }
        fn finished(&self, id: &str, ending: Ending) {
            self.endings.lock().unwrap().push(ending);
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
    fn says_the_format_and_how_fast_the_files_grow() {
        let setup = setup(BOTH, u64::MAX);
        setup
            .recorder
            .start(request(), AudioFormat::Flac, "")
            .unwrap();
        let RecorderState::Recording {
            format,
            bytes_per_second,
            ..
        } = setup.recorder.state()
        else {
            panic!("not recording");
        };
        assert_eq!(format, AudioFormat::Flac);
        // Two mono tracks of 16 bits at 48 kHz.
        assert_eq!(bytes_per_second, 2 * 96_000);
        setup.recorder.discard();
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

    fn say(events: &SyncSender<SourceEvent>, value: f32) {
        for kind in BOTH {
            events
                .send(SourceEvent::Audio {
                    kind: *kind,
                    samples: vec![value; 4_800],
                    at: Instant::now(),
                })
                .unwrap();
        }
    }

    fn pause_state(recorder: &Recorder) -> (u64, bool) {
        match recorder.state() {
            RecorderState::Recording {
                recorded_ms,
                since_ms,
                ..
            } => (recorded_ms, since_ms.is_none()),
            RecorderState::Idle => panic!("not recording"),
        }
    }

    #[test]
    fn a_pause_is_left_out_of_every_track() {
        let setup = setup(BOTH, u64::MAX);
        let recorder = &setup.recorder;
        recorder.start(request(), AudioFormat::Wav, "").unwrap();
        let events = setup.events.lock().unwrap().take().unwrap();
        std::thread::sleep(Duration::from_millis(200));
        say(&events, 0.5);

        recorder.pause();
        wait_until(|| pause_state(recorder).1);
        let (recorded, _) = pause_state(recorder);
        assert!((200..1_000).contains(&recorded), "{recorded}");
        // Longer than the interval that fills a silent source.
        std::thread::sleep(Duration::from_millis(2_500));
        say(&events, 0.25);
        std::thread::sleep(Duration::from_millis(100));

        recorder.resume();
        wait_until(|| !pause_state(recorder).1);
        std::thread::sleep(Duration::from_millis(100));
        // Blocks that began long before resuming.
        for kind in BOTH {
            events
                .send(SourceEvent::Audio {
                    kind: *kind,
                    samples: [vec![0.25; 48_000], vec![0.5; 48_000]].concat(),
                    at: Instant::now(),
                })
                .unwrap();
        }
        std::thread::sleep(Duration::from_millis(200));
        say(&events, 0.5);
        recorder.stop();

        let metadata = &setup.library.list()[0].metadata;
        let duration = metadata.duration_seconds;
        assert!((0.4..2.0).contains(&duration), "{duration}");
        let dir = setup.library.dir(&metadata.id).unwrap();
        for file in ["microphone.wav", "system.wav"] {
            let audio = read(&dir.join(file));
            assert!((audio.len() as f64 / 48_000.0 - duration).abs() < 0.001);
            let count = |value: i16| audio.iter().filter(|s| **s == value).count();
            assert!(count(16_384) >= 9_000, "{}", count(16_384));
            assert_eq!(count(8_192), 0);
        }
    }

    fn is_muted(recorder: &Recorder, kind: TrackKind) -> bool {
        match recorder.state() {
            RecorderState::Recording { sources, .. } => sources
                .iter()
                .any(|source| source.kind == kind && source.is_muted),
            RecorderState::Idle => panic!("not recording"),
        }
    }

    /// The samples of the microphone and of the computer.
    fn tracks(setup: &Setup) -> [Vec<i16>; 2] {
        let id = setup.library.list()[0].metadata.id.clone();
        let dir = setup.library.dir(&id).unwrap();
        ["microphone.wav", "system.wav"].map(|file| read(&dir.join(file)))
    }

    #[test]
    fn a_muted_source_goes_on_in_silence() {
        let setup = setup(BOTH, u64::MAX);
        let recorder = &setup.recorder;
        recorder.start(request(), AudioFormat::Wav, "").unwrap();
        let events = setup.events.lock().unwrap().take().unwrap();
        recorder.set_muted(TrackKind::Microphone, true);
        wait_until(|| is_muted(recorder, TrackKind::Microphone));
        assert!(!is_muted(recorder, TrackKind::System));
        std::thread::sleep(Duration::from_millis(200));
        say(&events, 0.5);
        recorder.stop();

        let [microphone, system] = tracks(&setup);
        assert!(microphone.iter().all(|sample| *sample == 0));
        assert!(system.iter().any(|sample| *sample != 0));
        assert_eq!(microphone.len(), system.len());
    }

    #[test]
    fn stays_muted_after_a_pause() {
        let setup = setup(BOTH, u64::MAX);
        let recorder = &setup.recorder;
        recorder.start(request(), AudioFormat::Wav, "").unwrap();
        let events = setup.events.lock().unwrap().take().unwrap();
        recorder.pause();
        recorder.set_muted(TrackKind::Microphone, true);
        recorder.resume();
        wait_until(|| is_muted(recorder, TrackKind::Microphone) && !pause_state(recorder).1);
        std::thread::sleep(Duration::from_millis(200));
        say(&events, 0.5);
        recorder.stop();

        let [microphone, system] = tracks(&setup);
        assert!(microphone.iter().all(|sample| *sample == 0));
        assert!(system.iter().any(|sample| *sample != 0));
    }

    #[test]
    fn can_stop_while_paused() {
        let setup = setup(BOTH, u64::MAX);
        setup
            .recorder
            .start(request(), AudioFormat::Wav, "")
            .unwrap();
        setup.recorder.pause();
        std::thread::sleep(Duration::from_millis(600));
        setup.recorder.stop();
        let metadata = &setup.library.list()[0].metadata;
        assert_eq!(metadata.state, RecordingState::Ready);
        assert!(metadata.duration_seconds < 0.5);
    }

    #[test]
    fn a_name_given_while_recording_is_kept() {
        let setup = setup(BOTH, u64::MAX);
        setup
            .recorder
            .start(request(), AudioFormat::Wav, "")
            .unwrap();
        setup.recorder.rename("  Sprint 48 ");
        wait_until(
            || matches!(setup.recorder.state(), RecorderState::Recording { title, .. } if title == "Sprint 48"),
        );
        // Right before stopping, as when leaving the field by clicking on the button.
        setup.recorder.rename("Sprint 49");
        setup.recorder.stop();
        assert_eq!(setup.library.list()[0].metadata.title, "Sprint 49");
    }

    #[test]
    fn discarding_leaves_nothing() {
        let setup = setup(BOTH, u64::MAX);
        let recorder = &setup.recorder;
        for is_paused in [false, true] {
            recorder.start(request(), AudioFormat::Flac, "").unwrap();
            say(setup.events.lock().unwrap().as_ref().unwrap(), 0.5);
            if is_paused {
                recorder.pause();
            }
            recorder.discard();
            assert_eq!(recorder.state(), RecorderState::Idle);
            let left = std::fs::read_dir(setup.library.root()).unwrap().count();
            assert_eq!(left, 0);
        }
        assert_eq!(setup.log.finished.lock().unwrap().len(), 2);
        assert_eq!(
            *setup.log.endings.lock().unwrap(),
            [Ending::Discarded, Ending::Discarded]
        );
        assert!(setup.log.notices.lock().unwrap().is_empty());
        // Nothing to act on.
        recorder.discard();
        recorder.pause();
        recorder.resume();
        recorder.rename("Nobody");
        assert_eq!(recorder.state(), RecorderState::Idle);
    }

    #[test]
    fn says_once_that_it_started_and_that_the_user_stopped_it() {
        let setup = setup(BOTH, u64::MAX);
        let recorder = &setup.recorder;
        recorder
            .start(request(), AudioFormat::Wav, "Daily")
            .unwrap();
        recorder.pause();
        recorder.resume();
        recorder.rename("Retro");
        recorder.stop();
        assert_eq!(*setup.log.started.lock().unwrap(), ["Daily"]);
        assert_eq!(*setup.log.endings.lock().unwrap(), [Ending::Stopped]);
    }

    #[test]
    fn a_full_disk_interrupts_the_recording() {
        let mut setup = setup(BOTH, u64::MAX);
        let calls = std::sync::atomic::AtomicUsize::new(0);
        Arc::get_mut(&mut setup.recorder.shared).unwrap().free_space = Box::new(move |_| {
            // The first call is the one before starting.
            Ok(match calls.fetch_add(1, Ordering::Relaxed) {
                0 => u64::MAX,
                _ => 0,
            })
        });
        setup
            .recorder
            .start(request(), AudioFormat::Wav, "")
            .unwrap();

        // Nobody calls `stop`.
        wait_until(|| !setup.log.finished.lock().unwrap().is_empty());

        assert_eq!(
            *setup.log.endings.lock().unwrap(),
            [Ending::Interrupted(tr().stopped_low_disk)]
        );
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
        assert_eq!(
            *setup.log.endings.lock().unwrap(),
            [Ending::Interrupted(tr().stopped_internal_error)]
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
    fn goes_on_when_a_device_returns_in_time() {
        let setup = setup(BOTH, u64::MAX);
        setup
            .recorder
            .start(request(), AudioFormat::Wav, "")
            .unwrap();
        let events = setup.events.lock().unwrap().take().unwrap();
        for kind in BOTH {
            events.send(SourceEvent::Lost { kind: *kind }).unwrap();
        }
        let microphone = Source {
            kind: TrackKind::Microphone,
            device_name: "Device".to_owned(),
            sample_rate: 44_100,
            channels: 2,
        };
        events.send(SourceEvent::Returned(microphone)).unwrap();
        std::thread::sleep(LOST_PATIENCE * 2);

        let RecorderState::Recording { sources, .. } = setup.recorder.state() else {
            panic!("it stopped");
        };
        let lost: Vec<_> = sources.iter().map(|source| source.is_lost).collect();
        assert_eq!(lost, [false, true]);
        assert_eq!(
            *setup.log.notices.lock().unwrap(),
            [
                tr().microphone_lost,
                tr().devices_lost,
                tr().microphone_returned
            ]
        );
        setup.recorder.stop();
    }

    #[test]
    fn a_pause_does_not_count_as_waiting_for_a_device() {
        let setup = setup(BOTH, u64::MAX);
        setup
            .recorder
            .start(request(), AudioFormat::Wav, "")
            .unwrap();
        setup.recorder.pause();
        let events = setup.events.lock().unwrap().take().unwrap();
        for kind in BOTH {
            events.send(SourceEvent::Lost { kind: *kind }).unwrap();
        }
        std::thread::sleep(LOST_PATIENCE * 2);
        assert_ne!(setup.recorder.state(), RecorderState::Idle);
        setup.recorder.resume();
        wait_until(|| setup.recorder.state() == RecorderState::Idle);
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
