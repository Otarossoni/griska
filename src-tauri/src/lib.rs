mod audio;
mod backup;
mod commands;
mod convert;
mod device_test;
mod dictation;
mod export;
mod i18n;
mod json_file;
mod library;
mod note_template;
mod notifications;
#[cfg(target_os = "linux")]
mod nvidia;
mod obsidian;
mod onboarding;
mod pill;
mod player;
#[cfg(target_os = "linux")]
mod pulse_cookie;
mod recorder;
mod recovery;
mod resample;
mod secrets;
mod settings;
mod shortcuts;
mod startup;
mod storage;
mod stretch;
mod summary;
mod transcription;
mod tray;
mod updates;
mod wav;

use settings::CloseAction;
use tauri::{Manager, RunEvent, WindowEvent};

pub fn run() {
    // On Wayland, the icon comes from the .desktop file with the same name as the window, and the
    // packages install it as `Griska.desktop`, after `productName`.
    #[cfg(target_os = "linux")]
    glib::set_prgname(Some("Griska"));
    // Before any thread, because both may change the environment.
    #[cfg(target_os = "linux")]
    {
        nvidia::ensure_window_is_drawn();
        pulse_cookie::ensure();
    }

    tauri::Builder::default()
        // Must come first: a second instance would damage a recording in progress.
        .plugin(tauri_plugin_single_instance::init(|app, args, _| {
            if !shortcuts::run_args(app, &args) && !startup::is_hidden(args) {
                tray::show_window(app);
            }
        }))
        .plugin(startup::plugin())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            pill::setup(app.handle());
            commands::setup(app.handle())?;
            tray::set_visible(app.handle(), commands::wants_tray(app.handle()));
            onboarding::prepare_window(app.handle());
            startup::open_window(app.handle());
            pill::refresh(app.handle());
            shortcuts::setup(app.handle())?;
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() != "main" {
                return;
            }
            let app = window.app_handle();
            match event {
                WindowEvent::CloseRequested { api, .. } => match commands::close_action(app) {
                    CloseAction::Tray => {
                        api.prevent_close();
                        tray::hide_window(app);
                    }
                    CloseAction::Ask => {
                        api.prevent_close();
                        commands::ask_how_to_close(app);
                    }
                    CloseAction::Quit => {
                        if commands::confirm_close(app) {
                            api.prevent_close();
                        }
                    }
                },
                WindowEvent::Focused(true) => pill::set_main_minimized(app, false),
                // It may have been minimized by the system.
                WindowEvent::Focused(false) => pill::refresh(app),
                // The pill is a window too, and would keep the app running.
                WindowEvent::Destroyed => app.exit(0),
                _ => {}
            }
        })
        .invoke_handler(tauri::generate_handler![
            audio::list_audio_devices,
            storage::get_disk_usage,
            commands::start_recording,
            commands::preview_title,
            commands::stop_recording,
            commands::pause_recording,
            commands::resume_recording,
            commands::mute_source,
            commands::name_recording,
            commands::discard_recording,
            commands::stop_and_quit,
            commands::start_device_test,
            commands::stop_device_test,
            commands::get_recorder_state,
            commands::list_recordings,
            commands::rename_recording,
            commands::delete_recordings,
            commands::get_settings,
            commands::save_settings,
            startup::get_startup,
            startup::set_startup,
            shortcuts::get_shortcuts,
            shortcuts::turn_shortcuts_on,
            shortcuts::turn_shortcuts_off,
            shortcuts::change_shortcut,
            shortcuts::capture_shortcut,
            shortcuts::configure_shortcuts,
            commands::get_language,
            commands::get_clock,
            commands::get_region,
            commands::hide_window,
            pill::is_pill_supported,
            pill::set_pill_area,
            pill::is_pointer_on_pill,
            pill::dismiss_pill,
            pill::show_window,
            pill::record_from_pill,
            pill::dictate_from_pill,
            pill::stop_recording_from_pill,
            pill::finish_dictation_from_pill,
            pill::open_recording_from_pill,
            pill::open_dictation_from_pill,
            pill::show_failure,
            pill::minimize_window,
            commands::quit_app,
            commands::player_load,
            commands::player_play,
            commands::player_pause,
            commands::player_seek,
            commands::player_set_muted,
            commands::player_set_volume,
            commands::player_set_track_volume,
            commands::player_set_speed,
            commands::player_close,
            commands::get_waveforms,
            commands::open_recording_folder,
            commands::open_recordings_folder,
            commands::open_link,
            commands::check_for_updates,
            commands::export_recordings,
            commands::save_transcript,
            commands::save_summary,
            commands::has_provider_key,
            commands::check_provider,
            commands::check_model,
            commands::connect_provider,
            commands::disconnect_provider,
            commands::list_provider_models,
            commands::summarize_recording,
            commands::cancel_summary,
            commands::get_summary,
            commands::get_summary_state,
            commands::list_obsidian_vaults,
            commands::choose_obsidian_vault,
            commands::choose_obsidian_folder,
            commands::choose_obsidian_template,
            commands::send_to_obsidian,
            commands::send_pending_notes,
            commands::open_in_obsidian,
            commands::back_up_recordings,
            commands::import_backup,
            commands::transcribe_recording,
            commands::get_transcript,
            commands::get_transcription_state,
            commands::get_model_download,
            commands::is_model_installed,
            commands::retry_model_download,
            commands::start_dictation,
            commands::pause_dictation,
            commands::resume_dictation,
            commands::finish_dictation,
            commands::get_dictation_state,
            commands::copy_text,
            commands::read_copied_text,
            commands::list_dictated_texts,
            commands::save_dictated_text,
            commands::pin_dictated_text,
            commands::delete_dictated_text,
            commands::clear_dictated_texts,
        ])
        .build(tauri::generate_context!())
        .expect("error while running tauri application")
        .run(|app, event| match event {
            RunEvent::Exit => commands::close(app),
            // A click on the Dock. Even with another window in sight, because it may be the pill.
            #[cfg(target_os = "macos")]
            RunEvent::Reopen { .. } => tray::show_window(app),
            _ => {}
        });
}
