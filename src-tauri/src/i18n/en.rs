use super::{Catalog, Clock};

pub const CATALOG: Catalog = Catalog {
    recording_not_found: "Recording not found.",
    recording_corrupted: "The contents of this recording are corrupted.",
    empty_title: "The name can't be empty.",
    recording_busy: "Wait for the recording to finish saving.",
    deletion_pending: "Some files of the recording couldn't be deleted yet. \
                       Griska will try again the next time it opens.",
    recording_not_accessed: "Couldn't access the recording: {error}",
    recording_data_damaged: "The data of this recording is damaged.",
    default_title: "Recording {date}, {time}",
    date: "{month} {day}",
    months: [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ],
    usual_clock: Clock::TwelveHour,

    settings_not_saved: "Couldn't save the settings: {error}",
    startup_not_changed: "Couldn't change whether Griska opens at startup: {error}",
    audio_not_read: "Couldn't read the audio: {error}",
    folder_not_opened: "Couldn't open the folder: {error}",
    stop_recording_to_listen: "Stop the recording to listen.",
    finish_dictation_to_listen: "Finish the dictation to listen.",
    audio_not_opened: "Couldn't open the audio: {error}",
    transcript_not_read: "Couldn't read the transcript. Transcribe it again.",
    model_not_downloaded: "The transcription model hasn't been downloaded yet.",
    text_not_copied: "Couldn't copy the text.",

    track_not_recovered: "One of the tracks couldn't be recovered.",
    audio_not_recovered: "The audio of this recording couldn't be recovered.",
    no_space_to_convert: "Not enough space to convert. The audio was kept as WAV.",
    conversion_failed: "The conversion to FLAC failed. The audio was kept as WAV.",
    microphone_lost: "The microphone was disconnected. Its track continues in silence.",
    system_audio_lost: "The audio output was disconnected. The system track continues in silence.",
    audio_dropped: "The computer couldn't save all the audio in time. \
                    Some parts are silent.",
    microphone_not_recorded: "Couldn't record the microphone.",
    system_audio_not_recorded: "Couldn't record the system audio.",

    conversion_not_finished: "Couldn't finish converting a recording. The audio was kept. \
                              Close and reopen Griska to try again.",
    playback_failed: "Couldn't play the recording.",
    stopped_low_disk: "The recording stopped because the disk is almost full.",
    stopped_max_duration: "The recording stopped after reaching the 12-hour limit.",
    stopped_devices_lost: "The recording stopped because the devices were disconnected.",
    stopped_write_failed: "The recording stopped because the audio couldn't be saved to disk.",
    stopped_internal_error: "The recording stopped because of an internal error.",
    already_recording: "A recording is already in progress.",
    recording_not_started: "Couldn't start the recording.",
    low_disk_to_start: "You need at least 1 GB of free disk space to record.",
    no_device_opened: "Couldn't open any audio device.",
    devices_in_use: "The devices are in use by a recording or a dictation.",

    model_no_space: "Not enough disk space to download the transcription model.",
    model_offline: "Couldn't download the transcription model. \
                    Check your internet connection and try again.",
    model_damaged: "The transcription model is damaged. Try again.",
    transcription_cancelled: "The transcription was canceled.",
    transcription_not_prepared: "Couldn't prepare the transcription: {error}",
    recording_not_transcribed: "Couldn't transcribe the recording: {error}",
    recording_audio_unreadable: "The audio of this recording can't be read.",
    transcription_interrupted: "A transcription was interrupted several times \
                                and won't restart on its own.",
    transcription_failed: "Couldn't transcribe the recording. Try again.",

    dictation_while_recording: "Finish the current recording to use dictation.",
    microphone_not_opened: "Couldn't open the microphone.",
    dictation_microphone_lost: "The microphone was disconnected. The dictation has ended.",
    dictation_failed: "Couldn't transcribe the dictation. Try again.",
    too_many_pinned: "You've already pinned {max} dictations. Unpin one to pin another.",
    history_not_saved: "Couldn't save the dictation history: {error}",
    history_not_read: "Couldn't read the dictation history: {error}",

    tray_new_recording: "New recording",
    tray_stop_recording: "Stop recording",
    tray_new_dictation: "New dictation",
    tray_finish_dictation: "Finish dictation",
    tray_open: "Open Griska",
    tray_quit: "Quit",
};
