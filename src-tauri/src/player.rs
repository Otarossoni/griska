//! Plays the tracks of a recording together. Done here, and not in the webview, so that
//! both tracks leave through the same stream and never drift apart.

use std::{
    collections::VecDeque,
    fs::File,
    io::{self, BufReader},
    path::Path,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, RecvTimeoutError, Sender},
        Arc, Mutex, PoisonError,
    },
    time::{Duration, Instant},
};

use cpal::{
    traits::{DeviceTrait, HostTrait, StreamTrait},
    BufferSize, StreamConfig,
};
use flac_codec::{decode::FlacSampleReader, metadata::Metadata as _};
use hound::WavReader;
use serde::Serialize;

use crate::{
    audio::{audio_host, is_fatal},
    library::TrackKind,
    wav::SAMPLE_RATE,
};

/// Audio decoded ahead of time: 200 ms.
const QUEUE_FRAMES: usize = SAMPLE_RATE as usize / 5;
const FILL_INTERVAL: Duration = Duration::from_millis(20);
const REPORT_INTERVAL: Duration = Duration::from_millis(100);
const OPEN_TIMEOUT: Duration = Duration::from_secs(5);

/// One track, in WAV or FLAC according to its extension.
pub struct TrackReader {
    decoder: Decoder,
    position: u64,
    length: u64,
}

enum Decoder {
    Wav(WavReader<BufReader<File>>),
    Flac(FlacSampleReader<BufReader<File>>),
}

impl TrackReader {
    pub fn open(path: &Path) -> io::Result<Self> {
        let is_flac = path
            .extension()
            .is_some_and(|extension| extension == "flac");
        let (decoder, length) = if is_flac {
            let file = BufReader::new(File::open(path)?);
            let reader = FlacSampleReader::new_seekable(file).map_err(io::Error::other)?;
            let length = reader.total_samples().unwrap_or(0);
            (Decoder::Flac(reader), length)
        } else {
            let reader = WavReader::open(path).map_err(io::Error::other)?;
            let length = u64::from(reader.duration());
            (Decoder::Wav(reader), length)
        };
        Ok(Self {
            decoder,
            position: 0,
            length,
        })
    }

    /// Going beyond the end is the same as going to the end.
    pub fn seek(&mut self, frame: u64) -> io::Result<()> {
        self.position = frame.min(self.length);
        if self.position == self.length {
            return Ok(());
        }
        match &mut self.decoder {
            Decoder::Wav(reader) => reader.seek(self.position as u32),
            Decoder::Flac(reader) => reader.seek(self.position).map_err(io::Error::other),
        }
    }

    /// Returns less than asked only at the end.
    pub fn read(&mut self, out: &mut [f32]) -> io::Result<usize> {
        let wanted = out.len().min((self.length - self.position) as usize);
        let mut done = 0;

        match &mut self.decoder {
            Decoder::Wav(reader) => {
                for sample in reader.samples::<i16>().take(wanted) {
                    out[done] = to_f32(i32::from(sample.map_err(io::Error::other)?));
                    done += 1;
                }
            }
            Decoder::Flac(reader) => {
                while done < wanted {
                    let decoded = reader.fill_buf().map_err(io::Error::other)?;
                    let len = decoded.len().min(wanted - done);
                    if len == 0 {
                        break;
                    }
                    for (target, sample) in out[done..].iter_mut().zip(&decoded[..len]) {
                        *target = to_f32(*sample);
                    }
                    reader.consume(len);
                    done += len;
                }
            }
        }
        self.position += done as u64;
        Ok(done)
    }
}

fn to_f32(sample: i32) -> f32 {
    sample as f32 / 32_768.0
}

/// Sums the tracks. Muted ones keep advancing, so they come back in the right place.
pub struct Mixer {
    tracks: Vec<MixerTrack>,
    scratch: Vec<f32>,
}

struct MixerTrack {
    kind: TrackKind,
    reader: TrackReader,
    is_muted: bool,
}

impl Mixer {
    pub fn new(tracks: Vec<(TrackKind, TrackReader)>) -> Self {
        Self {
            tracks: tracks
                .into_iter()
                .map(|(kind, reader)| MixerTrack {
                    kind,
                    reader,
                    is_muted: false,
                })
                .collect(),
            scratch: Vec::new(),
        }
    }

    /// Returns the length of the longest track read, which is 0 at the end.
    pub fn read(&mut self, out: &mut [f32]) -> io::Result<usize> {
        out.fill(0.0);
        self.scratch.resize(out.len(), 0.0);
        let mut longest = 0;
        for track in &mut self.tracks {
            let len = track.reader.read(&mut self.scratch)?;
            longest = longest.max(len);
            if !track.is_muted {
                for (target, sample) in out.iter_mut().zip(&self.scratch[..len]) {
                    *target = (*target + sample).clamp(-1.0, 1.0);
                }
            }
        }
        Ok(longest)
    }

    pub fn seek(&mut self, frame: u64) -> io::Result<()> {
        self.tracks
            .iter_mut()
            .try_for_each(|track| track.reader.seek(frame))
    }

    pub fn set_muted(&mut self, kind: TrackKind, muted: bool) {
        for track in &mut self.tracks {
            if track.kind == kind {
                track.is_muted = muted;
            }
        }
    }

    fn muted(&self) -> Vec<TrackKind> {
        self.tracks
            .iter()
            .filter(|track| track.is_muted)
            .map(|track| track.kind)
            .collect()
    }

    fn length(&self) -> u64 {
        self.tracks
            .iter()
            .map(|track| track.reader.length)
            .max()
            .unwrap_or(0)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerState {
    /// Recording that is loaded, if any.
    pub id: Option<String>,
    pub is_playing: bool,
    pub position_seconds: f64,
    pub duration_seconds: f64,
    pub muted: Vec<TrackKind>,
}

pub trait PlayerObserver: Send {
    fn state_changed(&self, state: &PlayerState);
    fn failed(&self, message: &str);
}

enum Command {
    Load(String, Mixer),
    Play,
    Pause,
    Seek(f64),
    SetMuted(TrackKind, bool),
    /// Answers once the audio device is released.
    Close(Sender<()>),
}

/// Remote control of the thread that plays.
pub struct Player {
    commands: Mutex<Sender<Command>>,
}

impl Player {
    pub fn new(observer: impl PlayerObserver + 'static) -> Self {
        let (commands, received) = mpsc::channel();
        std::thread::spawn(move || run(&received, &observer));
        Self {
            commands: Mutex::new(commands),
        }
    }

    pub fn load(&self, id: String, mixer: Mixer) {
        self.send(Command::Load(id, mixer));
    }

    pub fn play(&self) {
        self.send(Command::Play);
    }

    pub fn pause(&self) {
        self.send(Command::Pause);
    }

    pub fn seek(&self, seconds: f64) {
        self.send(Command::Seek(seconds));
    }

    pub fn set_muted(&self, kind: TrackKind, muted: bool) {
        self.send(Command::SetMuted(kind, muted));
    }

    pub fn close(&self) {
        let (done, closed) = mpsc::channel();
        self.send(Command::Close(done));
        let _ = closed.recv();
    }

    fn send(&self, command: Command) {
        let _ = self
            .commands
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .send(command);
    }
}

struct Playback {
    id: String,
    mixer: Mixer,
    /// Next frame to decode.
    position: u64,
    /// Exists only while playing, to release the device when paused.
    output: Option<Output>,
}

impl Playback {
    fn state(&self) -> PlayerState {
        let queued = self.output.as_ref().map_or(0, Output::queued) as u64;
        PlayerState {
            id: Some(self.id.clone()),
            is_playing: self.output.is_some(),
            position_seconds: to_seconds(self.position.saturating_sub(queued)),
            duration_seconds: to_seconds(self.mixer.length()),
            muted: self.mixer.muted(),
        }
    }

    fn seek(&mut self, frame: u64) -> io::Result<()> {
        if let Some(output) = &self.output {
            output.clear();
        }
        self.position = frame.min(self.mixer.length());
        self.mixer.seek(self.position)
    }

    /// Drops what was decoded but not heard, so that changes apply right away.
    fn rewind_queue(&mut self) -> io::Result<()> {
        let queued = self.output.as_ref().map_or(0, Output::queued) as u64;
        self.seek(self.position.saturating_sub(queued))
    }

    fn pause(&mut self) -> io::Result<()> {
        self.rewind_queue()?;
        self.output = None;
        Ok(())
    }

    /// Keeps the queue full. At the end, stops and goes back to the beginning.
    fn fill(&mut self) -> io::Result<()> {
        let Some(output) = &self.output else {
            return Ok(());
        };
        if output.is_broken.load(Ordering::Relaxed) {
            self.pause()?;
            return Err(io::Error::other("the audio output stopped"));
        }

        let mut block = vec![0.0; QUEUE_FRAMES.saturating_sub(output.queued())];
        let len = self.mixer.read(&mut block)?;
        self.position += len as u64;
        output.push(&block[..len]);
        if len == 0 && output.queued() == 0 && !block.is_empty() {
            self.output = None;
            self.seek(0)?;
        }
        Ok(())
    }
}

fn run(commands: &Receiver<Command>, observer: &dyn PlayerObserver) {
    let mut playback: Option<Playback> = None;
    let mut last_report = Instant::now();

    loop {
        let is_playing = playback.as_ref().is_some_and(|p| p.output.is_some());
        let command = if is_playing {
            match commands.recv_timeout(FILL_INTERVAL) {
                Ok(command) => Some(command),
                Err(RecvTimeoutError::Timeout) => None,
                Err(RecvTimeoutError::Disconnected) => return,
            }
        } else {
            match commands.recv() {
                Ok(command) => Some(command),
                Err(_) => return,
            }
        };

        let has_command = command.is_some();
        let result = match (command, &mut playback) {
            (Some(Command::Load(id, mixer)), _) => {
                playback = Some(Playback {
                    id,
                    mixer,
                    position: 0,
                    output: None,
                });
                Ok(())
            }
            (Some(Command::Close(done)), _) => {
                playback = None;
                let _ = done.send(());
                Ok(())
            }
            (Some(command), Some(playback)) => apply(command, playback),
            (None, Some(playback)) => playback.fill(),
            (_, None) => Ok(()),
        };

        if let Err(error) = result {
            eprintln!("Playback failed: {error}");
            if let Some(playback) = &mut playback {
                playback.output = None;
            }
            observer.failed("Não foi possível tocar a gravação.");
        }

        let is_playing_now = playback.as_ref().is_some_and(|p| p.output.is_some());
        if has_command || is_playing != is_playing_now || last_report.elapsed() >= REPORT_INTERVAL {
            last_report = Instant::now();
            let state = playback.as_ref().map(Playback::state).unwrap_or_default();
            observer.state_changed(&state);
        }
    }
}

fn apply(command: Command, playback: &mut Playback) -> io::Result<()> {
    match command {
        Command::Play if playback.output.is_none() => {
            playback.output = Some(Output::open().map_err(io::Error::other)?);
            playback.fill()
        }
        Command::Pause => playback.pause(),
        Command::Seek(seconds) => {
            // A cast from a negative or invalid number gives 0.
            playback.seek((seconds * f64::from(SAMPLE_RATE)) as u64)?;
            // Right away, or the empty queue would be heard as a gap.
            playback.fill()
        }
        Command::SetMuted(kind, muted) => {
            playback.rewind_queue()?;
            playback.mixer.set_muted(kind, muted);
            playback.fill()
        }
        Command::Play | Command::Load(..) | Command::Close(_) => Ok(()),
    }
}

fn to_seconds(frames: u64) -> f64 {
    frames as f64 / f64::from(SAMPLE_RATE)
}

fn output_config(channels: u16) -> StreamConfig {
    StreamConfig {
        channels,
        sample_rate: SAMPLE_RATE,
        // PulseAudio would hold 2 seconds by default, and muting or pausing would only be
        // heard after that. Other systems already use small buffers.
        buffer_size: if cfg!(target_os = "linux") {
            BufferSize::Fixed(SAMPLE_RATE / 25)
        } else {
            BufferSize::Default
        },
    }
}

/// The default output of the system, fed from a queue.
struct Output {
    queue: Arc<Mutex<VecDeque<f32>>>,
    is_broken: Arc<AtomicBool>,
    _stream: cpal::Stream,
}

impl Output {
    fn open() -> Result<Self, cpal::Error> {
        let device = audio_host()?
            .default_output_device()
            .ok_or_else(|| cpal::Error::new(cpal::ErrorKind::DeviceNotAvailable))?;
        let channels = device.default_output_config()?.channels();
        let config = output_config(channels);

        let queue = Arc::new(Mutex::new(VecDeque::with_capacity(QUEUE_FRAMES)));
        let is_broken = Arc::new(AtomicBool::new(false));
        let source = queue.clone();
        let broken = is_broken.clone();
        let stream = device.build_output_stream(
            config,
            move |out: &mut [f32], _: &cpal::OutputCallbackInfo| {
                let mut queue = source.lock().unwrap_or_else(PoisonError::into_inner);
                for frame in out.chunks_mut(usize::from(channels)) {
                    frame.fill(queue.pop_front().unwrap_or(0.0));
                }
            },
            move |error: cpal::Error| {
                eprintln!("Audio output error: {error}");
                if is_fatal(error.kind()) {
                    broken.store(true, Ordering::Relaxed);
                }
            },
            Some(OPEN_TIMEOUT),
        )?;
        stream.play()?;
        Ok(Self {
            queue,
            is_broken,
            _stream: stream,
        })
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, VecDeque<f32>> {
        self.queue.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn queued(&self) -> usize {
        self.lock().len()
    }

    fn push(&self, samples: &[f32]) {
        self.lock().extend(samples);
    }

    fn clear(&self) {
        self.lock().clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{convert::encode, wav::test_support::write};

    fn ramp(len: usize) -> Vec<i16> {
        (0..len).map(|i| (i % 30_000) as i16).collect()
    }

    /// The same audio as WAV and as FLAC.
    fn both(samples: &[i16]) -> (tempfile::TempDir, Vec<TrackReader>) {
        let dir = tempfile::tempdir().unwrap();
        let (wav, flac) = (dir.path().join("a.wav"), dir.path().join("a.flac"));
        write(&wav, samples);
        encode(&wav, &flac).unwrap();
        let readers = vec![
            TrackReader::open(&wav).unwrap(),
            TrackReader::open(&flac).unwrap(),
        ];
        (dir, readers)
    }

    fn constant(dir: &Path, name: &str, value: i16, len: usize) -> TrackReader {
        let path = dir.join(name);
        write(&path, &vec![value; len]);
        TrackReader::open(&path).unwrap()
    }

    #[test]
    fn reads_wav_and_flac_identically() {
        let audio = ramp(100_000);
        let (_dir, readers) = both(&audio);
        for mut reader in readers {
            let mut out = vec![0.0; 120_000];
            assert_eq!(reader.read(&mut out).unwrap(), 100_000);
            assert!(out
                .iter()
                .zip(&audio)
                .all(|(a, b)| *a == f32::from(*b) / 32_768.0));
            assert_eq!(reader.read(&mut out).unwrap(), 0);
        }
    }

    #[test]
    fn seek_lands_on_the_exact_frame() {
        let audio = ramp(100_000);
        let (_dir, readers) = both(&audio);
        for mut reader in readers {
            let mut out = [0.0; 1];
            for frame in [50_001, 3, 99_999, 4_096, 0] {
                reader.seek(frame).unwrap();
                assert_eq!(reader.read(&mut out).unwrap(), 1);
                assert_eq!(out[0], f32::from(audio[frame as usize]) / 32_768.0);
            }
            for frame in [100_000, 1_000_000] {
                reader.seek(frame).unwrap();
                assert_eq!(reader.read(&mut out).unwrap(), 0);
            }
            reader.seek(10).unwrap();
            assert_eq!(reader.read(&mut out).unwrap(), 1);
        }
    }

    #[test]
    fn mixes_and_clamps() {
        let dir = tempfile::tempdir().unwrap();
        let mut mixer = Mixer::new(vec![
            (
                TrackKind::Microphone,
                constant(dir.path(), "a.wav", 26_214, 10),
            ),
            (TrackKind::System, constant(dir.path(), "b.wav", 26_214, 20)),
        ]);
        let mut out = [0.0; 30];
        assert_eq!(mixer.read(&mut out).unwrap(), 20);
        assert_eq!(out[0], 1.0);
        assert!((out[15] - 0.8).abs() < 0.001);
    }

    #[test]
    fn muted_track_stays_in_sync() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.wav");
        let audio = ramp(20_000);
        write(&path, &audio);
        let reader = TrackReader::open(&path).unwrap();
        let mut mixer = Mixer::new(vec![(TrackKind::System, reader)]);

        mixer.set_muted(TrackKind::System, true);
        let mut out = [0.5; 10_000];
        assert_eq!(mixer.read(&mut out).unwrap(), 10_000);
        assert!(out.iter().all(|sample| *sample == 0.0));
        mixer.set_muted(TrackKind::System, false);
        mixer.read(&mut out).unwrap();
        assert_eq!(out[0], f32::from(audio[10_000]) / 32_768.0);
    }

    /// The server defaults to about 2 seconds, and what it holds can no longer be changed.
    #[test]
    #[cfg(target_os = "linux")]
    fn the_server_holds_little_audio() {
        let BufferSize::Fixed(frames) = output_config(2).buffer_size else {
            panic!("the server would choose");
        };
        // It holds two blocks.
        assert!(2 * frames <= SAMPLE_RATE / 10);
    }
}
