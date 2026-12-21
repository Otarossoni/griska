//! Opens the real devices and turns what they send into `SourceEvent`s.

use std::{
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc::{sync_channel, Receiver, SyncSender, TrySendError},
        Arc,
    },
    thread::JoinHandle,
    time::{Duration, Instant},
};

use cpal::{
    traits::{DeviceTrait, HostTrait, StreamTrait},
    Data, ErrorKind, FromSample, Sample, SampleFormat, StreamConfig,
};

use super::{session::Source, Opened, Request, SourceEvent};
use crate::{
    audio::{audio_host, device_id, is_fatal},
    library::TrackKind,
};

const OPEN_TIMEOUT: Duration = Duration::from_secs(5);
const PRESENCE_INTERVAL: Duration = Duration::from_secs(2);

pub fn open_sources(request: &Request, events: SyncSender<SourceEvent>) -> Opened {
    let wanted = [
        (TrackKind::Microphone, &request.microphone_id),
        (TrackKind::System, &request.system_id),
    ];

    let mut sources = Vec::new();
    let mut failed = Vec::new();
    let mut watched = Vec::new();
    let dropped = Arc::new(AtomicU64::new(0));
    let (wake, woken) = sync_channel(1);
    let mut open: Open<cpal::Stream> = {
        let (events, dropped, wake) = (events.clone(), dropped.clone(), wake.clone());
        Box::new(move |kind, id| {
            open_source(kind, id, events.clone(), dropped.clone(), wake.clone())
        })
    };

    for (kind, id) in wanted {
        let Some(id) = id else { continue };
        match open(kind, id) {
            Ok((source, live)) => {
                sources.push(source);
                watched.push(Watched {
                    kind,
                    id: id.clone(),
                    live: Some(live),
                    is_known_lost: false,
                    has_logged_error: false,
                });
            }
            Err(error) => {
                eprintln!("Could not open {id}: {error}");
                failed.push(kind);
            }
        }
    }

    let supervisor = Supervisor {
        watched,
        events,
        present: Box::new(present_devices),
        open,
    };
    Opened {
        sources,
        failed,
        dropped,
        streams: Box::new(Watcher::start(supervisor, wake, woken)),
    }
}

fn open_source(
    kind: TrackKind,
    id: &str,
    events: SyncSender<SourceEvent>,
    dropped: Arc<AtomicU64>,
    wake: SyncSender<()>,
) -> Result<(Source, Live<cpal::Stream>), cpal::Error> {
    let missing = || cpal::Error::new(ErrorKind::DeviceNotAvailable);
    let find = |id: &str| -> Result<cpal::Device, cpal::Error> {
        audio_host()?
            .devices()?
            .find(|device| device_id(device).as_deref() == Some(id))
            .ok_or_else(missing)
    };

    // The name shown to the user is the one of the output, not of its monitor.
    let chosen = find(id)?;
    let device_name = chosen.description()?.name().to_owned();
    let device = if cfg!(target_os = "linux") && kind == TrackKind::System {
        find(&format!("{id}.monitor"))?
    } else {
        chosen
    };

    let (config, format) = capture_config(kind, &device)?;
    let to_f32 = converter(format)?;
    let has_failed = Arc::new(AtomicBool::new(false));
    let on_error = {
        let has_failed = has_failed.clone();
        let mut has_logged_xrun = false;
        move |error: cpal::Error| {
            if must_log(error.kind(), &mut has_logged_xrun) {
                eprintln!("Audio stream error: {error}");
            }
            if is_fatal(error.kind()) {
                has_failed.store(true, Ordering::Relaxed);
                let _ = wake.try_send(());
            }
        }
    };
    let on_audio = move |data: &Data, _: &cpal::InputCallbackInfo| {
        let at = Instant::now();
        if let Some(samples) = to_f32(data) {
            send_audio(&events, &dropped, SourceEvent::Audio { kind, samples, at });
        }
    };

    let stream =
        device.build_input_stream_raw(config, format, on_audio, on_error, Some(OPEN_TIMEOUT))?;
    stream.play()?;

    let source = Source {
        kind,
        device_name,
        sample_rate: config.sample_rate,
        channels: config.channels,
    };
    let live = Live {
        _stream: stream,
        has_failed,
    };
    Ok((source, live))
}

/// On Windows, only the first xrun of each stream. They are frequent there even when the recording
/// is whole, and would hide the other errors.
fn must_log(kind: ErrorKind, has_logged_xrun: &mut bool) -> bool {
    if !cfg!(target_os = "windows") || kind != ErrorKind::Xrun {
        return true;
    }
    !std::mem::replace(has_logged_xrun, true)
}

/// Never waits, because it runs in the audio callback.
fn send_audio(events: &SyncSender<SourceEvent>, dropped: &AtomicU64, audio: SourceEvent) {
    // With a full queue the block is dropped. The track stays aligned with silence.
    if let Err(TrySendError::Full(_)) = events.try_send(audio) {
        dropped.fetch_add(1, Ordering::Relaxed);
    }
}

/// The audio server converts to what we ask for. Small blocks keep the levels responsive.
#[cfg(target_os = "linux")]
fn capture_config(
    _kind: TrackKind,
    device: &cpal::Device,
) -> Result<(StreamConfig, SampleFormat), cpal::Error> {
    use crate::wav::SAMPLE_RATE;
    use cpal::BufferSize;

    let config = StreamConfig {
        channels: device.default_input_config()?.channels(),
        sample_rate: SAMPLE_RATE,
        buffer_size: BufferSize::Fixed(SAMPLE_RATE / 50),
    };
    Ok((config, SampleFormat::F32))
}

/// An output opened for input gives the sound it plays, in its own format.
#[cfg(not(target_os = "linux"))]
fn capture_config(
    kind: TrackKind,
    device: &cpal::Device,
) -> Result<(StreamConfig, SampleFormat), cpal::Error> {
    let supported = match kind {
        TrackKind::Microphone => device.default_input_config()?,
        TrackKind::System => device.default_output_config()?,
    };
    Ok((supported.config(), supported.sample_format()))
}

type Converter = fn(&Data) -> Option<Vec<f32>>;

/// Chosen before recording, so that an unknown format is an error and not a silent track.
fn converter(format: SampleFormat) -> Result<Converter, cpal::Error> {
    fn convert<T: cpal::SizedSample>(data: &Data) -> Option<Vec<f32>>
    where
        f32: FromSample<T>,
    {
        Some(
            data.as_slice::<T>()?
                .iter()
                .map(|sample| f32::from_sample(*sample))
                .collect(),
        )
    }

    match format {
        SampleFormat::F32 => Ok(convert::<f32>),
        SampleFormat::F64 => Ok(convert::<f64>),
        SampleFormat::I16 => Ok(convert::<i16>),
        SampleFormat::I24 => Ok(convert::<cpal::I24>),
        SampleFormat::I32 => Ok(convert::<i32>),
        SampleFormat::U8 => Ok(convert::<u8>),
        SampleFormat::U16 => Ok(convert::<u16>),
        _ => Err(cpal::Error::with_message(
            ErrorKind::UnsupportedConfig,
            format!("unsupported sample format: {format:?}"),
        )),
    }
}

type Present = Box<dyn FnMut() -> Option<Vec<String>> + Send>;
type Open<S> = Box<dyn FnMut(TrackKind, &str) -> Result<(Source, Live<S>), cpal::Error> + Send>;

/// An open stream.
struct Live<S> {
    _stream: S,
    /// Set by the stream when it stops for good.
    has_failed: Arc<AtomicBool>,
}

struct Watched<S> {
    kind: TrackKind,
    id: String,
    live: Option<Live<S>>,
    /// What the receiver of the events was last told.
    is_known_lost: bool,
    has_logged_error: bool,
}

/// Owns the streams. Reports the devices that disappear, and opens them again when they return.
///
/// Every `Lost` and `Returned` comes from here, so that they never arrive out of order.
struct Supervisor<S> {
    watched: Vec<Watched<S>>,
    events: SyncSender<SourceEvent>,
    /// Ids of the connected devices. `None` if they could not be listed.
    present: Present,
    open: Open<S>,
}

impl<S> Supervisor<S> {
    /// Tells about the streams that failed by themselves.
    fn check_streams(&mut self) {
        for watched in &mut self.watched {
            let has_failed = |live: &Live<S>| live.has_failed.load(Ordering::Relaxed);
            if watched.live.as_ref().is_some_and(has_failed) {
                watched.live = None;
            }
            watched.report_loss(&self.events);
        }
    }

    /// Needed because PulseAudio may move a stream to another device instead of reporting an error.
    fn check_devices(&mut self) {
        // A failed listing says nothing about the devices.
        let Some(present) = (self.present)() else {
            return;
        };
        for watched in &mut self.watched {
            let is_present = present.contains(&watched.id);
            if !is_present {
                watched.live = None;
            }
            watched.report_loss(&self.events);
            if is_present && watched.live.is_none() && watched.is_known_lost {
                watched.reopen(&mut self.open, &self.events);
            }
        }
    }
}

impl<S> Watched<S> {
    /// With a full queue, tries again the next time.
    fn report_loss(&mut self, events: &SyncSender<SourceEvent>) {
        if self.live.is_none() && !self.is_known_lost {
            let lost = SourceEvent::Lost { kind: self.kind };
            self.is_known_lost = events.try_send(lost).is_ok();
            self.has_logged_error = false;
        }
    }

    fn reopen(&mut self, open: &mut Open<S>, events: &SyncSender<SourceEvent>) {
        match open(self.kind, &self.id) {
            // If it does not fit the queue, the stream is dropped and opened again later.
            Ok((source, live)) => {
                if events.try_send(SourceEvent::Returned(source)).is_ok() {
                    self.live = Some(live);
                    self.is_known_lost = false;
                }
            }
            // It may be listed a little before it is ready.
            Err(error) => {
                if !std::mem::replace(&mut self.has_logged_error, true) {
                    eprintln!("Could not open {} again: {error}", self.id);
                }
            }
        }
    }
}

/// Runs a `Supervisor` until dropped.
struct Watcher {
    stop: Arc<AtomicBool>,
    wake: SyncSender<()>,
    thread: Option<JoinHandle<()>>,
}

impl Watcher {
    /// A message in `woken` checks the streams at once. `wake` is its other end.
    fn start<S: Send + 'static>(
        mut supervisor: Supervisor<S>,
        wake: SyncSender<()>,
        woken: Receiver<()>,
    ) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let stopped = stop.clone();
        let thread = std::thread::spawn(move || loop {
            let is_time = woken.recv_timeout(PRESENCE_INTERVAL).is_err();
            if stopped.load(Ordering::Relaxed) {
                return;
            }
            supervisor.check_streams();
            // Only from time to time, so that a stream that always fails is not opened in a loop.
            if is_time {
                supervisor.check_devices();
            }
        });
        Self {
            stop,
            wake,
            thread: Some(thread),
        }
    }
}

impl Drop for Watcher {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        let _ = self.wake.try_send(());
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn present_devices() -> Option<Vec<String>> {
    let devices = audio_host().and_then(|host| host.devices()).ok()?;
    Some(devices.filter_map(|device| device_id(&device)).collect())
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use super::*;
    use crate::{
        library::Library,
        recorder::{session::Levels, Ending, Recorder, RecorderObserver, RecorderState},
        settings::AudioFormat,
    };

    struct Print;

    impl RecorderObserver for Print {
        fn state_changed(&self, state: &RecorderState) {
            println!("{state:?}");
        }
        fn levels(&self, levels: &Levels) {
            println!("{levels:?}");
        }
        fn notice(&self, message: &str) {
            println!("notice: {message}");
        }
        fn started(&self, title: &str) {
            println!("started {title}");
        }
        fn finished(&self, id: &str, ending: Ending) {
            println!("finished {id}: {ending:?}");
        }
    }

    #[test]
    fn counts_the_blocks_that_do_not_fit_the_queue() {
        let (events, received) = std::sync::mpsc::sync_channel(1);
        let dropped = AtomicU64::new(0);
        for _ in 0..3 {
            let audio = SourceEvent::Audio {
                kind: TrackKind::Microphone,
                samples: vec![0.5],
                at: Instant::now(),
            };
            send_audio(&events, &dropped, audio);
        }
        assert_eq!(received.try_iter().count(), 1);
        assert_eq!(dropped.load(Ordering::Relaxed), 2);
    }

    struct Devices {
        supervisor: Supervisor<()>,
        events: Receiver<SourceEvent>,
        present: Arc<Mutex<Option<Vec<String>>>>,
        can_open: Arc<AtomicBool>,
        /// Of the last stream opened.
        has_failed: Arc<Mutex<Arc<AtomicBool>>>,
    }

    /// One microphone, already open.
    fn devices(queue: usize) -> Devices {
        let (sender, events) = sync_channel(queue);
        let present = Arc::new(Mutex::new(Some(vec!["mic".to_owned()])));
        let can_open = Arc::new(AtomicBool::new(true));
        let has_failed = Arc::new(Mutex::new(Arc::new(AtomicBool::new(false))));
        let (listed, opens, last) = (present.clone(), can_open.clone(), has_failed.clone());
        let mut open: Open<()> = Box::new(move |kind, _| {
            if !opens.load(Ordering::Relaxed) {
                return Err(cpal::Error::new(ErrorKind::DeviceNotAvailable));
            }
            let has_failed = Arc::new(AtomicBool::new(false));
            *last.lock().unwrap() = has_failed.clone();
            let source = Source {
                kind,
                device_name: "Mic".to_owned(),
                sample_rate: 48_000,
                channels: 1,
            };
            let live = Live {
                _stream: (),
                has_failed,
            };
            Ok((source, live))
        });
        let (_, live) = open(TrackKind::Microphone, "mic").unwrap();
        let supervisor = Supervisor {
            watched: vec![Watched {
                kind: TrackKind::Microphone,
                id: "mic".to_owned(),
                live: Some(live),
                is_known_lost: false,
                has_logged_error: false,
            }],
            events: sender,
            present: Box::new(move || listed.lock().unwrap().clone()),
            open,
        };
        Devices {
            supervisor,
            events,
            present,
            can_open,
            has_failed,
        }
    }

    impl Devices {
        fn plug(&self, ids: &[&str]) {
            let ids = ids.iter().map(|id| (*id).to_owned()).collect();
            *self.present.lock().unwrap() = Some(ids);
        }

        /// What was told after looking at the devices.
        fn check(&mut self) -> Vec<&'static str> {
            self.supervisor.check_devices();
            self.told()
        }

        fn told(&self) -> Vec<&'static str> {
            self.events
                .try_iter()
                .map(|event| match event {
                    SourceEvent::Audio { .. } => "audio",
                    SourceEvent::Lost { .. } => "lost",
                    SourceEvent::Returned(_) => "returned",
                })
                .collect()
        }
    }

    #[test]
    fn opens_a_device_again_when_it_returns() {
        let mut devices = devices(8);
        assert!(devices.check().is_empty());
        // Another device does not replace it.
        devices.plug(&["other"]);
        assert_eq!(devices.check(), ["lost"]);
        assert!(devices.check().is_empty());

        // Listed, but not ready yet.
        devices.can_open.store(false, Ordering::Relaxed);
        devices.plug(&["other", "mic"]);
        assert!(devices.check().is_empty());
        devices.can_open.store(true, Ordering::Relaxed);
        assert_eq!(devices.check(), ["returned"]);
        assert!(devices.check().is_empty());
    }

    #[test]
    fn a_failed_listing_loses_nothing() {
        let mut devices = devices(8);
        *devices.present.lock().unwrap() = None;
        assert!(devices.check().is_empty());
    }

    #[test]
    fn opens_again_a_stream_that_failed() {
        let mut devices = devices(8);
        for _ in 0..2 {
            let has_failed = devices.has_failed.lock().unwrap().clone();
            has_failed.store(true, Ordering::Relaxed);
            devices.supervisor.check_streams();
            assert_eq!(devices.told(), ["lost"]);
            assert_eq!(devices.check(), ["returned"]);
        }
    }

    #[test]
    fn a_full_queue_delays_the_news() {
        let mut devices = devices(1);
        let audio = || SourceEvent::Audio {
            kind: TrackKind::Microphone,
            samples: Vec::new(),
            at: Instant::now(),
        };
        let events = devices.supervisor.events.clone();
        events.send(audio()).unwrap();
        devices.plug(&[]);
        assert_eq!(devices.check(), ["audio"]);
        assert_eq!(devices.check(), ["lost"]);

        events.send(audio()).unwrap();
        devices.plug(&["mic"]);
        assert_eq!(devices.check(), ["audio"]);
        assert_eq!(devices.check(), ["returned"]);
    }

    #[test]
    fn repeats_an_xrun_in_the_log_except_on_windows() {
        let mut has_logged_xrun = false;
        let mut logs = |kind| must_log(kind, &mut has_logged_xrun);
        assert!(logs(ErrorKind::Xrun));
        assert_eq!(logs(ErrorKind::Xrun), !cfg!(target_os = "windows"));
        for _ in 0..2 {
            assert!(logs(ErrorKind::DeviceNotAvailable));
        }
    }

    #[test]
    fn refuses_formats_it_cannot_convert() {
        let mut samples = [0i16, i16::MIN];
        let data = unsafe {
            Data::from_parts(
                samples.as_mut_ptr().cast(),
                samples.len(),
                SampleFormat::I16,
            )
        };
        let convert = converter(SampleFormat::I16).unwrap();
        assert_eq!(convert(&data), Some(vec![0.0, -1.0]));

        for format in [SampleFormat::I8, SampleFormat::I64, SampleFormat::U32] {
            let error = converter(format).unwrap_err();
            assert_eq!(error.kind(), ErrorKind::UnsupportedConfig);
        }
    }

    /// Needs a machine with audio devices:
    /// `cargo test records_real_devices -- --ignored --nocapture`.
    /// `GRISKA_OUTPUT` picks an output by id, instead of the default one.
    #[test]
    #[ignore]
    fn records_real_devices() {
        let host = audio_host().unwrap();
        let request = Request {
            microphone_id: host.default_input_device().as_ref().and_then(device_id),
            system_id: std::env::var("GRISKA_OUTPUT")
                .ok()
                .or_else(|| host.default_output_device().as_ref().and_then(device_id)),
        };
        println!("{request:?}");
        let dir = tempfile::tempdir().unwrap();
        let library = Library::new(dir.path().join("recordings"));
        let recorder = Recorder::new(
            library.clone(),
            Arc::new(Print),
            Box::new(open_sources),
            Box::new(|_| Ok(u64::MAX)),
        );

        recorder.start(request, AudioFormat::Wav, "").unwrap();
        std::thread::sleep(Duration::from_secs(5));
        recorder.stop();

        let metadata = library.list().remove(0).metadata;
        println!("{metadata:#?}");
        assert!((metadata.duration_seconds - 5.0).abs() < 0.2);
        assert_eq!(metadata.tracks.len(), 2);
    }
}
