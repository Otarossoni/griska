//! Complete copies of the recordings, which another Griska can bring into its library.
//!
//! A backup is a folder organized as the library itself, so it is read as one.

use std::{
    fs,
    path::{Path, PathBuf},
};

use chrono::Local;

use crate::i18n::{fill, tr};
use crate::{
    export::{
        check_destination, copy_audio, copy_each, create_folder, finish, refuse_busy, Report,
        PARTIAL_SUFFIX,
    },
    library::{Library, LibraryError, RecordingSummary},
    storage::available_bytes,
};

/// Copies every recording to a new folder in `destination`.
pub fn back_up(library: &Library, destination: &Path) -> Result<Report, String> {
    let recordings = library.list();
    check_destination(library, &recordings, destination)?;

    let failed = |error| LibraryError::Io(error).copy_message();
    let name = format!("Griska backup {}", Local::now().format("%Y-%m-%d %H-%M"));
    let partial = create_folder(destination, &name, PARTIAL_SUFFIX).map_err(failed)?;
    let outcome = copy_each(&recordings, |recording| {
        back_up_one(library, recording, &partial)
    });
    if outcome.done == 0 && !recordings.is_empty() {
        // Created above, so nothing of the user is in it.
        let _ = fs::remove_dir_all(&partial);
        return Err(outcome.problems);
    }
    let folder = finish(&partial, destination, &name).map_err(failed)?;

    let report = fill(
        tr().backup_done,
        &[
            ("count", &outcome.done),
            ("total", &recordings.len()),
            ("folder", &folder.display()),
        ],
    );
    Ok(Report::new(report, &[&outcome.problems]))
}

fn back_up_one(
    library: &Library,
    recording: &RecordingSummary,
    backup: &Path,
) -> Result<(), LibraryError> {
    refuse_busy(recording)?;
    let id = &recording.metadata.id;
    let target = backup.join(id);
    fs::create_dir(&target)?;
    let result = copy_audio(&library.dir(id)?, &target)
        .map_err(LibraryError::from)
        // Last, because a folder without them is not taken as a recording.
        .and_then(|()| library.copy_data(id, &target));
    if result.is_err() {
        let _ = fs::remove_dir_all(&target);
    }
    result
}

/// Brings the recordings of a backup that the library does not have. Never changes the others.
/// Takes the folder of the backup or the one where it is.
pub fn import(library: &Library, chosen: &Path) -> Result<Report, String> {
    let backups: Vec<_> = find_backups(chosen)
        .into_iter()
        .map(|backup| {
            let recordings = backup.list();
            (backup, recordings)
        })
        .collect();
    if backups.is_empty() {
        return Err(tr().import_not_found.to_owned());
    }

    let needed: u64 = backups
        .iter()
        .flat_map(|(_, recordings)| recordings)
        .filter(|recording| !library.has(recording))
        .map(|recording| recording.size_bytes)
        .sum();
    if available_bytes(library.root()).is_ok_and(|available| available < needed) {
        return Err(tr().import_no_space.to_owned());
    }

    let mut imported = 0;
    let mut existing = 0;
    let mut problems = Vec::new();
    for (backup, recordings) in &backups {
        let outcome = copy_each(recordings, |recording| {
            refuse_busy(recording)?;
            if library.import(backup, recording)? {
                imported += 1;
            } else {
                existing += 1;
            }
            Ok(())
        });
        problems.push(outcome.problems);
    }

    let report = fill(
        tr().import_done,
        &[("count", &imported), ("existing", &existing)],
    );
    let problems: Vec<&str> = problems.iter().map(String::as_str).collect();
    Ok(Report::new(report, &problems))
}

fn find_backups(chosen: &Path) -> Vec<Library> {
    let is_backup = |path: &PathBuf| !Library::new(path.clone()).list().is_empty();
    let chosen = chosen.to_owned();
    if is_backup(&chosen) {
        return vec![Library::new(chosen)];
    }
    fs::read_dir(&chosen)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .filter(is_backup)
        .map(Library::new)
        .collect()
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;

    use super::*;
    use crate::{
        library::{ObsidianNote, RecordingState, Track, TrackKind, TranscriptionState},
        settings::AudioFormat,
        summary::{Content, Provider, Summary},
        transcription::transcript::{Line, Transcript},
    };

    struct Setup {
        dir: tempfile::TempDir,
        library: Library,
        other: Library,
        disk: PathBuf,
    }

    fn setup() -> Setup {
        let dir = tempfile::tempdir().unwrap();
        let disk = dir.path().join("disk");
        fs::create_dir(&disk).unwrap();
        Setup {
            library: Library::new(dir.path().join("here")),
            other: Library::new(dir.path().join("there")),
            disk,
            dir,
        }
    }

    fn add(library: &Library, title: &str, seconds: f64) -> String {
        let now = Local.with_ymd_and_hms(2026, 12, 18, 14, 30, 0).unwrap();
        let id = library.create(now, AudioFormat::Flac, title).unwrap().id;
        let track = Track {
            kind: TrackKind::Microphone,
            file: "microphone.flac".into(),
            device_name: "mic".into(),
            was_muted: false,
        };
        library
            .update(&id, |metadata| {
                metadata.state = RecordingState::Ready;
                metadata.duration_seconds = seconds;
                metadata.tracks = vec![track];
            })
            .unwrap();
        fs::write(library.dir(&id).unwrap().join("microphone.flac"), title).unwrap();
        id
    }

    fn transcript() -> Transcript {
        Transcript {
            version: 1,
            model: "test".into(),
            lines: vec![Line {
                kind: TrackKind::Microphone,
                start: 0.0,
                end: 1.0,
                text: "Bom dia.".into(),
            }],
        }
    }

    fn summary() -> Summary {
        Summary {
            version: 1,
            provider: Provider::OpenAi,
            model: "test".into(),
            created_at: "2026-12-22T10:00:00-03:00".into(),
            content: Content {
                overview: "Texto.".into(),
                sections: vec![],
            },
        }
    }

    fn titles(library: &Library) -> Vec<String> {
        let mut titles: Vec<_> = library
            .list()
            .into_iter()
            .map(|recording| recording.metadata.title)
            .collect();
        titles.sort();
        titles
    }

    #[test]
    fn goes_to_another_computer_with_the_transcript() {
        let Setup {
            library,
            other,
            disk,
            dir: _dir,
        } = setup();
        let id = add(&library, "Reunião", 10.0);
        library.save_transcript(&id, &transcript()).unwrap();
        library.save_summary(&id, &summary()).unwrap();

        assert!(back_up(&library, &disk).unwrap().is_complete);
        // The disk itself, and not the folder of the backup.
        assert!(import(&other, &disk).unwrap().is_complete);

        assert_eq!(other.load(&id).unwrap(), library.load(&id).unwrap());
        assert_eq!(other.load_transcript(&id).unwrap(), transcript());
        assert_eq!(other.load_summary(&id), Some(summary()));
        let audio = other.dir(&id).unwrap().join("microphone.flac");
        assert_eq!(fs::read_to_string(audio).unwrap(), "Reunião");
    }

    #[test]
    fn importing_again_changes_nothing() {
        let Setup {
            library,
            disk,
            dir: _dir,
            ..
        } = setup();
        let id = add(&library, "Antes", 10.0);
        back_up(&library, &disk).unwrap();
        library.rename(&id, "Depois").unwrap();

        import(&library, &disk).unwrap();

        assert_eq!(titles(&library), ["Depois"]);
    }

    #[test]
    fn brings_back_a_deleted_recording() {
        let Setup {
            library,
            disk,
            dir: _dir,
            ..
        } = setup();
        let id = add(&library, "A", 10.0);
        back_up(&library, &disk).unwrap();
        library.delete(&id).unwrap();

        import(&library, &disk).unwrap();

        assert_eq!(titles(&library), ["A"]);
    }

    #[test]
    fn keeps_two_recordings_made_at_the_same_second() {
        let Setup {
            library,
            other,
            disk,
            dir: _dir,
        } = setup();
        let id = add(&library, "Daqui", 10.0);
        add(&other, "De lá", 20.0);
        back_up(&library, &disk).unwrap();

        import(&other, &disk).unwrap();
        import(&other, &disk).unwrap();

        assert_eq!(titles(&other), ["Daqui", "De lá"]);
        let new_id = format!("{id}-2");
        assert_eq!(other.load(&new_id).unwrap().id, new_id);
    }

    #[test]
    fn a_waiting_transcription_does_not_come_along() {
        let Setup {
            library,
            other,
            disk,
            dir: _dir,
        } = setup();
        let id = add(&library, "A", 10.0);
        library
            .update(&id, |metadata| {
                metadata.transcription = TranscriptionState::Pending;
            })
            .unwrap();
        back_up(&library, &disk).unwrap();

        import(&other, &disk).unwrap();

        let imported = other.load(&id).unwrap();
        assert_eq!(imported.transcription, TranscriptionState::None);
    }

    #[test]
    fn a_note_of_another_computer_does_not_come_along() {
        let Setup {
            library,
            other,
            disk,
            dir: _dir,
        } = setup();
        let id = add(&library, "A", 10.0);
        library
            .update(&id, |metadata| {
                metadata.obsidian = Some(ObsidianNote::Sent {
                    vault: "/vault".into(),
                    note: "Griska/A.md".into(),
                });
                metadata.obsidian_summary = Some(ObsidianNote::Pending);
            })
            .unwrap();
        back_up(&library, &disk).unwrap();

        import(&other, &disk).unwrap();

        assert_eq!(other.load(&id).unwrap().obsidian, None);
        assert_eq!(other.load(&id).unwrap().obsidian_summary, None);
    }

    #[test]
    fn read_only_files_give_copies_that_can_change() {
        let Setup {
            library,
            other,
            disk,
            dir: _dir,
        } = setup();
        let id = add(&library, "A", 10.0);
        for entry in fs::read_dir(library.dir(&id).unwrap()).unwrap() {
            let path = entry.unwrap().path();
            let mut permissions = path.metadata().unwrap().permissions();
            permissions.set_readonly(true);
            fs::set_permissions(path, permissions).unwrap();
        }

        back_up(&library, &disk).unwrap();
        import(&other, &disk).unwrap();

        for entry in fs::read_dir(other.dir(&id).unwrap()).unwrap() {
            assert!(!entry.unwrap().metadata().unwrap().permissions().readonly());
        }
    }

    #[test]
    fn an_interrupted_import_is_cleaned() {
        let Setup {
            library, dir: _dir, ..
        } = setup();
        let id = add(&library, "A", 10.0);
        let partial = library.root().join("2026-12-17T10-00-00.griska-importing");
        fs::create_dir(&partial).unwrap();

        assert_eq!(library.list().len(), 1);
        library.finish_deletions();

        assert!(!partial.exists());
        assert!(library.dir(&id).is_ok());
    }

    #[test]
    fn refuses_files_outside_the_recording() {
        let Setup {
            library,
            other,
            disk,
            dir: _dir,
        } = setup();
        let id = add(&library, "A", 10.0);
        library
            .update(&id, |metadata| metadata.tracks[0].file = "../x.flac".into())
            .unwrap();
        back_up(&library, &disk).unwrap();

        let report = import(&other, &disk).unwrap();

        assert!(!report.is_complete);
        let report = report.message;
        assert!(report.contains(tr().recording_corrupted), "{report}");
        assert!(!other.root().exists());
    }

    #[test]
    fn refuses_a_recording_without_its_audio() {
        let Setup {
            library,
            other,
            disk,
            dir: _dir,
        } = setup();
        let id = add(&library, "A", 10.0);
        fs::remove_file(library.dir(&id).unwrap().join("microphone.flac")).unwrap();
        back_up(&library, &disk).unwrap();

        import(&other, &disk).unwrap();

        assert!(other.list().is_empty());
    }

    #[test]
    fn a_damaged_recording_keeps_its_audio() {
        let Setup {
            library,
            other,
            disk,
            dir: _dir,
        } = setup();
        let id = add(&library, "A", 10.0);
        fs::write(library.dir(&id).unwrap().join("metadata.json"), "{").unwrap();
        back_up(&library, &disk).unwrap();

        import(&other, &disk).unwrap();
        import(&other, &disk).unwrap();

        assert_eq!(other.list().len(), 1);
        assert!(other.dir(&id).unwrap().join("microphone.flac").is_file());
    }

    #[test]
    fn a_folder_without_a_backup_is_refused() {
        let Setup {
            library,
            disk,
            dir: _dir,
            ..
        } = setup();
        fs::create_dir(disk.join("Fotos")).unwrap();

        assert_eq!(
            import(&library, &disk),
            Err(tr().import_not_found.to_owned())
        );
    }
}
