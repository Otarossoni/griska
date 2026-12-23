//! Bridge between the interface and the recordings. Errors are texts in the language of the
//! interface.

use std::{
    ffi::OsStr,
    path::{Path, PathBuf},
    sync::{
        mpsc::{self, Sender},
        Arc, Mutex, PoisonError,
    },
    time::Duration,
};

use chrono::Local;
use serde::Deserialize;
use tauri::{AppHandle, Emitter, Manager, State, WebviewWindow};
use tauri_plugin_clipboard_manager::ClipboardExt;
use tauri_plugin_dialog::DialogExt;

use crate::i18n::{self, fill, tr, Clock, Language};
use crate::{
    backup,
    convert::convert_or_warn,
    device_test::{DeviceTest, DeviceTestObserver},
    dictation::{
        history::{DictatedText, History},
        Dictation, DictationObserver, DictationState,
    },
    export,
    library::{
        title_date, title_for, title_time, Library, LibraryError, NoteKind, ObsidianNote,
        RecordingState, RecordingSummary, TrackKind, TrackPeaks, TranscriptionState,
    },
    notifications::{self, Event},
    obsidian, onboarding, pill,
    player::{Mixer, Player, PlayerObserver, PlayerState, TrackReader},
    recorder::{
        capture::open_sources, session::Levels, Ending, Recorder, RecorderObserver, RecorderState,
        Request,
    },
    recovery, secrets,
    settings::{self, CloseAction, Settings, TranscriptionMode},
    storage::{available_bytes, storage_dir},
    summary::{
        Backend, Options, Provider, ProviderModel, Summarizer, Summary, SummaryError,
        SummaryObserver, SummaryState,
    },
    transcription::{
        engine::{wait_unloaded, Engine, Parakeet},
        model::{self, ModelError},
        transcript::{group, Line},
        Active, ModelDownload, Transcriber, TranscriptionObserver,
    },
    tray, updates,
};

/// Detail of the waveform on the screen of a recording.
pub const WAVEFORM_BARS: usize = 150;

/// After this, a dictation uses its own model even with another in memory.
const UNLOAD_TIMEOUT: Duration = Duration::from_secs(20);

pub struct AppState {
    library: Library,
    recorder: Recorder,
    player: Arc<Player>,
    transcriber: Arc<Transcriber>,
    summarizer: Summarizer,
    dictation: Arc<Dictation>,
    dictation_history: History,
    device_test: Arc<DeviceTest>,
    settings_path: PathBuf,
    model_dir: PathBuf,
}

/// Prepares the recordings. Must run only in the first instance of the app, because it
/// takes unfinished recordings as interrupted.
pub fn setup(app: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    let library = Library::new(storage_dir(app)?.join("recordings"));
    let settings_path = app.path().app_config_dir()?.join("settings.json");
    apply_texts(&settings::load(&settings_path));
    let model_dir = storage_dir(app)?.join("models").join(model::NAME);
    let (downloaded_dir, prepared_dir) = (model_dir.clone(), model_dir.clone());
    let (repaired_dir, dictated_dir) = (model_dir.clone(), model_dir.clone());
    let recording_app = app.clone();
    let dictation_app = app.clone();
    let transcriber = Arc::new(Transcriber::new(
        library.clone(),
        Arc::new(TranscriptionEvents(app.clone())),
        Box::new(move |progress, keep_going| download_model(&downloaded_dir, progress, keep_going)),
        Box::new(move |progress, keep_going| prepare_model(&prepared_dir, progress, keep_going)),
        Box::new(move || repair_model(&repaired_dir)),
        // The recorder and the dictation are only created below.
        Box::new(move || {
            recording_app
                .try_state::<AppState>()
                .is_some_and(|state| state.recorder.is_busy() || state.dictation.is_active())
        }),
    ));
    let test_app = app.clone();
    let device_test = Arc::new(DeviceTest::new(
        Arc::new(DeviceTestEvents(app.clone())),
        Box::new(open_sources),
        Box::new(move || {
            test_app
                .try_state::<AppState>()
                .is_some_and(|state| state.recorder.is_busy() || state.dictation.is_active())
        }),
    ));
    let dictation_test = device_test.clone();
    let dictation_transcriber = transcriber.clone();
    let dictation = Arc::new(Dictation::new(
        Arc::new(DictationEvents(app.clone())),
        Box::new(move |request, events| {
            dictation_test.stop();
            open_sources(request, events)
        }),
        Box::new(move || {
            // A transcription gives its model up for the dictation, but not at once.
            wait_unloaded(UNLOAD_TIMEOUT);
            match Parakeet::load(&dictated_dir) {
                Ok(engine) => Ok(Box::new(engine)),
                Err(error) => {
                    repair_model(&dictated_dir);
                    dictation_transcriber.retry_download();
                    Err(error.to_string())
                }
            }
        }),
        Box::new(move || {
            dictation_app
                .try_state::<AppState>()
                .is_some_and(|state| state.recorder.is_busy())
        }),
    ));
    let automatic = AutomaticTranscription {
        library: library.clone(),
        transcriber: transcriber.clone(),
        settings_path: settings_path.clone(),
    };

    let (conversions, pending) = mpsc::channel::<String>();

    let worker_app = app.clone();
    let worker_library = library.clone();
    let worker_transcriber = transcriber.clone();
    let worker_automatic = automatic.clone();
    std::thread::spawn(move || {
        let convert = |id: &str| {
            let warn = |message: &str| emit(&worker_app, "notice", message);
            convert_or_warn(&worker_library, id, &available_bytes, &warn);
            notify_library(&worker_app);
            worker_automatic.request(id);
        };
        // Those that the app did not finish saving, and so could not be transcribed yet.
        let unfinished: Vec<_> = worker_library
            .list()
            .into_iter()
            .map(|summary| summary.metadata)
            .filter(|metadata| {
                matches!(
                    metadata.state,
                    RecordingState::Recording | RecordingState::Converting
                )
            })
            .map(|metadata| metadata.id)
            .collect();
        let interrupted = recovery::recover(&worker_library);
        notify_library(&worker_app);
        for summary in worker_library.list().into_iter().rev() {
            let metadata = summary.metadata;
            if metadata.transcription == TranscriptionState::Pending {
                worker_transcriber.resume(&metadata.id);
            }
        }
        unfinished
            .iter()
            .rev()
            .for_each(|id| worker_automatic.request(id));
        interrupted.iter().for_each(|id| convert(id));
        pending.iter().for_each(|id| convert(&id));
    });

    let observer = Arc::new(Events {
        app: app.clone(),
        library: library.clone(),
        conversions: Mutex::new(conversions),
        automatic,
    });
    let player = Arc::new(Player::new(PlayerEvents(app.clone())));
    let recording_player = player.clone();
    let recording_dictation = dictation.clone();
    let recording_test = device_test.clone();
    let open = move |request: &Request, events| {
        // Otherwise the playback would end up in the system track.
        recording_player.close();
        recording_dictation.interrupt();
        recording_test.stop();
        open_sources(request, events)
    };
    let options_path = settings_path.clone();
    let summarizer = Summarizer::new(
        library.clone(),
        Arc::new(SummaryEvents(app.clone())),
        Backend {
            options: Box::new(move || summary_options(settings::load(&options_path))),
            key: Box::new(secrets::load),
            summarize: Box::new(|provider, key, model, title, lines| {
                provider.summarize(key, model, title, lines)
            }),
        },
    );
    app.manage(AppState {
        recorder: Recorder::new(
            library.clone(),
            observer,
            Box::new(open),
            Box::new(available_bytes),
        ),
        player,
        library,
        transcriber,
        summarizer,
        dictation,
        dictation_history: History::new(storage_dir(app)?.join("dictations.json")),
        device_test,
        settings_path,
        model_dir,
    });
    Ok(())
}

/// What closing the window does now.
pub fn close_action(app: &AppHandle) -> CloseAction {
    let settings = settings::load(&app.state::<AppState>().settings_path);
    if tray::exists(app) {
        settings.on_close
    } else {
        CloseAction::Quit
    }
}

/// The user chooses between hiding the window and quitting.
pub fn ask_how_to_close(app: &AppHandle) {
    emit(app, "close-choice-requested", ());
}

/// Whether the tray icon is wanted.
pub fn wants_tray(app: &AppHandle) -> bool {
    settings::load(&app.state::<AppState>().settings_path).tray
}

pub fn load_settings(app: &AppHandle) -> Settings {
    settings::load(&app.state::<AppState>().settings_path)
}

/// Whether nothing was ever saved, as in a new installation.
#[cfg(target_os = "linux")]
pub fn has_no_settings(app: &AppHandle) -> bool {
    !app.state::<AppState>().settings_path.exists()
}

/// Ends the first run. The shortcuts stay on only if the system took them, so that it does not ask
/// about them again at each start.
#[cfg(target_os = "linux")]
pub fn save_first_settings(app: &AppHandle, has_shortcuts: bool) {
    let mut settings = load_settings(app);
    settings.shortcuts &= has_shortcuts;
    if let Err(error) = settings::save(&app.state::<AppState>().settings_path, &settings) {
        eprintln!("Could not save the first settings: {error}");
    }
    if !has_shortcuts {
        emit(app, "shortcuts-refused", ());
    }
}

/// Shows a recording that has just ended. The library of the interface must know it already.
pub fn open_recording(app: &AppHandle, id: &str) {
    emit(app, "open-recording-requested", id);
    tray::show_window_later(app);
}

/// Whether it is still in the library.
pub fn has_recording(app: &AppHandle, id: &str) -> bool {
    app.state::<AppState>().library.load(id).is_ok()
}

pub fn open_dictation(app: &AppHandle) {
    emit(app, "open-dictation-requested", ());
    tray::show_window_later(app);
}

pub fn open_settings(app: &AppHandle) {
    emit(app, "open-settings-requested", ());
    tray::show_window_later(app);
}

/// Whether closing must wait for the user. Asks them if so.
pub fn confirm_close(app: &AppHandle) -> bool {
    let is_recording = is_recording(app);
    if is_recording {
        emit(app, "close-requested", ());
    }
    is_recording
}

pub fn is_recording(app: &AppHandle) -> bool {
    app.state::<AppState>().recorder.state() != RecorderState::Idle
}

pub fn is_recording_paused(app: &AppHandle) -> bool {
    matches!(
        app.state::<AppState>().recorder.state(),
        RecorderState::Recording { since_ms: None, .. }
    )
}

/// Whether the user turned off this source of the recording in progress. `None` if it is not being
/// recorded.
pub fn is_source_muted(app: &AppHandle, kind: TrackKind) -> Option<bool> {
    match app.state::<AppState>().recorder.state() {
        RecorderState::Recording { sources, .. } => sources
            .iter()
            .find(|source| source.kind == kind && !source.is_lost)
            .map(|source| source.is_muted),
        RecorderState::Idle => None,
    }
}

pub fn is_dictating(app: &AppHandle) -> bool {
    app.state::<AppState>().dictation.state() != DictationState::Idle
}

pub fn is_dictation_paused(app: &AppHandle) -> bool {
    matches!(
        app.state::<AppState>().dictation.state(),
        DictationState::Paused { .. }
    )
}

/// The last words are still being transcribed.
pub fn is_dictation_finishing(app: &AppHandle) -> bool {
    app.state::<AppState>().dictation.state() == DictationState::Finishing
}

/// Something is starting or stopping, and cannot take another request yet.
pub fn is_changing(app: &AppHandle) -> bool {
    let AppState {
        recorder,
        dictation,
        ..
    } = &*app.state::<AppState>();
    recorder.is_changing()
        || is_dictation_finishing(app)
        || (dictation.is_active() && !is_dictating(app))
}

/// The interface starts it, because it knows the chosen devices. It only changes the screen if
/// the window is out of sight.
pub fn request_recording(app: &AppHandle) {
    emit(
        app,
        "new-recording-requested",
        pill::is_main_out_of_sight(app),
    );
}

/// The interface starts it, because it knows the chosen microphone and owns the text.
pub fn request_dictation(app: &AppHandle) {
    emit(
        app,
        "new-dictation-requested",
        pill::is_main_out_of_sight(app),
    );
}

/// The text is copied by the interface when the last words arrive.
pub fn finish_dictation_from(app: &AppHandle) {
    app.state::<AppState>().dictation.finish();
}

/// Whether stopping a recording must wait for the user. Asks them if so.
pub fn confirm_stop(app: &AppHandle) -> bool {
    let must_ask = settings::load(&app.state::<AppState>().settings_path).confirm_stop;
    if must_ask {
        emit(app, "stop-requested", ());
    }
    must_ask
}

/// Must not be called on the main thread: it returns once the recording is saved.
pub fn stop_recording_now(app: &AppHandle) {
    app.state::<AppState>().recorder.stop();
}

/// Does not wait for the files, which may take a while.
pub fn stop_recording_in_background(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || app.state::<AppState>().recorder.stop());
}

/// Pauses the recording in progress or, if it is paused, resumes it. Does not wait for a recording
/// that is starting or stopping.
pub fn toggle_pause_in_background(app: &AppHandle) {
    let is_paused = is_recording_paused(app);
    let app = app.clone();
    std::thread::spawn(move || {
        let recorder = &app.state::<AppState>().recorder;
        if is_paused {
            recorder.resume();
        } else {
            recorder.pause();
        }
    });
}

/// Turns a source of the recording in progress off or on again, without waiting, as
/// `toggle_pause_in_background`.
pub fn toggle_source_in_background(app: &AppHandle, kind: TrackKind) {
    let Some(is_muted) = is_source_muted(app, kind) else {
        return;
    };
    let app = app.clone();
    std::thread::spawn(move || {
        app.state::<AppState>().recorder.set_muted(kind, !is_muted);
    });
}

/// The same as `toggle_pause_in_background`, for the dictation in progress.
pub fn toggle_dictation_pause_in_background(app: &AppHandle) {
    let is_paused = is_dictation_paused(app);
    let app = app.clone();
    std::thread::spawn(move || {
        let dictation = &app.state::<AppState>().dictation;
        if !is_paused {
            dictation.pause();
        } else if let Err(message) = dictation.resume() {
            emit(&app, "notice", &message);
            pill::show_failure(app.clone(), message);
        }
    });
}

/// For when the window is hidden: the playback would go on with no way to stop it in sight.
pub fn pause_player(app: &AppHandle) {
    app.state::<AppState>().player.pause();
}

/// For when the window is hidden: the microphone must not stay open out of sight.
pub fn stop_device_test_in_background(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || app.state::<AppState>().device_test.stop());
}

struct Events {
    app: AppHandle,
    library: Library,
    conversions: Mutex<Sender<String>>,
    automatic: AutomaticTranscription,
}

/// Transcribes new recordings without being asked, if the user chose so.
#[derive(Clone)]
struct AutomaticTranscription {
    library: Library,
    transcriber: Arc<Transcriber>,
    settings_path: PathBuf,
}

impl AutomaticTranscription {
    /// Does nothing while the audio is not final.
    fn request(&self, id: &str) {
        let is_ready = self
            .library
            .load(id)
            .is_ok_and(|metadata| metadata.state == RecordingState::Ready);
        let mode = settings::load(&self.settings_path).transcription;
        if is_ready && mode == TranscriptionMode::Automatic {
            if let Err(error) = self.transcriber.request(id) {
                eprintln!("Could not transcribe {id}: {error}");
            }
        }
    }
}

fn download_model(
    dir: &Path,
    progress: &dyn Fn(f64),
    keep_going: &dyn Fn() -> bool,
) -> Result<(), ModelError> {
    model::ensure(
        dir,
        &model::FILES,
        &model::fetch,
        &available_bytes,
        progress,
        keep_going,
    )
}

/// Discards damaged files, so that they are downloaded again.
fn repair_model(dir: &Path) {
    if let Err(error) = model::remove_damaged(dir, &model::FILES) {
        eprintln!("Could not check the model: {error}");
    }
}

fn prepare_model(
    dir: &Path,
    progress: &dyn Fn(f64),
    keep_going: &dyn Fn() -> bool,
) -> Result<Box<dyn Engine>, ModelError> {
    download_model(dir, progress, keep_going)?;
    match Parakeet::load(dir) {
        Ok(engine) => Ok(Box::new(engine)),
        Err(error) => {
            eprintln!("Could not load the model: {error}");
            model::remove_damaged(dir, &model::FILES)?;
            Err(if model::is_ready(dir, &model::FILES) {
                ModelError::Io(error)
            } else {
                ModelError::Damaged
            })
        }
    }
}

struct TranscriptionEvents(AppHandle);

struct DeviceTestEvents(AppHandle);

impl DeviceTestObserver for DeviceTestEvents {
    fn running_changed(&self, is_running: bool) {
        emit(&self.0, "device-test-state", is_running);
    }

    fn levels(&self, levels: &Levels) {
        emit(&self.0, "device-test-levels", levels);
    }
}

struct DictationEvents(AppHandle);

impl DictationObserver for DictationEvents {
    fn state_changed(&self, state: &DictationState) {
        emit(&self.0, "dictation-state", state);
        tray::refresh(&self.0);
        pill::refresh(&self.0);
    }

    fn level(&self, peak: f32) {
        emit(&self.0, "dictation-level", peak);
    }

    fn text(&self, phrase: &str) {
        emit(&self.0, "dictation-text", phrase);
    }

    fn completed(&self) {
        emit(&self.0, "dictation-completed", ());
    }

    fn notice(&self, message: &str) {
        emit(&self.0, "notice", message);
    }
}

impl TranscriptionObserver for TranscriptionEvents {
    fn state_changed(&self, active: Option<&Active>) {
        emit(&self.0, "transcription-state", active);
    }

    fn model_changed(&self, download: Option<&ModelDownload>) {
        emit(&self.0, "model-download", download);
    }

    fn library_changed(&self) {
        notify_library(&self.0);
    }

    fn transcribed(&self, id: &str) {
        send_by_itself(&self.0, NoteKind::Transcript, id);
        let settings = load_settings(&self.0);
        if settings.summary_auto && summary_options(settings).is_some() {
            if let Some(state) = self.0.try_state::<AppState>() {
                state.summarizer.request(id, true);
            }
        }
    }

    fn notice(&self, message: &str) {
        emit(&self.0, "notice", message);
    }
}

struct SummaryEvents(AppHandle);

impl SummaryObserver for SummaryEvents {
    fn state_changed(&self, state: &SummaryState) {
        emit(&self.0, "summary-state", state);
    }

    fn saved(&self, id: &str) {
        emit(&self.0, "summary-saved", id);
        send_by_itself(&self.0, NoteKind::Summary, id);
    }

    fn failed_alone(&self, message: &str) {
        emit(&self.0, "notice", message);
    }
}

/// `None` until there is a provider and a model.
fn summary_options(settings: Settings) -> Option<Options> {
    Some(Options {
        provider: settings.summary_provider?,
        model: settings.summary_model?,
    })
}

impl RecorderObserver for Events {
    fn state_changed(&self, state: &RecorderState) {
        emit(&self.app, "recorder-state", state);
        if matches!(state, RecorderState::Recording { .. }) {
            pill::forget_recording(&self.app);
        }
        tray::refresh(&self.app);
        pill::refresh(&self.app);
    }

    fn levels(&self, levels: &Levels) {
        emit(&self.app, "recorder-levels", levels);
    }

    fn notice(&self, message: &str) {
        emit(&self.app, "notice", message);
    }

    fn started(&self, title: &str) {
        notifications::notify(&self.app, Event::Started(title.to_owned()));
    }

    fn finished(&self, id: &str, ending: Ending) {
        let opens_recording = pill::takes_recording(&self.app);
        let metadata = self.library.load(id).ok();
        let is_in = |state| metadata.as_ref().is_some_and(|it| it.state == state);
        let is_converting = is_in(RecordingState::Converting);
        // Not when it was discarded.
        let is_saved = is_converting || is_in(RecordingState::Ready);
        if let Some(metadata) = metadata.as_ref().filter(|_| is_saved) {
            emit(
                &self.app,
                "recording-saved",
                (id, metadata.duration_seconds),
            );
        }
        if is_converting {
            let conversions = self
                .conversions
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            let _ = conversions.send(id.to_owned());
        }
        notify_library(&self.app);
        if is_saved && opens_recording {
            open_recording(&self.app, id);
        }
        match (ending, metadata.filter(|_| is_saved)) {
            (Ending::Interrupted(message), saved) => notifications::notify(
                &self.app,
                Event::Interrupted {
                    id: saved.map(|_| id.to_owned()),
                    message,
                },
            ),
            // The window comes to the front with it.
            (Ending::Stopped, Some(_)) if opens_recording => {}
            (Ending::Stopped, Some(metadata)) => notifications::notify(
                &self.app,
                Event::Saved {
                    id: id.to_owned(),
                    title: metadata.title,
                    seconds: metadata.duration_seconds,
                },
            ),
            (Ending::Stopped, None) | (Ending::Discarded, _) => {}
        }
        self.automatic.request(id);
    }
}

struct PlayerEvents(AppHandle);

impl PlayerObserver for PlayerEvents {
    fn state_changed(&self, state: &PlayerState) {
        emit(&self.0, "player-state", state);
    }

    fn failed(&self, message: &str) {
        emit(&self.0, "notice", message);
    }
}

fn emit(app: &AppHandle, event: &str, payload: impl serde::Serialize + Clone) {
    if let Err(error) = app.emit(event, payload) {
        eprintln!("Could not emit {event}: {error}");
    }
}

fn notify_library(app: &AppHandle) {
    emit(app, "library-changed", ());
}

#[tauri::command(async)]
pub fn start_recording(
    state: State<'_, AppState>,
    microphone_id: Option<String>,
    system_id: Option<String>,
) -> Result<(), String> {
    let request = Request {
        microphone_id,
        system_id,
    };
    let settings = settings::load(&state.settings_path);
    state
        .recorder
        .start(request, settings.audio_format, &settings.title_pattern)
}

/// How a title pattern looks in a recording that starts now.
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TitlePreview {
    title: String,
    /// Used when the pattern is empty.
    default_pattern: &'static str,
    date: String,
    time: String,
}

#[tauri::command]
pub fn preview_title(pattern: String) -> TitlePreview {
    let now = Local::now();
    TitlePreview {
        title: title_for(&pattern, now),
        default_pattern: tr().default_title,
        date: title_date(now),
        time: title_time(now),
    }
}

#[tauri::command(async)]
pub fn stop_recording(state: State<'_, AppState>) {
    state.recorder.stop();
}

#[tauri::command(async)]
pub fn pause_recording(state: State<'_, AppState>) {
    state.recorder.pause();
}

#[tauri::command(async)]
pub fn resume_recording(state: State<'_, AppState>) {
    state.recorder.resume();
}

/// Turns a source of the recording in progress off or on again. Its track goes on in silence.
#[tauri::command(async)]
pub fn mute_source(state: State<'_, AppState>, kind: TrackKind, muted: bool) {
    state.recorder.set_muted(kind, muted);
}

/// Names the recording in progress. A failure arrives as a notice.
#[tauri::command(async)]
pub fn name_recording(state: State<'_, AppState>, title: &str) {
    state.recorder.rename(title);
}

/// Ends the recording in progress without saving it.
#[tauri::command(async)]
pub fn discard_recording(state: State<'_, AppState>) {
    state.recorder.discard();
}

/// Measures the devices without saving anything. Replaces the test in progress.
#[tauri::command(async)]
pub fn start_device_test(
    state: State<'_, AppState>,
    microphone_id: Option<String>,
    system_id: Option<String>,
) -> Result<(), String> {
    state.device_test.start(Request {
        microphone_id,
        system_id,
    })
}

#[tauri::command(async)]
pub fn stop_device_test(state: State<'_, AppState>) {
    state.device_test.stop();
}

#[tauri::command(async)]
pub fn stop_and_quit(app: AppHandle, state: State<'_, AppState>) {
    state.recorder.stop();
    app.exit(0);
}

#[tauri::command]
pub fn get_recorder_state(state: State<'_, AppState>) -> RecorderState {
    state.recorder.state()
}

#[tauri::command(async)]
pub fn list_recordings(state: State<'_, AppState>) -> Vec<RecordingSummary> {
    let mut recordings = state.library.list();
    for RecordingSummary { metadata, .. } in &mut recordings {
        metadata.warnings = metadata
            .warnings
            .iter()
            .map(|warning| i18n::localize_warning(warning))
            .collect();
        // Nothing would ever finish it. Better to let the user ask again.
        if metadata.transcription == TranscriptionState::Pending
            && !state.transcriber.is_queued(&metadata.id)
        {
            metadata.transcription = TranscriptionState::None;
        }
    }
    recordings
}

/// Must be called when the app closes.
pub fn close(app: &AppHandle) {
    app.state::<AppState>().transcriber.close();
}

#[tauri::command(async)]
pub fn rename_recording(
    app: AppHandle,
    state: State<'_, AppState>,
    id: &str,
    title: &str,
) -> Result<(), String> {
    state
        .library
        .rename(id, title)
        .map_err(|error| error.to_string())?;
    notify_library(&app);
    Ok(())
}

/// Deletes as many as possible. The error has each distinct reason once.
#[tauri::command(async)]
pub fn delete_recordings(
    app: AppHandle,
    state: State<'_, AppState>,
    mut ids: Vec<String>,
) -> Result<(), String> {
    state.player.close();
    // The active transcription goes last, or the next one of the queue would start in between.
    let active = state.transcriber.active().map(|active| active.id);
    ids.sort_by_key(|id| Some(id) == active.as_ref());
    for id in &ids {
        state.transcriber.cancel(id);
        state.summarizer.cancel(id);
    }

    let mut errors: Vec<String> = Vec::new();
    for id in &ids {
        if let Err(error) = state.library.delete(id) {
            let message = error.to_string();
            if !errors.contains(&message) {
                errors.push(message);
            }
        }
    }
    // Even an incomplete deletion takes the recording out of the list.
    notify_library(&app);
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join(" "))
    }
}

#[tauri::command(async)]
pub fn get_settings(state: State<'_, AppState>) -> Settings {
    settings::load(&state.settings_path)
}

#[tauri::command(async)]
pub fn save_settings(
    app: AppHandle,
    state: State<'_, AppState>,
    settings: Settings,
) -> Result<(), String> {
    let ends_onboarding = settings.onboarded && !load_settings(&app).onboarded;
    settings::save(&state.settings_path, &settings)
        .map_err(|error| fill(tr().settings_not_saved, &[("error", &error)]))?;
    apply_texts(&settings);
    emit(&app, "settings-changed", &settings);
    let current = app.clone();
    let _ = app.run_on_main_thread(move || tray::set_visible(&current, settings.tray));
    tray::refresh(&app);
    pill::refresh(&app);
    if ends_onboarding {
        onboarding::open_app(&app);
    }
    Ok(())
}

/// From here on, the texts follow these settings.
fn apply_texts(settings: &Settings) {
    let language = Language::resolve(settings.language);
    i18n::set_current(language);
    i18n::set_clock(settings.clock.resolve(language));
}

/// The language that the interface must use: the chosen one or the one of the system.
#[tauri::command]
pub fn get_language() -> Language {
    i18n::current()
}

/// The clock that the interface must use: the chosen one or the one of the system.
#[tauri::command]
pub fn get_clock() -> Clock {
    i18n::clock()
}

/// The country of the system, which says how the week starts.
#[tauri::command]
pub fn get_region() -> Option<String> {
    i18n::system_region()
}

#[tauri::command]
pub fn hide_window(app: AppHandle) {
    tray::hide_window(&app);
}

#[tauri::command]
pub fn quit_app(app: AppHandle) {
    tray::quit_app(&app);
}

/// Amplitudes of each track, from 0 to 1. Reads all the audio the first time, so it may take
/// seconds.
#[tauri::command(async)]
pub fn get_waveforms(
    state: State<'_, AppState>,
    id: &str,
) -> Result<Vec<(TrackKind, Vec<f32>)>, String> {
    waveforms(&state.library, id)
}

/// Finds only what is not kept from another time.
fn waveforms(library: &Library, id: &str) -> Result<Vec<(TrackKind, Vec<f32>)>, String> {
    let metadata = library.load(id).map_err(|error| error.to_string())?;
    let dir = library.dir(id).map_err(|error| error.to_string())?;
    let saved = library.load_waveforms(id);
    let mut has_new = false;
    let waveforms = metadata
        .tracks
        .iter()
        .map(|track| {
            // Opened even when the peaks are known, to tell when the audio cannot be read.
            let mut reader = TrackReader::open(&dir.join(&track.file))?;
            let frames = reader.length();
            let known = saved.iter().find(|saved| {
                saved.kind == track.kind
                    && saved.frames == frames
                    && saved.peaks.len() == WAVEFORM_BARS
            });
            if let Some(known) = known {
                return Ok(known.clone());
            }
            has_new = true;
            Ok(TrackPeaks {
                kind: track.kind,
                frames,
                peaks: reader.peaks(WAVEFORM_BARS)?,
            })
        })
        .collect::<std::io::Result<Vec<_>>>()
        .map_err(|error| fill(tr().audio_not_read, &[("error", &error)]))?;

    if has_new {
        if let Err(error) = library.save_waveforms(id, &waveforms) {
            eprintln!("Could not save the waveforms of {id}: {error}");
        }
    }
    Ok(waveforms
        .into_iter()
        .map(|track| (track.kind, track.peaks))
        .collect())
}

/// Shows the files of a recording in the file manager of the system.
#[tauri::command(async)]
pub fn open_recording_folder(state: State<'_, AppState>, id: &str) -> Result<(), String> {
    let dir = state.library.dir(id).map_err(|error| error.to_string())?;
    open_folder(&dir)
}

/// Shows the folder with all the recordings in the file manager of the system.
#[tauri::command(async)]
pub fn open_recordings_folder(state: State<'_, AppState>) -> Result<(), String> {
    let root = state.library.root();
    // Missing until the first recording.
    std::fs::create_dir_all(root)
        .map_err(|error| fill(tr().folder_not_opened, &[("error", &error)]))?;
    open_folder(root)
}

/// Copies recordings, or all of them without `ids`, to a folder that the user chooses. `None` when
/// they choose none.
#[tauri::command(async)]
pub fn export_recordings(
    window: WebviewWindow,
    state: State<'_, AppState>,
    ids: Option<Vec<String>>,
) -> Result<Option<export::Report>, String> {
    let Some(folder) = choose_folder(&window, tr().export_choose_folder)? else {
        return Ok(None);
    };
    export::export(&state.library, ids.as_deref(), &folder).map(Some)
}

/// Saves the transcript of a recording in a file that the user chooses. `None` when they choose
/// none.
#[tauri::command(async)]
pub fn save_transcript(
    window: WebviewWindow,
    state: State<'_, AppState>,
    id: &str,
    format: export::TranscriptFormat,
) -> Result<Option<export::Report>, String> {
    let metadata = state.library.load(id).map_err(|error| error.to_string())?;
    let name = export::transcript_file_name(&metadata.title, id, format);
    let Some(file) = choose_new_file(&window, tr().transcript_choose_file, name, format)? else {
        return Ok(None);
    };
    export::save_transcript(&state.library, id, format, &file).map_err(|error| match error {
        LibraryError::Io(error) => fill(tr().transcript_not_saved, &[("error", &error)]),
        other => other.to_string(),
    })?;
    Ok(Some(export::Report {
        message: fill(tr().transcript_saved, &[("file", &file.display())]),
        is_complete: true,
    }))
}

/// Like `save_transcript`, for the summary.
#[tauri::command(async)]
pub fn save_summary(
    window: WebviewWindow,
    state: State<'_, AppState>,
    id: &str,
    format: export::TranscriptFormat,
) -> Result<Option<export::Report>, String> {
    let metadata = state.library.load(id).map_err(|error| error.to_string())?;
    let name = export::summary_file_name(&metadata.title, id, format);
    let Some(file) = choose_new_file(&window, tr().summary_choose_file, name, format)? else {
        return Ok(None);
    };
    export::save_summary(&state.library, id, format, &file).map_err(|error| match error {
        LibraryError::Io(error) => fill(tr().summary_not_saved, &[("error", &error)]),
        other => other.to_string(),
    })?;
    Ok(Some(export::Report {
        message: fill(tr().summary_saved, &[("file", &file.display())]),
        is_complete: true,
    }))
}

/// Waits for the user. `None` when they give up.
fn choose_new_file(
    window: &WebviewWindow,
    title: &str,
    name: String,
    format: export::TranscriptFormat,
) -> Result<Option<PathBuf>, String> {
    let filter = match format {
        export::TranscriptFormat::Markdown => "Markdown",
        export::TranscriptFormat::Text => tr().transcript_filter_text,
    };
    window
        .dialog()
        .file()
        .set_parent(window)
        .set_title(title)
        .set_file_name(name)
        .add_filter(filter, &[format.extension()])
        .blocking_save_file()
        .map(|file| file.into_path())
        .transpose()
        .map_err(|error| fill(tr().folder_not_opened, &[("error", &error)]))
}

/// Whether there is a saved key. The key itself never goes to the interface.
#[tauri::command(async)]
pub fn has_provider_key(provider: Provider) -> Result<bool, String> {
    match secrets::load(provider) {
        Ok(_) => Ok(true),
        Err(SummaryError::NotConnected) => Ok(false),
        Err(error) => Err(error.message("")),
    }
}

/// The one that was typed or, without it, the one that is saved.
fn key_of(provider: Provider, typed: Option<&str>) -> Result<String, SummaryError> {
    match typed {
        Some(key) => secrets::clean_key(key).map(str::to_owned),
        None => secrets::load(provider),
    }
}

/// The models that a key can use. Without `key`, uses the one that is saved. Saves nothing.
#[tauri::command(async)]
pub fn check_provider(provider: Provider, key: Option<&str>) -> Result<Vec<ProviderModel>, String> {
    key_of(provider, key)
        .and_then(|key| provider.list_models(&key))
        .map_err(|error| error.message(""))
}

/// Whether `model` can make a summary. Without `key`, uses the one that is saved.
#[tauri::command(async)]
pub fn check_model(provider: Provider, key: Option<&str>, model: &str) -> Result<(), String> {
    key_of(provider, key)
        .and_then(|key| provider.check_model(&key, model))
        .map_err(|error| error.message(model))
}

/// Keeps the key. The interface then saves the provider in the settings.
#[tauri::command(async)]
pub fn connect_provider(provider: Provider, key: &str) -> Result<(), String> {
    secrets::clean_key(key)
        .and_then(|key| secrets::save(provider, key))
        .map_err(|error| error.message(""))
}

#[tauri::command(async)]
pub fn disconnect_provider(provider: Provider) -> Result<(), String> {
    secrets::delete(provider).map_err(|error| error.message(""))
}

/// With the key that is saved.
#[tauri::command(async)]
pub fn list_provider_models(provider: Provider) -> Result<Vec<ProviderModel>, String> {
    check_provider(provider, None)
}

#[tauri::command]
pub fn summarize_recording(state: State<'_, AppState>, id: &str) {
    state.summarizer.request(id, false);
}

#[tauri::command]
pub fn cancel_summary(state: State<'_, AppState>, id: &str) {
    state.summarizer.cancel(id);
}

#[tauri::command(async)]
pub fn get_summary(state: State<'_, AppState>, id: &str) -> Option<Summary> {
    state.library.load_summary(id)
}

#[tauri::command]
pub fn get_summary_state(state: State<'_, AppState>) -> SummaryState {
    state.summarizer.state()
}

/// Where the notes go. `None` when Obsidian is not connected.
fn notes_target(settings: Settings) -> Option<obsidian::Target> {
    Some(obsidian::Target {
        vault: settings.obsidian_vault?,
        folder: settings.obsidian_folder,
        template: settings.obsidian_template,
        summary_template: settings.obsidian_summary_template,
    })
}

/// The notes that are sent without being asked to. `None` when the user does not want any.
fn automatic_notes(app: &AppHandle) -> Option<(Library, obsidian::Target, Vec<NoteKind>)> {
    let settings = load_settings(app);
    let kinds: Vec<_> = [
        (NoteKind::Transcript, settings.obsidian_auto),
        (NoteKind::Summary, settings.obsidian_summary_auto),
    ]
    .into_iter()
    .filter_map(|(kind, is_wanted)| is_wanted.then_some(kind))
    .collect();
    if kinds.is_empty() {
        return None;
    }
    let library = app.try_state::<AppState>()?.library.clone();
    Some((library, notes_target(settings)?, kinds))
}

/// Of something that is ready now. Does nothing when the user wants to send it by hand.
fn send_by_itself(app: &AppHandle, kind: NoteKind, id: &str) {
    let Some((library, target, kinds)) = automatic_notes(app) else {
        return;
    };
    if !kinds.contains(&kind) {
        return;
    }
    match obsidian::mark_pending(&library, kind, id, &target.vault) {
        Ok(()) => send_notes_later(app),
        Err(error) => emit(app, "notice", error.to_string()),
    }
}

/// Without waiting: the vault may be in a slow disk.
fn send_notes_later(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        if let Some(message) = send_pending_notes(app.clone()) {
            emit(&app, "notice", message);
        }
    });
}

/// The vaults that Obsidian knows in this computer.
#[tauri::command(async)]
pub fn list_obsidian_vaults(app: AppHandle) -> Vec<String> {
    let mut dirs: Vec<PathBuf> = app
        .path()
        .config_dir()
        .into_iter()
        .map(|dir| dir.join("obsidian"))
        .collect();
    if cfg!(target_os = "linux") {
        // Flatpak and Snap.
        let home = app.path().home_dir().into_iter();
        dirs.extend(home.flat_map(|home| {
            [
                home.join(".var/app/md.obsidian/config/obsidian"),
                home.join("snap/obsidian/current/.config/obsidian"),
            ]
        }));
    }
    obsidian::vaults_in(&dirs)
        .into_iter()
        .filter_map(|vault| vault.into_os_string().into_string().ok())
        .collect()
}

/// `None` when the user chooses none.
#[tauri::command(async)]
pub fn choose_obsidian_vault(window: WebviewWindow) -> Result<Option<String>, String> {
    let Some(folder) = choose_folder(&window, tr().obsidian_choose_vault)? else {
        return Ok(None);
    };
    match folder.to_str() {
        Some(path) if obsidian::is_vault(&folder) => Ok(Some(path.to_owned())),
        _ => Err(tr().obsidian_not_a_vault.to_owned()),
    }
}

/// The folder of the notes, relative to the vault. `None` when the user chooses none.
#[tauri::command(async)]
pub fn choose_obsidian_folder(
    window: WebviewWindow,
    vault: &str,
) -> Result<Option<String>, String> {
    let vault = Path::new(vault);
    if !obsidian::is_vault(vault) {
        return Err(obsidian::SendError::VaultMissing.to_string());
    }
    let Some(folder) = choose_folder_from(&window, tr().obsidian_choose_folder, Some(vault))?
    else {
        return Ok(None);
    };
    obsidian::relative_folder(vault, &folder)
        .map(Some)
        .map_err(|error| error.to_string())
}

/// The Markdown file that the notes will follow. `None` when the user chooses none.
#[tauri::command(async)]
pub fn choose_obsidian_template(
    window: WebviewWindow,
    vault: PathBuf,
) -> Result<Option<String>, String> {
    let chosen = window
        .dialog()
        .file()
        .set_parent(&window)
        .set_title(tr().obsidian_choose_template)
        .set_directory(vault)
        .add_filter("Markdown", &["md"])
        .blocking_pick_file()
        .map(|file| file.into_path())
        .transpose()
        .map_err(|error| fill(tr().folder_not_opened, &[("error", &error)]))?;
    let Some(file) = chosen else {
        return Ok(None);
    };
    // Better to know now than when a meeting ends.
    match (std::fs::read_to_string(&file), file.to_str()) {
        (Ok(_), Some(path)) => Ok(Some(path.to_owned())),
        _ => Err(tr().obsidian_template_unreadable.to_owned()),
    }
}

/// Writes a note of a recording. Without `replace`, only says when there is one already.
#[tauri::command(async)]
pub fn send_to_obsidian(
    app: AppHandle,
    state: State<'_, AppState>,
    id: &str,
    kind: NoteKind,
    replace: bool,
) -> Result<obsidian::Sending, String> {
    let target = notes_target(load_settings(&app)).ok_or(tr().obsidian_vault_missing)?;
    let result = obsidian::send(&state.library, &target, kind, id, replace);
    // Also after an error, which may have been a lost transcript.
    notify_library(&app);
    if matches!(result, Ok(obsidian::Sending::Sent { .. })) {
        // The vault is within reach again.
        send_notes_later(&app);
    }
    result.map_err(|error| error.to_string())
}

/// Tries again what could not be sent before. Called when the interface opens, which can then show
/// what went wrong.
#[tauri::command(async)]
pub fn send_pending_notes(app: AppHandle) -> Option<String> {
    let (library, target, kinds) = automatic_notes(&app)?;
    let failure = obsidian::send_pending(&library, &target, &kinds);
    notify_library(&app);
    failure
}

/// `false` when the note is no longer there.
#[tauri::command(async)]
pub fn open_in_obsidian(
    state: State<'_, AppState>,
    id: &str,
    kind: NoteKind,
) -> Result<bool, String> {
    let metadata = state.library.load(id).map_err(|error| error.to_string())?;
    // Otherwise it would seem that the user deleted the note.
    if let Some(ObsidianNote::Sent { vault, .. }) = metadata.note(kind) {
        if !obsidian::is_vault(vault) {
            return Err(obsidian::SendError::VaultMissing.to_string());
        }
    }
    let Some(note) = obsidian::existing_note(&metadata, kind) else {
        return Ok(false);
    };
    open_address(&obsidian::open_url(&note))
        .map(|()| true)
        .map_err(|error| fill(tr().link_not_opened, &[("error", &error)]))
}

/// Copies the complete recordings to a folder that the user chooses, for `import_backup`.
#[tauri::command(async)]
pub fn back_up_recordings(
    window: WebviewWindow,
    state: State<'_, AppState>,
) -> Result<Option<export::Report>, String> {
    let Some(folder) = choose_folder(&window, tr().backup_choose_folder)? else {
        return Ok(None);
    };
    backup::back_up(&state.library, &folder).map(Some)
}

/// Brings the recordings of a backup that the user chooses.
#[tauri::command(async)]
pub fn import_backup(
    app: AppHandle,
    window: WebviewWindow,
    state: State<'_, AppState>,
) -> Result<Option<export::Report>, String> {
    let Some(folder) = choose_folder(&window, tr().import_choose_folder)? else {
        return Ok(None);
    };
    let report = backup::import(&state.library, &folder);
    notify_library(&app);
    report.map(Some)
}

/// Waits for the user. `None` when they give up.
fn choose_folder(window: &WebviewWindow, title: &str) -> Result<Option<PathBuf>, String> {
    choose_folder_from(window, title, None)
}

/// The dialog opens in `start`.
fn choose_folder_from(
    window: &WebviewWindow,
    title: &str,
    start: Option<&Path>,
) -> Result<Option<PathBuf>, String> {
    let mut dialog = window.dialog().file().set_parent(window).set_title(title);
    if let Some(start) = start {
        dialog = dialog.set_directory(start);
    }
    dialog
        .blocking_pick_folder()
        .map(|folder| folder.into_path())
        .transpose()
        .map_err(|error| fill(tr().folder_not_opened, &[("error", &error)]))
}

fn open_folder(dir: &Path) -> Result<(), String> {
    open_outside(dir.as_os_str())
        .map_err(|error| fill(tr().folder_not_opened, &[("error", &error)]))
}

/// Like `open_outside`, for an address with parameters: Explorer cuts it at the `=`.
fn open_address(address: &str) -> std::io::Result<()> {
    if !cfg!(target_os = "windows") {
        return open_outside(address.as_ref());
    }
    let mut child = std::process::Command::new("rundll32")
        .args(["url.dll,FileProtocolHandler", address])
        .spawn()?;
    std::thread::spawn(move || child.wait());
    Ok(())
}

/// Opens a folder or an address in the program that the system uses for it.
fn open_outside(target: &OsStr) -> std::io::Result<()> {
    let program = if cfg!(target_os = "windows") {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    let mut child = std::process::Command::new(program).arg(target).spawn()?;
    // It may last as long as the file manager, and must be waited for to be released.
    std::thread::spawn(move || child.wait());
    Ok(())
}

/// The only pages that the interface can open.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Link {
    Repository,
    Releases,
    OpenAiKeys,
    OpenAiPricing,
    AnthropicKeys,
    AnthropicPricing,
    DeepSeekKeys,
    DeepSeekPricing,
    OpenRouterKeys,
    OpenRouterPricing,
}

#[tauri::command(async)]
pub fn open_link(link: Link) -> Result<(), String> {
    let address = match link {
        Link::Repository => "https://github.com/Otarossoni/griska",
        Link::Releases => "https://github.com/Otarossoni/griska/releases",
        Link::OpenAiKeys => "https://platform.openai.com/api-keys",
        Link::OpenAiPricing => "https://developers.openai.com/api/docs/pricing",
        Link::AnthropicKeys => "https://platform.claude.com/keys/api-keys",
        Link::AnthropicPricing => "https://platform.claude.com/docs/en/about-claude/pricing",
        Link::DeepSeekKeys => "https://platform.deepseek.com/api_keys",
        Link::DeepSeekPricing => "https://api-docs.deepseek.com/quick_start/pricing",
        Link::OpenRouterKeys => "https://openrouter.ai/keys",
        Link::OpenRouterPricing => "https://openrouter.ai/models",
    };
    open_outside(OsStr::new(address))
        .map_err(|error| fill(tr().link_not_opened, &[("error", &error)]))
}

/// The newest version, if newer than this one.
#[tauri::command(async)]
pub fn check_for_updates() -> Result<Option<String>, String> {
    updates::check().map_err(|error| {
        eprintln!("Could not check for updates: {error}");
        tr().updates_not_checked.to_owned()
    })
}

fn refuse_while_listening(state: &AppState) -> Result<(), String> {
    if state.recorder.is_busy() {
        return Err(tr().stop_recording_to_listen.to_owned());
    }
    // The microphone would hear it.
    if state.dictation.is_active() {
        return Err(tr().finish_dictation_to_listen.to_owned());
    }
    Ok(())
}

#[tauri::command(async)]
pub fn player_load(state: State<'_, AppState>, id: String) -> Result<(), String> {
    refuse_while_listening(&state)?;
    let metadata = state.library.load(&id).map_err(|error| error.to_string())?;
    let dir = state.library.dir(&id).map_err(|error| error.to_string())?;
    let tracks = metadata
        .tracks
        .iter()
        .map(|track| Ok((track.kind, TrackReader::open(&dir.join(&track.file))?)))
        .collect::<std::io::Result<Vec<_>>>()
        .map_err(|error| fill(tr().audio_not_opened, &[("error", &error)]))?;
    state.player.load(id, Mixer::new(tracks));
    Ok(())
}

#[tauri::command(async)]
pub fn player_play(state: State<'_, AppState>) -> Result<(), String> {
    refuse_while_listening(&state)?;
    state.player.play();
    Ok(())
}

#[tauri::command(async)]
pub fn player_pause(state: State<'_, AppState>) {
    state.player.pause();
}

#[tauri::command(async)]
pub fn player_seek(state: State<'_, AppState>, seconds: f64) {
    state.player.seek(seconds);
}

#[tauri::command(async)]
pub fn player_set_muted(state: State<'_, AppState>, kind: TrackKind, muted: bool) {
    state.player.set_muted(kind, muted);
}

#[tauri::command(async)]
pub fn player_set_volume(state: State<'_, AppState>, volume: f32) {
    state.player.set_volume(volume);
}

#[tauri::command(async)]
pub fn player_set_track_volume(state: State<'_, AppState>, kind: TrackKind, volume: f32) {
    state.player.set_track_volume(kind, volume);
}

#[tauri::command(async)]
pub fn player_set_speed(state: State<'_, AppState>, speed: f32) {
    state.player.set_speed(speed);
}

#[tauri::command(async)]
pub fn player_close(state: State<'_, AppState>) {
    state.player.close();
}

#[tauri::command(async)]
pub fn transcribe_recording(state: State<'_, AppState>, id: &str) -> Result<(), String> {
    state.transcriber.request(id)
}

/// What was said, in blocks ready to be read.
#[tauri::command(async)]
pub fn get_transcript(
    app: AppHandle,
    state: State<'_, AppState>,
    id: &str,
) -> Result<Vec<Line>, String> {
    match state.library.load_transcript(id) {
        Ok(transcript) => Ok(group(transcript.lines)),
        Err(error) => {
            eprintln!("Could not read the transcript of {id}: {error}");
            // It may have gone back to not transcribed.
            notify_library(&app);
            Err(tr().transcript_not_read.to_owned())
        }
    }
}

#[tauri::command]
pub fn get_transcription_state(state: State<'_, AppState>) -> Option<Active> {
    state.transcriber.active()
}

#[tauri::command]
pub fn get_model_download(state: State<'_, AppState>) -> Option<ModelDownload> {
    state.transcriber.model_download()
}

#[tauri::command(async)]
pub fn is_model_installed(state: State<'_, AppState>) -> bool {
    model::is_ready(&state.model_dir, &model::FILES)
}

#[tauri::command]
pub fn retry_model_download(state: State<'_, AppState>) {
    state.transcriber.retry_download();
}

#[tauri::command(async)]
pub fn start_dictation(state: State<'_, AppState>, microphone_id: String) -> Result<(), String> {
    if !model::is_ready(&state.model_dir, &model::FILES) {
        return Err(tr().model_not_downloaded.to_owned());
    }
    // Otherwise the microphone would hear the playback.
    state.player.close();
    state.dictation.start(microphone_id)
}

#[tauri::command(async)]
pub fn pause_dictation(state: State<'_, AppState>) {
    state.dictation.pause();
}

#[tauri::command(async)]
pub fn resume_dictation(state: State<'_, AppState>) -> Result<(), String> {
    state.dictation.resume()
}

#[tauri::command(async)]
pub fn finish_dictation(state: State<'_, AppState>) {
    state.dictation.finish();
}

#[tauri::command]
pub fn get_dictation_state(state: State<'_, AppState>) -> DictationState {
    state.dictation.state()
}

#[tauri::command(async)]
pub fn copy_text(app: AppHandle, text: String) -> Result<(), String> {
    app.clipboard().write_text(text).map_err(|error| {
        eprintln!("Could not copy: {error}");
        tr().text_not_copied.to_owned()
    })
}

/// Empty when what was copied is not a text.
#[tauri::command(async)]
pub fn read_copied_text(app: AppHandle) -> String {
    app.clipboard().read_text().unwrap_or_default()
}

#[tauri::command(async)]
pub fn list_dictated_texts(state: State<'_, AppState>) -> Result<Vec<DictatedText>, String> {
    state.dictation_history.list()
}

/// The commands that change the history return it as it became.
#[tauri::command(async)]
pub fn save_dictated_text(
    state: State<'_, AppState>,
    id: &str,
    text: &str,
) -> Result<Vec<DictatedText>, String> {
    state.dictation_history.save(id, text)
}

#[tauri::command(async)]
pub fn pin_dictated_text(
    state: State<'_, AppState>,
    id: &str,
    is_pinned: bool,
) -> Result<Vec<DictatedText>, String> {
    state.dictation_history.set_pinned(id, is_pinned)
}

#[tauri::command(async)]
pub fn delete_dictated_text(
    state: State<'_, AppState>,
    id: &str,
) -> Result<Vec<DictatedText>, String> {
    state.dictation_history.delete(id)
}

#[tauri::command(async)]
pub fn clear_dictated_texts(state: State<'_, AppState>) -> Result<Vec<DictatedText>, String> {
    state.dictation_history.clear()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{convert::encode, library::Track, settings::AudioFormat, wav::test_support::write};

    const FRAMES: u64 = 3_000;

    /// A ready recording with one track.
    fn setup() -> (tempfile::TempDir, Library, String) {
        let dir = tempfile::tempdir().unwrap();
        let library = Library::new(dir.path().join("recordings"));
        let id = library
            .create(Local::now(), AudioFormat::Wav, "")
            .unwrap()
            .id;
        write(
            &library.dir(&id).unwrap().join("system.wav"),
            &[16_384; FRAMES as usize],
        );
        library
            .update(&id, |metadata| {
                metadata.state = RecordingState::Ready;
                metadata.tracks = vec![Track {
                    kind: TrackKind::System,
                    file: "system.wav".into(),
                    device_name: String::new(),
                    was_muted: false,
                }];
            })
            .unwrap();
        (dir, library, id)
    }

    fn peaks(frames: u64, value: f32) -> Vec<TrackPeaks> {
        vec![TrackPeaks {
            kind: TrackKind::System,
            frames,
            peaks: vec![value; WAVEFORM_BARS],
        }]
    }

    fn heard(value: f32) -> Vec<(TrackKind, Vec<f32>)> {
        vec![(TrackKind::System, vec![value; WAVEFORM_BARS])]
    }

    #[test]
    fn waveforms_are_found_once() {
        let (_dir, library, id) = setup();
        assert_eq!(waveforms(&library, &id).unwrap(), heard(0.5));
        assert_eq!(library.load_waveforms(&id), peaks(FRAMES, 0.5));

        // Not what the audio has, to tell where they come from.
        library.save_waveforms(&id, &peaks(FRAMES, 0.25)).unwrap();
        assert_eq!(waveforms(&library, &id).unwrap(), heard(0.25));
    }

    #[test]
    fn waveforms_survive_the_conversion() {
        let (_dir, library, id) = setup();
        library.save_waveforms(&id, &peaks(FRAMES, 0.25)).unwrap();
        let dir = library.dir(&id).unwrap();
        encode(&dir.join("system.wav"), &dir.join("system.flac")).unwrap();
        library
            .update(&id, |metadata| {
                metadata.tracks[0].file = "system.flac".into();
            })
            .unwrap();

        assert_eq!(waveforms(&library, &id).unwrap(), heard(0.25));
    }

    #[test]
    fn waveforms_of_another_audio_are_replaced() {
        let (_dir, library, id) = setup();
        library
            .save_waveforms(&id, &peaks(FRAMES + 1, 0.25))
            .unwrap();

        assert_eq!(waveforms(&library, &id).unwrap(), heard(0.5));
        assert_eq!(library.load_waveforms(&id), peaks(FRAMES, 0.5));
    }

    #[test]
    fn damaged_waveforms_are_found_again() {
        let (_dir, library, id) = setup();
        let file = library.dir(&id).unwrap().join("waveforms.json");
        std::fs::write(file, "{").unwrap();

        assert_eq!(waveforms(&library, &id).unwrap(), heard(0.5));
        assert_eq!(library.load_waveforms(&id), peaks(FRAMES, 0.5));
    }

    #[test]
    fn unreadable_audio_is_an_error_even_with_known_waveforms() {
        let (_dir, library, id) = setup();
        library.save_waveforms(&id, &peaks(FRAMES, 0.25)).unwrap();
        std::fs::remove_file(library.dir(&id).unwrap().join("system.wav")).unwrap();

        assert!(waveforms(&library, &id).is_err());
    }
}
