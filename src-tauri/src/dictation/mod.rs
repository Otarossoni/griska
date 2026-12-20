//! Turns speech into text while the user talks. The audio is never saved.

pub mod history;
pub mod phrases;

use std::{
    panic::{catch_unwind, AssertUnwindSafe},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, RecvTimeoutError, Sender},
        Arc, Mutex, MutexGuard, PoisonError,
    },
    thread::JoinHandle,
    time::{Duration, Instant},
};

use chrono::Local;
use serde::Serialize;

use crate::i18n::tr;
use crate::{
    corrections::{self, LoadCorrections},
    recorder::{OpenSources, Opened, Request, SourceEvent},
    transcription::{engine::Engine, transcript::plain_text},
};
use phrases::Phrases;

/// Blocks waiting to be heard, at about 20 ms each.
const QUEUE_BLOCKS: usize = 1_024;
const LISTEN_TIMEOUT: Duration = Duration::from_millis(25);
const LEVEL_INTERVAL: Duration = Duration::from_millis(100);

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    tag = "status"
)]
pub enum DictationState {
    Idle,
    Listening {
        /// Unix time in milliseconds.
        since_ms: i64,
        /// Time listening before the last pause.
        recorded_ms: i64,
    },
    Paused {
        recorded_ms: i64,
    },
    /// The last words are being transcribed.
    Finishing,
}

pub trait DictationObserver: Send + Sync {
    fn state_changed(&self, state: &DictationState);
    /// Peak since the previous report, from 0 to 1.
    fn level(&self, peak: f32);
    fn text(&self, phrase: &str);
    /// After the last text and before `Idle`. Only when the user finished and something was said.
    fn completed(&self);
    fn notice(&self, message: &str);
}

/// Errors are texts for the log.
pub type LoadEngine = dyn Fn() -> Result<Box<dyn Engine>, String> + Send + Sync;

pub struct Dictation {
    shared: Arc<Shared>,
    /// Reaches the dictation in progress. Held while one starts, so that a recording about to
    /// start waits to know whether there is a microphone to release.
    controls: Mutex<Option<Sender<Control>>>,
}

struct Shared {
    observer: Arc<dyn DictationObserver>,
    open: Box<OpenSources>,
    load: Box<LoadEngine>,
    is_recording: Box<dyn Fn() -> bool + Send + Sync>,
    corrections: Box<LoadCorrections>,
    state: Mutex<DictationState>,
    is_active: AtomicBool,
}

enum Control {
    Pause,
    Resume(Sender<Result<(), String>>),
    Finish,
    /// Answered once the microphone is released.
    Interrupt(Sender<()>),
}

/// Why a dictation ended.
#[derive(Clone, Copy, PartialEq)]
enum End {
    User,
    Recording,
    MicrophoneLost,
    /// What went wrong is in the result of the thread that writes.
    WriterStopped,
}

impl Dictation {
    pub fn new(
        observer: Arc<dyn DictationObserver>,
        open: Box<OpenSources>,
        load: Box<LoadEngine>,
        is_recording: Box<dyn Fn() -> bool + Send + Sync>,
        corrections: Box<LoadCorrections>,
    ) -> Self {
        Self {
            shared: Arc::new(Shared {
                observer,
                open,
                load,
                is_recording,
                corrections,
                state: Mutex::new(DictationState::Idle),
                is_active: AtomicBool::new(false),
            }),
            controls: Mutex::new(None),
        }
    }

    pub fn state(&self) -> DictationState {
        self.shared.state()
    }

    /// Whether it is using the microphone or the model, or about to.
    pub fn is_active(&self) -> bool {
        self.shared.is_active.load(Ordering::SeqCst)
    }

    /// Returns once the microphone is open. Errors are texts for the user.
    pub fn start(&self, microphone_id: String) -> Result<(), String> {
        let mut controls = self.lock_controls();
        // The previous one already ended for the user, and is about to end here.
        while self.is_active() && self.state() == DictationState::Idle {
            std::thread::sleep(Duration::from_millis(1));
        }
        if self.shared.is_active.swap(true, Ordering::SeqCst) {
            return Ok(());
        }
        // Only now: a recording that starts after this check calls `interrupt`, which waits
        // for `controls`.
        if (self.shared.is_recording)() {
            self.shared.is_active.store(false, Ordering::SeqCst);
            return Err(tr().dictation_while_recording.to_owned());
        }

        let (sender, received) = mpsc::channel();
        let (ready, started) = mpsc::channel();
        let shared = self.shared.clone();
        // Audio streams cannot change threads on every system, so one thread owns them.
        std::thread::spawn(move || {
            let run = || shared.run(microphone_id, &ready, received);
            if catch_unwind(AssertUnwindSafe(run)).is_err() {
                shared.observer.notice(tr().dictation_failed);
                shared.set_state(DictationState::Idle);
            }
            shared.is_active.store(false, Ordering::SeqCst);
        });
        started
            .recv()
            .unwrap_or_else(|_| Err(tr().microphone_not_opened.to_owned()))?;
        *controls = Some(sender);
        Ok(())
    }

    /// Stops listening. What was said is still transcribed.
    pub fn pause(&self) {
        self.send(Control::Pause);
    }

    /// Returns once the microphone is open again. Errors are texts for the user.
    pub fn resume(&self) -> Result<(), String> {
        let (answer, answered) = mpsc::channel();
        let controls = self.lock_controls();
        if let Some(controls) = &*controls {
            let _ = controls.send(Control::Resume(answer));
            // Without an answer, the dictation has just ended.
            return answered.recv().unwrap_or(Ok(()));
        }
        Ok(())
    }

    /// Does not wait for the last words.
    pub fn finish(&self) {
        self.send(Control::Finish);
    }

    /// Ends the dictation for a recording that is about to start. Returns once the microphone
    /// is released, without waiting for the last words.
    pub fn interrupt(&self) {
        let (answer, answered) = mpsc::channel();
        if let Some(controls) = self.lock_controls().take() {
            let _ = controls.send(Control::Interrupt(answer));
            let _ = answered.recv();
        }
    }

    fn send(&self, control: Control) {
        if let Some(controls) = &*self.lock_controls() {
            let _ = controls.send(control);
        }
    }

    fn lock_controls(&self) -> MutexGuard<'_, Option<Sender<Control>>> {
        self.controls.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Shared {
    fn state(&self) -> DictationState {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn set_state(&self, state: DictationState) {
        *self.state.lock().unwrap_or_else(PoisonError::into_inner) = state.clone();
        self.observer.state_changed(&state);
    }

    /// The whole life of a dictation.
    fn run(
        self: &Arc<Self>,
        microphone_id: String,
        ready: &Sender<Result<(), String>>,
        controls: Receiver<Control>,
    ) {
        let request = Request {
            microphone_id: Some(microphone_id),
            system_id: None,
        };
        let microphone = match Microphone::open(&self.open, &request) {
            Ok(microphone) => microphone,
            Err(message) => {
                let _ = ready.send(Err(message));
                return;
            }
        };
        // Apart from the capture, which must never wait for the model.
        let (phrases, pending) = mpsc::channel();
        let writer = {
            let shared = self.clone();
            std::thread::spawn(move || shared.write(&pending))
        };
        self.set_state(listening(Duration::ZERO));
        let _ = ready.send(Ok(()));

        let end = self.listen(microphone, &request, &controls, &phrases, &writer);
        // Whoever asks for something from now on is not left waiting.
        drop(controls);
        drop(phrases);
        if end == End::MicrophoneLost {
            self.observer.notice(tr().dictation_microphone_lost);
        }
        match writer.join() {
            Ok(Ok(has_text)) => {
                if has_text && end == End::User {
                    self.observer.completed();
                }
            }
            Ok(Err(error)) => {
                eprintln!("Could not transcribe the dictation: {error}");
                self.observer.notice(tr().dictation_failed);
            }
            Err(_) => self.observer.notice(tr().dictation_failed),
        }
        self.set_state(DictationState::Idle);
    }

    /// Sends what is said to `phrases` until something ends the dictation. The microphone is
    /// closed on return.
    fn listen(
        &self,
        microphone: Microphone,
        request: &Request,
        controls: &Receiver<Control>,
        phrases: &Sender<Vec<f32>>,
        writer: &JoinHandle<Result<bool, String>>,
    ) -> End {
        let mut recorded = Duration::ZERO;
        let mut microphone = Some(microphone);
        let mut last_level = Instant::now();
        loop {
            if writer.is_finished() {
                self.set_state(DictationState::Finishing);
                return End::WriterStopped;
            }
            if let Some(open) = &mut microphone {
                if open.listen(phrases) {
                    self.finish(microphone.take(), phrases);
                    return End::MicrophoneLost;
                }
                if last_level.elapsed() >= LEVEL_INTERVAL {
                    last_level = Instant::now();
                    self.observer.level(std::mem::take(&mut open.peak));
                }
            }

            let wait = match microphone {
                Some(_) => Duration::ZERO,
                None => LEVEL_INTERVAL,
            };
            let control = match controls.recv_timeout(wait) {
                Ok(control) => control,
                Err(RecvTimeoutError::Timeout) => continue,
                // The app is closing.
                Err(RecvTimeoutError::Disconnected) => {
                    self.finish(microphone.take(), phrases);
                    return End::Recording;
                }
            };
            match control {
                Control::Pause => {
                    if let Some(open) = microphone.take() {
                        recorded += open.since.elapsed();
                        open.close(phrases);
                        self.set_state(DictationState::Paused {
                            recorded_ms: milliseconds(recorded),
                        });
                    }
                }
                Control::Resume(answer) => {
                    let result = if microphone.is_some() {
                        Ok(())
                    } else {
                        Microphone::open(&self.open, request).map(|open| {
                            microphone = Some(open);
                            self.set_state(listening(recorded));
                        })
                    };
                    let _ = answer.send(result);
                }
                Control::Finish => {
                    self.finish(microphone.take(), phrases);
                    return End::User;
                }
                Control::Interrupt(answer) => {
                    self.finish(microphone.take(), phrases);
                    let _ = answer.send(());
                    return End::Recording;
                }
            }
        }
    }

    /// Says that it is finishing before the last words can be written.
    fn finish(&self, microphone: Option<Microphone>, phrases: &Sender<Vec<f32>>) {
        self.set_state(DictationState::Finishing);
        if let Some(microphone) = microphone {
            microphone.close(phrases);
        }
    }

    /// Writes the phrases as they come. Returns whether there was any text.
    fn write(&self, phrases: &Receiver<Vec<f32>>) -> Result<bool, String> {
        let mut engine = (self.load)()?;
        let mut has_text = false;
        for phrase in phrases {
            let words = engine.words(&phrase).map_err(|error| error.to_string())?;
            let text = plain_text(&words);
            let text = text.trim();
            // A noise may have no words.
            if !text.is_empty() {
                has_text = true;
                // Read for each phrase, so that a change counts from the next one.
                self.observer
                    .text(&corrections::apply(text, &(self.corrections)()));
            }
        }
        Ok(has_text)
    }
}

fn listening(recorded: Duration) -> DictationState {
    DictationState::Listening {
        since_ms: Local::now().timestamp_millis(),
        recorded_ms: milliseconds(recorded),
    }
}

fn milliseconds(duration: Duration) -> i64 {
    i64::try_from(duration.as_millis()).unwrap_or(i64::MAX)
}

/// The open microphone and what it heard since the last phrase.
struct Microphone {
    opened: Opened,
    events: Receiver<SourceEvent>,
    channels: usize,
    phrases: Phrases,
    /// Since the last report.
    peak: f32,
    since: Instant,
}

impl Microphone {
    fn open(open: &OpenSources, request: &Request) -> Result<Self, String> {
        let (sender, events) = mpsc::sync_channel(QUEUE_BLOCKS);
        let opened = open(request, sender);
        let source = opened
            .sources
            .first()
            .ok_or_else(|| tr().microphone_not_opened.to_owned())?;
        let phrases = Phrases::new(source.sample_rate).map_err(|error| {
            eprintln!("Could not prepare the microphone: {error}");
            tr().microphone_not_opened.to_owned()
        })?;
        Ok(Self {
            channels: usize::from(source.channels).max(1),
            phrases,
            opened,
            events,
            peak: 0.0,
            since: Instant::now(),
        })
    }

    /// Waits a little for sound. Returns whether the microphone was lost.
    fn listen(&mut self, phrases: &Sender<Vec<f32>>) -> bool {
        match self.events.recv_timeout(LISTEN_TIMEOUT) {
            Ok(SourceEvent::Audio { samples, .. }) => {
                self.hear(&samples, phrases);
                false
            }
            Ok(SourceEvent::Lost { .. }) | Err(RecvTimeoutError::Disconnected) => true,
            Err(RecvTimeoutError::Timeout) => false,
        }
    }

    fn hear(&mut self, samples: &[f32], phrases: &Sender<Vec<f32>>) {
        let mono: Vec<_> = samples
            .chunks_exact(self.channels)
            .map(|frame| frame.iter().sum::<f32>() / self.channels as f32)
            .collect();
        self.peak = mono
            .iter()
            .fold(self.peak, |peak, sample| peak.max(sample.abs()))
            .min(1.0);
        match self.phrases.push(&mono) {
            Ok(found) => found.into_iter().for_each(|phrase| {
                let _ = phrases.send(phrase);
            }),
            Err(error) => eprintln!("Could not read the microphone: {error}"),
        }
    }

    /// Releases the microphone and sends what was said until now.
    fn close(mut self, phrases: &Sender<Vec<f32>>) {
        drop(std::mem::replace(&mut self.opened.streams, Box::new(())));
        while let Ok(event) = self.events.try_recv() {
            if let SourceEvent::Audio { samples, .. } = event {
                self.hear(&samples, phrases);
            }
        }
        match self.phrases.flush() {
            Ok(rest) => rest.into_iter().for_each(|phrase| {
                let _ = phrases.send(phrase);
            }),
            Err(error) => eprintln!("Could not read the microphone: {error}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::{
        io,
        sync::{
            atomic::{AtomicU64, AtomicUsize},
            mpsc::SyncSender,
        },
    };

    use super::*;
    use crate::{
        library::TrackKind, recorder::session::Source, transcription::transcript::Word,
        wav::SAMPLE_RATE,
    };

    const BLOCK: usize = SAMPLE_RATE as usize / 50;

    #[derive(Debug, Clone, PartialEq)]
    enum Event {
        Listening,
        Paused,
        Finishing,
        Idle,
        Text(String),
        Completed,
        Notice(String),
    }

    #[derive(Default)]
    struct Log(Mutex<Vec<Event>>);

    impl Log {
        fn push(&self, event: Event) {
            self.0.lock().unwrap().push(event);
        }
    }

    impl DictationObserver for Log {
        fn state_changed(&self, state: &DictationState) {
            self.push(match state {
                DictationState::Idle => Event::Idle,
                DictationState::Listening { .. } => Event::Listening,
                DictationState::Paused { .. } => Event::Paused,
                DictationState::Finishing => Event::Finishing,
            });
        }
        fn level(&self, _: f32) {}
        fn text(&self, phrase: &str) {
            self.push(Event::Text(phrase.to_owned()));
        }
        fn completed(&self) {
            self.push(Event::Completed);
        }
        fn notice(&self, message: &str) {
            self.push(Event::Notice(message.to_owned()));
        }
    }

    type Answer = Arc<dyn Fn() -> io::Result<String> + Send + Sync>;

    struct FakeEngine(Answer);

    impl Engine for FakeEngine {
        fn words(&mut self, _: &[f32]) -> io::Result<Vec<Word>> {
            Ok(vec![Word {
                start: 0.0,
                end: 0.5,
                text: (self.0)()?,
            }])
        }
    }

    /// Stands for the microphone being open.
    struct Open(Arc<AtomicUsize>);

    impl Drop for Open {
        fn drop(&mut self) {
            self.0.fetch_sub(1, Ordering::SeqCst);
        }
    }

    struct Setup {
        dictation: Arc<Dictation>,
        log: Arc<Log>,
        microphone: Arc<Mutex<Option<SyncSender<SourceEvent>>>>,
        open_count: Arc<AtomicUsize>,
        is_recording: Arc<AtomicBool>,
        has_microphone: Arc<AtomicBool>,
    }

    /// Answers "Frase 1.", "Frase 2."...
    fn numbered() -> impl Fn() -> io::Result<String> + Send + Sync {
        let count = AtomicUsize::new(0);
        move || {
            Ok(format!(
                "Frase {}.",
                count.fetch_add(1, Ordering::SeqCst) + 1
            ))
        }
    }

    fn setup(answer: impl Fn() -> io::Result<String> + Send + Sync + 'static) -> Setup {
        let answer: Answer = Arc::new(answer);
        setup_with_load(move || Ok(Box::new(FakeEngine(answer.clone())) as Box<dyn Engine>))
    }

    fn setup_with_load(
        load: impl Fn() -> Result<Box<dyn Engine>, String> + Send + Sync + 'static,
    ) -> Setup {
        let log = Arc::new(Log::default());
        let microphone = Arc::new(Mutex::new(None));
        let open_count = Arc::new(AtomicUsize::new(0));
        let is_recording = Arc::new(AtomicBool::new(false));
        let has_microphone = Arc::new(AtomicBool::new(true));

        let (opened, count, available) = (
            microphone.clone(),
            open_count.clone(),
            has_microphone.clone(),
        );
        let open = move |request: &Request, events: SyncSender<SourceEvent>| {
            assert_eq!(request.microphone_id.as_deref(), Some("mic"));
            assert_eq!(request.system_id, None);
            let dropped = Arc::new(AtomicU64::new(0));
            if !available.load(Ordering::SeqCst) {
                return Opened {
                    sources: vec![],
                    failed: vec![TrackKind::Microphone],
                    dropped,
                    streams: Box::new(()),
                };
            }
            count.fetch_add(1, Ordering::SeqCst);
            *opened.lock().unwrap() = Some(events);
            Opened {
                sources: vec![Source {
                    kind: TrackKind::Microphone,
                    device_name: "Microfone".to_owned(),
                    sample_rate: SAMPLE_RATE,
                    channels: 2,
                }],
                failed: vec![],
                dropped,
                streams: Box::new(Open(count.clone())),
            }
        };
        let recording = is_recording.clone();
        Setup {
            dictation: Arc::new(Dictation::new(
                log.clone(),
                Box::new(open),
                Box::new(load),
                Box::new(move || recording.load(Ordering::SeqCst)),
                Box::new(griska),
            )),
            log,
            microphone,
            open_count,
            is_recording,
            has_microphone,
        }
    }

    impl Setup {
        fn start(&self) -> Result<(), String> {
            self.dictation.start("mic".to_owned())
        }

        fn send(&self, event: SourceEvent) {
            let microphone = self.microphone.lock().unwrap().clone();
            let _ = microphone.expect("never opened").send(event);
        }

        fn sound(&self, seconds: f32, amplitude: f32) {
            for block in 0..(seconds * 50.0) as usize {
                let samples = (0..BLOCK)
                    .flat_map(|index| {
                        let at = (block * BLOCK + index) as f32 / SAMPLE_RATE as f32;
                        [(at * 440.0 * std::f32::consts::TAU).sin() * amplitude; 2]
                    })
                    .collect();
                self.send(SourceEvent::Audio {
                    kind: TrackKind::Microphone,
                    samples,
                    at: Instant::now(),
                });
            }
        }

        fn speak(&self) {
            self.sound(1.0, 0.3);
        }

        fn stay_quiet(&self) {
            self.sound(1.0, 0.0);
        }

        fn events(&self) -> Vec<Event> {
            self.log.0.lock().unwrap().clone()
        }

        fn wait_for(&self, event: &Event) {
            wait_until(|| self.events().contains(event));
        }

        fn wait_idle(&self) {
            wait_until(|| !self.dictation.is_active());
            assert_eq!(self.dictation.state(), DictationState::Idle);
        }

        fn is_open(&self) -> bool {
            self.open_count.load(Ordering::SeqCst) > 0
        }
    }

    fn wait_until(condition: impl Fn() -> bool) {
        let start = Instant::now();
        while !condition() {
            assert!(start.elapsed() < Duration::from_secs(10), "timed out");
            std::thread::sleep(Duration::from_millis(2));
        }
    }

    fn text(phrase: &str) -> Event {
        Event::Text(phrase.to_owned())
    }

    fn notice(message: &str) -> Event {
        Event::Notice(message.to_owned())
    }

    use Event::{Completed, Finishing, Idle, Listening, Paused};

    fn griska() -> Vec<crate::corrections::Correction> {
        vec![crate::corrections::Correction {
            from: "Grisca".to_owned(),
            to: "Griska".to_owned(),
        }]
    }

    #[test]
    fn corrects_each_phrase() {
        let setup = setup(|| Ok("Grisca.".to_owned()));
        setup.start().unwrap();
        setup.speak();
        setup.dictation.finish();
        setup.wait_idle();

        assert!(setup.events().contains(&text("Griska.")));
    }

    #[test]
    fn writes_phrases_in_order() {
        let setup = setup(numbered());
        setup.start().unwrap();
        assert!(setup.dictation.is_active() && setup.is_open());
        setup.speak();
        setup.stay_quiet();
        // While still listening.
        setup.wait_for(&text("Frase 1."));
        setup.speak();
        setup.dictation.finish();
        setup.wait_idle();

        let expected = [
            Listening,
            text("Frase 1."),
            Finishing,
            text("Frase 2."),
            Completed,
            Idle,
        ];
        assert_eq!(setup.events(), expected);
        assert!(!setup.is_open());
    }

    #[test]
    fn keeps_what_was_said_while_loading() {
        let setup = setup_with_load(|| {
            std::thread::sleep(Duration::from_millis(200));
            Ok(Box::new(FakeEngine(Arc::new(numbered()))))
        });
        setup.start().unwrap();
        setup.speak();
        setup.dictation.finish();
        setup.wait_idle();

        let expected = [Listening, Finishing, text("Frase 1."), Completed, Idle];
        assert_eq!(setup.events(), expected);
    }

    #[test]
    fn pausing_writes_what_was_said() {
        let setup = setup(numbered());
        setup.start().unwrap();
        setup.speak();
        std::thread::sleep(Duration::from_millis(50));
        setup.dictation.pause();
        setup.wait_for(&text("Frase 1."));
        setup.wait_for(&Paused);
        assert!(!setup.is_open());
        assert!(setup.dictation.is_active());

        setup.dictation.resume().unwrap();
        assert!(setup.is_open());
        assert!(matches!(
            setup.dictation.state(),
            DictationState::Listening { recorded_ms, .. } if recorded_ms >= 50
        ));
        setup.speak();
        setup.dictation.finish();
        setup.wait_idle();
        assert!(setup.events().contains(&text("Frase 2.")));
    }

    #[test]
    fn can_finish_while_paused() {
        let setup = setup(numbered());
        setup.start().unwrap();
        setup.speak();
        setup.dictation.pause();
        setup.wait_for(&Paused);
        setup.dictation.finish();
        setup.wait_idle();

        assert!(setup.events().ends_with(&[Completed, Idle]));
    }

    #[test]
    fn stays_paused_when_the_microphone_does_not_open_again() {
        let setup = setup(numbered());
        setup.start().unwrap();
        setup.dictation.pause();
        setup.wait_for(&Paused);

        setup.has_microphone.store(false, Ordering::SeqCst);
        assert_eq!(
            setup.dictation.resume(),
            Err(tr().microphone_not_opened.to_owned())
        );
        assert!(matches!(
            setup.dictation.state(),
            DictationState::Paused { .. }
        ));

        setup.has_microphone.store(true, Ordering::SeqCst);
        setup.dictation.resume().unwrap();
        assert!(setup.is_open());
    }

    #[test]
    fn saying_nothing_does_not_complete() {
        // The model finds no words in a noise.
        let setup = setup(|| Ok(" ".to_owned()));
        setup.start().unwrap();
        setup.speak();
        setup.stay_quiet();
        setup.dictation.finish();
        setup.wait_idle();

        assert_eq!(setup.events(), [Listening, Finishing, Idle]);
    }

    #[test]
    fn does_not_start_without_a_microphone() {
        let setup = setup(numbered());
        setup.has_microphone.store(false, Ordering::SeqCst);

        assert_eq!(setup.start(), Err(tr().microphone_not_opened.to_owned()));
        setup.wait_idle();
        assert_eq!(setup.events(), []);
    }

    #[test]
    fn can_start_right_after_a_failure() {
        for _ in 0..200 {
            let setup = setup(numbered());
            setup.has_microphone.store(false, Ordering::SeqCst);
            setup.start().unwrap_err();
            setup.has_microphone.store(true, Ordering::SeqCst);
            setup.start().unwrap();
            assert!(setup.is_open());
        }
    }

    #[test]
    fn does_not_start_during_a_recording() {
        let setup = setup(numbered());
        setup.is_recording.store(true, Ordering::SeqCst);

        assert_eq!(
            setup.start(),
            Err(tr().dictation_while_recording.to_owned())
        );
        assert!(!setup.is_open());
        setup.wait_idle();
    }

    #[test]
    fn recording_interrupts() {
        let is_released = Arc::new(AtomicBool::new(false));
        let released = is_released.clone();
        let setup = setup(move || {
            wait_until(|| released.load(Ordering::SeqCst));
            Ok("Fim.".to_owned())
        });
        setup.start().unwrap();
        setup.speak();

        let start = Instant::now();
        setup.dictation.interrupt();
        assert!(!setup.is_open());
        // Also while the last words are being transcribed.
        setup.dictation.interrupt();
        assert!(start.elapsed() < Duration::from_secs(1));

        is_released.store(true, Ordering::SeqCst);
        setup.wait_idle();
        // Not completed: the clipboard must stay as it was.
        assert_eq!(setup.events(), [Listening, Finishing, text("Fim."), Idle]);
    }

    #[test]
    fn recording_and_dictation_never_overlap() {
        for _ in 0..200 {
            let setup = setup(numbered());
            let dictation = setup.dictation.clone();
            let starting = std::thread::spawn(move || dictation.start("mic".to_owned()));
            setup.is_recording.store(true, Ordering::SeqCst);
            setup.dictation.interrupt();
            let _ = starting.join().unwrap();
            assert!(!setup.is_open());
        }
    }

    #[test]
    fn losing_the_microphone_keeps_the_text() {
        let setup = setup(numbered());
        setup.start().unwrap();
        setup.speak();
        setup.send(SourceEvent::Lost {
            kind: TrackKind::Microphone,
        });
        setup.wait_idle();

        let events = setup.events();
        assert!(events.contains(&text("Frase 1.")));
        assert!(events.contains(&notice(tr().dictation_microphone_lost)));
        assert!(!events.contains(&Completed));
    }

    #[test]
    fn a_failing_model_ends_the_dictation() {
        let fails = |setup: &Setup| {
            setup.start().unwrap();
            setup.speak();
            setup.stay_quiet();
            setup.wait_idle();
            assert_eq!(
                setup.events(),
                [Listening, Finishing, notice(tr().dictation_failed), Idle]
            );
            assert!(!setup.is_open());
        };

        fails(&setup_with_load(|| Err("no model".to_owned())));
        fails(&setup(|| Err(io::Error::other("no memory"))));

        let calls = AtomicUsize::new(0);
        let setup = setup(move || match calls.fetch_add(1, Ordering::SeqCst) {
            0 => panic!("expected by the test"),
            _ => Ok("De novo.".to_owned()),
        });
        fails(&setup);
        setup.start().unwrap();
        setup.speak();
        setup.dictation.finish();
        setup.wait_idle();
        assert!(setup
            .events()
            .ends_with(&[text("De novo."), Completed, Idle]));
    }

    #[test]
    fn repeated_commands_are_harmless() {
        let setup = setup(numbered());
        setup.dictation.pause();
        setup.dictation.resume().unwrap();
        setup.dictation.finish();
        setup.dictation.interrupt();
        assert_eq!(setup.events(), []);

        setup.start().unwrap();
        setup.start().unwrap();
        assert_eq!(setup.open_count.load(Ordering::SeqCst), 1);
        setup.dictation.resume().unwrap();
        assert_eq!(setup.open_count.load(Ordering::SeqCst), 1);
        setup.speak();
        setup.dictation.finish();
        setup.dictation.finish();
        setup.wait_idle();

        let expected = [Listening, Finishing, text("Frase 1."), Completed, Idle];
        assert_eq!(setup.events(), expected);
    }
}
