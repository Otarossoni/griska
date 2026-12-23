//! Repairs what an unexpected shutdown left behind. Runs once, when the app opens.

use std::{fs, io, path::Path};

use crate::i18n::{localize_warning, tr};
use crate::{
    convert::same_samples,
    library::{Library, LibraryError, Metadata, RecordingState, Track, TrackKind},
    recorder::{
        session::{silence_message, MIN_DURATION_TO_JUDGE_SILENCE},
        track::waveform,
    },
    settings::AudioFormat,
    wav::{self, SAMPLE_RATE},
};

pub const WAVEFORM_BARS: usize = 34;

/// Repairs interrupted recordings and returns the ids that still need conversion.
pub fn recover(library: &Library) -> Vec<String> {
    let mut pending = Vec::new();

    for summary in library.list().into_iter().rev() {
        let id = summary.metadata.id;
        match recover_one(library, &id) {
            Ok(RecordingState::Converting) => pending.push(id),
            Ok(_) => {}
            Err(error) => eprintln!("Could not recover {id}: {error}"),
        }
    }
    library.finish_deletions();
    pending
}

/// Returns the state the recording ends up in.
pub fn recover_one(library: &Library, id: &str) -> Result<RecordingState, LibraryError> {
    let metadata = library.load(id)?;
    let dir = library.dir(id)?;

    library.remove_temporary_files(id)?;
    for track in &metadata.tracks {
        remove_converted_wav(&dir, track);
    }
    if metadata.state != RecordingState::Recording {
        return Ok(metadata.state);
    }

    let repaired = match repair_tracks(&dir, &metadata) {
        // Left as it is, to be tried again the next time the app opens.
        Err(error) if !is_damage(&error) => return Err(error.into()),
        repaired => repaired,
    };
    let metadata = library.update(id, |metadata| {
        metadata.recovered = true;
        match repaired {
            Ok(repaired) => {
                if repaired.tracks.len() < metadata.tracks.len() {
                    let warning = tr().track_not_recovered;
                    metadata.warnings.push(warning.to_owned());
                }
                metadata
                    .warnings
                    .extend(repaired.silent.into_iter().map(str::to_owned));
                metadata.tracks = repaired.tracks;
                metadata.duration_seconds = repaired.frames as f64 / f64::from(SAMPLE_RATE);
                metadata.waveform = repaired.waveform;
                metadata.state = match metadata.format {
                    AudioFormat::Flac => RecordingState::Converting,
                    AudioFormat::Wav => RecordingState::Ready,
                };
            }
            Err(error) => {
                eprintln!("Could not repair {id}: {error}");
                let warning = tr().audio_not_recovered;
                metadata.warnings.push(warning.to_owned());
                metadata.state = RecordingState::Failed;
            }
        }
    })?;
    Ok(metadata.state)
}

/// Whether the file itself is bad, and not the access to it.
fn is_damage(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::InvalidData | io::ErrorKind::UnexpectedEof | io::ErrorKind::NotFound
    )
}

struct Repaired {
    tracks: Vec<Track>,
    frames: u64,
    waveform: Vec<f32>,
    /// Texts for the user about the tracks without any sound.
    silent: Vec<&'static str>,
}

/// Keeps the tracks that can be read, all with the length of the longest one.
fn repair_tracks(dir: &Path, metadata: &Metadata) -> io::Result<Repaired> {
    let mut tracks = Vec::new();
    let mut frames = 0;
    for track in &metadata.tracks {
        match wav::repair(&dir.join(&track.file)) {
            Ok(length) => {
                frames = frames.max(length);
                tracks.push(track.clone());
            }
            Err(error) if is_damage(&error) => {
                eprintln!("Could not repair {}: {error}", track.file);
            }
            Err(error) => return Err(error),
        }
    }
    if tracks.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "no readable track",
        ));
    }

    let paths: Vec<_> = tracks.iter().map(|track| dir.join(&track.file)).collect();
    for path in &paths {
        // The player copes with tracks of different lengths.
        if let Err(error) = wav::pad(path, frames) {
            eprintln!("Could not pad {}: {error}", path.display());
        }
    }
    let is_long_enough =
        frames as f64 / f64::from(SAMPLE_RATE) >= MIN_DURATION_TO_JUDGE_SILENCE.as_secs_f64();
    let silent = tracks
        .iter()
        .zip(&paths)
        .filter(|(track, _)| is_long_enough && !track.was_muted && !was_lost(metadata, track.kind))
        .filter_map(|(track, path)| {
            let message = silence_message(track.kind, cfg!(target_os = "macos"))?;
            is_silent(path).then_some(message)
        })
        .collect();
    Ok(Repaired {
        silent,
        waveform: waveform(&paths, WAVEFORM_BARS).unwrap_or_else(|error| {
            eprintln!("Could not draw the waveform: {error}");
            vec![0.0; WAVEFORM_BARS]
        }),
        tracks,
        frames,
    })
}

/// Whether the loss of the source was already explained, maybe in another language.
fn was_lost(metadata: &Metadata, kind: TrackKind) -> bool {
    let lost = match kind {
        TrackKind::Microphone => tr().microphone_lost,
        TrackKind::System => tr().system_audio_lost,
    };
    metadata
        .warnings
        .iter()
        .any(|warning| localize_warning(warning) == lost)
}

/// Whether the file has nothing but zeros. Stops at the first sound. When in doubt it is not.
fn is_silent(path: &Path) -> bool {
    hound::WavReader::open(path).is_ok_and(|mut reader| {
        reader
            .samples::<i16>()
            .all(|sample| sample.is_ok_and(|sample| sample == 0))
    })
}

/// Removes the WAV that a conversion could not remove, if the FLAC really replaces it.
fn remove_converted_wav(dir: &Path, track: &Track) {
    let flac = dir.join(&track.file);
    let wav = flac.with_extension("wav");
    if track.file.ends_with(".flac") && wav.is_file() && same_samples(&wav, &flac).unwrap_or(false)
    {
        if let Err(error) = fs::remove_file(&wav) {
            eprintln!("Could not remove {}: {error}", wav.display());
        }
    }
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use chrono::Local;

    use super::*;
    use crate::{
        convert::convert_recording,
        library::TrackKind,
        wav::{
            test_support::{read, write},
            WavWriter,
        },
    };

    const SECOND: usize = SAMPLE_RATE as usize;

    fn library() -> (tempfile::TempDir, Library) {
        let dir = tempfile::tempdir().unwrap();
        let library = Library::new(dir.path().join("recordings"));
        (dir, library)
    }

    fn create(library: &Library, format: AudioFormat, kinds: &[TrackKind]) -> String {
        let id = library.create(Local::now(), format, "").unwrap().id;
        library
            .update(&id, |metadata| {
                metadata.tracks = kinds
                    .iter()
                    .map(|kind| Track {
                        kind: *kind,
                        file: format!("{}.wav", kind.file_stem()),
                        device_name: "Device".to_owned(),
                        was_muted: false,
                    })
                    .collect();
            })
            .unwrap();
        id
    }

    /// Audio whose header still says it is empty, as if the app had been killed.
    fn write_interrupted(path: &Path, frames: usize) {
        drop(WavWriter::create(path).unwrap());
        let mut file = fs::OpenOptions::new().append(true).open(path).unwrap();
        file.write_all(&[1].repeat(frames * 2)).unwrap();
    }

    #[test]
    fn recovers_an_interrupted_recording() {
        for (format, state) in [
            (AudioFormat::Flac, RecordingState::Converting),
            (AudioFormat::Wav, RecordingState::Ready),
        ] {
            let (_dir, library) = library();
            let id = create(
                &library,
                format,
                &[TrackKind::Microphone, TrackKind::System],
            );
            let folder = library.dir(&id).unwrap();
            write_interrupted(&folder.join("microphone.wav"), 3 * SECOND);
            write_interrupted(&folder.join("system.wav"), 2 * SECOND);

            let pending = recover(&library);

            let metadata = library.load(&id).unwrap();
            assert_eq!(metadata.state, state);
            assert!(metadata.recovered);
            assert_eq!(metadata.duration_seconds, 3.0);
            assert_eq!(metadata.waveform.len(), 34);
            assert_eq!(metadata.waveform[0], 1.0);
            assert_eq!(read(&folder.join("microphone.wav")).len(), 3 * SECOND);
            assert_eq!(read(&folder.join("system.wav")).len(), 3 * SECOND);
            let expected = if format == AudioFormat::Flac {
                vec![id]
            } else {
                vec![]
            };
            assert_eq!(pending, expected);
        }
    }

    /// Recovers a microphone that recorded these samples, and returns the warnings.
    fn warnings_after(samples: &[i16], prepare: impl FnOnce(&mut Metadata)) -> Vec<String> {
        let (_dir, library) = library();
        let id = create(&library, AudioFormat::Wav, &[TrackKind::Microphone]);
        write(&library.dir(&id).unwrap().join("microphone.wav"), samples);
        library.update(&id, prepare).unwrap();
        recover(&library);
        library.load(&id).unwrap().warnings
    }

    #[test]
    fn a_silent_microphone_is_explained() {
        let silence = vec![0; 2 * SECOND];
        assert_eq!(warnings_after(&silence, |_| {}), [tr().microphone_silent]);

        let mut noise = silence.clone();
        noise[SECOND] = 1;
        assert!(warnings_after(&noise, |_| {}).is_empty());
        // Too short to tell.
        assert!(warnings_after(&silence[..SECOND / 2], |_| {}).is_empty());
        // The user turned it off.
        assert!(
            warnings_after(&silence, |metadata| metadata.tracks[0].was_muted = true).is_empty()
        );
        let lost = warnings_after(&silence, |metadata| {
            metadata.warnings.push(tr().microphone_lost.to_owned());
        });
        assert_eq!(lost, [tr().microphone_lost]);
    }

    #[test]
    fn unreadable_audio_is_kept() {
        let (_dir, library) = library();
        let id = create(&library, AudioFormat::Flac, &[TrackKind::Microphone]);
        let path = library.dir(&id).unwrap().join("microphone.wav");
        fs::write(&path, b"garbage").unwrap();

        assert!(recover(&library).is_empty());

        let metadata = library.load(&id).unwrap();
        assert_eq!(metadata.state, RecordingState::Failed);
        assert_eq!(metadata.warnings.len(), 1);
        assert_eq!(fs::read(&path).unwrap(), b"garbage");
    }

    #[test]
    fn a_missing_waveform_does_not_condemn_the_audio() {
        let (_dir, library) = library();
        let id = create(&library, AudioFormat::Wav, &[TrackKind::Microphone]);
        let path = library.dir(&id).unwrap().join("microphone.wav");
        // Readable, but too wide for the waveform.
        let spec = hound::WavSpec {
            channels: 1,
            sample_rate: SAMPLE_RATE,
            bits_per_sample: 24,
            sample_format: hound::SampleFormat::Int,
        };
        let mut writer = hound::WavWriter::create(&path, spec).unwrap();
        (0..100).for_each(|_| writer.write_sample(1 << 20).unwrap());
        writer.finalize().unwrap();

        recover(&library);

        assert_eq!(library.load(&id).unwrap().state, RecordingState::Ready);
    }

    #[test]
    #[cfg(unix)]
    fn temporary_errors_are_retried_next_time() {
        use std::os::unix::fs::PermissionsExt;
        let (_dir, library) = library();
        let id = create(&library, AudioFormat::Wav, &[TrackKind::Microphone]);
        let path = library.dir(&id).unwrap().join("microphone.wav");
        write_interrupted(&path, SECOND);
        fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).unwrap();

        recover(&library);
        assert_eq!(library.load(&id).unwrap().state, RecordingState::Recording);

        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
        recover(&library);
        assert_eq!(library.load(&id).unwrap().state, RecordingState::Ready);
    }

    #[test]
    fn one_readable_track_is_enough() {
        let (_dir, library) = library();
        let kinds = [TrackKind::Microphone, TrackKind::System];
        let id = create(&library, AudioFormat::Wav, &kinds);
        let folder = library.dir(&id).unwrap();
        fs::write(folder.join("microphone.wav"), b"garbage").unwrap();
        write_interrupted(&folder.join("system.wav"), SECOND);

        recover(&library);

        let metadata = library.load(&id).unwrap();
        assert_eq!(metadata.state, RecordingState::Ready);
        assert_eq!(metadata.tracks.len(), 1);
        assert_eq!(metadata.tracks[0].kind, TrackKind::System);
        assert_eq!(metadata.warnings.len(), 1);
        assert!(folder.join("microphone.wav").exists());
    }

    #[test]
    #[cfg(unix)]
    fn finishes_an_interrupted_deletion() {
        use std::os::unix::fs::PermissionsExt;
        let (_dir, library) = library();
        let id = create(&library, AudioFormat::Wav, &[TrackKind::Microphone]);
        library
            .update(&id, |m| m.state = RecordingState::Ready)
            .unwrap();
        // Nothing can be removed from a read-only folder.
        let locked = library.dir(&id).unwrap().join("locked");
        fs::create_dir(&locked).unwrap();
        fs::write(locked.join("microphone.wav"), [0; 1000]).unwrap();
        fs::set_permissions(&locked, fs::Permissions::from_mode(0o500)).unwrap();

        let error = library.delete(&id).unwrap_err();
        assert!(library.list().is_empty());
        let left: Vec<_> = fs::read_dir(library.root())
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .collect();
        assert_eq!(left.len(), 1);

        let locked = left[0].join("locked");
        fs::set_permissions(&locked, fs::Permissions::from_mode(0o700)).unwrap();
        recover(&library);
        assert_eq!(fs::read_dir(library.root()).unwrap().count(), 0);
        assert!(error.to_string().contains("próxima abertura"), "{error}");
    }

    #[test]
    fn only_removes_folders_marked_for_deletion() {
        let (_dir, library) = library();
        let id = create(&library, AudioFormat::Wav, &[]);
        let root = library.root();
        let marked = root.join("2026-12-16T14-30-05.griska-deleting");
        let foreign = [
            "2026-12-16T14-30-06",
            "2026-12-16T14-30-06.deleting",
            "my folder.griska-deleting",
            ".griska-deleting",
        ];
        for name in foreign {
            fs::create_dir(root.join(name)).unwrap();
        }
        let file = root.join("2026-12-16T14-30-07.griska-deleting");
        fs::write(&file, b"x").unwrap();
        fs::create_dir(&marked).unwrap();
        fs::write(marked.join("system.wav"), b"x").unwrap();

        recover(&library);

        assert!(!marked.exists());
        assert!(library.dir(&id).is_ok());
        assert!(file.exists());
        for name in foreign {
            assert!(root.join(name).exists(), "{name}");
        }
    }

    #[test]
    fn resumes_a_pending_conversion() {
        let (_dir, library) = library();
        let id = create(&library, AudioFormat::Flac, &[TrackKind::Microphone]);
        write(&library.dir(&id).unwrap().join("microphone.wav"), &[1, 2]);
        library
            .update(&id, |m| m.state = RecordingState::Converting)
            .unwrap();

        assert_eq!(recover(&library), std::slice::from_ref(&id));
        assert!(!library.load(&id).unwrap().recovered);
    }

    #[test]
    fn cleaning_waits_for_a_change_in_progress() {
        let (_dir, library) = library();
        let id = create(&library, AudioFormat::Wav, &[]);
        library
            .update(&id, |m| m.state = RecordingState::Ready)
            .unwrap();
        let temporary = library.dir(&id).unwrap().join("metadata.json.tmp");

        std::thread::scope(|scope| {
            library
                .update(&id, |_| {
                    // As a rename would, at the moment before it replaces the metadata.
                    fs::write(&temporary, b"x").unwrap();
                    scope.spawn(|| recover_one(&library, &id).unwrap());
                    std::thread::sleep(std::time::Duration::from_millis(300));
                    assert!(temporary.exists(), "removed during a change");
                })
                .unwrap();
        });

        assert!(!temporary.exists());
    }

    #[test]
    fn removes_leftovers() {
        let (_dir, library) = library();
        let id = create(&library, AudioFormat::Flac, &[TrackKind::Microphone]);
        let folder = library.dir(&id).unwrap();
        let wav = folder.join("microphone.wav");
        write(&wav, &[1, 2, 3]);
        convert_recording(&library, &id, &|_| Ok(u64::MAX)).unwrap();
        fs::write(folder.join("system.flac.tmp"), b"x").unwrap();

        write(&wav, &[1, 2, 3]);
        recover(&library);
        assert!(!wav.exists());
        assert!(!folder.join("system.flac.tmp").exists());

        write(&wav, &[1, 2, 4]);
        recover(&library);
        assert!(wav.exists(), "a WAV with different audio must be kept");
    }
}
