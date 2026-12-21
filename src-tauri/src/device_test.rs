//! Lets the user check the devices before recording. The audio is only measured, never saved.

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

use crate::i18n::tr;
use crate::{
    library::TrackKind,
    recorder::{session::Levels, OpenSources, Request, SourceEvent},
};

/// Blocks waiting to be measured, at about 20 ms each.
const QUEUE_BLOCKS: usize = 256;
const LISTEN_TIMEOUT: Duration = Duration::from_millis(25);
const LEVELS_INTERVAL: Duration = Duration::from_millis(100);

pub trait DeviceTestObserver: Send + Sync {
    fn running_changed(&self, is_running: bool);
    fn levels(&self, levels: &Levels);
}

pub struct DeviceTest {
    shared: Arc<Shared>,
    /// Held while starting and stopping, so that a recording about to start waits to know whether
    /// there are devices to release.
    active: Mutex<Option<Active>>,
}

struct Shared {
    observer: Arc<dyn DeviceTestObserver>,
    open: Box<OpenSources>,
    /// Whether a recording or a dictation is using the devices, or about to.
    is_busy: Box<dyn Fn() -> bool + Send + Sync>,
}

struct Active {
    stop: Arc<AtomicBool>,
    thread: JoinHandle<()>,
}

impl Active {
    /// Returns once the devices are released.
    fn end(self) {
        self.stop.store(true, Ordering::Relaxed);
        let _ = self.thread.join();
    }
}

impl DeviceTest {
    pub fn new(
        observer: Arc<dyn DeviceTestObserver>,
        open: Box<OpenSources>,
        is_busy: Box<dyn Fn() -> bool + Send + Sync>,
    ) -> Self {
        Self {
            shared: Arc::new(Shared {
                observer,
                open,
                is_busy,
            }),
            active: Mutex::new(None),
        }
    }

    /// Returns once the devices are open. Replaces the test in progress, if there is one. Errors
    /// are texts for the user.
    pub fn start(&self, request: Request) -> Result<(), String> {
        let mut active = self.lock_active();
        let had_test = active.take().map(Active::end).is_some();
        let result = self.open(request);
        match result {
            Ok(started) => *active = Some(started),
            Err(message) => {
                if had_test {
                    self.shared.observer.running_changed(false);
                }
                return Err(message);
            }
        }
        Ok(())
    }

    /// Returns once the devices are released. Does nothing without a test.
    pub fn stop(&self) {
        let mut active = self.lock_active();
        if let Some(test) = active.take() {
            test.end();
            self.shared.observer.running_changed(false);
        }
    }

    fn open(&self, request: Request) -> Result<Active, String> {
        // A recording or a dictation that starts after this check calls `stop`, which waits for
        // `active`.
        if (self.shared.is_busy)() {
            return Err(tr().devices_in_use.to_owned());
        }
        let stop = Arc::new(AtomicBool::new(false));
        let stopped = stop.clone();
        let (ready, started) = mpsc::channel();
        let shared = self.shared.clone();
        // Audio streams cannot change threads on every system, so one thread owns them.
        let thread = std::thread::spawn(move || {
            let run = || shared.run(&request, &ready, &stopped);
            if catch_unwind(AssertUnwindSafe(run)).is_err() {
                shared.observer.running_changed(false);
            }
        });
        let result = started
            .recv()
            .unwrap_or_else(|_| Err(tr().no_device_opened.to_owned()));
        if let Err(message) = result {
            // Nothing stays open after an error.
            let _ = thread.join();
            return Err(message);
        }
        Ok(Active { stop, thread })
    }

    fn lock_active(&self) -> MutexGuard<'_, Option<Active>> {
        self.active.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Shared {
    /// The whole life of a test.
    fn run(&self, request: &Request, ready: &Sender<Result<(), String>>, stopped: &AtomicBool) {
        let (sender, events) = mpsc::sync_channel(QUEUE_BLOCKS);
        let opened = (self.open)(request, sender);
        if opened.sources.is_empty() {
            let _ = ready.send(Err(tr().no_device_opened.to_owned()));
            return;
        }
        let mut levels = Levels::default();
        for source in &opened.sources {
            *level_of(&mut levels, source.kind) = Some(0.0);
        }
        self.observer.running_changed(true);
        let _ = ready.send(Ok(()));

        self.measure(levels, &events, stopped);
        drop(opened.streams);
        // Whoever asked for the stop tells about it.
        if !stopped.load(Ordering::Relaxed) {
            self.observer.running_changed(false);
        }
    }

    /// Returns when asked to stop or when there is no device left.
    fn measure(&self, mut levels: Levels, events: &Receiver<SourceEvent>, stopped: &AtomicBool) {
        let mut last_report = Instant::now();
        while !stopped.load(Ordering::Relaxed) {
            match events.recv_timeout(LISTEN_TIMEOUT) {
                Ok(SourceEvent::Audio { kind, samples, .. }) => {
                    if let Some(peak) = level_of(&mut levels, kind) {
                        *peak = samples
                            .iter()
                            .fold(*peak, |peak, sample| peak.max(sample.abs()))
                            .min(1.0);
                    }
                }
                Ok(SourceEvent::Lost { kind }) => {
                    *level_of(&mut levels, kind) = None;
                    if levels == Levels::default() {
                        return;
                    }
                }
                // The user can test it again.
                Ok(SourceEvent::Returned(_)) => {}
                // An output that plays nothing may send nothing.
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return,
            }
            if last_report.elapsed() >= LEVELS_INTERVAL {
                last_report = Instant::now();
                self.observer.levels(&levels);
                levels.microphone = levels.microphone.map(|_| 0.0);
                levels.system = levels.system.map(|_| 0.0);
            }
        }
    }
}

fn level_of(levels: &mut Levels, kind: TrackKind) -> &mut Option<f32> {
    match kind {
        TrackKind::Microphone => &mut levels.microphone,
        TrackKind::System => &mut levels.system,
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{
        atomic::{AtomicU64, AtomicUsize},
        mpsc::SyncSender,
    };

    use super::*;
    use crate::recorder::{session::Source, Opened};

    #[derive(Default)]
    struct Log {
        running: Mutex<Vec<bool>>,
        levels: Mutex<Vec<Levels>>,
    }

    impl DeviceTestObserver for Log {
        fn running_changed(&self, is_running: bool) {
            self.running.lock().unwrap().push(is_running);
        }
        fn levels(&self, levels: &Levels) {
            self.levels.lock().unwrap().push(*levels);
        }
    }

    /// Counts the open devices.
    struct Open(Arc<AtomicUsize>);

    impl Drop for Open {
        fn drop(&mut self) {
            // Slow, as a real device, so that nobody gets away with not waiting for it.
            std::thread::sleep(Duration::from_millis(20));
            self.0.fetch_sub(1, Ordering::SeqCst);
        }
    }

    struct Setup {
        test: DeviceTest,
        log: Arc<Log>,
        events: Arc<Mutex<Option<SyncSender<SourceEvent>>>>,
        open_count: Arc<AtomicUsize>,
        is_busy: Arc<AtomicBool>,
    }

    /// Opens what is asked, except for the devices called `broken`.
    fn setup() -> Setup {
        let log = Arc::new(Log::default());
        let events = Arc::new(Mutex::new(None));
        let open_count = Arc::new(AtomicUsize::new(0));
        let is_busy = Arc::new(AtomicBool::new(false));
        let (sender, count, busy) = (events.clone(), open_count.clone(), is_busy.clone());
        let open = move |request: &Request, events: SyncSender<SourceEvent>| {
            *sender.lock().unwrap() = Some(events);
            count.fetch_add(1, Ordering::SeqCst);
            let wanted = [
                (TrackKind::Microphone, &request.microphone_id),
                (TrackKind::System, &request.system_id),
            ];
            Opened {
                sources: wanted
                    .into_iter()
                    .filter(|(_, id)| id.as_ref().is_some_and(|id| id != "broken"))
                    .map(|(kind, _)| Source {
                        kind,
                        device_name: "Device".to_owned(),
                        sample_rate: 48_000,
                        channels: 1,
                    })
                    .collect(),
                failed: vec![],
                dropped: Arc::new(AtomicU64::new(0)),
                streams: Box::new(Open(count.clone())),
            }
        };
        Setup {
            test: DeviceTest::new(
                log.clone(),
                Box::new(open),
                Box::new(move || busy.load(Ordering::SeqCst)),
            ),
            log,
            events,
            open_count,
            is_busy,
        }
    }

    fn request(microphone: Option<&str>, system: Option<&str>) -> Request {
        Request {
            microphone_id: microphone.map(str::to_owned),
            system_id: system.map(str::to_owned),
        }
    }

    impl Setup {
        fn send(&self, event: SourceEvent) {
            let sender = self.events.lock().unwrap().clone();
            sender.expect("never opened").send(event).unwrap();
        }

        fn running(&self) -> Vec<bool> {
            self.log.running.lock().unwrap().clone()
        }

        fn open_count(&self) -> usize {
            self.open_count.load(Ordering::SeqCst)
        }

        fn wait_for_levels(&self, matches: impl Fn(&Levels) -> bool) {
            wait_until(|| self.log.levels.lock().unwrap().iter().any(&matches));
        }
    }

    fn wait_until(condition: impl Fn() -> bool) {
        let start = Instant::now();
        while !condition() {
            assert!(start.elapsed() < Duration::from_secs(5), "took too long");
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn measures_each_source_until_stopped() {
        let setup = setup();
        setup.test.start(request(Some("mic"), Some("out"))).unwrap();
        setup.send(SourceEvent::Audio {
            kind: TrackKind::Microphone,
            samples: vec![0.1, -0.5, 0.2],
            at: Instant::now(),
        });

        setup
            .wait_for_levels(|levels| levels.microphone == Some(0.5) && levels.system == Some(0.0));
        // Each report starts over.
        wait_until(|| {
            let levels = setup.log.levels.lock().unwrap();
            levels.last().unwrap().microphone == Some(0.0)
        });
        setup.test.stop();
        setup.test.stop();

        assert_eq!(setup.open_count(), 0);
        assert_eq!(setup.running(), [true, false]);
    }

    #[test]
    fn a_source_left_out_has_no_level() {
        let setup = setup();
        setup.test.start(request(Some("mic"), None)).unwrap();
        setup.wait_for_levels(|levels| levels.microphone.is_some() && levels.system.is_none());
        setup.test.stop();
    }

    #[test]
    fn another_start_replaces_the_devices() {
        let setup = setup();
        setup.test.start(request(Some("mic"), None)).unwrap();
        setup.test.start(request(None, Some("out"))).unwrap();

        assert_eq!(setup.open_count(), 1);
        setup.wait_for_levels(|levels| levels.system.is_some());
        assert_eq!(setup.running(), [true, true]);
        setup.test.stop();
    }

    #[test]
    fn says_that_it_ended_when_the_new_devices_fail() {
        let setup = setup();
        setup.test.start(request(Some("mic"), None)).unwrap();

        assert!(setup.test.start(request(Some("broken"), None)).is_err());

        assert_eq!(setup.open_count(), 0);
        assert_eq!(setup.running(), [true, false]);
    }

    #[test]
    fn ends_only_when_every_device_is_lost() {
        let setup = setup();
        setup.test.start(request(Some("mic"), Some("out"))).unwrap();
        setup.send(SourceEvent::Lost {
            kind: TrackKind::Microphone,
        });
        setup.wait_for_levels(|levels| levels.microphone.is_none() && levels.system.is_some());
        assert_eq!(setup.running(), [true]);

        setup.send(SourceEvent::Lost {
            kind: TrackKind::System,
        });
        wait_until(|| setup.running() == [true, false]);
        assert_eq!(setup.open_count(), 0);
    }

    #[test]
    fn leaves_the_devices_to_a_recording() {
        let setup = setup();
        setup.is_busy.store(true, Ordering::SeqCst);

        assert!(setup.test.start(request(Some("mic"), None)).is_err());

        assert_eq!(setup.open_count(), 0);
        assert!(setup.running().is_empty());
    }
}
