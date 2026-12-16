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
    convert::convert_or_warn,
    library::{Library, RecordingState, RecordingSummary, TrackKind},
    player::{Mixer, Player, PlayerObserver, PlayerState, TrackReader},
    recorder::{
        capture::open_sources, session::Levels, Recorder, RecorderObserver, RecorderState, Request,
    },
    recovery,
    settings::{self, Settings},
    storage::{available_bytes, storage_dir},
};

/// Detail of the waveform on the screen of a recording.
const WAVEFORM_BARS: usize = 150;

pub struct AppState {
    library: Library,
    recorder: Recorder,
    player: Arc<Player>,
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
            let warn = |message: &str| emit(&worker_app, "notice", message);
            convert_or_warn(&worker_library, id, &available_bytes, &warn);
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
    let player = Arc::new(Player::new(PlayerEvents(app.clone())));
    let recording_player = player.clone();
    let open = move |request: &Request, events| {
        // Otherwise the playback would end up in the system track.
        recording_player.close();
        open_sources(request, events)
    };
    app.manage(AppState {
        recorder: Recorder::new(
            library.clone(),
            observer,
            Box::new(open),
            Box::new(available_bytes),
        ),
        player,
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
    state.player.close();
    let result = state.library.delete(id);
    // Even an incomplete deletion takes the recording out of the list.
    notify_library(&app);
    result.map_err(|error| error.to_string())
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

/// Amplitudes of each track, from 0 to 1. Reads all the audio, so it may take seconds.
#[tauri::command(async)]
pub fn get_waveforms(
    state: State<'_, AppState>,
    id: &str,
) -> Result<Vec<(TrackKind, Vec<f32>)>, String> {
    let metadata = state.library.load(id).map_err(|error| error.to_string())?;
    let dir = state.library.dir(id).map_err(|error| error.to_string())?;
    metadata
        .tracks
        .iter()
        .map(|track| {
            let peaks = TrackReader::open(&dir.join(&track.file))?.peaks(WAVEFORM_BARS)?;
            Ok((track.kind, peaks))
        })
        .collect::<std::io::Result<_>>()
        .map_err(|error| format!("Não foi possível ler o áudio: {error}"))
}

/// Shows the files of a recording in the file manager of the system.
#[tauri::command(async)]
pub fn open_recording_folder(state: State<'_, AppState>, id: &str) -> Result<(), String> {
    let dir = state.library.dir(id).map_err(|error| error.to_string())?;
    let program = if cfg!(target_os = "windows") {
        "explorer"
    } else {
        "xdg-open"
    };
    let mut child = std::process::Command::new(program)
        .arg(dir)
        .spawn()
        .map_err(|error| format!("Não foi possível abrir a pasta: {error}"))?;
    // It may last as long as the file manager, and must be waited for to be released.
    std::thread::spawn(move || child.wait());
    Ok(())
}

fn refuse_while_recording(state: &AppState) -> Result<(), String> {
    if state.recorder.is_busy() {
        return Err("Pare a gravação para ouvir.".to_owned());
    }
    Ok(())
}

#[tauri::command(async)]
pub fn player_load(state: State<'_, AppState>, id: String) -> Result<(), String> {
    refuse_while_recording(&state)?;
    let metadata = state.library.load(&id).map_err(|error| error.to_string())?;
    let dir = state.library.dir(&id).map_err(|error| error.to_string())?;
    let tracks = metadata
        .tracks
        .iter()
        .map(|track| Ok((track.kind, TrackReader::open(&dir.join(&track.file))?)))
        .collect::<std::io::Result<Vec<_>>>()
        .map_err(|error| format!("Não foi possível abrir o áudio: {error}"))?;
    state.player.load(id, Mixer::new(tracks));
    Ok(())
}

#[tauri::command(async)]
pub fn player_play(state: State<'_, AppState>) -> Result<(), String> {
    refuse_while_recording(&state)?;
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
