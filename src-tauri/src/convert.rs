//! Replaces the WAV files of a finished recording by FLAC.

use std::{
    fs::{self, File},
    io::{self, BufReader, BufWriter},
    path::Path,
    time::Duration,
};

use flac_codec::{
    decode::FlacSampleReader,
    encode::{FlacSampleWriter, Options},
};
use hound::WavReader;

use crate::{
    library::{Library, LibraryError, Metadata, RecordingState, Track},
    settings::AudioFormat,
    wav::SAMPLE_RATE,
};

const BLOCK_SAMPLES: usize = 48_000;
/// Waits between attempts to save the metadata.
const RETRY_DELAYS: [Duration; 3] = [
    Duration::from_millis(250),
    Duration::from_secs(1),
    Duration::from_secs(3),
];

/// Converts every WAV track, then marks the recording as ready. A track that cannot be
/// converted stays in WAV and adds a warning.
pub fn convert_recording(
    library: &Library,
    id: &str,
    free_space: &dyn Fn(&Path) -> io::Result<u64>,
) -> Result<(), LibraryError> {
    let dir = library.dir(id)?;
    let mut warning = None;

    for track in library.load(id)?.tracks {
        let Some(stem) = track.file.strip_suffix(".wav") else {
            continue;
        };
        let wav = dir.join(&track.file);
        let file = format!("{stem}.flac");

        match convert_track(&wav, &dir.join(&file), free_space) {
            Ok(Outcome::Converted) => {
                update_with_retries(library, id, |metadata| {
                    for saved in &mut metadata.tracks {
                        if saved.kind == track.kind {
                            saved.file.clone_from(&file);
                        }
                    }
                })?;
                // Only now is the FLAC the official copy. A leftover WAV is harmless and
                // gets removed the next time the app opens.
                if let Err(error) = fs::remove_file(&wav) {
                    eprintln!("Could not remove {}: {error}", wav.display());
                }
            }
            Ok(Outcome::Empty) => {}
            Ok(Outcome::NoSpace) => {
                warning = Some("Sem espaço para converter. O áudio foi mantido em WAV.");
            }
            Err(error) => {
                eprintln!("Could not convert {}: {error}", wav.display());
                warning = Some("A conversão para FLAC falhou. O áudio foi mantido em WAV.");
            }
        }
    }

    update_with_retries(library, id, |metadata| {
        let is_flac = |track: &Track| track.file.ends_with(".flac");
        metadata.format = if metadata.tracks.iter().all(is_flac) {
            AudioFormat::Flac
        } else {
            AudioFormat::Wav
        };
        metadata.state = RecordingState::Ready;
        metadata.warnings.extend(warning.map(str::to_owned));
    })
}

/// Converts and tells the user if the recording could not be updated.
pub fn convert_or_warn(
    library: &Library,
    id: &str,
    free_space: &dyn Fn(&Path) -> io::Result<u64>,
    warn: &dyn Fn(&str),
) {
    if let Err(error) = convert_recording(library, id, free_space) {
        eprintln!("Could not convert {id}: {error}");
        warn(
            "Não foi possível concluir a conversão de uma gravação. O áudio foi mantido. \
             Feche e abra o Griska para tentar de novo.",
        );
    }
}

/// Without this, a passing error would leave the recording as converting until the app
/// is opened again.
fn update_with_retries(
    library: &Library,
    id: &str,
    change: impl Fn(&mut Metadata),
) -> Result<(), LibraryError> {
    with_retries(id, || library.update(id, &change).map(|_| ()))
}

/// For changes that must not be lost because of a passing error.
pub fn with_retries(
    id: &str,
    change: impl Fn() -> Result<(), LibraryError>,
) -> Result<(), LibraryError> {
    for delay in RETRY_DELAYS {
        match change() {
            Err(error) if !matches!(error, LibraryError::NotFound) => {
                eprintln!("Could not update {id}, trying again: {error}");
            }
            result => return result,
        }
        std::thread::sleep(delay);
    }
    change()
}

enum Outcome {
    Converted,
    /// FLAC cannot represent a file without audio.
    Empty,
    NoSpace,
}

fn convert_track(
    wav: &Path,
    flac: &Path,
    free_space: &dyn Fn(&Path) -> io::Result<u64>,
) -> io::Result<Outcome> {
    if open_wav(wav)?.len() == 0 {
        return Ok(Outcome::Empty);
    }
    if free_space(wav)? < fs::metadata(wav)?.len() {
        return Ok(Outcome::NoSpace);
    }

    let temporary = flac.with_extension("flac.tmp");
    let result = encode(wav, &temporary).and_then(|()| {
        if !same_samples(wav, &temporary)? {
            return Err(io::Error::other("the converted audio is different"));
        }
        fs::rename(&temporary, flac)
    });
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result.map(|()| Outcome::Converted)
}

/// Whether both files hold exactly the same audio.
pub fn same_samples(wav: &Path, flac: &Path) -> io::Result<bool> {
    let mut wav = open_wav(wav)?;
    let mut expected = wav.samples::<i16>();
    let mut flac =
        FlacSampleReader::new(BufReader::new(File::open(flac)?)).map_err(io::Error::other)?;

    let mut block = vec![0; BLOCK_SAMPLES];
    loop {
        let len = flac.read(&mut block).map_err(io::Error::other)?;
        if len == 0 {
            return Ok(expected.next().is_none());
        }
        for sample in &block[..len] {
            match expected.next().transpose().map_err(io::Error::other)? {
                Some(original) if i32::from(original) == *sample => {}
                _ => return Ok(false),
            }
        }
    }
}

pub fn encode(wav: &Path, flac: &Path) -> io::Result<()> {
    let mut wav = open_wav(wav)?;
    let output = BufWriter::new(File::create(flac)?);
    let mut writer = FlacSampleWriter::new(output, Options::default(), SAMPLE_RATE, 16, 1, None)
        .map_err(io::Error::other)?;

    let mut block = Vec::with_capacity(BLOCK_SAMPLES);
    let mut samples = wav.samples::<i16>();
    loop {
        block.clear();
        for sample in samples.by_ref().take(BLOCK_SAMPLES) {
            block.push(i32::from(sample.map_err(io::Error::other)?));
        }
        if block.is_empty() {
            break;
        }
        writer.write(&block).map_err(io::Error::other)?;
    }
    writer.finalize().map_err(io::Error::other)?;
    File::options().write(true).open(flac)?.sync_all()
}

fn open_wav(path: &Path) -> io::Result<WavReader<BufReader<File>>> {
    WavReader::open(path).map_err(io::Error::other)
}

#[cfg(test)]
mod tests {
    use chrono::Local;

    use super::*;
    use crate::{library::TrackKind, wav::test_support::write};

    const PLENTY: u64 = u64::MAX;

    /// A recording waiting for conversion, with one WAV per given track.
    fn recording(tracks: &[(TrackKind, &[i16])]) -> (tempfile::TempDir, Library, String) {
        let dir = tempfile::tempdir().unwrap();
        let library = Library::new(dir.path().join("recordings"));
        let id = library.create(Local::now(), AudioFormat::Flac).unwrap().id;
        let folder = library.dir(&id).unwrap();
        library
            .update(&id, |metadata| {
                metadata.state = RecordingState::Converting;
                for (kind, samples) in tracks {
                    let file = format!("{}.wav", kind.file_stem());
                    write(&folder.join(&file), samples);
                    metadata.tracks.push(Track {
                        kind: *kind,
                        file,
                        device_name: "Device".to_owned(),
                    });
                }
            })
            .unwrap();
        (dir, library, id)
    }

    fn noise(len: usize) -> Vec<i16> {
        let mut state = 1u32;
        (0..len)
            .map(|_| {
                state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                (state >> 16) as i16
            })
            .collect()
    }

    fn read_flac(path: &Path) -> Vec<i16> {
        let mut samples = Vec::new();
        FlacSampleReader::new(BufReader::new(File::open(path).unwrap()))
            .unwrap()
            .read_to_end(&mut samples)
            .unwrap();
        samples.into_iter().map(|sample| sample as i16).collect()
    }

    #[test]
    fn converts_and_removes_the_wav() {
        let audio = noise(100_000);
        let (_dir, library, id) = recording(&[(TrackKind::Microphone, &audio)]);

        convert_recording(&library, &id, &|_| Ok(PLENTY)).unwrap();

        let folder = library.dir(&id).unwrap();
        let metadata = library.load(&id).unwrap();
        assert_eq!(metadata.state, RecordingState::Ready);
        assert_eq!(metadata.format, AudioFormat::Flac);
        assert_eq!(metadata.tracks[0].file, "microphone.flac");
        assert!(metadata.warnings.is_empty());
        assert_eq!(read_flac(&folder.join("microphone.flac")), audio);
        assert!(!folder.join("microphone.wav").exists());
        assert!(!folder.join("microphone.flac.tmp").exists());
    }

    #[test]
    fn keeps_the_wav_without_space() {
        let audio = noise(1_000);
        let (_dir, library, id) = recording(&[(TrackKind::Microphone, &audio)]);

        convert_recording(&library, &id, &|_| Ok(2_043)).unwrap();

        let metadata = library.load(&id).unwrap();
        assert_eq!(metadata.state, RecordingState::Ready);
        assert_eq!(metadata.format, AudioFormat::Wav);
        assert_eq!(metadata.tracks[0].file, "microphone.wav");
        assert_eq!(metadata.warnings.len(), 1);
        let wav = library.dir(&id).unwrap().join("microphone.wav");
        assert_eq!(crate::wav::test_support::read(&wav), audio);
    }

    #[test]
    fn detects_a_different_sample() {
        let dir = tempfile::tempdir().unwrap();
        let (wav, other) = (dir.path().join("a.wav"), dir.path().join("b.wav"));
        let flac = dir.path().join("a.flac");
        let mut audio = noise(60_000);
        write(&wav, &audio);
        encode(&wav, &flac).unwrap();
        assert!(same_samples(&wav, &flac).unwrap());

        audio[59_999] ^= 1;
        write(&other, &audio);
        assert!(!same_samples(&other, &flac).unwrap());
        write(&other, &audio[..59_000]);
        assert!(!same_samples(&other, &flac).unwrap());
    }

    #[test]
    fn keeps_the_wav_when_conversion_fails() {
        let audio = noise(1_000);
        let (_dir, library, id) = recording(&[(TrackKind::Microphone, &audio)]);
        let folder = library.dir(&id).unwrap();
        fs::create_dir(folder.join("microphone.flac.tmp")).unwrap();

        convert_recording(&library, &id, &|_| Ok(PLENTY)).unwrap();

        let metadata = library.load(&id).unwrap();
        assert_eq!(metadata.state, RecordingState::Ready);
        assert_eq!(metadata.format, AudioFormat::Wav);
        assert_eq!(metadata.warnings.len(), 1);
        assert!(folder.join("microphone.wav").exists());
    }

    #[test]
    fn resumes_after_the_first_track() {
        let audio = noise(5_000);
        let tracks = [
            (TrackKind::Microphone, &audio[..]),
            (TrackKind::System, &audio[..]),
        ];
        let (_dir, library, id) = recording(&tracks);
        let folder = library.dir(&id).unwrap();
        encode(
            &folder.join("microphone.wav"),
            &folder.join("microphone.flac"),
        )
        .unwrap();
        fs::remove_file(folder.join("microphone.wav")).unwrap();
        library
            .update(&id, |m| m.tracks[0].file = "microphone.flac".to_owned())
            .unwrap();

        convert_recording(&library, &id, &|_| Ok(PLENTY)).unwrap();

        let metadata = library.load(&id).unwrap();
        assert_eq!(metadata.state, RecordingState::Ready);
        assert_eq!(metadata.format, AudioFormat::Flac);
        assert_eq!(metadata.tracks[1].file, "system.flac");
        assert!(metadata.warnings.is_empty());
        assert_eq!(read_flac(&folder.join("microphone.flac")), audio);
    }

    /// Makes every change to the metadata fail while the returned folder exists.
    fn block_metadata(library: &Library, id: &str) -> std::path::PathBuf {
        let blocker = library.dir(id).unwrap().join("metadata.json.tmp");
        fs::create_dir(&blocker).unwrap();
        blocker
    }

    #[test]
    fn survives_a_temporary_metadata_error() {
        // Without audio, only the last update happens.
        for (audio, file) in [
            (noise(1_000), "microphone.flac"),
            (vec![], "microphone.wav"),
        ] {
            let (_dir, library, id) = recording(&[(TrackKind::Microphone, &audio)]);
            let blocker = block_metadata(&library, &id);
            let unblock = std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_millis(300));
                fs::remove_dir(blocker).unwrap();
            });

            let result = convert_recording(&library, &id, &|_| Ok(PLENTY));
            unblock.join().unwrap();

            result.unwrap();
            let metadata = library.load(&id).unwrap();
            assert_eq!(metadata.state, RecordingState::Ready);
            assert_eq!(metadata.tracks[0].file, file);
            assert!(metadata.warnings.is_empty());
        }
    }

    #[test]
    fn a_lasting_metadata_error_is_explained_and_keeps_the_wav() {
        let audio = noise(1_000);
        let (_dir, library, id) = recording(&[(TrackKind::Microphone, &audio)]);
        let blocker = block_metadata(&library, &id);
        let warnings = std::cell::RefCell::new(Vec::new());
        let warn = |message: &str| warnings.borrow_mut().push(message.to_owned());

        convert_or_warn(&library, &id, &|_| Ok(PLENTY), &warn);

        assert_eq!(warnings.borrow().len(), 1);
        assert_eq!(library.load(&id).unwrap().tracks[0].file, "microphone.wav");
        let wav = library.dir(&id).unwrap().join("microphone.wav");
        assert_eq!(crate::wav::test_support::read(&wav), audio);

        // The next start finishes the work.
        fs::remove_dir(blocker).unwrap();
        assert_eq!(
            crate::recovery::recover(&library),
            std::slice::from_ref(&id)
        );
        convert_or_warn(&library, &id, &|_| Ok(PLENTY), &warn);
        assert_eq!(warnings.borrow().len(), 1);
        let metadata = library.load(&id).unwrap();
        assert_eq!(metadata.state, RecordingState::Ready);
        assert_eq!(metadata.tracks[0].file, "microphone.flac");
        assert!(!wav.exists());
    }

    #[test]
    fn handles_an_empty_track() {
        let (_dir, library, id) = recording(&[(TrackKind::Microphone, &[])]);
        convert_recording(&library, &id, &|_| Ok(PLENTY)).unwrap();

        let metadata = library.load(&id).unwrap();
        assert_eq!(metadata.state, RecordingState::Ready);
        assert!(metadata.warnings.is_empty());
        let file = library.dir(&id).unwrap().join(&metadata.tracks[0].file);
        assert!(file.exists());
    }
}
