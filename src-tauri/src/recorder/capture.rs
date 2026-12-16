//! Opens the real devices and turns what they send into `SourceEvent`s.

use std::{
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::SyncSender,
        Arc,
    },
    thread::JoinHandle,
    time::{Duration, Instant},
};

use cpal::{
    traits::{DeviceTrait, HostTrait, StreamTrait},
    BufferSize, Data, ErrorKind, FromSample, Sample, SampleFormat, StreamConfig,
};

use super::{session::Source, Opened, Request, SourceEvent};
use crate::{
    audio::{audio_host, device_id},
    library::TrackKind,
    wav::SAMPLE_RATE,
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

    for (kind, id) in wanted {
        let Some(id) = id else { continue };
        match open_source(kind, id, events.clone()) {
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
        streams: Box::new((streams, Watcher::start(watched, events))),
    }
}

fn open_source(
    kind: TrackKind,
    id: &str,
    events: SyncSender<SourceEvent>,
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
    let on_error = {
        let events = events.clone();
        move |error: cpal::Error| {
            eprintln!("Audio stream error: {error}");
            if matches!(
                error.kind(),
                ErrorKind::DeviceNotAvailable
                    | ErrorKind::StreamInvalidated
                    | ErrorKind::HostUnavailable
            ) {
                let _ = events.try_send(SourceEvent::Lost { kind });
            }
        }
    };
    let on_audio = move |data: &Data, _: &cpal::InputCallbackInfo| {
        let at = Instant::now();
        if let Some(samples) = to_f32(data) {
            // With a full queue the block is dropped. The track stays aligned with silence.
            let _ = events.try_send(SourceEvent::Audio { kind, samples, at });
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

/// The audio server converts to what we ask for. Small blocks keep the levels responsive.
#[cfg(target_os = "linux")]
fn capture_config(
    _kind: TrackKind,
    device: &cpal::Device,
) -> Result<(StreamConfig, SampleFormat), cpal::Error> {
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

fn to_f32(data: &Data) -> Option<Vec<f32>> {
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

    match data.sample_format() {
        SampleFormat::F32 => convert::<f32>(data),
        SampleFormat::F64 => convert::<f64>(data),
        SampleFormat::I16 => convert::<i16>(data),
        SampleFormat::I24 => convert::<cpal::I24>(data),
        SampleFormat::I32 => convert::<i32>(data),
        SampleFormat::U8 => convert::<u8>(data),
        SampleFormat::U16 => convert::<u16>(data),
        _ => None,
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
        recorder::{session::Levels, Recorder, RecorderObserver, RecorderState},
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
        fn finished(&self, id: &str) {
            println!("finished {id}");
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

        recorder.start(request, AudioFormat::Wav).unwrap();
        std::thread::sleep(Duration::from_secs(5));
        recorder.stop();

        let metadata = library.list().remove(0).metadata;
        println!("{metadata:#?}");
        assert!((metadata.duration_seconds - 5.0).abs() < 0.2);
        assert_eq!(metadata.tracks.len(), 2);
    }
}
