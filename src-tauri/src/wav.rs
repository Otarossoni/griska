//! Mono 16-bit WAV files that stay readable while they are being written.

use std::{
    fs::{File, OpenOptions},
    io::{self, BufWriter, Read, Seek, SeekFrom, Write},
    path::Path,
};

pub const SAMPLE_RATE: u32 = 48_000;
const HEADER_LEN: u64 = 44;
const FRAME_LEN: u64 = 2;
/// Of one track, without the header.
pub const BYTES_PER_SECOND: u64 = SAMPLE_RATE as u64 * FRAME_LEN;

pub struct WavWriter {
    file: BufWriter<File>,
    frames: u64,
}

impl WavWriter {
    pub fn create(path: &Path) -> io::Result<Self> {
        let mut writer = Self {
            file: BufWriter::new(File::create(path)?),
            frames: 0,
        };
        writer.file.write_all(&header())?;
        writer.flush()?;
        Ok(writer)
    }

    pub fn frames(&self) -> u64 {
        self.frames
    }

    pub fn write(&mut self, samples: &[i16]) -> io::Result<()> {
        for sample in samples {
            self.file.write_all(&sample.to_le_bytes())?;
        }
        self.frames += samples.len() as u64;
        Ok(())
    }

    /// Written in small pieces, because the gap may last for hours.
    pub fn write_silence(&mut self, frames: u64) -> io::Result<()> {
        io::copy(&mut io::repeat(0).take(frames * FRAME_LEN), &mut self.file)?;
        self.frames += frames;
        Ok(())
    }

    /// Makes everything written so far readable, even if the app dies afterwards.
    pub fn flush(&mut self) -> io::Result<()> {
        self.file.flush()?;
        let file = self.file.get_mut();
        write_sizes(file, HEADER_LEN - 4, self.frames * FRAME_LEN)?;
        file.seek(SeekFrom::End(0))?;
        Ok(())
    }

    /// Pads or cuts the file to exactly `frames`.
    pub fn finish(mut self, frames: u64) -> io::Result<()> {
        self.write_silence(frames.saturating_sub(self.frames))?;
        self.file.flush()?;
        self.file
            .get_ref()
            .set_len(HEADER_LEN + frames * FRAME_LEN)?;
        self.frames = frames;
        self.flush()?;
        self.file.get_ref().sync_all()
    }
}

fn header() -> [u8; HEADER_LEN as usize] {
    let mut header = [0; HEADER_LEN as usize];
    header[..4].copy_from_slice(b"RIFF");
    header[8..16].copy_from_slice(b"WAVEfmt ");
    header[16..20].copy_from_slice(&16u32.to_le_bytes());
    header[20..22].copy_from_slice(&1u16.to_le_bytes()); // PCM
    header[22..24].copy_from_slice(&1u16.to_le_bytes()); // channels
    header[24..28].copy_from_slice(&SAMPLE_RATE.to_le_bytes());
    header[28..32].copy_from_slice(&(SAMPLE_RATE * FRAME_LEN as u32).to_le_bytes());
    header[32..34].copy_from_slice(&(FRAME_LEN as u16).to_le_bytes());
    header[34..36].copy_from_slice(&16u16.to_le_bytes());
    header[36..40].copy_from_slice(b"data");
    header
}

/// `size_at` is the position of the size field of the `data` chunk.
fn write_sizes(file: &mut File, size_at: u64, data_len: u64) -> io::Result<()> {
    let clamp = |value: u64| u32::try_from(value).unwrap_or(u32::MAX).to_le_bytes();
    file.seek(SeekFrom::Start(4))?;
    file.write_all(&clamp(size_at + 4 + data_len - 8))?;
    file.seek(SeekFrom::Start(size_at))?;
    file.write_all(&clamp(data_len))
}

/// Fixes the header of an interrupted file from the file size. Returns the frame count.
pub fn repair(path: &Path) -> io::Result<u64> {
    let mut file = OpenOptions::new().read(true).write(true).open(path)?;
    let file_len = file.metadata()?.len();

    let mut riff = [0; 12];
    file.read_exact(&mut riff)?;
    if &riff[..4] != b"RIFF" || &riff[8..] != b"WAVE" {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "not a WAV file"));
    }

    loop {
        let mut chunk = [0; 8];
        file.read_exact(&mut chunk)?;
        let start = file.stream_position()?;
        if &chunk[..4] == b"data" {
            let frames = (file_len - start) / FRAME_LEN;
            file.set_len(start + frames * FRAME_LEN)?;
            write_sizes(&mut file, start - 4, frames * FRAME_LEN)?;
            file.sync_all()?;
            return Ok(frames);
        }
        let size = u32::from_le_bytes([chunk[4], chunk[5], chunk[6], chunk[7]]);
        file.seek(SeekFrom::Start(
            start + u64::from(size) + u64::from(size % 2),
        ))?;
    }
}

/// Adds silence to a valid file until it has `frames`. Longer files are left as they are.
pub fn pad(path: &Path, frames: u64) -> io::Result<()> {
    let missing = frames.saturating_sub(repair(path)?);
    if missing > 0 {
        let file = OpenOptions::new().write(true).open(path)?;
        file.set_len(file.metadata()?.len() + missing * FRAME_LEN)?;
        drop(file);
        repair(path)?;
    }
    Ok(())
}

#[cfg(test)]
pub mod test_support {
    use super::*;

    pub fn read(path: &Path) -> Vec<i16> {
        let mut reader = hound::WavReader::open(path).unwrap();
        assert_eq!(reader.spec().channels, 1);
        assert_eq!(reader.spec().sample_rate, SAMPLE_RATE);
        assert_eq!(reader.spec().bits_per_sample, 16);
        reader.samples().map(Result::unwrap).collect()
    }

    pub fn write(path: &Path, samples: &[i16]) {
        let mut writer = WavWriter::create(path).unwrap();
        writer.write(samples).unwrap();
        writer.finish(samples.len() as u64).unwrap();
    }
}

#[cfg(test)]
mod tests {
    use super::{test_support::read, *};

    fn file() -> (tempfile::TempDir, std::path::PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("audio.wav");
        (dir, path)
    }

    #[test]
    fn writes_samples_and_silence() {
        let (_dir, path) = file();
        let mut writer = WavWriter::create(&path).unwrap();
        writer.write(&[1, -2]).unwrap();
        writer.write_silence(100_000).unwrap();
        writer.write(&[3]).unwrap();
        writer.finish(100_003).unwrap();

        let samples = read(&path);
        assert_eq!(samples.len(), 100_003);
        assert_eq!(samples[..3], [1, -2, 0]);
        assert_eq!(samples[100_002], 3);
    }

    #[test]
    fn finish_pads_and_cuts() {
        let (_dir, path) = file();
        let mut writer = WavWriter::create(&path).unwrap();
        writer.write(&[1, 2, 3]).unwrap();
        writer.finish(2).unwrap();
        assert_eq!(read(&path), [1, 2]);

        let mut writer = WavWriter::create(&path).unwrap();
        writer.write(&[1]).unwrap();
        writer.finish(3).unwrap();
        assert_eq!(read(&path), [1, 0, 0]);
    }

    #[test]
    fn flushed_audio_is_readable_while_writing() {
        let (_dir, path) = file();
        let mut writer = WavWriter::create(&path).unwrap();
        writer.write(&[1, 2]).unwrap();
        writer.flush().unwrap();
        assert_eq!(read(&path), [1, 2]);
        writer.write(&[3]).unwrap();
        writer.finish(3).unwrap();
        assert_eq!(read(&path), [1, 2, 3]);
    }

    #[test]
    fn repairs_a_stale_header() {
        let (_dir, path) = file();
        let mut writer = WavWriter::create(&path).unwrap();
        writer.write(&[7; 48_000]).unwrap();
        writer.flush().unwrap();
        drop(writer);
        let mut raw = OpenOptions::new().append(true).open(&path).unwrap();
        raw.write_all(&[0; 96_000 * 2]).unwrap();
        assert_eq!(read(&path).len(), 48_000);

        assert_eq!(repair(&path).unwrap(), 144_000);
        assert_eq!(read(&path).len(), 144_000);
    }

    #[test]
    fn repair_drops_a_trailing_half_sample() {
        let (_dir, path) = file();
        test_support::write(&path, &[1, 2, 3]);
        let mut raw = OpenOptions::new().append(true).open(&path).unwrap();
        raw.write_all(&[9]).unwrap();

        assert_eq!(repair(&path).unwrap(), 3);
        assert_eq!(read(&path), [1, 2, 3]);
    }

    #[test]
    fn repair_leaves_foreign_files_untouched() {
        let (_dir, path) = file();
        for content in [&b""[..], b"garbage", &[7; 100]] {
            std::fs::write(&path, content).unwrap();
            assert!(repair(&path).is_err());
            assert_eq!(std::fs::read(&path).unwrap(), content);
        }
    }
}
