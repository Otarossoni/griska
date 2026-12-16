use std::io;

use rubato::{audioadapter_buffers::direct::InterleavedSlice, Fft, FixedSync, Resampler as _};

const CHUNK_FRAMES: usize = 1_024;

/// Changes the sample rate of a mono stream that arrives in blocks of any size.
pub struct Resampler {
    /// `None` when both rates are the same.
    engine: Option<Engine>,
}

struct Engine {
    fft: Fft<f32>,
    ratio: f64,
    waiting: Vec<f32>,
    scratch: Vec<f32>,
    /// Frames of start-up delay still to be dropped, so that the output is not shifted.
    delay_left: usize,
    received: u64,
    emitted: u64,
}

impl Resampler {
    pub fn new(input_rate: u32, output_rate: u32) -> io::Result<Self> {
        if input_rate == output_rate {
            return Ok(Self { engine: None });
        }

        let fft = Fft::new(
            input_rate as usize,
            output_rate as usize,
            CHUNK_FRAMES,
            1,
            FixedSync::Input,
        )
        .map_err(io::Error::other)?;

        Ok(Self {
            engine: Some(Engine {
                ratio: f64::from(output_rate) / f64::from(input_rate),
                waiting: Vec::new(),
                scratch: vec![0.0; fft.output_frames_max()],
                delay_left: fft.output_delay(),
                received: 0,
                emitted: 0,
                fft,
            }),
        })
    }

    /// Appends what is ready to `output`.
    pub fn push(&mut self, input: &[f32], output: &mut Vec<f32>) -> io::Result<()> {
        match &mut self.engine {
            None => output.extend_from_slice(input),
            Some(engine) => {
                engine.received += input.len() as u64;
                engine.process(input, output)?;
            }
        }
        Ok(())
    }

    /// Output frames still to come for the input received so far.
    pub fn pending_frames(&self) -> u64 {
        self.engine.as_ref().map_or(0, Engine::pending_frames)
    }

    /// Appends the pending frames to `output`.
    pub fn finish(&mut self, output: &mut Vec<f32>) -> io::Result<()> {
        let Some(engine) = &mut self.engine else {
            return Ok(());
        };
        let target = output.len() + engine.pending_frames() as usize;
        while output.len() < target {
            engine.process(&[0.0; CHUNK_FRAMES], output)?;
        }
        output.truncate(target);
        Ok(())
    }
}

impl Engine {
    fn pending_frames(&self) -> u64 {
        ((self.received as f64 * self.ratio).round() as u64).saturating_sub(self.emitted)
    }

    fn process(&mut self, input: &[f32], output: &mut Vec<f32>) -> io::Result<()> {
        self.waiting.extend_from_slice(input);

        let mut used = 0;
        while self.waiting.len() - used >= self.fft.input_frames_next() {
            let chunk = &self.waiting[used..used + self.fft.input_frames_next()];
            let source = InterleavedSlice::new(chunk, 1, chunk.len()).map_err(io::Error::other)?;
            let capacity = self.scratch.len();
            let mut target = InterleavedSlice::new_mut(&mut self.scratch, 1, capacity)
                .map_err(io::Error::other)?;

            let (read, written) = self
                .fft
                .process_into_buffer(&source, &mut target, None)
                .map_err(io::Error::other)?;

            let skipped = written.min(self.delay_left);
            self.delay_left -= skipped;
            output.extend_from_slice(&self.scratch[skipped..written]);
            self.emitted += (written - skipped) as u64;
            used += read;
        }
        self.waiting.drain(..used);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::TAU;

    fn resample(input: &[f32], input_rate: u32, output_rate: u32, block: usize) -> Vec<f32> {
        let mut resampler = Resampler::new(input_rate, output_rate).unwrap();
        let mut output = Vec::new();
        for block in input.chunks(block) {
            resampler.push(block, &mut output).unwrap();
        }
        resampler.finish(&mut output).unwrap();
        output
    }

    #[test]
    fn same_rate_is_untouched() {
        let input = [0.1, -0.2, 0.3];
        assert_eq!(resample(&input, 48_000, 48_000, 2), input);
    }

    #[test]
    fn keeps_length_pitch_and_position() {
        for rate in [44_100, 16_000, 96_000] {
            let sine: Vec<f32> = (0..rate * 2)
                .map(|i| (TAU * 440.0 * i as f32 / rate as f32).sin() * 0.5)
                .collect();

            let output = resample(&sine, rate, 48_000, 441);

            assert!(
                (output.len() as i64 - 96_000).abs() <= 1,
                "{}",
                output.len()
            );
            for (i, sample) in output.iter().enumerate().take(90_000).skip(4_800) {
                let expected = (TAU * 440.0 * i as f32 / 48_000.0).sin() * 0.5;
                assert!((sample - expected).abs() < 0.02, "rate {rate}, frame {i}");
            }
        }
    }

    #[test]
    fn pending_frames_account_for_all_input() {
        let mut resampler = Resampler::new(44_100, 48_000).unwrap();
        let mut output = Vec::new();
        for _ in 0..50 {
            resampler.push(&[0.0; 441], &mut output).unwrap();
        }
        let total = output.len() as i64 + resampler.pending_frames() as i64;
        assert!((total - 24_000).abs() <= 1, "{total}");
    }
}
