//! Bridge between the interface and the recordings. Errors are texts in pt-BR.

use std::{
    path::PathBuf,
    sync::{
        mpsc::{self, Sender},
        Arc, Mutex, PoisonError,
    },
};

use tauri::{AppHandle, Emitter, Manager, State};

use crate::{
    convert::convert_recording,
    library::{Library, RecordingState, RecordingSummary},
    recorder::{
        capture::open_sources, session::Levels, Recorder, RecorderObserver, RecorderState, Request,
    },
    recovery,
    settings::{self, Settings},
    storage::{available_bytes, storage_dir},
};

pub struct AppState {
    library: Library,
    recorder: Recorder,
    settings_path: PathBuf,
}

/// Prepares the recordings. Must run only in the first instance of the app, because it
/// takes unfinished recordings as interrupted.
pub fn setup(app: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    let library = Library::new(storage_dir(app)?.join("recordings"));
    let (conversions, pending) = mpsc::channel::<String>();

    let worker_app = app.clone();
    let worker_library = library.clone();
    std::thread::spawn(move || {
        let convert = |id: &str| {
            if let Err(error) = convert_recording(&worker_library, id, &available_bytes) {
                eprintln!("Could not convert {id}: {error}");
            }
            notify_library(&worker_app);
        };
        let interrupted = recovery::recover(&worker_library);
        notify_library(&worker_app);
        interrupted.iter().for_each(|id| convert(id));
        pending.iter().for_each(|id| convert(&id));
    });

    let observer = Arc::new(Events {
        app: app.clone(),
        library: library.clone(),
        conversions: Mutex::new(conversions),
    });
    app.manage(AppState {
        recorder: Recorder::new(
            library.clone(),
            observer,
            Box::new(open_sources),
            Box::new(available_bytes),
        ),
        library,
        settings_path: app.path().app_config_dir()?.join("settings.json"),
    });
    Ok(())
}

/// Whether closing must wait for the user. Asks them if so.
pub fn confirm_close(app: &AppHandle) -> bool {
    let is_recording = app.state::<AppState>().recorder.state() != RecorderState::Idle;
    if is_recording {
        emit(app, "close-requested", ());
    }
    is_recording
}

struct Events {
    app: AppHandle,
    library: Library,
    conversions: Mutex<Sender<String>>,
}

impl RecorderObserver for Events {
    fn state_changed(&self, state: &RecorderState) {
        emit(&self.app, "recorder-state", state);
    }

    fn levels(&self, levels: &Levels) {
        emit(&self.app, "recorder-levels", levels);
    }

    fn notice(&self, message: &str) {
        emit(&self.app, "notice", message);
    }

    fn finished(&self, id: &str) {
        let is_converting = self
            .library
            .load(id)
            .is_ok_and(|metadata| metadata.state == RecordingState::Converting);
        if is_converting {
            let conversions = self
                .conversions
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            let _ = conversions.send(id.to_owned());
        }
        notify_library(&self.app);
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
    let format = settings::load(&state.settings_path).audio_format;
    state.recorder.start(request, format)
}

#[tauri::command(async)]
pub fn stop_recording(state: State<'_, AppState>) {
    state.recorder.stop();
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
    state.library.list()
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

#[tauri::command(async)]
pub fn delete_recording(
    app: AppHandle,
    state: State<'_, AppState>,
    id: &str,
) -> Result<(), String> {
    state
        .library
        .delete(id)
        .map_err(|error| error.to_string())?;
    notify_library(&app);
    Ok(())
}

#[tauri::command(async)]
pub fn get_settings(state: State<'_, AppState>) -> Settings {
    settings::load(&state.settings_path)
}

#[tauri::command(async)]
pub fn save_settings(state: State<'_, AppState>, settings: Settings) -> Result<(), String> {
    settings::save(&state.settings_path, &settings)
        .map_err(|error| format!("Não foi possível salvar as configurações: {error}"))
}
