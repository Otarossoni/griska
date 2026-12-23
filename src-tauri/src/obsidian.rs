//! Transcripts and summaries as notes in an Obsidian vault, which is a folder with Markdown files. A note belongs
//! to the user once it is there: the app only replaces it when asked to.

use std::{
    fmt,
    fs::{self, File},
    io::{self, BufRead, BufReader, Write},
    path::{Component, Path, PathBuf},
    sync::{Mutex, PoisonError},
};

use chrono::DateTime;
use serde::Serialize;

use crate::i18n::{default_title_without_date, fill, summary_names, tr};
use crate::{
    export::{
        candidates, escape_markdown, folder_name, format_duration, one_line, speaker, summary_body,
        summary_title, PARTIAL_SUFFIX,
    },
    library::{Library, LibraryError, Metadata, NoteKind, ObsidianNote, TranscriptionState},
    note_template::{render, Formats, Values},
    summary::Summary,
    transcription::transcript::Transcript,
};

/// What Obsidian creates in every vault.
const VAULT_MARK: &str = ".obsidian";
/// Where a note of a summary points to the one of the transcript.
const LINK_PROPERTY: &str = "transcript";

/// One at a time, so that two never choose the same name.
static SENDING: Mutex<()> = Mutex::new(());

/// Where the notes go.
#[derive(Debug, Clone)]
pub struct Target {
    pub vault: PathBuf,
    /// Relative to the vault.
    pub folder: String,
    /// Markdown file that the notes of the transcripts follow.
    pub template: Option<PathBuf>,
    pub summary_template: Option<PathBuf>,
}

impl NoteKind {
    /// The property with the recording that the note is of. Not the same for the two, so that one
    /// is never taken for the other.
    fn id_property(self) -> &'static str {
        match self {
            Self::Transcript => "griska_id",
            Self::Summary => "griska_summary_id",
        }
    }
}

/// What a note says, besides what every note of a recording has.
struct Draft {
    kind: NoteKind,
    title: String,
    /// Markdown.
    content: String,
    /// As `name: value`.
    properties: Vec<String>,
}

impl Draft {
    fn of_transcript(metadata: &Metadata, transcript: &Transcript) -> Self {
        Self {
            kind: NoteKind::Transcript,
            title: metadata.title.clone(),
            content: said(transcript),
            properties: vec![id_of(metadata, NoteKind::Transcript)],
        }
    }

    /// `link` is the one to the transcript, when it is in the vault.
    fn of_summary(metadata: &Metadata, summary: &Summary, link: Option<&str>) -> Self {
        let body = summary_body(&summary.content, "## ", |text| escape(&one_line(text)));
        let mut properties = vec![id_of(metadata, NoteKind::Summary)];
        properties.extend(link.map(link_property));
        Self {
            kind: NoteKind::Summary,
            title: summary_title(&metadata.title),
            content: format!("{body}\n"),
            properties,
        }
    }
}

fn id_of(metadata: &Metadata, kind: NoteKind) -> String {
    format!("{}: {}", kind.id_property(), quoted(&metadata.id))
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(tag = "status", rename_all = "lowercase")]
pub enum Sending {
    Sent {
        /// The note is there, but not as the user wanted.
        #[serde(skip_serializing_if = "Option::is_none")]
        warning: Option<&'static str>,
    },
    /// Nothing was done: the user must agree to replace it.
    Exists {
        /// Whether the name of the note would change too.
        renames: bool,
    },
}

#[derive(Debug)]
pub enum SendError {
    /// Moved, deleted or in a disk that is not connected.
    VaultMissing,
    InvalidFolder,
    Library(LibraryError),
    Io(io::Error),
}

impl fmt::Display for SendError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::VaultMissing => f.write_str(tr().obsidian_vault_missing),
            Self::InvalidFolder => f.write_str(tr().obsidian_folder_invalid),
            Self::Library(error) => error.fmt(f),
            Self::Io(error) => f.write_str(&fill(tr().obsidian_not_sent, &[("error", error)])),
        }
    }
}

impl From<LibraryError> for SendError {
    fn from(error: LibraryError) -> Self {
        Self::Library(error)
    }
}

impl From<io::Error> for SendError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

pub fn is_vault(path: &Path) -> bool {
    path.join(VAULT_MARK).is_dir()
}

/// The vaults in the `obsidian.json` of each folder, without repeating. The format is not
/// documented, so anything unexpected only means no vaults.
pub fn vaults_in(config_dirs: &[PathBuf]) -> Vec<PathBuf> {
    let mut vaults = Vec::new();
    for dir in config_dirs {
        let Ok(text) = fs::read(dir.join("obsidian.json")) else {
            continue;
        };
        let config: serde_json::Value = serde_json::from_slice(&text).unwrap_or_default();
        let listed = config["vaults"].as_object().into_iter().flatten();
        for path in listed.filter_map(|(_, vault)| vault["path"].as_str()) {
            let path = PathBuf::from(path);
            if is_vault(&path) && !vaults.contains(&path) {
                vaults.push(path);
            }
        }
    }
    vaults
}

/// The folder relative to the vault, with `/`. Refuses the vault itself, which the notes would
/// fill, and what is outside it.
pub fn relative_folder(vault: &Path, folder: &Path) -> Result<String, SendError> {
    // Either may be reached through a link.
    let (vault, folder) = (vault.canonicalize()?, folder.canonicalize()?);
    let relative = folder
        .strip_prefix(&vault)
        .map_err(|_| SendError::InvalidFolder)?;
    let names: Option<Vec<&str>> = relative.iter().map(|name| name.to_str()).collect();
    let relative = names.ok_or(SendError::InvalidFolder)?.join("/");
    check_folder(&relative)?;
    Ok(relative)
}

/// The settings are a file that anyone can edit.
fn check_folder(folder: &str) -> Result<(), SendError> {
    let mut components = Path::new(folder).components().peekable();
    let is_valid = components.peek().is_some()
        && components.all(|component| match component {
            // Obsidian does not show hidden folders.
            Component::Normal(name) => !name.to_string_lossy().starts_with('.'),
            _ => false,
        });
    if is_valid {
        Ok(())
    } else {
        Err(SendError::InvalidFolder)
    }
}

/// Writes a note of a recording. One that is already there is only replaced with `replace`.
pub fn send(
    library: &Library,
    target: &Target,
    kind: NoteKind,
    id: &str,
    replace: bool,
) -> Result<Sending, SendError> {
    let _guard = SENDING.lock().unwrap_or_else(PoisonError::into_inner);
    // Never created: without the disk of the vault, the note would go to an empty folder.
    if !is_vault(&target.vault) {
        return Err(SendError::VaultMissing);
    }
    check_folder(&target.folder)?;

    let metadata = library.load(id)?;
    let name = note_name(&metadata, kind);
    let existing = find_note(target, &metadata, kind);
    let renames = existing
        .as_deref()
        .is_some_and(|note| !note_names(&metadata, kind).any(|name| is_named(note, &name)));
    if let (Some(note), false) = (&existing, replace) {
        record(library, target, kind, id, note)?;
        return Ok(Sending::Exists { renames });
    }

    let (draft, template) = match kind {
        NoteKind::Transcript => (
            Draft::of_transcript(&metadata, &library.load_transcript(id)?),
            &target.template,
        ),
        NoteKind::Summary => {
            let summary = library.load_summary(id).ok_or(LibraryError::NotFound)?;
            let link = find_note(target, &metadata, NoteKind::Transcript)
                .and_then(|note| link_to(&target.vault, &note));
            (
                Draft::of_summary(&metadata, &summary, link.as_deref()),
                &target.summary_template,
            )
        }
    };
    let template = template.as_deref().map(fs::read_to_string);
    // Without the template, the meeting still has its note.
    let warning = matches!(template, Some(Err(_))).then(|| tr().obsidian_template_missing);
    let text = match template {
        Some(Ok(template)) => {
            let formats = Formats::of_vault(&target.vault);
            templated_text(&template, &formats, &metadata, &draft)
        }
        _ => note_text(&metadata, &draft),
    };
    // It stays where the user left it, even if the folder in the settings is another now.
    let folder = match existing.as_deref().and_then(Path::parent) {
        Some(folder) => folder.to_owned(),
        None => target.vault.join(&target.folder),
    };
    fs::create_dir_all(&folder)?;
    let replaced = existing.as_deref().filter(|_| !renames);
    let note = write_note(&folder, &name, &text, replaced)?;

    record(library, target, kind, id, &note)?;
    // Last, so that a failure never leaves the user without a note.
    if let (Some(old), true) = (existing, renames) {
        fs::remove_file(&old)?;
        if kind == NoteKind::Transcript {
            if let Some(summary) = find_note(target, &metadata, NoteKind::Summary) {
                // The transcript is there. Sending the summary again also solves it.
                if let Err(error) = relink(&target.vault, &summary, &old, &note) {
                    eprintln!(
                        "Could not change the link in {}: {error}",
                        summary.display()
                    );
                }
            }
        }
    }
    Ok(Sending::Sent { warning })
}

/// Makes a note of a summary point to the new name of the transcript. Changes only that property:
/// the rest may have been edited.
fn relink(vault: &Path, summary: &Path, old: &Path, new: &Path) -> io::Result<()> {
    let property = |note| link_to(vault, note).map(|link| link_property(&link));
    let (Some(old), Some(new)) = (property(old), property(new)) else {
        return Ok(());
    };
    let text = fs::read_to_string(summary)?;
    let end = text.find("\n---").unwrap_or(0);
    let (properties, body) = text.split_at(end);
    if !properties.lines().any(|line| line == old) {
        return Ok(());
    }
    let text = format!("{}{body}", properties.replacen(&old, &new, 1));
    let folder = summary.parent().unwrap_or(vault);
    write_note(folder, "link", &text, Some(summary)).map(drop)
}

fn link_property(link: &str) -> String {
    format!("{LINK_PROPERTY}: {}", quoted(link))
}

/// Keeps where the note is.
fn record(
    library: &Library,
    target: &Target,
    kind: NoteKind,
    id: &str,
    note: &Path,
) -> Result<(), LibraryError> {
    let sent = Some(ObsidianNote::Sent {
        vault: target.vault.clone(),
        note: note.strip_prefix(&target.vault).unwrap_or(note).to_owned(),
    });
    if library.load(id)?.note(kind) != sent.as_ref() {
        library.update(id, |metadata| *metadata.note_mut(kind) = sent)?;
    }
    Ok(())
}

/// The note that is in the vault now.
fn find_note(target: &Target, metadata: &Metadata, kind: NoteKind) -> Option<PathBuf> {
    existing_note(metadata, kind)
        .filter(|note| note.starts_with(&target.vault))
        .or_else(|| unrecorded_note(target, metadata, kind))
}

/// A link of Obsidian. `None` when the folder has what cannot be in one.
fn link_to(vault: &Path, note: &Path) -> Option<String> {
    let note = note.strip_prefix(vault).ok()?.with_extension("");
    let names: Option<Vec<&str>> = note.iter().map(|name| name.to_str()).collect();
    let path = names?.join("/");
    (!path.contains(['[', ']', '#', '^', '|'])).then(|| format!("[[{path}]]"))
}

/// The note of a recording that does not know about it: the vault moved, or the app closed before
/// it was recorded.
fn unrecorded_note(target: &Target, metadata: &Metadata, kind: NoteKind) -> Option<PathBuf> {
    let folder = target.vault.join(&target.folder);
    note_names(metadata, kind).find_map(|name| {
        candidates(&name)
            .map(|name| folder.join(format!("{name}.md")))
            .take_while(|path| path.symlink_metadata().is_ok())
            .find(|path| id_in(path, kind).as_ref() == Some(&metadata.id))
    })
}

/// The note that was sent. `None` when it was never sent, was moved or is of another recording.
pub fn existing_note(metadata: &Metadata, kind: NoteKind) -> Option<PathBuf> {
    let Some(ObsidianNote::Sent { vault, note }) = metadata.note(kind) else {
        return None;
    };
    let path = vault.join(note);
    (id_in(&path, kind)? == metadata.id).then_some(path)
}

/// The recording that a note says it is of. Obsidian writes the properties again when the user
/// changes them, and may leave the quotes out.
fn id_in(note: &Path, kind: NoteKind) -> Option<String> {
    let mut lines = BufReader::new(File::open(note).ok()?)
        .lines()
        .map_while(Result::ok);
    if lines.next()?.trim_end() != "---" {
        return None;
    }
    lines
        .take_while(|line| line.trim_end() != "---")
        .find_map(|line| {
            let value = line
                .strip_prefix(kind.id_property())?
                .strip_prefix(':')?
                .trim();
            Some(value.trim_matches(['"', '\'']).to_owned())
        })
}

/// Whether the note has this name, even with a number after it.
fn is_named(note: &Path, name: &str) -> bool {
    let stem = note.file_stem().and_then(|stem| stem.to_str());
    let Some(rest) = stem.and_then(|stem| stem.strip_prefix(name)) else {
        return false;
    };
    let number = rest
        .strip_prefix(" (")
        .and_then(|rest| rest.strip_suffix(')'));
    rest.is_empty()
        || number.is_some_and(|number| {
            !number.is_empty() && number.chars().all(|character| character.is_ascii_digit())
        })
}

/// Gives the note in one step, so that Obsidian never sees half of it. Takes the place of
/// `replaced`, or a name that is free.
fn write_note(
    folder: &Path,
    name: &str,
    text: &str,
    replaced: Option<&Path>,
) -> io::Result<PathBuf> {
    // Hidden, so that it does not show up in Obsidian.
    let partial = folder.join(format!(".{name}{PARTIAL_SUFFIX}"));
    let result = File::create(&partial)
        .and_then(|mut file| {
            file.write_all(text.as_bytes())?;
            file.sync_all()
        })
        .and_then(|()| {
            let path = match replaced {
                Some(path) => path.to_owned(),
                None => free_path(folder, name),
            };
            fs::rename(&partial, &path).map(|()| path)
        });
    if result.is_err() {
        let _ = fs::remove_file(&partial);
    }
    result
}

fn free_path(folder: &Path, name: &str) -> PathBuf {
    candidates(name)
        .map(|name| folder.join(format!("{name}.md")))
        // Also sees a broken link, which `exists` does not.
        .find(|path| path.symlink_metadata().is_err())
        .expect("the names never end")
}

/// Without the extension. The one for a new note comes first, and then the ones that it has when it
/// was sent in another language.
fn note_names(metadata: &Metadata, kind: NoteKind) -> impl Iterator<Item = String> {
    let name = base_name(metadata);
    let words: Vec<_> = match kind {
        NoteKind::Transcript => vec![None],
        NoteKind::Summary => summary_names().map(Some).collect(),
    };
    words.into_iter().map(move |word| match word {
        None => name.clone(),
        // After it, so that the two are together in the list.
        Some(word) => format!("{name} - {word}"),
    })
}

fn note_name(metadata: &Metadata, kind: NoteKind) -> String {
    note_names(metadata, kind)
        .next()
        .expect("there is always one")
}

/// The date comes first, so that the notes are in order.
fn base_name(metadata: &Metadata) -> String {
    // Obsidian does not take these in links.
    let date = DateTime::parse_from_rfc3339(&metadata.recorded_at).ok();
    // The date is already in front.
    let title = date
        .and_then(|date| default_title_without_date(&metadata.title, date))
        .unwrap_or_else(|| metadata.title.clone());
    let title = title.replace(['#', '^', '[', ']'], "-");
    let title = folder_name(&title, &metadata.id);
    match date {
        Some(date) => format!("{} {title}", date.format("%Y-%m-%d")),
        None => title,
    }
}

/// The names of the properties are the same in every language, so that a search in the vault goes
/// on working when the user changes it.
fn note_text(metadata: &Metadata, draft: &Draft) -> String {
    let date = DateTime::parse_from_rfc3339(&metadata.recorded_at)
        .map(|date| format!("date: {}\n", date.format("%Y-%m-%dT%H:%M:%S")))
        .unwrap_or_default();
    let heading = match draft.kind {
        NoteKind::Transcript => format!("## {}\n\n", tr().markdown_transcript),
        // It has its own, and the name of the note says what it is.
        NoteKind::Summary => String::new(),
    };
    format!(
        "---\ntitle: {}\n{date}duration: {}\ntags:\n  - griska\n{}\n---\n\n{heading}{}",
        quoted(&draft.title),
        quoted(&format_duration(metadata.duration_seconds)),
        draft.properties.join("\n"),
        draft.content,
    )
}

fn templated_text(template: &str, formats: &Formats, metadata: &Metadata, draft: &Draft) -> String {
    let ids = [NoteKind::Transcript, NoteKind::Summary].map(NoteKind::id_property);
    let (variable, heading, reserved) = match draft.kind {
        NoteKind::Transcript => {
            // Only from a note of a summary. Otherwise it is of the user.
            let is_ours = template
                .lines()
                .any(|line| line.starts_with(NoteKind::Summary.id_property()));
            let link = is_ours.then_some(LINK_PROPERTY);
            let reserved = ids.into_iter().chain(link).collect();
            ("transcript", tr().markdown_transcript, reserved)
        }
        NoteKind::Summary => (
            "summary",
            tr().summary_name,
            [ids.as_slice(), &[LINK_PROPERTY]].concat(),
        ),
    };
    let values = Values {
        title: &metadata.title,
        date: DateTime::parse_from_rfc3339(&metadata.recorded_at).ok(),
        variable,
        content: &draft.content,
        heading,
        properties: &draft.properties,
        reserved: &reserved,
    };
    render(template, &values, formats)
}

/// What was said, one paragraph for each line.
fn said(transcript: &Transcript) -> String {
    if transcript.lines.is_empty() {
        return format!("{}\n", tr().no_speech);
    }
    let lines: Vec<String> = transcript
        .lines
        .iter()
        .map(|line| {
            let (time, text) = (format_duration(line.start), escape(&line.text));
            format!("**[{time}] {}:** {text}\n", speaker(line.kind))
        })
        .collect();
    lines.join("\n")
}

/// A text in JSON is also one in YAML.
fn quoted(text: &str) -> String {
    serde_json::Value::from(text).to_string()
}

/// Besides Markdown, Obsidian has `$` for formulas, `%%` for comments and `==` for highlights.
fn escape(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for character in escape_markdown(text).chars() {
        if matches!(character, '$' | '%' | '=') {
            escaped.push('\\');
        }
        escaped.push(character);
    }
    escaped
}

/// Does nothing when it was already sent to this vault. A transcript without speech does not wait: it
/// is only sent by hand.
pub fn mark_pending(
    library: &Library,
    kind: NoteKind,
    id: &str,
    vault: &Path,
) -> Result<(), LibraryError> {
    let has_no_speech = kind == NoteKind::Transcript
        && library
            .load_transcript(id)
            .is_ok_and(|transcript| transcript.lines.is_empty());
    library.update(id, |metadata| {
        if has_no_speech {
            // Of an earlier transcript, which had speech.
            if metadata.note(kind) == Some(&ObsidianNote::Pending) {
                *metadata.note_mut(kind) = None;
            }
            return;
        }
        let is_sent = matches!(
            metadata.note(kind),
            Some(ObsidianNote::Sent { vault: sent, .. }) if sent == vault
        );
        if !is_sent {
            *metadata.note_mut(kind) = Some(ObsidianNote::Pending);
        }
    })?;
    Ok(())
}

/// Sends what waits, but only of `kinds`, the ones that the user wants to send without asking.
/// Gives what to tell the user about what was not sent, which goes on waiting. `None` when nothing
/// failed.
pub fn send_pending(library: &Library, target: &Target, kinds: &[NoteKind]) -> Option<String> {
    let mut failure = None;
    for recording in library.list().into_iter().rev() {
        let metadata = recording.metadata;
        // The transcript goes first, for the summary to have a link to it.
        for kind in [NoteKind::Transcript, NoteKind::Summary] {
            if !kinds.contains(&kind)
                || metadata.note(kind) != Some(&ObsidianNote::Pending)
                || !is_ready(library, &metadata, kind)
            {
                continue;
            }
            match send(library, target, kind, &metadata.id, false) {
                Ok(Sending::Sent { warning }) => {
                    failure = failure.or(warning.map(str::to_owned));
                }
                Ok(Sending::Exists { .. }) => {}
                // The others would fail in the same way.
                Err(error @ (SendError::VaultMissing | SendError::InvalidFolder)) => {
                    return Some(error.to_string());
                }
                Err(error) => {
                    eprintln!("Could not send {} to Obsidian: {error}", metadata.id);
                    failure = Some(error.to_string());
                }
            }
        }
    }
    failure
}

/// One that lost its text waits for the next one.
fn is_ready(library: &Library, metadata: &Metadata, kind: NoteKind) -> bool {
    match kind {
        NoteKind::Transcript => metadata.transcription == TranscriptionState::Done,
        NoteKind::Summary => library.load_summary(&metadata.id).is_some(),
    }
}

/// The address that opens the note in Obsidian.
pub fn open_url(note: &Path) -> String {
    let mut url = "obsidian://open?path=".to_owned();
    for byte in note.to_string_lossy().bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                url.push(byte.into());
            }
            _ => url.push_str(&format!("%{byte:02X}")),
        }
    }
    url
}

#[cfg(test)]
mod tests {
    use chrono::{Local, TimeZone};

    use super::*;
    use crate::{
        library::{RecordingState, TrackKind},
        settings::AudioFormat,
        summary::{Content, Provider, Section},
        transcription::transcript::Line,
    };

    const SENT: Sending = Sending::Sent { warning: None };

    const BOTH: [NoteKind; 2] = [NoteKind::Transcript, NoteKind::Summary];

    struct Setup {
        dir: tempfile::TempDir,
        library: Library,
        target: Target,
    }

    impl Setup {
        fn folder(&self) -> PathBuf {
            self.target.vault.join("Griska")
        }

        fn note(&self, name: &str) -> PathBuf {
            self.folder().join(name)
        }

        fn send(&self, id: &str, replace: bool) -> Result<Sending, SendError> {
            send(
                &self.library,
                &self.target,
                NoteKind::Transcript,
                id,
                replace,
            )
        }

        fn send_summary(&self, id: &str, replace: bool) -> Result<Sending, SendError> {
            send(&self.library, &self.target, NoteKind::Summary, id, replace)
        }

        /// As when its disk is disconnected: the folder stays, without what is in it.
        fn disconnect(&self) {
            fs::rename(&self.target.vault, self.dir.path().join("away")).unwrap();
            fs::create_dir(&self.target.vault).unwrap();
        }

        fn reconnect(&self) {
            fs::remove_dir(&self.target.vault).unwrap();
            fs::rename(self.dir.path().join("away"), &self.target.vault).unwrap();
        }
    }

    fn setup() -> Setup {
        let dir = tempfile::tempdir().unwrap();
        let vault = dir.path().join("vault");
        fs::create_dir_all(vault.join(".obsidian")).unwrap();
        Setup {
            library: Library::new(dir.path().join("recordings")),
            target: Target {
                vault,
                folder: "Griska".to_owned(),
                template: None,
                summary_template: None,
            },
            dir,
        }
    }

    fn transcript(lines: &[(TrackKind, f64, &str)]) -> Transcript {
        Transcript {
            version: 1,
            model: "test".into(),
            lines: lines
                .iter()
                .map(|&(kind, start, text)| Line {
                    kind,
                    start,
                    end: start + 1.0,
                    text: text.into(),
                })
                .collect(),
        }
    }

    fn add(library: &Library, title: &str, second: u32) -> String {
        let now = Local
            .with_ymd_and_hms(2026, 12, 22, 14, 30, second)
            .unwrap();
        let id = library.create(now, AudioFormat::Flac, title).unwrap().id;
        library
            .update(&id, |metadata| metadata.state = RecordingState::Ready)
            .unwrap();
        let transcript = transcript(&[(TrackKind::Microphone, 3.0, "Bom dia.")]);
        library.save_transcript(&id, &transcript).unwrap();
        id
    }

    /// With a summary.
    fn add_summary(setup: &Setup, title: &str, second: u32) -> String {
        let id = add(&setup.library, title, second);
        let summary = Summary {
            version: 1,
            provider: Provider::OpenAi,
            model: "m-1".into(),
            created_at: "2026-12-22T15:00:00-03:00".into(),
            content: Content {
                overview: "Texto\n$1.".into(),
                sections: vec![Section {
                    title: "Decisões".into(),
                    paragraphs: vec![],
                    bullets: vec!["Lançar".into()],
                }],
            },
        };
        setup.library.save_summary(&id, &summary).unwrap();
        id
    }

    fn transcript_text(metadata: &Metadata, transcript: &Transcript) -> String {
        note_text(metadata, &Draft::of_transcript(metadata, transcript))
    }

    /// A recording that is not in a library.
    fn metadata(title: &str) -> Metadata {
        let setup = setup();
        let id = add(&setup.library, "x", 0);
        Metadata {
            id: "a".to_owned(),
            title: title.to_owned(),
            recorded_at: "2026-12-22T14:30:00-03:00".to_owned(),
            duration_seconds: 2530.0,
            ..setup.library.load(&id).unwrap()
        }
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
    fn writes_the_note() {
        let transcript = transcript(&[
            (
                TrackKind::Microphone,
                3.0,
                "Bom dia, vamos começar pela pauta.",
            ),
            (TrackKind::System, 8.0, "Pode ser."),
        ]);

        assert_eq!(
            transcript_text(&metadata("Reunião de pauta"), &transcript),
            "---\n\
             title: \"Reunião de pauta\"\n\
             date: 2026-12-22T14:30:00\n\
             duration: \"42:10\"\n\
             tags:\n  - griska\n\
             griska_id: \"a\"\n\
             ---\n\n\
             ## Transcrição\n\n\
             **[0:03] Você:** Bom dia, vamos começar pela pauta.\n\n\
             **[0:08] Participantes:** Pode ser.\n"
        );
        assert_eq!(
            note_name(&metadata("Reunião de pauta"), NoteKind::Transcript),
            "2026-12-22 Reunião de pauta"
        );
    }

    #[test]
    fn keeps_the_properties_valid() {
        let text = transcript_text(&metadata(r#"Pauta: "A" \ B"#), &transcript(&[]));

        assert!(
            text.contains("\ntitle: \"Pauta: \\\"A\\\" \\\\ B\"\n"),
            "{text}"
        );
    }

    #[test]
    fn names_the_file_without_breaking_links() {
        assert_eq!(
            note_name(&metadata("a/b #1 [[x]] ^y"), NoteKind::Transcript),
            "2026-12-22 a-b -1 --x-- -y"
        );
    }

    #[test]
    fn does_not_repeat_the_date_of_a_default_title() {
        for (title, expected) in [
            ("Gravação 22 dez, 14:30", "2026-12-22 Gravação 14-30"),
            // Made in another language, or with the other clock.
            ("Recording Dec 22, 2:30 PM", "2026-12-22 Recording 2-30 PM"),
            // Of another moment, so the user wrote it.
            (
                "Gravação 21 dez, 14:30",
                "2026-12-22 Gravação 21 dez, 14-30",
            ),
            ("Gravação 22 dez", "2026-12-22 Gravação 22 dez"),
        ] {
            assert_eq!(note_name(&metadata(title), NoteKind::Transcript), expected);
        }
    }

    #[test]
    fn escapes_what_obsidian_formats() {
        assert_eq!(escape("$5 %% ==a== *b*"), r"\$5 \%\% \=\=a\=\= \*b\*");
    }

    #[test]
    fn a_meeting_without_speech_has_a_note() {
        let text = transcript_text(&metadata("Pauta"), &transcript(&[]));

        assert!(
            text.ends_with("## Transcrição\n\nNenhuma fala encontrada\n"),
            "{text}"
        );
    }

    #[test]
    fn a_date_that_cannot_be_read_is_left_out() {
        let metadata = Metadata {
            recorded_at: "?".to_owned(),
            ..metadata("Pauta")
        };

        assert!(!transcript_text(&metadata, &transcript(&[])).contains("date:"));
        assert_eq!(note_name(&metadata, NoteKind::Transcript), "Pauta");
    }

    #[test]
    fn creates_the_note_in_the_folder() {
        let setup = setup();
        let id = add(&setup.library, "Pauta", 0);

        assert_eq!(setup.send(&id, false).unwrap(), SENT);

        assert_eq!(names(&setup.folder()), ["2026-12-22 Pauta.md"]);
        assert_eq!(
            setup.library.load(&id).unwrap().obsidian,
            Some(ObsidianNote::Sent {
                vault: setup.target.vault.clone(),
                note: Path::new("Griska").join("2026-12-22 Pauta.md"),
            })
        );
    }

    #[test]
    fn asks_before_replacing() {
        let setup = setup();
        let id = add(&setup.library, "Pauta", 0);
        setup.send(&id, false).unwrap();
        let note = setup.note("2026-12-22 Pauta.md");
        let original = fs::read_to_string(&note).unwrap();
        let edited = format!("{original}\nMinha anotação\n");
        fs::write(&note, &edited).unwrap();

        assert_eq!(
            setup.send(&id, false).unwrap(),
            Sending::Exists { renames: false }
        );
        assert_eq!(fs::read_to_string(&note).unwrap(), edited);

        assert_eq!(setup.send(&id, true).unwrap(), SENT);
        assert_eq!(fs::read_to_string(&note).unwrap(), original);
        assert_eq!(names(&setup.folder()), ["2026-12-22 Pauta.md"]);
    }

    #[test]
    fn renames_the_note_with_the_recording() {
        let setup = setup();
        let id = add(&setup.library, "Antes", 0);
        setup.send(&id, false).unwrap();
        setup.library.rename(&id, "Depois").unwrap();

        assert_eq!(
            setup.send(&id, false).unwrap(),
            Sending::Exists { renames: true }
        );
        assert_eq!(names(&setup.folder()), ["2026-12-22 Antes.md"]);

        setup.send(&id, true).unwrap();
        assert_eq!(names(&setup.folder()), ["2026-12-22 Depois.md"]);
    }

    #[test]
    fn does_not_touch_a_note_of_the_same_name() {
        let setup = setup();
        fs::create_dir(setup.folder()).unwrap();
        for name in ["2026-12-22 A.md", "2026-12-22 B.md"] {
            fs::write(setup.note(name), "minha").unwrap();
        }
        let id = add(&setup.library, "A", 0);

        setup.send(&id, false).unwrap();
        assert!(setup.note("2026-12-22 A (2).md").is_file());
        assert_eq!(
            setup.send(&id, false).unwrap(),
            Sending::Exists { renames: false }
        );

        setup.library.rename(&id, "B").unwrap();
        setup.send(&id, true).unwrap();
        assert_eq!(
            names(&setup.folder()),
            ["2026-12-22 A.md", "2026-12-22 B (2).md", "2026-12-22 B.md"]
        );
        for name in ["2026-12-22 A.md", "2026-12-22 B.md"] {
            assert_eq!(fs::read_to_string(setup.note(name)).unwrap(), "minha");
        }
    }

    #[test]
    fn recognizes_a_note_that_was_not_recorded() {
        let setup = setup();
        let id = add(&setup.library, "Pauta", 0);
        fs::create_dir(setup.folder()).unwrap();
        fs::write(setup.note("2026-12-22 Pauta.md"), "minha").unwrap();
        setup.send(&id, false).unwrap();
        let sent = setup.library.load(&id).unwrap().obsidian;
        // As when the app closes between writing the note and recording it.
        setup
            .library
            .update(&id, |metadata| {
                metadata.obsidian = Some(ObsidianNote::Pending);
            })
            .unwrap();

        assert_eq!(send_pending(&setup.library, &setup.target, &BOTH), None);

        assert_eq!(
            names(&setup.folder()),
            ["2026-12-22 Pauta (2).md", "2026-12-22 Pauta.md"]
        );
        assert_eq!(setup.library.load(&id).unwrap().obsidian, sent);
    }

    #[test]
    fn a_vault_that_moved_keeps_its_notes() {
        let mut setup = setup();
        let id = add(&setup.library, "Pauta", 0);
        setup.send(&id, false).unwrap();
        let moved = setup.dir.path().join("moved");
        fs::rename(&setup.target.vault, &moved).unwrap();
        setup.target.vault = moved;

        assert_eq!(
            setup.send(&id, false).unwrap(),
            Sending::Exists { renames: false }
        );

        assert_eq!(names(&setup.folder()), ["2026-12-22 Pauta.md"]);
    }

    #[test]
    fn a_moved_note_gives_a_new_one() {
        let setup = setup();
        let id = add(&setup.library, "Pauta", 0);
        setup.send(&id, false).unwrap();
        let moved = setup.target.vault.join("Outra.md");
        fs::rename(setup.note("2026-12-22 Pauta.md"), &moved).unwrap();

        assert_eq!(setup.send(&id, false).unwrap(), SENT);

        assert!(moved.is_file());
        assert_eq!(names(&setup.folder()), ["2026-12-22 Pauta.md"]);
    }

    #[test]
    fn another_recording_in_its_place_is_kept() {
        let setup = setup();
        let id = add(&setup.library, "Pauta", 0);
        setup.send(&id, false).unwrap();
        let note = setup.note("2026-12-22 Pauta.md");
        let other = "---\ngriska_id: \"other\"\n---\n";
        fs::write(&note, other).unwrap();

        assert_eq!(
            existing_note(&setup.library.load(&id).unwrap(), NoteKind::Transcript),
            None
        );
        setup.send(&id, true).unwrap();

        assert_eq!(fs::read_to_string(&note).unwrap(), other);
        assert!(setup.note("2026-12-22 Pauta (2).md").is_file());
    }

    #[test]
    fn recognizes_the_id_without_quotes() {
        let setup = setup();
        let id = add(&setup.library, "Pauta", 0);
        setup.send(&id, false).unwrap();
        let note = setup.note("2026-12-22 Pauta.md");
        fs::write(&note, format!("---\ntitle: Pauta\ngriska_id: {id}\n---\n")).unwrap();

        let metadata = setup.library.load(&id).unwrap();
        assert_eq!(
            existing_note(&metadata, NoteKind::Transcript),
            Some(note.clone())
        );

        // Only the properties count, and not what is written in the note.
        fs::write(&note, format!("---\ntitle: Pauta\n---\ngriska_id: {id}\n")).unwrap();
        assert_eq!(existing_note(&metadata, NoteKind::Transcript), None);
    }

    #[test]
    fn refuses_a_missing_vault() {
        let setup = setup();
        let id = add(&setup.library, "Pauta", 0);
        setup.disconnect();

        assert!(matches!(
            setup.send(&id, false),
            Err(SendError::VaultMissing)
        ));
        assert!(names(&setup.target.vault).is_empty());
    }

    #[test]
    fn refuses_a_folder_outside_the_vault() {
        let mut setup = setup();
        let id = add(&setup.library, "Pauta", 0);
        for folder in ["", ".", "../x", "/x", ".trash"] {
            setup.target.folder = folder.to_owned();
            assert!(
                matches!(setup.send(&id, false), Err(SendError::InvalidFolder)),
                "{folder}"
            );
        }

        let vault = &setup.target.vault;
        let inside = vault.join("Trabalho").join("Reuniões");
        fs::create_dir_all(&inside).unwrap();
        assert_eq!(
            relative_folder(vault, &inside).unwrap(),
            "Trabalho/Reuniões"
        );
        for folder in [vault.as_path(), setup.dir.path()] {
            assert!(matches!(
                relative_folder(vault, folder),
                Err(SendError::InvalidFolder)
            ));
        }
    }

    #[test]
    fn follows_the_template_and_still_knows_its_note() {
        let mut setup = setup();
        let id = add(&setup.library, "Pauta", 0);
        let template = setup.dir.path().join("Reunião.md");
        fs::write(&template, "**Data**: {{date}}\n\n{{transcript}}\n").unwrap();
        setup.target.template = Some(template.clone());

        assert_eq!(setup.send(&id, false).unwrap(), SENT);

        let note = setup.note("2026-12-22 Pauta.md");
        assert_eq!(
            fs::read_to_string(&note).unwrap(),
            format!(
                "---\ngriska_id: \"{id}\"\n---\n\
                 **Data**: 2026-12-22\n\n**[0:03] Você:** Bom dia.\n"
            )
        );
        assert_eq!(
            setup.send(&id, false).unwrap(),
            Sending::Exists { renames: false }
        );
        assert!(fs::read_to_string(&template).unwrap().contains("{{date}}"));
    }

    #[test]
    fn a_missing_template_does_not_lose_the_note() {
        let mut setup = setup();
        let id = add(&setup.library, "Pauta", 0);
        setup.target.template = Some(setup.dir.path().join("deleted.md"));
        mark_pending(
            &setup.library,
            NoteKind::Transcript,
            &id,
            &setup.target.vault,
        )
        .unwrap();

        assert_eq!(
            send_pending(&setup.library, &setup.target, &BOTH).as_deref(),
            Some(tr().obsidian_template_missing)
        );

        let text = fs::read_to_string(setup.note("2026-12-22 Pauta.md")).unwrap();
        assert!(text.contains("title: \"Pauta\""), "{text}");
        assert_eq!(send_pending(&setup.library, &setup.target, &BOTH), None);
    }

    #[test]
    fn sends_what_is_pending() {
        let setup = setup();
        let ids = [add(&setup.library, "A", 0), add(&setup.library, "B", 1)];
        add(&setup.library, "C", 2);
        for id in &ids {
            mark_pending(
                &setup.library,
                NoteKind::Transcript,
                id,
                &setup.target.vault,
            )
            .unwrap();
        }

        assert_eq!(send_pending(&setup.library, &setup.target, &BOTH), None);

        assert_eq!(
            names(&setup.folder()),
            ["2026-12-22 A.md", "2026-12-22 B.md"]
        );
    }

    #[test]
    fn does_not_send_one_without_speech_by_itself() {
        let setup = setup();
        let id = add(&setup.library, "Pauta", 0);
        let mark = || {
            mark_pending(
                &setup.library,
                NoteKind::Transcript,
                &id,
                &setup.target.vault,
            )
            .unwrap();
        };
        // It was waiting for the vault when it was transcribed again.
        mark();
        setup
            .library
            .save_transcript(&id, &transcript(&[]))
            .unwrap();
        mark();

        assert_eq!(setup.library.load(&id).unwrap().obsidian, None);
        assert_eq!(send_pending(&setup.library, &setup.target, &BOTH), None);
        assert!(!setup.folder().exists());

        // Only by hand.
        assert_eq!(setup.send(&id, false).unwrap(), SENT);
        assert_eq!(names(&setup.folder()), ["2026-12-22 Pauta.md"]);
    }

    #[test]
    fn keeps_waiting_for_the_vault() {
        let setup = setup();
        let ids = [add(&setup.library, "A", 0), add(&setup.library, "B", 1)];
        for id in &ids {
            mark_pending(
                &setup.library,
                NoteKind::Transcript,
                id,
                &setup.target.vault,
            )
            .unwrap();
        }
        setup.disconnect();

        assert_eq!(
            send_pending(&setup.library, &setup.target, &BOTH).as_deref(),
            Some(tr().obsidian_vault_missing)
        );
        for id in &ids {
            let metadata = setup.library.load(id).unwrap();
            assert_eq!(metadata.obsidian, Some(ObsidianNote::Pending));
        }

        setup.reconnect();
        assert_eq!(send_pending(&setup.library, &setup.target, &BOTH), None);
        assert_eq!(names(&setup.folder()).len(), 2);
    }

    #[test]
    fn one_that_fails_does_not_stop_the_others() {
        let setup = setup();
        let ids = [add(&setup.library, "A", 0), add(&setup.library, "B", 1)];
        for id in &ids {
            mark_pending(
                &setup.library,
                NoteKind::Transcript,
                id,
                &setup.target.vault,
            )
            .unwrap();
        }
        let dir = setup.library.dir(&ids[0]).unwrap();
        fs::remove_file(dir.join("transcript.json")).unwrap();

        assert!(send_pending(&setup.library, &setup.target, &BOTH).is_some());

        assert_eq!(names(&setup.folder()), ["2026-12-22 B.md"]);
    }

    #[test]
    fn does_not_send_again_by_itself() {
        let setup = setup();
        let id = add(&setup.library, "Pauta", 0);
        setup.send(&id, false).unwrap();
        let sent = setup.library.load(&id).unwrap().obsidian;

        mark_pending(
            &setup.library,
            NoteKind::Transcript,
            &id,
            &setup.target.vault,
        )
        .unwrap();
        assert_eq!(setup.library.load(&id).unwrap().obsidian, sent);

        mark_pending(
            &setup.library,
            NoteKind::Transcript,
            &id,
            Path::new("/another"),
        )
        .unwrap();
        assert_eq!(
            setup.library.load(&id).unwrap().obsidian,
            Some(ObsidianNote::Pending)
        );
    }

    fn config(dir: &Path, vaults: &[&Path]) -> PathBuf {
        let listed: serde_json::Map<_, _> = vaults
            .iter()
            .enumerate()
            .map(|(index, path)| {
                let vault = serde_json::json!({ "path": path, "ts": 1, "open": true });
                (index.to_string(), vault)
            })
            .collect();
        fs::create_dir_all(dir).unwrap();
        let text = serde_json::json!({ "vaults": listed }).to_string();
        fs::write(dir.join("obsidian.json"), text).unwrap();
        dir.to_owned()
    }

    #[test]
    fn finds_the_vaults() {
        let Setup { dir, target, .. } = setup();
        let deleted = dir.path().join("deleted");

        let found = config(&dir.path().join("config"), &[&target.vault, &deleted]);

        assert_eq!(vaults_in(&[found]), [target.vault]);
    }

    #[test]
    fn the_same_vault_comes_once() {
        let Setup { dir, target, .. } = setup();
        let one = config(&dir.path().join("one"), &[&target.vault]);
        let other = config(&dir.path().join("other"), &[&target.vault]);

        assert_eq!(vaults_in(&[one, other]), [target.vault]);
    }

    #[test]
    fn a_file_that_cannot_be_read_gives_none() {
        let dir = tempfile::tempdir().unwrap();
        let dirs = [dir.path().to_owned()];
        assert!(vaults_in(&dirs).is_empty());
        for text in ["{oops", "{}", r#"{"vaults":[1]}"#, r#"{"vaults":{"a":1}}"#] {
            fs::write(dir.path().join("obsidian.json"), text).unwrap();
            assert!(vaults_in(&dirs).is_empty(), "{text}");
        }
    }

    const SUMMARY_NOTE: &str = "2026-12-22 Pauta - Resumo.md";

    #[test]
    fn writes_the_note_of_the_summary() {
        let setup = setup();
        let id = add_summary(&setup, "Pauta", 0);

        assert_eq!(setup.send_summary(&id, false).unwrap(), SENT);

        // Only it: the transcript was not asked for.
        assert_eq!(names(&setup.folder()), [SUMMARY_NOTE]);
        let note = fs::read_to_string(setup.note(SUMMARY_NOTE)).unwrap();
        assert!(
            note.starts_with("---\ntitle: \"Resumo - Pauta\"\ndate: "),
            "{note}"
        );
        assert!(
            note.ends_with(&format!(
                "griska_summary_id: \"{id}\"\n---\n\nTexto \\$1.\n\n## Decisões\n\n- Lançar\n"
            )),
            "{note}"
        );
        let metadata = setup.library.load(&id).unwrap();
        assert_eq!(metadata.obsidian, None);
        assert_eq!(
            existing_note(&metadata, NoteKind::Summary),
            Some(setup.note(SUMMARY_NOTE))
        );
    }

    #[test]
    fn links_to_the_transcript() {
        let setup = setup();
        let id = add_summary(&setup, "Pauta", 0);
        setup.send(&id, false).unwrap();

        setup.send_summary(&id, false).unwrap();

        let note = fs::read_to_string(setup.note(SUMMARY_NOTE)).unwrap();
        assert!(
            note.contains("\ntranscript: \"[[Griska/2026-12-22 Pauta]]\"\n---\n"),
            "{note}"
        );
    }

    #[test]
    fn leaves_out_a_link_that_would_break() {
        for case in ["deleted", "another vault", "folder"] {
            let mut setup = setup();
            let id = add_summary(&setup, "Pauta", 0);
            if case == "folder" {
                setup.target.folder = "A #1".to_owned();
            }
            setup.send(&id, false).unwrap();
            match case {
                "deleted" => fs::remove_file(setup.note("2026-12-22 Pauta.md")).unwrap(),
                "another vault" => {
                    setup.target.vault = setup.dir.path().join("other");
                    fs::create_dir_all(setup.target.vault.join(".obsidian")).unwrap();
                }
                _ => {}
            }

            assert_eq!(setup.send_summary(&id, false).unwrap(), SENT);

            let folder = setup.target.vault.join(&setup.target.folder);
            let note = fs::read_to_string(folder.join(SUMMARY_NOTE)).unwrap();
            assert!(!note.contains("transcript:"), "{case}: {note}");
        }
    }

    #[test]
    fn the_two_notes_do_not_mix() {
        let setup = setup();
        let a = add_summary(&setup, "Pauta", 0);
        let b = add(&setup.library, "Pauta - Resumo", 1);

        setup.send_summary(&a, false).unwrap();
        setup.send(&b, false).unwrap();
        // Of the same recording, with the names changed by hand.
        let c = add_summary(&setup, "C", 2);
        setup.send(&c, false).unwrap();
        fs::rename(
            setup.note("2026-12-22 C.md"),
            setup.note("2026-12-22 C - Resumo.md"),
        )
        .unwrap();
        setup.send_summary(&c, true).unwrap();

        assert_eq!(
            names(&setup.folder()),
            [
                "2026-12-22 C - Resumo (2).md",
                "2026-12-22 C - Resumo.md",
                "2026-12-22 Pauta - Resumo (2).md",
                SUMMARY_NOTE,
            ]
        );
        let note = |id: &str, kind| existing_note(&setup.library.load(id).unwrap(), kind);
        assert_eq!(note(&a, NoteKind::Summary), Some(setup.note(SUMMARY_NOTE)));
        assert_eq!(
            note(&b, NoteKind::Transcript),
            Some(setup.note("2026-12-22 Pauta - Resumo (2).md"))
        );
    }

    #[test]
    fn asks_before_replacing_a_summary() {
        let setup = setup();
        let id = add_summary(&setup, "Pauta", 0);
        setup.send_summary(&id, false).unwrap();
        let note = setup.note(SUMMARY_NOTE);
        let original = fs::read_to_string(&note).unwrap();
        let edited = format!("{original}\nMinha anotação\n");
        fs::write(&note, &edited).unwrap();

        assert_eq!(
            setup.send_summary(&id, false).unwrap(),
            Sending::Exists { renames: false }
        );
        assert_eq!(fs::read_to_string(&note).unwrap(), edited);

        assert_eq!(setup.send_summary(&id, true).unwrap(), SENT);
        assert_eq!(fs::read_to_string(&note).unwrap(), original);
        assert_eq!(names(&setup.folder()), [SUMMARY_NOTE]);
    }

    #[test]
    fn renames_the_summary_with_the_recording() {
        let setup = setup();
        let id = add_summary(&setup, "Pauta", 0);
        setup.send_summary(&id, false).unwrap();
        setup.library.rename(&id, "Depois").unwrap();

        assert_eq!(
            setup.send_summary(&id, false).unwrap(),
            Sending::Exists { renames: true }
        );
        setup.send_summary(&id, true).unwrap();

        assert_eq!(names(&setup.folder()), ["2026-12-22 Depois - Resumo.md"]);
    }

    #[test]
    fn without_a_summary_nothing_is_written() {
        let setup = setup();
        let id = add(&setup.library, "Pauta", 0);

        assert!(matches!(
            setup.send_summary(&id, false),
            Err(SendError::Library(LibraryError::NotFound))
        ));
        assert!(!setup.folder().exists());
    }

    #[test]
    fn the_summary_has_its_own_template() {
        let mut setup = setup();
        let id = add_summary(&setup, "Pauta", 0);
        let template = setup.dir.path().join("Resumo.md");
        fs::write(&template, "# {{title}}\n\n{{summary}}\n\nFim\n").unwrap();
        setup.target.summary_template = Some(template);

        setup.send(&id, false).unwrap();
        setup.send_summary(&id, false).unwrap();

        let transcript = fs::read_to_string(setup.note("2026-12-22 Pauta.md")).unwrap();
        assert!(transcript.contains("## Transcrição"), "{transcript}");
        assert_eq!(
            fs::read_to_string(setup.note(SUMMARY_NOTE)).unwrap(),
            format!(
                "---\ngriska_summary_id: \"{id}\"\n\
                 transcript: \"[[Griska/2026-12-22 Pauta]]\"\n---\n\
                 # Pauta\n\nTexto \\$1.\n\n## Decisões\n\n- Lançar\n\nFim\n"
            )
        );
    }

    /// Both notes of a recording wait.
    fn add_pending(setup: &Setup) -> String {
        let id = add_summary(setup, "Pauta", 0);
        for kind in BOTH {
            mark_pending(&setup.library, kind, &id, &setup.target.vault).unwrap();
        }
        id
    }

    #[test]
    fn sends_only_the_kinds_that_the_user_wants() {
        for (kind, other, name) in [
            (NoteKind::Summary, NoteKind::Transcript, SUMMARY_NOTE),
            (
                NoteKind::Transcript,
                NoteKind::Summary,
                "2026-12-22 Pauta.md",
            ),
        ] {
            let setup = setup();
            let id = add_pending(&setup);

            assert_eq!(send_pending(&setup.library, &setup.target, &[kind]), None);

            assert_eq!(names(&setup.folder()), [name]);
            let metadata = setup.library.load(&id).unwrap();
            assert_eq!(metadata.note(other), Some(&ObsidianNote::Pending));
        }
    }

    #[test]
    fn the_transcript_goes_before_its_summary() {
        let setup = setup();
        add_pending(&setup);

        let kinds = [NoteKind::Summary, NoteKind::Transcript];
        assert_eq!(send_pending(&setup.library, &setup.target, &kinds), None);

        let note = fs::read_to_string(setup.note(SUMMARY_NOTE)).unwrap();
        assert!(note.contains("transcript: \"[[Griska/"), "{note}");
    }

    #[test]
    fn a_new_summary_does_not_touch_a_note_already_sent() {
        let setup = setup();
        let id = add_summary(&setup, "Pauta", 0);
        setup.send_summary(&id, false).unwrap();
        let note = setup.note(SUMMARY_NOTE);
        let edited = format!("{}\nMinha\n", fs::read_to_string(&note).unwrap());
        fs::write(&note, &edited).unwrap();
        let mut summary = setup.library.load_summary(&id).unwrap();
        summary.content.overview = "Outro".into();
        setup.library.save_summary(&id, &summary).unwrap();

        mark_pending(&setup.library, NoteKind::Summary, &id, &setup.target.vault).unwrap();
        assert_eq!(send_pending(&setup.library, &setup.target, &BOTH), None);

        assert_eq!(fs::read_to_string(&note).unwrap(), edited);
        assert_eq!(names(&setup.folder()), [SUMMARY_NOTE]);
    }

    #[test]
    fn a_pending_summary_that_is_gone_waits() {
        let setup = setup();
        let id = add_pending(&setup);
        fs::remove_file(setup.library.dir(&id).unwrap().join("summary.json")).unwrap();

        let kinds = [NoteKind::Summary];
        assert_eq!(send_pending(&setup.library, &setup.target, &kinds), None);

        assert!(!setup.folder().exists());
        let metadata = setup.library.load(&id).unwrap();
        assert_eq!(metadata.obsidian_summary, Some(ObsidianNote::Pending));
    }

    #[test]
    fn a_summary_waits_for_the_vault() {
        let setup = setup();
        add_pending(&setup);
        let kinds = [NoteKind::Summary];
        setup.disconnect();
        assert_eq!(
            send_pending(&setup.library, &setup.target, &kinds).as_deref(),
            Some(tr().obsidian_vault_missing)
        );

        setup.reconnect();
        assert_eq!(send_pending(&setup.library, &setup.target, &kinds), None);

        assert_eq!(names(&setup.folder()), [SUMMARY_NOTE]);
    }

    #[test]
    fn a_new_name_of_the_transcript_reaches_the_link_of_the_summary() {
        let setup = setup();
        let id = add_summary(&setup, "Pauta", 0);
        setup.send(&id, false).unwrap();
        setup.send_summary(&id, false).unwrap();
        let note = setup.note(SUMMARY_NOTE);
        let old = "transcript: \"[[Griska/2026-12-22 Pauta]]\"";
        // The same text outside the properties is of the user.
        let edited = format!("{}\n{old}\nMinha\n", fs::read_to_string(&note).unwrap());
        fs::write(&note, &edited).unwrap();
        setup.library.rename(&id, "Depois").unwrap();

        setup.send(&id, true).unwrap();

        let new = "transcript: \"[[Griska/2026-12-22 Depois]]\"";
        assert_eq!(
            fs::read_to_string(&note).unwrap(),
            edited.replacen(old, new, 1)
        );
        assert_eq!(
            names(&setup.folder()),
            ["2026-12-22 Depois.md", SUMMARY_NOTE]
        );
    }

    #[test]
    fn another_language_keeps_the_name_of_the_summary() {
        let setup = setup();
        let id = add_summary(&setup, "Pauta", 0);
        setup.send_summary(&id, false).unwrap();
        // As if the app was in English then.
        let english = setup.note("2026-12-22 Pauta - Summary.md");
        fs::rename(setup.note(SUMMARY_NOTE), &english).unwrap();
        // Found also when the recording does not know about it.
        setup
            .library
            .update(&id, |metadata| metadata.obsidian_summary = None)
            .unwrap();

        assert_eq!(
            setup.send_summary(&id, false).unwrap(),
            Sending::Exists { renames: false }
        );
        setup.send_summary(&id, true).unwrap();

        assert_eq!(names(&setup.folder()), ["2026-12-22 Pauta - Summary.md"]);
    }

    #[test]
    fn a_template_from_a_summary_does_not_bring_its_link() {
        let mut setup = setup();
        let id = add(&setup.library, "Pauta", 0);
        let template = setup.dir.path().join("T.md");
        setup.target.template = Some(template.clone());
        let note = setup.note("2026-12-22 Pauta.md");

        let link = "transcript: \"[[x]]\"\n";
        fs::write(
            &template,
            format!("---\ngriska_summary_id: \"b\"\n{link}---\n"),
        )
        .unwrap();
        setup.send(&id, false).unwrap();
        assert!(!fs::read_to_string(&note).unwrap().contains(link));

        // Without the id, the property is of the user.
        fs::write(&template, format!("---\n{link}---\n")).unwrap();
        setup.send(&id, true).unwrap();
        assert!(fs::read_to_string(&note).unwrap().contains(link));
    }

    #[test]
    fn encodes_the_path_of_the_note() {
        assert_eq!(
            open_url(Path::new("/v/Griska/Reunião 1&2.md")),
            "obsidian://open?path=%2Fv%2FGriska%2FReuni%C3%A3o%201%262.md"
        );
    }
}
