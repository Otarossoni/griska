//! Splits live audio into phrases, at the pauses of who is speaking.

use std::{collections::VecDeque, io};

use crate::{
    resample::Resampler,
    transcription::chunks::{loudness, MODEL_RATE, SILENCE},
};

const FRAME: usize = MODEL_RATE as usize * 30 / 1_000;
/// Frames without speech that end a phrase: about 0.7 s.
const PAUSE_FRAMES: usize = 24;
/// Frames kept before the speech, so that its first syllable is whole.
const LEAD_FRAMES: usize = 7;
/// Fewer frames of speech than this are a click or a knock.
const MIN_SPEECH_FRAMES: usize = 4;
/// The most that the model handles: 30 s.
const MAX_FRAMES: usize = 1_000;
/// How far back to look for a place to cut someone who does not pause: 6 s.
const CUT_FRAMES: usize = 200;

/// The noise of the room is measured over the last 10 s.
const NOISE_FRAMES: usize = 333;
const SPEECH_OVER_NOISE: f32 = 2.5;
/// Louder than this is speech, whatever the noise. Otherwise, someone talking without a pause
/// would be taken for noise.
const MAX_SILENCE: f32 = 0.02;

pub struct Phrases {
    input_rate: u32,
    resampler: Resampler,
    /// The phrase being spoken. Before the speech, only its lead.
    waiting: Vec<f32>,
    /// One for each whole frame of `waiting`.
    frames: VecDeque<Frame>,
    /// Loudness of the last frames, for the noise.
    recent: VecDeque<f32>,
}

#[derive(Clone, Copy)]
struct Frame {
    loudness: f32,
    is_speech: bool,
}

impl Phrases {
    /// Receives mono audio at `input_rate` and gives it at `MODEL_RATE`.
    pub fn new(input_rate: u32) -> io::Result<Self> {
        Ok(Self {
            input_rate,
            resampler: Resampler::new(input_rate, MODEL_RATE)?,
            waiting: Vec::new(),
            frames: VecDeque::new(),
            recent: VecDeque::new(),
        })
    }

    /// The phrases that ended with this block.
    pub fn push(&mut self, samples: &[f32]) -> io::Result<Vec<Vec<f32>>> {
        self.resampler.push(samples, &mut self.waiting)?;
        let mut phrases = Vec::new();
        while self.measure_frame() {
            phrases.extend(self.cut());
        }
        Ok(phrases)
    }

    /// What is left, if there is speech in it. Afterwards it can be used again.
    pub fn flush(&mut self) -> io::Result<Option<Vec<f32>>> {
        self.resampler.finish(&mut self.waiting)?;
        self.resampler = Resampler::new(self.input_rate, MODEL_RATE)?;
        while self.measure_frame() {}
        let has_speech = self.speech_frames() >= MIN_SPEECH_FRAMES;
        self.frames.clear();
        let rest = std::mem::take(&mut self.waiting);
        Ok(has_speech.then_some(rest))
    }

    /// Returns false when there is no whole frame left to measure.
    fn measure_frame(&mut self) -> bool {
        let start = self.frames.len() * FRAME;
        let Some(samples) = self.waiting.get(start..start + FRAME) else {
            return false;
        };
        let loudness = loudness(samples);
        if self.recent.len() == NOISE_FRAMES {
            self.recent.pop_front();
        }
        self.recent.push_back(loudness);
        self.frames.push_back(Frame {
            loudness,
            is_speech: loudness > self.silence(),
        });
        true
    }

    /// Loudness below which there is no speech.
    fn silence(&self) -> f32 {
        let mut recent: Vec<_> = self.recent.iter().copied().collect();
        let tenth = recent.len() / 10;
        let (_, noise, _) = recent.select_nth_unstable_by(tenth, f32::total_cmp);
        (*noise * SPEECH_OVER_NOISE).clamp(SILENCE, MAX_SILENCE)
    }

    fn speech_frames(&self) -> usize {
        self.frames.iter().filter(|frame| frame.is_speech).count()
    }

    /// The phrase that the last frame ended, if any.
    fn cut(&mut self) -> Option<Vec<f32>> {
        let quiet = self
            .frames
            .iter()
            .rev()
            .take_while(|frame| !frame.is_speech)
            .count();
        if quiet == self.frames.len() {
            self.take(quiet.saturating_sub(LEAD_FRAMES));
            None
        } else if quiet >= PAUSE_FRAMES {
            let has_speech = self.speech_frames() >= MIN_SPEECH_FRAMES;
            let phrase = self.take(self.frames.len() - LEAD_FRAMES);
            has_speech.then_some(phrase)
        } else if self.frames.len() >= MAX_FRAMES {
            let quietest = (self.frames.len() - CUT_FRAMES..self.frames.len())
                .min_by(|a, b| {
                    let loudness_at = |index: usize| self.frames[index].loudness;
                    loudness_at(*a).total_cmp(&loudness_at(*b))
                })
                .unwrap_or(self.frames.len());
            Some(self.take(quietest))
        } else {
            None
        }
    }

    /// Takes the first frames out of `waiting`.
    fn take(&mut self, frames: usize) -> Vec<f32> {
        self.frames.drain(..frames);
        self.waiting.drain(..frames * FRAME).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{transcription::chunks::MODEL_RATE, wav::SAMPLE_RATE};

    const BLOCK: usize = SAMPLE_RATE as usize / 50;

    /// A tone of `seconds`, or silence, over noise of amplitude `noise`.
    fn signal(parts: &[(bool, f64)], noise: f32) -> Vec<f32> {
        let mut seed = 1u32;
        let mut samples = Vec::new();
        for (is_loud, seconds) in parts {
            for index in 0..(seconds * f64::from(SAMPLE_RATE)) as usize {
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                let random = (seed >> 16) as f32 / 32_768.0 - 1.0;
                let at = index as f32 / SAMPLE_RATE as f32;
                let tone = (at * 440.0 * std::f32::consts::TAU).sin() * 0.3;
                samples.push(random * noise + if *is_loud { tone } else { 0.0 });
            }
        }
        samples
    }

    fn push_all(phrases: &mut Phrases, samples: &[f32]) -> Vec<Vec<f32>> {
        samples
            .chunks(BLOCK)
            .flat_map(|block| phrases.push(block).unwrap())
            .collect()
    }

    fn seconds(phrase: &[f32]) -> f64 {
        phrase.len() as f64 / f64::from(MODEL_RATE)
    }

    fn phrases() -> Phrases {
        Phrases::new(SAMPLE_RATE).unwrap()
    }

    const TWO_PHRASES: [(bool, f64); 4] = [(true, 2.0), (false, 1.0), (true, 2.0), (false, 1.0)];

    fn assert_two_phrases(found: &[Vec<f32>]) {
        let lengths: Vec<_> = found.iter().map(|phrase| seconds(phrase)).collect();
        assert_eq!(lengths.len(), 2, "{lengths:?}");
        assert!(
            lengths.iter().all(|length| (2.0..=3.2).contains(length)),
            "{lengths:?}"
        );
    }

    #[test]
    fn cuts_at_a_pause() {
        assert_two_phrases(&push_all(&mut phrases(), &signal(&TWO_PHRASES, 0.0)));
    }

    #[test]
    fn constant_noise_does_not_hide_pauses() {
        assert_two_phrases(&push_all(&mut phrases(), &signal(&TWO_PHRASES, 0.01)));
    }

    #[test]
    fn short_gaps_do_not_cut() {
        let mut phrases = phrases();
        let speech = [(true, 1.0), (false, 0.3)].repeat(4);

        assert!(push_all(&mut phrases, &signal(&speech, 0.0)).is_empty());
        let rest = phrases.flush().unwrap().unwrap();
        assert!((seconds(&rest) - 5.2).abs() < 0.1);
    }

    #[test]
    fn cuts_endless_speech() {
        let mut phrases = phrases();
        let mut found = push_all(&mut phrases, &signal(&[(true, 70.0)], 0.0));
        found.extend(phrases.flush().unwrap());

        assert!(found.len() >= 3);
        assert!(found.iter().all(|phrase| seconds(phrase) <= 30.0));
        let total: f64 = found.iter().map(|phrase| seconds(phrase)).sum();
        assert!((total - 70.0).abs() < 0.1, "{total}");
    }

    #[test]
    fn silence_gives_nothing() {
        let mut phrases = phrases();

        assert!(push_all(&mut phrases, &signal(&[(false, 60.0)], 0.0)).is_empty());
        assert!(phrases.waiting.len() <= MODEL_RATE as usize);
        assert!(phrases.flush().unwrap().is_none());
    }

    #[test]
    fn a_click_is_not_speech() {
        let mut phrases = phrases();
        let click = [(false, 1.0), (true, 0.03), (false, 2.0)];

        assert!(push_all(&mut phrases, &signal(&click, 0.0)).is_empty());
        assert!(phrases.flush().unwrap().is_none());
    }

    #[test]
    fn keeps_the_first_syllable() {
        let speech = [(false, 1.0), (true, 1.0), (false, 1.0)];
        let found = push_all(&mut phrases(), &signal(&speech, 0.0));

        let loud = found[0].iter().position(|sample| sample.abs() > 0.1);
        let before = loud.unwrap() as f64 / f64::from(MODEL_RATE);
        assert!((0.15..=0.3).contains(&before), "{before}");
    }

    #[test]
    fn works_again_after_a_flush() {
        let mut phrases = phrases();
        for _ in 0..2 {
            assert!(push_all(&mut phrases, &signal(&[(true, 2.0)], 0.0)).is_empty());
            let phrase = phrases.flush().unwrap().unwrap();
            assert!((seconds(&phrase) - 2.0).abs() < 0.05);
        }
    }

    /// Needs the model in `GRISKA_MODEL_DIR` and mono speech in `GRISKA_SAMPLE_WAV`:
    /// `cargo test --release dictates_a_file -- --ignored --nocapture`.
    #[test]
    #[ignore = "needs the model"]
    fn dictates_a_file() {
        use crate::transcription::{
            engine::{Engine, Parakeet},
            transcript::plain_text,
        };

        let dir = std::env::var_os("GRISKA_MODEL_DIR").unwrap();
        let sample = std::env::var_os("GRISKA_SAMPLE_WAV").unwrap();
        let mut reader = hound::WavReader::open(sample).unwrap();
        let rate = reader.spec().sample_rate;
        assert_eq!(reader.spec().channels, 1);
        let samples: Vec<f32> = reader
            .samples::<i16>()
            .map(|sample| f32::from(sample.unwrap()) / 32_768.0)
            .collect();

        let mut phrases = Phrases::new(rate).unwrap();
        let mut found = Vec::new();
        for block in samples.chunks(rate as usize / 50) {
            found.extend(phrases.push(block).unwrap());
        }
        found.extend(phrases.flush().unwrap());

        let start = std::time::Instant::now();
        let mut engine = Parakeet::load(std::path::Path::new(&dir)).unwrap();
        println!("model loaded in {:.1?}", start.elapsed());
        for phrase in found {
            let start = std::time::Instant::now();
            let text = plain_text(&engine.words(&phrase).unwrap());
            let (length, took) = (seconds(&phrase), start.elapsed());
            println!("{length:5.1}s in {took:6.1?}  {text}");
        }
    }
}
