mod audio;
mod json_file;
mod library;
mod settings;
mod storage;

pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            audio::list_audio_devices,
            storage::get_disk_usage
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
