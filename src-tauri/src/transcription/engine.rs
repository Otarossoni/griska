//! The model that turns audio into words.

use std::{
    io,
    path::Path,
    sync::{Condvar, Mutex, PoisonError},
    time::Duration,
};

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
pub struct Parakeet {
    model: ParakeetModel,
    /// Dropped after the model, because fields are dropped in order.
    _memory: InMemory,
}

/// Waits for every model to leave the memory, up to `limit`. Returns whether they did.
pub fn wait_unloaded(limit: Duration) -> bool {
    let count = LOADED.lock().unwrap_or_else(PoisonError::into_inner);
    let (count, _) = UNLOADED
        .wait_timeout_while(count, limit, |count| *count > 0)
        .unwrap_or_else(PoisonError::into_inner);
    *count == 0
}

/// Models in memory or being loaded. Each takes almost 2 GB.
static LOADED: Mutex<usize> = Mutex::new(0);
static UNLOADED: Condvar = Condvar::new();

/// Counts a model, and gives its memory back in the end.
struct InMemory;

impl InMemory {
    fn new() -> Self {
        *LOADED.lock().unwrap_or_else(PoisonError::into_inner) += 1;
        Self
    }
}

impl Drop for InMemory {
    fn drop(&mut self) {
        // The C library keeps what is freed for itself: after a few uses, more than 2 GB.
        #[cfg(all(target_os = "linux", target_env = "gnu"))]
        // SAFETY: it takes no pointers and may be called at any time, from any thread.
        unsafe {
            libc::malloc_trim(0);
        }
        *LOADED.lock().unwrap_or_else(PoisonError::into_inner) -= 1;
        UNLOADED.notify_all();
    }
}

impl Parakeet {
    pub fn load(dir: &Path) -> io::Result<Self> {
        let memory = InMemory::new();
        ParakeetModel::load(dir, &Quantization::Int8)
            .map(|model| Self {
                model,
                _memory: memory,
            })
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
            .model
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
    fn waits_for_the_model_to_be_unloaded() {
        let loaded = InMemory::new();
        assert!(!wait_unloaded(Duration::from_millis(20)));

        let dropping = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(50));
            drop(loaded);
        });
        assert!(wait_unloaded(Duration::from_secs(10)));
        dropping.join().unwrap();
    }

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

    /// Needs the model in `GRISKA_MODEL_DIR`.
    #[test]
    #[ignore = "needs the model"]
    #[cfg(target_os = "linux")]
    fn gives_the_memory_back() {
        let resident_mb = || {
            let status = std::fs::read_to_string("/proc/self/status").unwrap();
            let line = status.lines().find(|line| line.starts_with("VmRSS"));
            let kilobytes = line.unwrap().split_whitespace().nth(1).unwrap();
            kilobytes.parse::<u64>().unwrap() / 1024
        };
        let before = resident_mb();
        // How much is kept varies, so one use proves nothing.
        let mut most = 0;
        for _ in 0..8 {
            // As in the app, where each one is loaded by a different thread.
            let use_once = || {
                let dir = std::env::var_os("GRISKA_MODEL_DIR").unwrap();
                let mut engine = Parakeet::load(Path::new(&dir)).unwrap();
                engine.words(&[0.01; 16_000 * 10]).unwrap();
            };
            std::thread::spawn(use_once).join().unwrap();
            most = most.max(resident_mb());
        }

        println!("{before} MB before, at most {most} MB after");
        assert!(most < before + 500);
    }
}
