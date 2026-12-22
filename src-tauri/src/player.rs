//! Plays the tracks of a recording together. Done here, and not in the webview, so that
//! both tracks leave through the same stream and never drift apart.

use std::{
    collections::VecDeque,
    fs::File,
    io::{self, BufReader},
    path::Path,
    sync::{
        atomic::{AtomicBool, AtomicU32, Ordering},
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

use crate::i18n::tr;
use crate::{
    audio::{audio_host, is_fatal},
    library::TrackKind,
    stretch::{Frame, Stretcher},
    wav::SAMPLE_RATE,
};

/// Audio decoded ahead of time: 200 ms.
const QUEUE_FRAMES: usize = SAMPLE_RATE as usize / 5;
/// Change of volume per frame. Going from silence to full takes 40 ms, without clicks.
const GAIN_STEP: f32 = 1.0 / (SAMPLE_RATE / 25) as f32;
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

    /// In samples. Known from the header, without reading the audio.
    pub fn length(&self) -> u64 {
        self.length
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

    /// Loudest amplitude of each of the `bars` equal parts of the track.
    pub fn peaks(&mut self, bars: usize) -> io::Result<Vec<f32>> {
        let mut peaks = vec![0.0f32; bars];
        let mut block = vec![0.0; SAMPLE_RATE as usize];
        loop {
            let start = self.position;
            let len = self.read(&mut block)?;
            if len == 0 {
                return Ok(peaks);
            }
            for (frame, sample) in (start..).zip(&block[..len]) {
                let peak = &mut peaks[(frame * bars as u64 / self.length) as usize];
                *peak = peak.max(sample.abs());
            }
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

/// Volume of each track. Applied when the audio leaves, so that changes are heard right away
/// and the audio that waits in the queue is left alone.
#[derive(Default)]
struct Gains([AtomicU32; 2]);

impl Gains {
    fn set(&self, track: usize, gain: f32) {
        self.0[track].store(gain.to_bits(), Ordering::Relaxed);
    }

    fn get(&self) -> Frame {
        [0, 1].map(|track| f32::from_bits(self.0[track].load(Ordering::Relaxed)))
    }
}

/// Sums the tracks, taking `gains` one step towards `target`.
fn mix(frame: Frame, gains: &mut Frame, target: Frame) -> f32 {
    for (gain, target) in gains.iter_mut().zip(target) {
        *gain += (target - *gain).clamp(-GAIN_STEP, GAIN_STEP);
    }
    (frame[0] * gains[0] + frame[1] * gains[1]).clamp(-1.0, 1.0)
}

/// Reads the tracks together. Muted ones keep advancing, so they come back in the right place.
pub struct Mixer {
    tracks: Vec<MixerTrack>,
    volume: f32,
    gains: Arc<Gains>,
    scratch: Vec<f32>,
}

struct MixerTrack {
    kind: TrackKind,
    reader: TrackReader,
    is_muted: bool,
    volume: f32,
}

impl Mixer {
    pub fn new(tracks: Vec<(TrackKind, TrackReader)>) -> Self {
        let mixer = Self {
            tracks: tracks
                .into_iter()
                // There is one for each kind.
                .take(2)
                .map(|(kind, reader)| MixerTrack {
                    kind,
                    reader,
                    is_muted: false,
                    volume: 1.0,
                })
                .collect(),
            volume: 1.0,
            gains: Arc::default(),
            scratch: Vec::new(),
        };
        mixer.update_gains();
        mixer
    }

    /// Returns the length of the longest track read, which is 0 at the end.
    pub fn read(&mut self, out: &mut [Frame]) -> io::Result<usize> {
        out.fill([0.0; 2]);
        self.scratch.resize(out.len(), 0.0);
        let mut longest = 0;
        for (index, track) in self.tracks.iter_mut().enumerate() {
            let len = track.reader.read(&mut self.scratch)?;
            longest = longest.max(len);
            for (target, sample) in out.iter_mut().zip(&self.scratch[..len]) {
                target[index] = *sample;
            }
        }
        Ok(longest)
    }

    fn update_gains(&self) {
        for (index, track) in self.tracks.iter().enumerate() {
            let gain = if track.is_muted { 0.0 } else { track.volume };
            self.gains.set(index, gain * self.volume);
        }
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
        self.update_gains();
    }

    /// From 0 to 1.
    pub fn set_volume(&mut self, volume: f32) {
        self.volume = volume.clamp(0.0, 1.0);
        self.update_gains();
    }

    /// From 0 to 1, on top of the volume of the whole.
    pub fn set_track_volume(&mut self, kind: TrackKind, volume: f32) {
        for track in &mut self.tracks {
            if track.kind == kind {
                track.volume = volume.clamp(0.0, 1.0);
            }
        }
        self.update_gains();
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
    /// From 0 to 1.
    pub volume: f32,
    pub track_volumes: Vec<(TrackKind, f32)>,
    pub speed: f32,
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
    SetVolume(f32),
    SetTrackVolume(TrackKind, f32),
    SetSpeed(f32),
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

    pub fn set_volume(&self, volume: f32) {
        self.send(Command::SetVolume(volume));
    }

    pub fn set_track_volume(&self, kind: TrackKind, volume: f32) {
        self.send(Command::SetTrackVolume(kind, volume));
    }

    pub fn set_speed(&self, speed: f32) {
        self.send(Command::SetSpeed(speed));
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
    stretcher: Stretcher,
    /// Exists only while playing, to release the device when paused.
    output: Option<Output>,
}

impl Playback {
    /// Frames of the recording that were decoded but not heard.
    fn queued(&self) -> u64 {
        let queued = self.output.as_ref().map_or(0, Output::queued);
        (queued as f32 * self.stretcher.speed()) as u64 + self.stretcher.pending() as u64
    }

    fn state(&self) -> PlayerState {
        let queued = self.queued();
        PlayerState {
            id: Some(self.id.clone()),
            is_playing: self.output.is_some(),
            position_seconds: to_seconds(self.position.saturating_sub(queued)),
            duration_seconds: to_seconds(self.mixer.length()),
            muted: self.mixer.muted(),
            volume: self.mixer.volume,
            track_volumes: self
                .mixer
                .tracks
                .iter()
                .map(|track| (track.kind, track.volume))
                .collect(),
            speed: self.stretcher.speed(),
        }
    }

    fn seek(&mut self, frame: u64) -> io::Result<()> {
        if let Some(output) = &self.output {
            output.clear();
        }
        self.stretcher.clear();
        self.position = frame.min(self.mixer.length());
        self.mixer.seek(self.position)
    }

    /// Drops what was decoded but not heard, so that changes apply right away.
    fn rewind_queue(&mut self) -> io::Result<()> {
        let queued = self.queued();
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

        let missing = QUEUE_FRAMES.saturating_sub(output.queued());
        let mut block = vec![[0.0; 2]; (missing as f32 * self.stretcher.speed()) as usize];
        let len = self.mixer.read(&mut block)?;
        self.position += len as u64;
        output.push(&self.stretcher.push(&block[..len]));
        if len < block.len() {
            output.push(&self.stretcher.finish());
        }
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
                    stretcher: Stretcher::new(1.0),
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
            observer.failed(tr().playback_failed);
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
            playback.output =
                Some(Output::open(playback.mixer.gains.clone()).map_err(io::Error::other)?);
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
            playback.mixer.set_muted(kind, muted);
            playback.fill()
        }
        Command::SetVolume(volume) => {
            playback.mixer.set_volume(volume);
            playback.fill()
        }
        Command::SetTrackVolume(kind, volume) => {
            playback.mixer.set_track_volume(kind, volume);
            playback.fill()
        }
        Command::SetSpeed(speed) => {
            playback.rewind_queue()?;
            playback.stretcher = Stretcher::new((speed.clamp(0.5, 2.0) * 4.0).round() / 4.0);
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
    queue: Arc<Mutex<VecDeque<Frame>>>,
    is_broken: Arc<AtomicBool>,
    _stream: cpal::Stream,
}

impl Output {
    fn open(volumes: Arc<Gains>) -> Result<Self, cpal::Error> {
        let device = audio_host()?
            .default_output_device()
            .ok_or_else(|| cpal::Error::new(cpal::ErrorKind::DeviceNotAvailable))?;
        let channels = device.default_output_config()?.channels();
        let config = output_config(channels);

        let queue = Arc::new(Mutex::new(VecDeque::with_capacity(QUEUE_FRAMES)));
        let is_broken = Arc::new(AtomicBool::new(false));
        let source = queue.clone();
        let mut gains = volumes.get();
        let broken = is_broken.clone();
        let stream = device.build_output_stream(
            config,
            move |out: &mut [f32], _: &cpal::OutputCallbackInfo| {
                let mut queue = source.lock().unwrap_or_else(PoisonError::into_inner);
                let target = volumes.get();
                for frame in out.chunks_mut(usize::from(channels)) {
                    let next = queue.pop_front().unwrap_or_default();
                    frame.fill(mix(next, &mut gains, target));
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

    fn lock(&self) -> std::sync::MutexGuard<'_, VecDeque<Frame>> {
        self.queue.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn queued(&self) -> usize {
        self.lock().len()
    }

    fn push(&self, samples: &[Frame]) {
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

    /// What would be played next, once the volumes settle.
    fn hear(mixer: &mut Mixer, len: usize) -> Vec<f32> {
        let mut block = vec![[0.0; 2]; len];
        let len = mixer.read(&mut block).unwrap();
        let target = mixer.gains.get();
        let mut gains = target;
        block[..len]
            .iter()
            .map(|frame| mix(*frame, &mut gains, target))
            .collect()
    }

    #[test]
    fn volume_changes_are_gradual_and_quick() {
        let mut gains = [1.0, 1.0];
        let heard: Vec<f32> = (0..SAMPLE_RATE / 20)
            .map(|_| mix([0.5, 0.0], &mut gains, [0.0, 1.0]))
            .collect();
        let jump = heard.windows(2).map(|w| w[0] - w[1]).fold(0.0, f32::max);
        assert!(0.5 - heard[0] < 0.001 && jump < 0.001, "jump of {jump}");
        assert_eq!(heard.last(), Some(&0.0));
        assert_eq!(gains, [0.0, 1.0]);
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
        let out = hear(&mut mixer, 30);
        assert_eq!(out.len(), 20);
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
        let out = hear(&mut mixer, 10_000);
        assert_eq!(out.len(), 10_000);
        assert!(out.iter().all(|sample| *sample == 0.0));
        mixer.set_muted(TrackKind::System, false);
        let out = hear(&mut mixer, 1);
        assert_eq!(out[0], f32::from(audio[10_000]) / 32_768.0);
    }

    #[test]
    fn volumes_multiply() {
        let dir = tempfile::tempdir().unwrap();
        let mut mixer = Mixer::new(vec![
            (
                TrackKind::Microphone,
                constant(dir.path(), "a.wav", 16_384, 10),
            ),
            (TrackKind::System, constant(dir.path(), "b.wav", 8_192, 10)),
        ]);
        mixer.set_volume(0.5);
        mixer.set_track_volume(TrackKind::Microphone, 0.5);
        assert_eq!(hear(&mut mixer, 1)[0], 0.5 * (0.5 * 0.5 + 0.25));
        mixer.set_volume(7.0);
        mixer.set_track_volume(TrackKind::System, -1.0);
        assert_eq!(hear(&mut mixer, 1)[0], 0.25);
    }

    #[test]
    fn peaks_share_one_scale() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.wav");
        write(&path, &[0, 0, -100, 0, 0, 0, 50, 0]);
        let loud = TrackReader::open(&path).unwrap().peaks(4).unwrap();
        assert_eq!(loud, [0.0, 100.0 / 32_768.0, 0.0, 50.0 / 32_768.0]);
        write(&path, &[]);
        let empty = TrackReader::open(&path).unwrap().peaks(4).unwrap();
        assert_eq!(empty, [0.0; 4]);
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
