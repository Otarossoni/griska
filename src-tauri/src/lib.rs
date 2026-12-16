mod audio;
mod convert;
mod json_file;
mod library;
mod recorder;
mod recovery;
mod resample;
mod settings;
mod storage;
mod wav;

pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            audio::list_audio_devices,
            storage::get_disk_usage
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
