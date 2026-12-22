//! Copies of the recordings for use outside the app: one folder each, with the audio and the
//! transcript and the summary as text. Also each of these two alone, as Markdown or text.

use std::{
    fs::{self, File},
    io,
    path::{Path, PathBuf},
};

use chrono::DateTime;
use serde::{Deserialize, Serialize};

use crate::i18n::{fill, tr};
use crate::{
    library::{
        Library, LibraryError, Metadata, RecordingState, RecordingSummary, TrackKind,
        TranscriptionState,
    },
    storage::available_bytes,
    summary::{Content, Summary},
    transcription::transcript::Transcript,
};

const TRANSCRIPT_FILE: &str = "transcript.txt";
const SUMMARY_FILE: &str = "summary.txt";
/// Marks a folder still being copied, so that an interrupted copy does not look complete.
pub const PARTIAL_SUFFIX: &str = ".griska-partial";
/// File systems allow 255 bytes in a name. Leaves room for the suffixes.
const MAX_NAME_BYTES: usize = 200;
const MAX_NAME_CHARS: usize = 80;

/// What a copy says to the user.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    pub message: String,
    /// Whether nothing was left out.
    pub is_complete: bool,
}

impl Report {
    /// `problems` are empty when nothing was left out.
    pub fn new(done: String, problems: &[&str]) -> Self {
        let problems: Vec<&str> = problems
            .iter()
            .copied()
            .filter(|text| !text.is_empty())
            .collect();
        Self {
            message: format!("{done} {}", problems.join(" ")).trim().to_owned(),
            is_complete: problems.is_empty(),
        }
    }
}

/// Copies the recordings `ids`, or all of them, into `destination`. Never replaces what is there.
pub fn export(
    library: &Library,
    ids: Option<&[String]>,
    destination: &Path,
) -> Result<Report, String> {
    let mut recordings = library.list();
    if let Some(ids) = ids {
        recordings.retain(|recording| ids.contains(&recording.metadata.id));
    }
    check_destination(library, &recordings, destination)?;

    let outcome = copy_each(&recordings, |recording| {
        export_one(library, recording, destination)
    });
    let report = fill(
        tr().export_done,
        &[
            ("count", &outcome.done),
            ("total", &recordings.len()),
            ("folder", &destination.display()),
        ],
    );
    Ok(Report::new(report, &[&outcome.problems]))
}

/// Copies can only go outside the library, where there is space for them.
pub fn check_destination(
    library: &Library,
    recordings: &[RecordingSummary],
    destination: &Path,
) -> Result<(), String> {
    let is_inside = match (destination.canonicalize(), library.root().canonicalize()) {
        (Ok(destination), Ok(root)) => destination.starts_with(root),
        _ => false,
    };
    if is_inside {
        return Err(tr().export_inside_library.to_owned());
    }
    let needed: u64 = recordings
        .iter()
        .map(|recording| recording.size_bytes)
        .sum();
    if available_bytes(destination).is_ok_and(|available| available < needed) {
        return Err(tr().export_no_space.to_owned());
    }
    Ok(())
}

pub struct Outcome {
    pub done: usize,
    /// Says what was left out and why. Empty when nothing was.
    pub problems: String,
}

/// One that fails does not stop the others.
pub fn copy_each(
    recordings: &[RecordingSummary],
    mut copy: impl FnMut(&RecordingSummary) -> Result<(), LibraryError>,
) -> Outcome {
    let mut failed: Vec<&str> = Vec::new();
    let mut errors: Vec<String> = Vec::new();
    for recording in recordings {
        if let Err(error) = copy(recording) {
            failed.push(&recording.metadata.title);
            let message = error.copy_message();
            if !errors.contains(&message) {
                errors.push(message);
            }
        }
    }
    let problems = if failed.is_empty() {
        String::new()
    } else {
        let missing = fill(tr().copy_missing, &[("titles", &failed.join("; "))]);
        format!("{missing} {}", errors.join(" "))
    };
    Outcome {
        done: recordings.len() - failed.len(),
        problems,
    }
}

impl LibraryError {
    pub fn copy_message(&self) -> String {
        match self {
            Self::Io(error) => fill(tr().copy_failed, &[("error", error)]),
            other => other.to_string(),
        }
    }
}

/// The files of a recording still being saved are not final.
pub fn refuse_busy(recording: &RecordingSummary) -> Result<(), LibraryError> {
    match recording.metadata.state {
        RecordingState::Recording | RecordingState::Converting => Err(LibraryError::Busy),
        RecordingState::Ready | RecordingState::Failed => Ok(()),
    }
}

fn export_one(
    library: &Library,
    recording: &RecordingSummary,
    destination: &Path,
) -> Result<(), LibraryError> {
    let metadata = &recording.metadata;
    refuse_busy(recording)?;

    let source = library.dir(&metadata.id)?;
    let transcript = match metadata.transcription {
        TranscriptionState::Done => Some(library.load_transcript(&metadata.id)?),
        TranscriptionState::None | TranscriptionState::Pending => None,
    };

    let summary = library.load_summary(&metadata.id);

    let name = folder_name(&metadata.title, &metadata.id);
    let partial = create_folder(destination, &name, PARTIAL_SUFFIX)?;
    let result = copy_audio(&source, &partial)
        .and_then(|()| match &transcript {
            Some(transcript) => {
                fs::write(partial.join(TRANSCRIPT_FILE), as_text(metadata, transcript))
            }
            None => Ok(()),
        })
        .and_then(|()| match &summary {
            Some(summary) => fs::write(
                partial.join(SUMMARY_FILE),
                summary_as_text(metadata, summary),
            ),
            None => Ok(()),
        })
        .and_then(|()| finish(&partial, destination, &name).map(drop));
    if result.is_err() {
        // Created above, so nothing of the user is in it.
        let _ = fs::remove_dir_all(&partial);
    }
    Ok(result?)
}

/// How the transcript or the summary alone is saved.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TranscriptFormat {
    Markdown,
    Text,
}

impl TranscriptFormat {
    pub fn extension(self) -> &'static str {
        match self {
            Self::Markdown => "md",
            Self::Text => "txt",
        }
    }
}

/// Writes the transcript of `id` to `file`, which the user chose.
pub fn save_transcript(
    library: &Library,
    id: &str,
    format: TranscriptFormat,
    file: &Path,
) -> Result<(), LibraryError> {
    let metadata = library.load(id)?;
    let transcript = library.load_transcript(id)?;
    let text = match format {
        TranscriptFormat::Markdown => as_markdown(&metadata, &transcript),
        TranscriptFormat::Text => as_text(&metadata, &transcript),
    };
    fs::write(file, text)?;
    Ok(())
}

/// The name suggested when saving the transcript of a recording.
pub fn transcript_file_name(title: &str, id: &str, format: TranscriptFormat) -> String {
    format!("{}.{}", folder_name(title, id), format.extension())
}

/// Writes the summary of `id` to `file`, which the user chose.
pub fn save_summary(
    library: &Library,
    id: &str,
    format: TranscriptFormat,
    file: &Path,
) -> Result<(), LibraryError> {
    let metadata = library.load(id)?;
    let summary = library.load_summary(id).ok_or(LibraryError::NotFound)?;
    let text = match format {
        TranscriptFormat::Markdown => summary_as_markdown(&metadata, &summary),
        TranscriptFormat::Text => summary_as_text(&metadata, &summary),
    };
    fs::write(file, text)?;
    Ok(())
}

/// The name suggested when saving the summary of a recording. Not the one of the transcript, which
/// may go to the same folder.
pub fn summary_file_name(title: &str, id: &str, format: TranscriptFormat) -> String {
    let name = summary_title(&folder_name(title, id));
    format!("{name}.{}", format.extension())
}

/// Tells the summary of a recording from its transcript.
pub(crate) fn summary_title(title: &str) -> String {
    format!("{} - {title}", tr().summary_name)
}

/// Every audio file, even of a recording whose metadata is damaged.
pub fn copy_audio(source: &Path, target: &Path) -> io::Result<()> {
    for entry in fs::read_dir(source)? {
        let path = entry?.path();
        let is_audio = path
            .extension()
            .is_some_and(|extension| extension == "flac" || extension == "wav");
        if let (true, Some(name)) = (is_audio, path.file_name()) {
            copy_file(&path, &target.join(name))?;
        }
    }
    Ok(())
}

/// Unlike `fs::copy`, a read-only file does not give a read-only copy, which the app could not
/// change later.
pub fn copy_file(source: &Path, target: &Path) -> io::Result<()> {
    let mut copy = File::create(target)?;
    io::copy(&mut File::open(source)?, &mut copy)?;
    // The user may delete the original or unplug the disk right after.
    copy.sync_all()
}

/// `name`, or `name (2)` and so on when it is taken.
pub fn candidates(name: &str) -> impl Iterator<Item = String> + '_ {
    (1..).map(move |number: u32| match number {
        1 => name.to_owned(),
        _ => format!("{name} ({number})"),
    })
}

pub fn create_folder(parent: &Path, name: &str, suffix: &str) -> io::Result<PathBuf> {
    for name in candidates(name) {
        let path = parent.join(format!("{name}{suffix}"));
        match fs::create_dir(&path) {
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            result => return result.map(|()| path),
        }
    }
    unreachable!("the names never end")
}

/// Gives the folder its final name.
pub fn finish(partial: &Path, parent: &Path, name: &str) -> io::Result<PathBuf> {
    for name in candidates(name) {
        let path = parent.join(name);
        // Also sees a broken link, which `exists` does not.
        if path.symlink_metadata().is_err() {
            return fs::rename(partial, &path).map(|()| path);
        }
    }
    unreachable!("the names never end")
}

/// The title as a name that Windows and Linux accept.
pub fn folder_name(title: &str, id: &str) -> String {
    let mut name = String::new();
    for character in title.chars().take(MAX_NAME_CHARS) {
        let character = match character {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '-',
            other if other.is_control() => ' ',
            other => other,
        };
        if name.len() + character.len_utf8() > MAX_NAME_BYTES {
            break;
        }
        name.push(character);
    }

    // Windows drops dots and spaces at the end, and a dot at the start hides the folder on Linux.
    let name = name
        .trim()
        .trim_start_matches('.')
        .trim_end_matches(['.', ' '])
        .trim();
    if name.is_empty() {
        return id.to_owned();
    }
    if is_reserved(name) {
        return format!("_{name}");
    }
    name.to_owned()
}

/// Names of devices on Windows, with or without an extension.
fn is_reserved(name: &str) -> bool {
    let stem = name
        .split('.')
        .next()
        .unwrap_or(name)
        .trim()
        .to_ascii_uppercase();
    let is_port = ["COM", "LPT"].iter().any(|port| {
        stem.strip_prefix(port)
            .is_some_and(|number| number.len() == 1 && number.chars().all(|c| c.is_ascii_digit()))
    });
    is_port || ["CON", "PRN", "AUX", "NUL"].contains(&stem.as_str())
}

fn as_text(metadata: &Metadata, transcript: &Transcript) -> String {
    let mut text = format!("{}\n{}\n", metadata.title, recorded_date(metadata));
    if transcript.lines.is_empty() {
        text.push_str(&format!("\n{}\n", tr().no_speech));
    }
    for line in &transcript.lines {
        let time = format_duration(line.start);
        text.push_str(&format!(
            "\n[{time}] {}: {}\n",
            speaker(line.kind),
            line.text
        ));
    }
    text
}

fn summary_as_text(metadata: &Metadata, summary: &Summary) -> String {
    let body = summary_body(&summary.content, "", one_line);
    format!(
        "{}\n{}\n\n{body}\n",
        summary_title(&metadata.title),
        recorded_date(metadata)
    )
}

fn summary_as_markdown(metadata: &Metadata, summary: &Summary) -> String {
    let body = summary_body(&summary.content, "## ", |text| {
        escape_markdown(&one_line(text))
    });
    let title = summary_title(&metadata.title);
    format!("{}\n{body}\n", markdown_heading(&title, metadata))
}

/// `write` prepares each text, and `mark` goes before the titles.
pub(crate) fn summary_body(
    content: &Content,
    mark: &str,
    write: impl Fn(&str) -> String,
) -> String {
    let mut blocks = vec![write(&content.overview)];
    for section in &content.sections {
        blocks.push(format!("{mark}{}", write(&section.title)));
        blocks.extend(section.paragraphs.iter().map(|text| write(text)));
        if !section.bullets.is_empty() {
            let bullets: Vec<_> = section
                .bullets
                .iter()
                .map(|text| format!("- {}", write(text)))
                .collect();
            blocks.push(bullets.join("\n"));
        }
    }
    blocks.join("\n\n")
}

/// A line break could start a title or a list.
pub(crate) fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn markdown_heading(title: &str, metadata: &Metadata) -> String {
    let catalog = tr();
    format!(
        "# {}\n\n- **{}:** {}\n- **{}:** {}\n",
        escape_markdown(title),
        catalog.markdown_date,
        recorded_date(metadata),
        catalog.markdown_duration,
        format_duration(metadata.duration_seconds),
    )
}

fn as_markdown(metadata: &Metadata, transcript: &Transcript) -> String {
    let catalog = tr();
    let mut text = format!(
        "{}\n## {}\n",
        markdown_heading(&metadata.title, metadata),
        catalog.markdown_transcript,
    );
    if transcript.lines.is_empty() {
        text.push_str(&format!("\n{}\n", catalog.no_speech));
    }
    for line in &transcript.lines {
        let time = format_duration(line.start);
        let said = escape_markdown(&line.text);
        text.push_str(&format!("\n**[{time}] {}:** {said}\n", speaker(line.kind)));
    }
    text
}

/// So that the text shows as it was said: `#` would close a title, `&` start an entity and `~`
/// strike the text.
pub fn escape_markdown(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for character in text.chars() {
        if matches!(
            character,
            '\\' | '*' | '_' | '`' | '[' | ']' | '<' | '#' | '&' | '~'
        ) {
            escaped.push('\\');
        }
        escaped.push(character);
    }
    escaped
}

fn recorded_date(metadata: &Metadata) -> String {
    DateTime::parse_from_rfc3339(&metadata.recorded_at)
        .map(|date| date.format("%Y-%m-%d %H:%M").to_string())
        .unwrap_or_else(|_| metadata.recorded_at.clone())
}

pub fn speaker(kind: TrackKind) -> &'static str {
    match kind {
        TrackKind::Microphone => tr().speaker_microphone,
        TrackKind::System => tr().speaker_system,
    }
}

/// `m:ss`, or `h:mm:ss` from one hour on. Mirrors src/lib/format-duration.ts.
pub fn format_duration(seconds: f64) -> String {
    let total = seconds as u64;
    let (hours, minutes, seconds) = (total / 3600, total / 60 % 60, total % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

#[cfg(test)]
mod tests {
    use chrono::{Local, TimeZone};

    use super::*;
    use crate::{
        settings::AudioFormat,
        summary::{Content, Provider, Section},
        transcription::transcript::Line,
    };

    struct Setup {
        _dir: tempfile::TempDir,
        library: Library,
        destination: PathBuf,
    }

    fn setup() -> Setup {
        let dir = tempfile::tempdir().unwrap();
        let destination = dir.path().join("exported");
        fs::create_dir(&destination).unwrap();
        Setup {
            library: Library::new(dir.path().join("recordings")),
            destination,
            _dir: dir,
        }
    }

    fn add(library: &Library, day: u32, title: &str, state: RecordingState) -> String {
        let now = Local.with_ymd_and_hms(2026, 12, day, 14, 30, 0).unwrap();
        let id = library.create(now, AudioFormat::Flac, title).unwrap().id;
        library
            .update(&id, |metadata| metadata.state = state)
            .unwrap();
        fs::write(library.dir(&id).unwrap().join("microphone.flac"), title).unwrap();
        id
    }

    fn names(dir: &Path) -> Vec<String> {
        let mut names: Vec<_> = fs::read_dir(dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn copies_the_audio_and_the_transcript() {
        let Setup {
            library,
            destination,
            _dir,
        } = setup();
        let id = add(&library, 18, "Reunião 14:30", RecordingState::Ready);
        let line = |kind, start, text: &str| Line {
            kind,
            start,
            end: start + 1.0,
            text: text.into(),
        };
        let transcript = Transcript {
            version: 1,
            model: "test".into(),
            lines: vec![
                line(TrackKind::Microphone, 5.4, "Bom dia."),
                line(TrackKind::System, 3725.0, "Até mais."),
            ],
        };
        library.save_transcript(&id, &transcript).unwrap();

        let report = export(&library, None, &destination).unwrap();

        assert!(report.is_complete);

        assert_eq!(names(&destination), ["Reunião 14-30"]);
        let folder = destination.join("Reunião 14-30");
        assert_eq!(names(&folder), ["microphone.flac", "transcript.txt"]);
        assert_eq!(
            fs::read_to_string(folder.join("transcript.txt")).unwrap(),
            "Reunião 14:30\n2026-12-18 14:30\n\n[0:05] Você: Bom dia.\n\n\
             [1:02:05] Participantes: Até mais.\n"
        );
        assert!(library.load_transcript(&id).is_ok());
    }

    #[test]
    fn saves_the_transcript_as_markdown() {
        let Setup {
            library,
            destination,
            _dir,
        } = setup();
        let id = add(&library, 18, "Reunião 14:30", RecordingState::Ready);
        let line = |kind, start, text: &str| Line {
            kind,
            start,
            end: start + 1.0,
            text: text.into(),
        };
        let transcript = Transcript {
            version: 1,
            model: "test".into(),
            lines: vec![
                line(TrackKind::Microphone, 5.4, "Bom dia."),
                line(TrackKind::System, 3725.0, "Até mais."),
            ],
        };
        library.save_transcript(&id, &transcript).unwrap();
        library
            .update(&id, |metadata| metadata.duration_seconds = 3726.0)
            .unwrap();
        let file = destination.join("Reunião.md");

        save_transcript(&library, &id, TranscriptFormat::Markdown, &file).unwrap();

        assert_eq!(
            fs::read_to_string(file).unwrap(),
            "# Reunião 14:30\n\n- **Data:** 2026-12-18 14:30\n- **Duração:** 1:02:06\n\n\
             ## Transcrição\n\n**[0:05] Você:** Bom dia.\n\n\
             **[1:02:05] Participantes:** Até mais.\n"
        );
        assert_eq!(
            transcript_file_name("a/b: c", "id", TranscriptFormat::Markdown),
            "a-b- c.md"
        );
    }

    #[test]
    fn saves_the_transcript_as_text() {
        let Setup {
            library,
            destination,
            _dir,
        } = setup();
        let id = add(&library, 18, "A", RecordingState::Ready);
        let transcript = Transcript {
            version: 1,
            model: "test".into(),
            lines: vec![Line {
                kind: TrackKind::Microphone,
                start: 5.4,
                end: 6.4,
                text: "Bom dia.".into(),
            }],
        };
        library.save_transcript(&id, &transcript).unwrap();
        let file = destination.join("A.txt");

        save_transcript(&library, &id, TranscriptFormat::Text, &file).unwrap();

        let metadata = library.load(&id).unwrap();
        assert_eq!(
            fs::read_to_string(file).unwrap(),
            as_text(&metadata, &transcript)
        );
        assert_eq!(
            transcript_file_name("A", "id", TranscriptFormat::Text),
            "A.txt"
        );
    }

    #[test]
    fn markdown_needs_a_transcript() {
        let Setup {
            library,
            destination,
            _dir,
        } = setup();
        let id = add(&library, 18, "A", RecordingState::Ready);

        let file = destination.join("A.md");
        assert!(save_transcript(&library, &id, TranscriptFormat::Markdown, &file).is_err());
        assert!(names(&destination).is_empty());
    }

    #[test]
    fn markdown_without_speech() {
        let Setup { library, _dir, .. } = setup();
        add(&library, 18, "*Pauta*", RecordingState::Ready);
        let metadata = library.list().remove(0).metadata;
        let transcript = Transcript {
            version: 1,
            model: "test".into(),
            lines: vec![],
        };

        let markdown = as_markdown(&metadata, &transcript);

        assert!(markdown.starts_with("# \\*Pauta\\*\n"), "{markdown}");
        assert!(
            markdown.ends_with("## Transcrição\n\nNenhuma fala encontrada\n"),
            "{markdown}"
        );
    }

    #[test]
    fn markdown_escapes_formatting() {
        assert_eq!(
            escape_markdown(r"a*b_c`d[e]f<g\h"),
            r"a\*b\_c\`d\[e\]f\<g\\h"
        );
        assert_eq!(escape_markdown("Até 22 vezes."), "Até 22 vezes.");
        assert_eq!(escape_markdown("a & b ~x~ #1"), r"a \& b \~x\~ \#1");
    }

    #[test]
    fn never_replaces_what_is_there() {
        let Setup {
            library,
            destination,
            _dir,
        } = setup();
        add(&library, 17, "A", RecordingState::Ready);
        add(&library, 18, "A", RecordingState::Ready);
        fs::create_dir(destination.join("A")).unwrap();

        export(&library, None, &destination).unwrap();

        assert_eq!(names(&destination), ["A", "A (2)", "A (3)"]);
        assert!(names(&destination.join("A")).is_empty());
    }

    #[test]
    fn copies_only_the_chosen_ones() {
        let Setup {
            library,
            destination,
            _dir,
        } = setup();
        let id = add(&library, 17, "A", RecordingState::Ready);
        add(&library, 18, "B", RecordingState::Ready);

        export(&library, Some(&[id]), &destination).unwrap();

        assert_eq!(names(&destination), ["A"]);
    }

    #[test]
    fn explains_what_was_left_out() {
        let Setup {
            library,
            destination,
            _dir,
        } = setup();
        add(&library, 17, "Pronta", RecordingState::Ready);
        add(&library, 18, "Salvando", RecordingState::Converting);

        let report = export(&library, None, &destination).unwrap();

        assert_eq!(names(&destination), ["Pronta"]);
        assert!(!report.is_complete);
        let report = report.message;
        assert!(report.contains("1 de 2"), "{report}");
        assert!(report.contains("Salvando"), "{report}");
        assert!(report.contains(tr().recording_busy), "{report}");
    }

    #[test]
    fn damaged_recordings_keep_their_audio() {
        let Setup {
            library,
            destination,
            _dir,
        } = setup();
        let id = add(&library, 18, "A", RecordingState::Ready);
        fs::write(library.dir(&id).unwrap().join("metadata.json"), "{").unwrap();

        export(&library, None, &destination).unwrap();

        let exported = names(&destination);
        assert_eq!(names(&destination.join(&exported[0])), ["microphone.flac"]);
    }

    #[test]
    fn refuses_the_library_itself() {
        let Setup { library, _dir, .. } = setup();
        let id = add(&library, 18, "A", RecordingState::Ready);

        for inside in [library.root().to_owned(), library.dir(&id).unwrap()] {
            assert!(export(&library, None, &inside).is_err());
        }
        assert_eq!(names(library.root()), [id]);
    }

    #[test]
    fn names_work_on_every_system() {
        for (title, expected) in [
            ("a/b\\c: d?", "a-b-c- d-"),
            ("..", "id"),
            ("../fora", "-fora"),
            (".oculta", "oculta"),
            ("Fim. ", "Fim"),
            ("con", "_con"),
            ("COM1.txt", "_COM1.txt"),
            ("Contrato", "Contrato"),
        ] {
            assert_eq!(folder_name(title, "id"), expected);
        }
        assert!(folder_name(&"😀".repeat(120), "id").len() <= MAX_NAME_BYTES);
    }

    fn summary(bullet: &str) -> Summary {
        Summary {
            version: 1,
            provider: Provider::OpenAi,
            model: "test".into(),
            created_at: "2026-12-22T10:00:00-03:00".into(),
            content: Content {
                overview: "Texto.".into(),
                sections: vec![Section {
                    title: "Decisões".into(),
                    paragraphs: vec![],
                    bullets: vec![bullet.into()],
                }],
            },
        }
    }

    /// What `format` writes for a summary with one bullet.
    fn saved_summary(bullet: &str, format: TranscriptFormat) -> String {
        let Setup {
            library,
            destination,
            _dir,
        } = setup();
        let id = add(&library, 21, "Pauta #1", RecordingState::Ready);
        library
            .update(&id, |metadata| metadata.duration_seconds = 130.0)
            .unwrap();
        library.save_summary(&id, &summary(bullet)).unwrap();
        let file = destination.join("file");
        save_summary(&library, &id, format, &file).unwrap();
        fs::read_to_string(file).unwrap()
    }

    #[test]
    fn writes_a_summary_as_markdown() {
        assert_eq!(
            saved_summary("Lançar a 0.1.0", TranscriptFormat::Markdown),
            "# Resumo - Pauta \\#1\n\n- **Data:** 2026-12-21 14:30\n- **Duração:** 2:10\n\n\
             Texto.\n\n## Decisões\n\n- Lançar a 0.1.0\n"
        );
        assert_eq!(
            summary_file_name("a/b", "id", TranscriptFormat::Markdown),
            "Resumo - a-b.md"
        );
    }

    #[test]
    fn writes_a_summary_as_text() {
        assert_eq!(
            saved_summary("Lançar a *0.1.0*", TranscriptFormat::Text),
            "Resumo - Pauta #1\n2026-12-21 14:30\n\nTexto.\n\nDecisões\n\n- Lançar a *0.1.0*\n"
        );
    }

    #[test]
    fn a_line_break_does_not_open_a_markdown_block() {
        let text = saved_summary("a\n# b", TranscriptFormat::Markdown);
        assert!(text.ends_with("- a \\# b\n"), "{text}");
    }

    #[test]
    fn exports_the_summary_too() {
        let Setup {
            library,
            destination,
            _dir,
        } = setup();
        let id = add(&library, 17, "A", RecordingState::Ready);
        add(&library, 18, "B", RecordingState::Ready);
        library.save_summary(&id, &summary("a")).unwrap();

        export(&library, None, &destination).unwrap();

        assert_eq!(
            names(&destination.join("A")),
            ["microphone.flac", "summary.txt"]
        );
        assert_eq!(names(&destination.join("B")), ["microphone.flac"]);
    }
}
