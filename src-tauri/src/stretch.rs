//! Changes the speed of audio without changing its pitch (WSOLA).
//!
//! Plays short pieces at their normal pace, but skips or repeats a little between them. Each
//! piece starts where its wave best continues the previous one, so that the splice is not heard.

/// One sample of each track. They are cut at the same places, to stay in sync.
pub type Frame = [f32; 2];

/// New audio in each piece: 30 ms at 48 kHz. Speeds in steps of 0.25 keep its advance exact.
const PIECE: usize = 1_440;
/// Fade between two pieces: 10 ms.
const OVERLAP: usize = 480;
/// How far to look for the best start: 15 ms, one cycle of the lowest voices.
const SEARCH: usize = 720;

pub struct Stretcher {
    speed: f32,
    /// Received, but not played yet.
    input: Vec<Frame>,
    /// What would come after the last piece. Empty before the first one.
    tail: Vec<Frame>,
}

impl Stretcher {
    pub fn new(speed: f32) -> Self {
        Self {
            speed,
            input: Vec::new(),
            tail: Vec::new(),
        }
    }

    pub fn speed(&self) -> f32 {
        self.speed
    }

    /// Frames received that are not in any output yet.
    pub fn pending(&self) -> usize {
        self.input.len()
    }

    pub fn push(&mut self, input: &[Frame]) -> Vec<Frame> {
        if self.speed == 1.0 {
            return input.to_vec();
        }
        self.input.extend_from_slice(input);

        let advance = (PIECE as f32 * self.speed) as usize;
        let needed = advance.max(SEARCH + PIECE + OVERLAP);
        let mut out = Vec::new();
        while self.input.len() >= needed {
            let start = best_start(&self.tail, &self.input);
            let end = start + PIECE;
            fade(&self.tail, &self.input[start..end], &mut out);
            self.tail.clear();
            self.tail.extend(&self.input[end..end + OVERLAP]);
            self.input.drain(..advance);
        }
        out
    }

    /// Gives what is left, at the end of the audio.
    pub fn finish(&mut self) -> Vec<Frame> {
        let mut out = Vec::new();
        fade(&self.tail, &self.input, &mut out);
        self.clear();
        out
    }

    /// Forgets the audio received, for a jump to another position.
    pub fn clear(&mut self) {
        self.input.clear();
        self.tail.clear();
    }
}

/// Adds `piece` to `out`, coming gradually from `tail`.
fn fade(tail: &[Frame], piece: &[Frame], out: &mut Vec<Frame>) {
    out.extend(piece.iter().enumerate().map(|(i, sample)| {
        let Some(previous) = tail.get(i) else {
            return *sample;
        };
        let weight = i as f32 / OVERLAP as f32;
        [0, 1].map(|track| previous[track] + (sample[track] - previous[track]) * weight)
    }));
}

/// Where the input is most similar to `tail`, whatever the volume of each.
fn best_start(tail: &[Frame], input: &[Frame]) -> usize {
    let mut best = (0, 0.0);
    if tail.is_empty() {
        return 0;
    }
    for start in 0..SEARCH {
        let (mut product, mut energy) = (0.0, f32::EPSILON);
        // Every other sample is enough for the comparison.
        for i in (0..OVERLAP).step_by(2) {
            let sample = input[start + i][0] + input[start + i][1];
            product += (tail[i][0] + tail[i][1]) * sample;
            energy += sample * sample;
        }
        let similarity = product / energy.sqrt();
        if similarity > best.1 {
            best = (start, similarity);
        }
    }
    best.0
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: usize = 48_000;

    /// One second and a half of a steady tone, delivered in uneven blocks.
    fn stretch_tone(hertz: f32, speed: f32) -> Vec<f32> {
        let tone: Vec<Frame> = (0..RATE * 3 / 2)
            .map(|i| (i as f32 * hertz * std::f32::consts::TAU / RATE as f32).sin() * 0.5)
            .map(|sample| [sample, 0.0])
            .collect();
        let mut stretcher = Stretcher::new(speed);
        let mut out: Vec<Frame> = tone
            .chunks(1_777)
            .flat_map(|block| stretcher.push(block))
            .collect();
        out.extend(stretcher.finish());
        out.into_iter().map(|frame| frame[0]).collect()
    }

    #[test]
    fn changes_the_length_and_keeps_the_pitch() {
        for speed in [0.75, 1.25, 1.5, 2.0] {
            for hertz in [110.0, 230.0, 1_000.0] {
                let out = stretch_tone(hertz, speed);

                let expected = RATE as f32 * 1.5 / speed;
                let length = out.len() as f32 / expected;
                assert!((0.95..1.05).contains(&length), "{speed}x: length {length}");

                let cycles = out.windows(2).filter(|w| w[0] < 0.0 && w[1] >= 0.0).count();
                let heard = cycles as f32 * RATE as f32 / out.len() as f32;
                let pitch = heard / hertz;
                assert!(
                    (0.97..1.03).contains(&pitch),
                    "{speed}x: {heard} of {hertz} Hz"
                );

                // A bad splice would be heard as a click.
                let steepest = 0.5 * hertz * std::f32::consts::TAU / RATE as f32;
                let jump = out
                    .windows(2)
                    .map(|w| (w[1] - w[0]).abs())
                    .fold(0.0, f32::max);
                assert!(
                    jump < steepest * 1.5,
                    "{speed}x, {hertz} Hz: jump of {jump}"
                );
            }
        }
    }

    #[test]
    fn silence_and_short_audio_are_valid() {
        let mut stretcher = Stretcher::new(1.5);
        assert!(stretcher.push(&[]).is_empty());
        assert!(stretcher.finish().is_empty());

        assert!(stretcher.push(&[[0.25, 0.5]; 100]).is_empty());
        assert_eq!(stretcher.pending(), 100);
        assert_eq!(stretcher.finish(), [[0.25, 0.5]; 100]);
        assert_eq!(stretcher.pending(), 0);

        let out = stretcher.push(&[[0.0; 2]; 48_000]);
        assert!(!out.is_empty() && out.iter().all(|frame| *frame == [0.0; 2]));
    }
}
