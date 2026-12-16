//! The model that turns audio into words.

use std::{io, path::Path};

use transcribe_rs::{
    onnx::{
        parakeet::{ParakeetModel, ParakeetParams, TimestampGranularity},
        Quantization,
    },
    TranscriptionSegment,
};

use super::{chunks::MODEL_RATE, transcript::Word};

/// Shorter audio is completed with silence.
const MIN_SAMPLES: usize = MODEL_RATE as usize;
/// The model says when a word starts, not when it ends. Without a limit, the last word
/// before a pause would last until the next one.
const MAX_WORD_SECONDS: f64 = 1.0;

pub trait Engine {
    /// Receives mono audio at `MODEL_RATE`. Times count from the start of `samples`.
    fn words(&mut self, samples: &[f32]) -> io::Result<Vec<Word>>;
}

/// Parakeet TDT 0.6B v3, by NVIDIA. Runs on the CPU.
pub struct Parakeet(ParakeetModel);

impl Parakeet {
    pub fn load(dir: &Path) -> io::Result<Self> {
        ParakeetModel::load(dir, &Quantization::Int8)
            .map(Self)
            .map_err(io::Error::other)
    }
}

impl Engine for Parakeet {
    fn words(&mut self, samples: &[f32]) -> io::Result<Vec<Word>> {
        let mut samples = samples.to_vec();
        samples.resize(samples.len().max(MIN_SAMPLES), 0.0);
        let params = ParakeetParams {
            timestamp_granularity: Some(TimestampGranularity::Word),
            ..Default::default()
        };
        let result = self
            .0
            .transcribe_with(&samples, &params)
            .map_err(io::Error::other)?;
        let segments = result.segments.unwrap_or_default();
        Ok(segments.into_iter().map(to_word).collect())
    }
}

fn to_word(segment: TranscriptionSegment) -> Word {
    let start = f64::from(segment.start);
    Word {
        start,
        end: f64::from(segment.end).min(start + MAX_WORD_SECONDS),
        text: segment.text,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_words_before_a_pause_do_not_fill_it() {
        let segment = |start, end| TranscriptionSegment {
            start,
            end,
            text: "oi".to_owned(),
        };

        let words: Vec<_> = [segment(1.0, 1.5), segment(1.5, 18.0)]
            .into_iter()
            .map(to_word)
            .collect();

        assert_eq!((words[0].start, words[0].end), (1.0, 1.5));
        assert_eq!((words[1].start, words[1].end), (1.5, 2.5));
    }

    /// Needs the model in `GRISKA_MODEL_DIR` and 16 kHz mono speech in `GRISKA_SAMPLE_WAV`.
    #[test]
    #[ignore = "needs the model"]
    fn transcribes_the_sample() {
        let dir = std::env::var_os("GRISKA_MODEL_DIR").unwrap();
        let sample = std::env::var_os("GRISKA_SAMPLE_WAV").unwrap();
        let samples: Vec<f32> = hound::WavReader::open(sample)
            .unwrap()
            .samples::<i16>()
            .map(|sample| f32::from(sample.unwrap()) / 32_768.0)
            .collect();
        let mut engine = Parakeet::load(Path::new(&dir)).unwrap();

        let words = engine.words(&samples).unwrap();

        println!("{words:?}");
        assert!(words.len() > 3);
        assert!(words.is_sorted_by(|a, b| a.start <= b.start));
        engine.words(&samples[..800]).unwrap();
    }
}
