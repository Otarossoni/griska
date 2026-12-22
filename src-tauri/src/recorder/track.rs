use std::{
    io,
    path::{Path, PathBuf},
    time::Duration,
};

use crate::{
    resample::Resampler,
    wav::{WavWriter, SAMPLE_RATE},
};

/// Largest distance accepted between a track and the clock: 100 ms.
pub const MAX_DRIFT_FRAMES: u64 = 4_800;

/// A silent source is only filled in after this long, and never up to the present, so
/// that audio still on its way is not mistaken for excess.
const TICK_PATIENCE_FRAMES: u64 = SAMPLE_RATE as u64;
const TICK_MARGIN_FRAMES: u64 = SAMPLE_RATE as u64 / 2;

/// Length of the blocks whose peaks are kept while recording: 100 ms.
const PEAK_BLOCK_FRAMES: u64 = 4_800;

/// Loudest amplitude of each block of a track, found while it is written. Reading a long file
/// again would make the user wait.
#[derive(Debug, Default)]
pub struct Peaks {
    /// Silence at the end may be missing.
    blocks: Vec<u16>,
    frames: u64,
}

impl Peaks {
    /// `start` is the place of the first sample in the track.
    fn add(&mut self, start: u64, mut samples: &[i16]) {
        let mut position = start;
        while !samples.is_empty() {
            let left = PEAK_BLOCK_FRAMES - position % PEAK_BLOCK_FRAMES;
            let (now, later) = samples.split_at(samples.len().min(left as usize));
            let block = (position / PEAK_BLOCK_FRAMES) as usize;
            if self.blocks.len() <= block {
                self.blocks.resize(block + 1, 0);
            }
            let loudest = now.iter().map(|sample| sample.unsigned_abs()).max();
            self.blocks[block] = self.blocks[block].max(loudest.unwrap_or(0));
            position += now.len() as u64;
            samples = later;
        }
    }

    /// Length of the track.
    pub fn frames(&self) -> u64 {
        self.frames
    }

    /// Peak of each of the `bars` slices of the track. A block belongs to the slice where it
    /// starts, so the track should be much longer than `bars` blocks.
    pub fn bars(&self, bars: usize) -> Vec<u16> {
        let mut peaks = vec![0; bars];
        let starts = (0..self.frames).step_by(PEAK_BLOCK_FRAMES as usize);
        for (start, block) in starts.zip(&self.blocks) {
            let bar = (start * bars as u64 / self.frames) as usize;
            let peak = &mut peaks[bar.min(bars - 1)];
            *peak = (*peak).max(*block);
        }
        peaks
    }
}

/// Writes one audio source to disk, kept in step with the clock of the recording.
pub struct TrackWriter {
    wav: WavWriter,
    resampler: Resampler,
    channels: usize,
    level: f32,
    /// Whether any sample was not zero.
    has_sound: bool,
    peaks: Peaks,
    mono: Vec<f32>,
    resampled: Vec<f32>,
    samples: Vec<i16>,
}

impl TrackWriter {
    pub fn create(path: &Path, input_rate: u32, input_channels: u16) -> io::Result<Self> {
        Ok(Self {
            wav: WavWriter::create(path)?,
            resampler: Resampler::new(input_rate, SAMPLE_RATE)?,
            channels: usize::from(input_channels.max(1)),
            level: 0.0,
            has_sound: false,
            peaks: Peaks::default(),
            mono: Vec::new(),
            resampled: Vec::new(),
            samples: Vec::new(),
        })
    }

    /// The source comes from another stream, which may have another format. What the resampler still
    /// held, a few milliseconds, is dropped: its place in time is already past.
    pub fn change_input(&mut self, input_rate: u32, input_channels: u16) -> io::Result<()> {
        self.resampler = Resampler::new(input_rate, SAMPLE_RATE)?;
        self.channels = usize::from(input_channels.max(1));
        Ok(())
    }

    /// `end` is when the last frame was captured, counted from the start of the recording.
    pub fn push(&mut self, interleaved: &[f32], end: Duration) -> io::Result<()> {
        // Before mixing and rounding, which can turn a faint noise into zeros.
        self.has_sound = self.has_sound
            || interleaved
                .iter()
                .any(|sample| *sample != 0.0 && !sample.is_nan());
        self.mono.clear();
        self.mono
            .extend(interleaved.chunks_exact(self.channels).map(|frame| {
                let sample = frame.iter().sum::<f32>() / frame.len() as f32;
                if sample.is_nan() {
                    0.0
                } else {
                    sample.clamp(-1.0, 1.0)
                }
            }));
        self.level = self
            .mono
            .iter()
            .fold(self.level, |peak, sample| peak.max(sample.abs()));

        self.resampled.clear();
        self.resampler.push(&self.mono, &mut self.resampled)?;

        // Where this block starts according to the clock. Signed: it may be before zero.
        let start = to_frames(end) as i64
            - self.resampler.pending_frames() as i64
            - self.resampled.len() as i64;
        let late = start - self.wav.frames() as i64;

        let mut excess = 0;
        if late > MAX_DRIFT_FRAMES as i64 {
            self.wav.write_silence(late as u64)?;
        } else if late < -(MAX_DRIFT_FRAMES as i64) {
            excess = (-late as usize).min(self.resampled.len());
        }
        self.write_resampled(excess)
    }

    /// Keeps a source that stopped sending audio moving, as silence.
    pub fn tick(&mut self, now: Duration) -> io::Result<()> {
        let now = to_frames(now);
        if now > self.wav.frames() + TICK_PATIENCE_FRAMES {
            self.wav
                .write_silence(now - TICK_MARGIN_FRAMES - self.wav.frames())?;
        }
        Ok(())
    }

    pub fn flush(&mut self) -> io::Result<()> {
        self.wav.flush()
    }

    /// Peak since the last call, from 0 to 1.
    pub fn take_level(&mut self) -> f32 {
        std::mem::take(&mut self.level)
    }

    /// `false` if the source sent nothing but zeros, or nothing at all. Even a quiet room has noise.
    pub fn has_sound(&self) -> bool {
        self.has_sound
    }

    pub fn finish(mut self, total: Duration) -> io::Result<Peaks> {
        self.resampled.clear();
        self.resampler.finish(&mut self.resampled)?;
        self.write_resampled(0)?;
        self.peaks.frames = to_frames(total);
        self.wav.finish(self.peaks.frames)?;
        Ok(self.peaks)
    }

    fn write_resampled(&mut self, skip: usize) -> io::Result<()> {
        self.samples.clear();
        self.samples.extend(
            self.resampled[skip..]
                .iter()
                .map(|sample| (sample * f32::from(i16::MAX)).round() as i16),
        );
        self.peaks.add(self.wav.frames(), &self.samples);
        self.wav.write(&self.samples)
    }

    #[cfg(test)]
    fn frames(&self) -> u64 {
        self.wav.frames()
    }
}

fn to_frames(time: Duration) -> u64 {
    (time.as_secs_f64() * f64::from(SAMPLE_RATE)).round() as u64
}

/// Peak of each of the `bars` slices of all files together, normalized to the loudest.
pub fn waveform(paths: &[PathBuf], bars: usize) -> io::Result<Vec<f32>> {
    let mut peaks = vec![0u16; bars];

    for path in paths {
        let mut reader = hound::WavReader::open(path).map_err(io::Error::other)?;
        let total = reader.len() as usize;
        for (i, sample) in reader.samples::<i16>().enumerate() {
            let peak = &mut peaks[(i * bars / total).min(bars - 1)];
            *peak = (*peak).max(sample.map_err(io::Error::other)?.unsigned_abs());
        }
    }

    Ok(normalize(&peaks))
}

/// The same as `waveform`, from what was found while recording.
pub fn waveform_from_peaks(tracks: &[Peaks], bars: usize) -> Vec<f32> {
    let mut peaks = vec![0; bars];
    for track in tracks {
        for (peak, other) in peaks.iter_mut().zip(track.bars(bars)) {
            *peak = other.max(*peak);
        }
    }
    normalize(&peaks)
}

fn normalize(peaks: &[u16]) -> Vec<f32> {
    let loudest = f32::from(peaks.iter().copied().max().unwrap_or(0).max(1));
    peaks
        .iter()
        .map(|peak| f32::from(*peak) / loudest)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wav::test_support::{read, write};

    const SECOND: usize = SAMPLE_RATE as usize;

    fn file() -> (tempfile::TempDir, PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("audio.wav");
        (dir, path)
    }

    fn seconds(value: f64) -> Duration {
        Duration::from_secs_f64(value)
    }

    #[test]
    fn writes_mono_48k_16_bit() {
        let (_dir, path) = file();
        let mut track = TrackWriter::create(&path, SAMPLE_RATE, 2).unwrap();
        let stereo = [0.5, -0.5, 0.5, 0.5].repeat(SECOND / 2);
        track.push(&stereo, seconds(1.0)).unwrap();
        track.finish(seconds(1.0)).unwrap();

        let samples = read(&path);
        assert_eq!(samples.len(), SECOND);
        assert_eq!(samples[..2], [0, 16_384]);
    }

    #[test]
    fn resamples_44100() {
        let (_dir, path) = file();
        let mut track = TrackWriter::create(&path, 44_100, 1).unwrap();
        let sine: Vec<f32> = (0..441_000)
            .map(|i| (std::f32::consts::TAU * 440.0 * i as f32 / 44_100.0).sin() * 0.5)
            .collect();
        for (i, block) in sine.chunks(441).enumerate() {
            track.push(block, seconds((i + 1) as f64 / 100.0)).unwrap();
        }
        track.finish(seconds(10.0)).unwrap();

        let samples = read(&path);
        assert_eq!(samples.len(), 10 * SECOND);
        let crossings = samples
            .windows(2)
            .filter(|pair| pair[0] < 0 && pair[1] >= 0)
            .count();
        assert!((4_356..=4_444).contains(&crossings), "{crossings}");
    }

    #[test]
    fn fills_a_gap_with_silence() {
        let (_dir, path) = file();
        let mut track = TrackWriter::create(&path, SAMPLE_RATE, 1).unwrap();
        track.push(&vec![0.5; SECOND], seconds(1.0)).unwrap();
        track.push(&vec![0.5; SECOND], seconds(4.0)).unwrap();
        track.finish(seconds(4.0)).unwrap();

        let samples = read(&path);
        assert_eq!(samples.len(), 4 * SECOND);
        assert!(samples[SECOND..3 * SECOND - 4_800].iter().all(|s| *s == 0));
        assert!(samples[3 * SECOND + 4_800..].iter().all(|s| *s != 0));
    }

    #[test]
    fn drops_audio_ahead_of_the_clock() {
        let (_dir, path) = file();
        let mut track = TrackWriter::create(&path, SAMPLE_RATE, 1).unwrap();
        track.push(&vec![0.5; 3 * SECOND], seconds(1.0)).unwrap();
        track.push(&vec![0.5; SECOND], seconds(2.0)).unwrap();
        assert!(track.frames() <= 2 * SAMPLE_RATE as u64 + MAX_DRIFT_FRAMES);
        track.finish(seconds(2.0)).unwrap();
        assert_eq!(read(&path).len(), 2 * SECOND);
    }

    #[test]
    fn drift_stays_bounded() {
        for block_rate in [SECOND as f64 * 1.0012, SECOND as f64 * 0.9988] {
            let (_dir, path) = file();
            let mut track = TrackWriter::create(&path, SAMPLE_RATE, 1).unwrap();
            let block = vec![0.1; SECOND / 10];
            let mut elapsed = 0.0;
            while elapsed < 600.0 {
                elapsed += block.len() as f64 / block_rate;
                track.push(&block, seconds(elapsed)).unwrap();
                let drift = track.frames() as f64 - elapsed * SECOND as f64;
                let limit = MAX_DRIFT_FRAMES as f64 + block.len() as f64;
                assert!(drift.abs() <= limit, "{drift} at {elapsed}");
            }
        }
    }

    #[test]
    fn tick_keeps_a_dead_track_running() {
        let (_dir, path) = file();
        let mut track = TrackWriter::create(&path, SAMPLE_RATE, 1).unwrap();
        track.tick(seconds(10.0)).unwrap();
        assert!(track.frames() >= 9 * SAMPLE_RATE as u64);
        track.finish(seconds(10.0)).unwrap();
        assert_eq!(read(&path).len(), 10 * SECOND);
    }

    #[test]
    fn tick_leaves_room_for_late_audio() {
        let (_dir, path) = file();
        let mut track = TrackWriter::create(&path, SAMPLE_RATE, 1).unwrap();
        track.tick(seconds(0.9)).unwrap();
        assert_eq!(track.frames(), 0);
    }

    #[test]
    fn long_gap_is_filled() {
        let (_dir, path) = file();
        let mut track = TrackWriter::create(&path, SAMPLE_RATE, 1).unwrap();
        track.tick(seconds(1_200.0)).unwrap();
        track.finish(seconds(1_200.0)).unwrap();
        let length = std::fs::metadata(&path).unwrap().len();
        assert_eq!(length, 44 + 1_200 * 96_000);
    }

    #[test]
    fn clamps_out_of_range_samples() {
        let (_dir, path) = file();
        let mut track = TrackWriter::create(&path, SAMPLE_RATE, 1).unwrap();
        track.push(&[2.0, f32::NAN, -2.0], Duration::ZERO).unwrap();
        assert_eq!(track.take_level(), 1.0);
        assert_eq!(track.take_level(), 0.0);
        track.finish(seconds(3.0 / 48_000.0)).unwrap();
        assert_eq!(read(&path), [i16::MAX, 0, -i16::MAX]);
    }

    #[test]
    fn tells_faint_noise_from_digital_silence() {
        let (_dir, path) = file();
        let mut track = TrackWriter::create(&path, SAMPLE_RATE, 2).unwrap();
        track
            .push(&[0.0, -0.0, f32::NAN, 0.0], seconds(0.1))
            .unwrap();
        track.tick(seconds(5.0)).unwrap();
        assert!(!track.has_sound());
        // Too low for 16 bits, and opposite in the two channels.
        track.push(&[1e-7, -1e-7], seconds(5.0)).unwrap();
        assert!(track.has_sound());
        track.finish(seconds(5.0)).unwrap();
        assert!(read(&path).iter().all(|sample| *sample == 0));
    }

    #[test]
    fn waveform_shows_the_loudest_track() {
        let dir = tempfile::tempdir().unwrap();
        let (a, b) = (dir.path().join("a.wav"), dir.path().join("b.wav"));
        write(&a, &[0, 0, 100, 0, 0, 0, 0, 0]);
        write(&b, &[0, 0, 0, 0, 0, 0, -200, 0]);
        assert_eq!(waveform(&[a, b], 4).unwrap(), [0.0, 0.5, 0.0, 1.0]);
    }

    #[test]
    fn peaks_match_the_waveform_of_the_file() {
        let (_dir, path) = file();
        let mut track = TrackWriter::create(&path, SAMPLE_RATE, 1).unwrap();
        // Loud from 20.03 s to 25.07 s, which are not at the edge of a block.
        let loud = 961_440..1_203_360;
        let audio: Vec<f32> = (0..61 * SECOND)
            .map(|i| if loud.contains(&i) { 0.8 } else { 0.1 })
            .collect();
        for (i, block) in audio.chunks(441).enumerate() {
            let end = ((i * 441 + block.len()) as f64) / SECOND as f64;
            track.push(block, seconds(end)).unwrap();
        }
        let peaks = track.finish(seconds(61.0)).unwrap();

        assert_eq!(peaks.frames(), read(&path).len() as u64);
        let expected = waveform(&[path], 34).unwrap();
        let found = waveform_from_peaks(&[peaks], 34);
        assert!(expected.contains(&1.0) && expected.iter().any(|bar| *bar < 0.2));
        let edges = [loud.start, loud.end].map(|frame| frame * 34 / (61 * SECOND));
        for bar in 0..34 {
            if edges.iter().all(|edge| edge.abs_diff(bar) > 1) {
                assert_eq!(found[bar], expected[bar], "bar {bar}");
            }
        }
    }

    #[test]
    fn peaks_have_the_silence_of_a_gap_in_its_place() {
        let (_dir, path) = file();
        let mut track = TrackWriter::create(&path, SAMPLE_RATE, 1).unwrap();
        track.push(&vec![0.5; SECOND], seconds(1.0)).unwrap();
        track.push(&vec![0.5; SECOND], seconds(4.0)).unwrap();
        let peaks = track.finish(seconds(4.0)).unwrap();

        assert_eq!(peaks.bars(4), [16_384, 0, 0, 16_384]);
        assert_eq!(waveform_from_peaks(&[peaks], 4), [1.0, 0.0, 0.0, 1.0]);
    }

    #[test]
    fn peaks_follow_the_final_length() {
        for (total, expected) in [(2.0, [3_277, 3_277]), (6.0, [16_384, 0])] {
            let (_dir, path) = file();
            let mut track = TrackWriter::create(&path, SAMPLE_RATE, 1).unwrap();
            let mut audio = vec![0.1; 2 * SECOND];
            audio.extend(vec![0.5; SECOND]);
            track.push(&audio, seconds(3.0)).unwrap();
            let peaks = track.finish(seconds(total)).unwrap();

            assert_eq!(peaks.frames(), read(&path).len() as u64);
            assert_eq!(peaks.bars(2), expected);
        }
    }

    #[test]
    fn peaks_of_nothing_are_zero() {
        let (_dir, path) = file();
        let track = TrackWriter::create(&path, SAMPLE_RATE, 1).unwrap();
        let peaks = track.finish(Duration::ZERO).unwrap();
        assert_eq!(waveform_from_peaks(&[peaks], 34), [0.0; 34]);
    }

    #[test]
    fn waveform_of_silence_is_zero() {
        let (_dir, path) = file();
        write(&path, &[0; 1_000]);
        assert_eq!(waveform(&[path], 34).unwrap(), [0.0; 34]);
    }

    #[test]
    fn waveform_of_empty_file_is_zero() {
        let (_dir, path) = file();
        write(&path, &[]);
        assert_eq!(waveform(&[path], 34).unwrap(), [0.0; 34]);
    }
}
