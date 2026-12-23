//! Splits the audio of a track into pieces that the model can handle.

use std::io;

use crate::{resample::Resampler, wav::SAMPLE_RATE};

/// Sample rate that the model expects.
pub const MODEL_RATE: u32 = 16_000;
const FRAME: usize = MODEL_RATE as usize * 30 / 1_000;
const MAX_FRAMES: usize = 1_000;
/// The cut is searched from here to the maximum.
const MIN_FRAMES: usize = 800;
/// Loudness (RMS) below which there is no speech.
pub const SILENCE: f32 = 0.003;

/// Loudness around a word below which the model made it up. Much lower than `SILENCE`, because the
/// words of someone who speaks low fall below that one.
const MUTE: f32 = 0.0003;
/// Seconds around a word that count as part of it, because its times are not exact.
const WORD_MARGIN: f64 = 0.5;

pub struct Chunk {
    /// In seconds, from the start of the recording.
    pub start: f64,
    pub samples: Vec<f32>,
    /// Whether there is nothing to transcribe.
    pub is_silent: bool,
}

impl Chunk {
    /// Whether there is any sound around these times, in seconds from the start of the piece. The
    /// model may invent words in a silence that comes after speech.
    pub fn has_sound(&self, start: f64, end: f64) -> bool {
        let at = |seconds: f64| {
            let sample = seconds.max(0.0) * f64::from(MODEL_RATE);
            (sample as usize).min(self.samples.len())
        };
        let from = at(start - WORD_MARGIN);
        let to = at(end + WORD_MARGIN).max(from);
        self.samples[from..to]
            .chunks(FRAME)
            .any(|frame| loudness(frame) > MUTE)
    }
}

/// `read` gives mono audio at the rate of the recordings, and 0 at the end.
pub struct Chunks<R> {
    read: R,
    resampler: Resampler,
    block: Vec<f32>,
    waiting: Vec<f32>,
    /// Samples already taken out of `waiting`.
    taken: u64,
    is_finished: bool,
}

impl<R: FnMut(&mut [f32]) -> io::Result<usize>> Chunks<R> {
    pub fn new(read: R) -> io::Result<Self> {
        Ok(Self {
            read,
            resampler: Resampler::new(SAMPLE_RATE, MODEL_RATE)?,
            block: vec![0.0; SAMPLE_RATE as usize],
            waiting: Vec::new(),
            taken: 0,
            is_finished: false,
        })
    }

    /// The next piece, of at most 30 seconds, or `None` at the end.
    pub fn next(&mut self) -> io::Result<Option<Chunk>> {
        self.fill()?;
        if self.waiting.is_empty() {
            return Ok(None);
        }
        let start = self.taken as f64 / f64::from(MODEL_RATE);
        let samples: Vec<_> = self.waiting.drain(..self.cut()).collect();
        self.taken += samples.len() as u64;
        Ok(Some(Chunk {
            start,
            is_silent: samples
                .chunks(FRAME)
                .all(|frame| loudness(frame) <= SILENCE),
            samples,
        }))
    }

    fn fill(&mut self) -> io::Result<()> {
        while !self.is_finished && self.waiting.len() < MAX_FRAMES * FRAME {
            let len = (self.read)(&mut self.block)?;
            if len == 0 {
                self.resampler.finish(&mut self.waiting)?;
                self.is_finished = true;
            } else {
                self.resampler.push(&self.block[..len], &mut self.waiting)?;
            }
        }
        Ok(())
    }

    /// Where to cut: in the quietest moment, to avoid splitting a word.
    fn cut(&self) -> usize {
        if self.waiting.len() <= MAX_FRAMES * FRAME {
            return self.waiting.len();
        }
        (MIN_FRAMES..MAX_FRAMES)
            .map(|frame| frame * FRAME)
            .min_by(|a, b| {
                let loudness_at = |start: usize| loudness(&self.waiting[start..start + FRAME]);
                loudness_at(*a).total_cmp(&loudness_at(*b))
            })
            .map_or(self.waiting.len(), |start| start + FRAME / 2)
    }
}

pub fn loudness(frame: &[f32]) -> f32 {
    let energy: f32 = frame.iter().map(|sample| sample * sample).sum();
    (energy / frame.len() as f32).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: usize = SAMPLE_RATE as usize;

    /// Reads a signal described by seconds: a tone where `is_loud`, silence elsewhere.
    fn chunks(
        seconds: usize,
        is_loud: impl Fn(f64) -> bool,
    ) -> Chunks<impl FnMut(&mut [f32]) -> io::Result<usize>> {
        let mut position = 0;
        Chunks::new(move |out: &mut [f32]| {
            let len = out.len().min(seconds * RATE - position);
            for (index, sample) in out[..len].iter_mut().enumerate() {
                let at = (position + index) as f64 / RATE as f64;
                *sample = if is_loud(at) {
                    (at * 440.0 * std::f64::consts::TAU).sin() as f32 * 0.3
                } else {
                    0.0
                };
            }
            position += len;
            Ok(len)
        })
        .unwrap()
    }

    fn all(mut chunks: Chunks<impl FnMut(&mut [f32]) -> io::Result<usize>>) -> Vec<Chunk> {
        std::iter::from_fn(|| chunks.next().unwrap()).collect()
    }

    fn seconds(chunk: &Chunk) -> f64 {
        chunk.samples.len() as f64 / f64::from(MODEL_RATE)
    }

    #[test]
    fn cuts_at_the_pause() {
        let chunks = all(chunks(40, |at| !(26.0..27.0).contains(&at)));

        assert_eq!(chunks.len(), 2);
        assert!((26.0..=27.0).contains(&chunks[1].start));
        assert_eq!(chunks[0].start, 0.0);
        assert!((seconds(&chunks[0]) - chunks[1].start).abs() < 0.001);
        assert!((seconds(&chunks[0]) + seconds(&chunks[1]) - 40.0).abs() < 0.01);
    }

    #[test]
    fn never_exceeds_thirty_seconds() {
        let chunks = all(chunks(95, |_| true));

        assert!(chunks.iter().all(|chunk| seconds(chunk) <= 30.0));
        assert!((chunks.iter().map(seconds).sum::<f64>() - 95.0).abs() < 0.01);
    }

    #[test]
    fn returns_silence_in_pieces() {
        let mut chunks = chunks(10 * 60, |_| false);

        let mut pieces = 0;
        while let Some(chunk) = chunks.next().unwrap() {
            assert!(chunk.is_silent);
            pieces += 1;
        }

        assert!(pieces >= 20, "the caller can stop between them");
        assert!(chunks.waiting.capacity() <= 64 * MODEL_RATE as usize);
    }

    #[test]
    fn keeps_the_start_after_silence() {
        let chunks = all(chunks(65, |at| at >= 60.0));

        let first = chunks.iter().find(|chunk| !chunk.is_silent).unwrap();
        assert!(first.start <= 60.0);
        let loud = first
            .samples
            .iter()
            .position(|sample| sample.abs() > 0.1)
            .unwrap();
        let at = first.start + loud as f64 / f64::from(MODEL_RATE);
        assert!((at - 60.0).abs() < 0.05, "{at}");
    }

    #[test]
    fn finds_words_without_sound() {
        let chunk = |amplitude: f32| Chunk {
            start: 60.0,
            samples: (0..10 * MODEL_RATE)
                .map(|at| if at < 5 * MODEL_RATE { amplitude } else { 0.0 })
                .collect(),
            is_silent: false,
        };
        // Lower than what counts as speech in a whole piece.
        for amplitude in [0.3, 0.001] {
            let chunk = chunk(amplitude);
            assert!(chunk.has_sound(1.0, 1.4));
            // The times of the model are not exact.
            assert!(chunk.has_sound(5.2, 5.6));
            assert!(!chunk.has_sound(7.0, 7.4));
            // Up to a second after the end, for the last word.
            assert!(!chunk.has_sound(9.9, 10.9));
            assert!(!chunk.has_sound(12.0, 13.0));
        }
    }

    #[test]
    fn empty_audio_has_no_chunks() {
        assert!(all(chunks(0, |_| true)).is_empty());
    }
}
