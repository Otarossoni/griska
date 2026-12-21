//! Opens the real devices and turns what they send into `SourceEvent`s.

use std::{
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc::{SyncSender, TrySendError},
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
    let mut streams = Vec::new();
    let mut watched = Vec::new();
    let dropped = Arc::new(AtomicU64::new(0));

    for (kind, id) in wanted {
        let Some(id) = id else { continue };
        match open_source(kind, id, events.clone(), dropped.clone()) {
            Ok((source, stream)) => {
                sources.push(source);
                streams.push(stream);
                watched.push((kind, id.clone()));
            }
            Err(error) => {
                eprintln!("Could not open {id}: {error}");
                failed.push(kind);
            }
        }
    }

    Opened {
        sources,
        failed,
        dropped,
        streams: Box::new((streams, Watcher::start(watched, events))),
    }
}

fn open_source(
    kind: TrackKind,
    id: &str,
    events: SyncSender<SourceEvent>,
    dropped: Arc<AtomicU64>,
) -> Result<(Source, cpal::Stream), cpal::Error> {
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
    let on_error = {
        let events = events.clone();
        let mut has_logged_xrun = false;
        move |error: cpal::Error| {
            if must_log(error.kind(), &mut has_logged_xrun) {
                eprintln!("Audio stream error: {error}");
            }
            if is_fatal(error.kind()) {
                let _ = events.try_send(SourceEvent::Lost { kind });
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
    Ok((source, stream))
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

/// Reports devices that disappear. Needed because PulseAudio may move a stream to another
/// device instead of reporting an error.
struct Watcher {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Watcher {
    fn start(watched: Vec<(TrackKind, String)>, events: SyncSender<SourceEvent>) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let stopped = stop.clone();
        let thread = std::thread::spawn(move || {
            while !stopped.load(Ordering::Relaxed) {
                std::thread::park_timeout(PRESENCE_INTERVAL);
                // A failed listing says nothing about the devices.
                let Ok(present) = audio_host().and_then(|host| host.devices()) else {
                    continue;
                };
                let present: Vec<_> = present.filter_map(|device| device_id(&device)).collect();
                for (kind, id) in &watched {
                    if !present.contains(id) {
                        let _ = events.try_send(SourceEvent::Lost { kind: *kind });
                    }
                }
            }
        });
        Self {
            stop,
            thread: Some(thread),
        }
    }
}

impl Drop for Watcher {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            thread.thread().unpark();
            let _ = thread.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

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
