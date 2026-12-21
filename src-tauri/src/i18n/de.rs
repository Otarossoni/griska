use super::{Catalog, Clock};

pub const CATALOG: Catalog = Catalog {
    recording_not_found: "Aufnahme nicht gefunden.",
    recording_corrupted: "Der Inhalt dieser Aufnahme ist beschädigt.",
    empty_title: "Der Name darf nicht leer sein.",
    recording_busy: "Warten Sie, bis die Aufnahme gespeichert ist.",
    deletion_pending: "Einige Dateien der Aufnahme konnten noch nicht gelöscht werden. \
                       Griska versucht es beim nächsten Start erneut.",
    recording_not_accessed: "Kein Zugriff auf die Aufnahme: {error}",
    recording_data_damaged: "Die Daten dieser Aufnahme sind beschädigt.",
    default_title: "Aufnahme {date}, {time}",
    date: "{day}. {month}",
    months: [
        "Jan", "Feb", "Mär", "Apr", "Mai", "Jun", "Jul", "Aug", "Sep", "Okt", "Nov", "Dez",
    ],
    usual_clock: Clock::TwentyFourHour,

    settings_not_saved: "Die Einstellungen konnten nicht gespeichert werden: {error}",
    startup_not_changed: "Der Start beim Anmelden konnte nicht geändert werden: {error}",
    audio_not_read: "Das Audio konnte nicht gelesen werden: {error}",
    folder_not_opened: "Der Ordner konnte nicht geöffnet werden: {error}",
    link_not_opened: "Der Browser konnte nicht geöffnet werden: {error}",
    updates_not_checked: "Die Suche nach Updates ist fehlgeschlagen. Prüfen Sie die Internetverbindung und versuchen Sie es erneut.",
    stop_recording_to_listen: "Beenden Sie die Aufnahme, um sie anzuhören.",
    finish_dictation_to_listen: "Beenden Sie das Diktat, um es anzuhören.",
    audio_not_opened: "Das Audio konnte nicht geöffnet werden: {error}",
    transcript_not_read: "Das Transkript konnte nicht gelesen werden. Transkribieren Sie erneut.",
    model_not_downloaded: "Das Transkriptionsmodell wurde noch nicht heruntergeladen.",
    text_not_copied: "Der Text konnte nicht kopiert werden.",

    track_not_recovered: "Eine der Spuren konnte nicht wiederhergestellt werden.",
    audio_not_recovered: "Das Audio dieser Aufnahme konnte nicht wiederhergestellt werden.",
    no_space_to_convert: "Nicht genug Speicherplatz für die Umwandlung. \
                          Das Audio wurde als WAV behalten.",
    conversion_failed: "Die Umwandlung in FLAC ist fehlgeschlagen. \
                        Das Audio wurde als WAV behalten.",
    microphone_lost: "Das Mikrofon wurde getrennt. Seine Spur bleibt stumm, bis es zurück ist.",
    system_audio_lost: "Die Audioausgabe wurde getrennt. \
                        Die Systemspur bleibt stumm, bis sie zurück ist.",
    audio_dropped: "Der Computer konnte nicht das gesamte Audio rechtzeitig speichern. \
                    Einige Stellen sind stumm.",
    microphone_not_recorded: "Das Mikrofon konnte nicht aufgenommen werden.",
    system_audio_not_recorded: "Das Systemaudio konnte nicht aufgenommen werden.",
    microphone_silent: "Das Mikrofon hat keinen Ton aufgenommen. \
        Prüfen Sie, ob es stummgeschaltet ist und ob Griska es verwenden darf.",
    system_audio_silent: "Es wurde kein Systemaudio aufgenommen. \
        Falls etwas abgespielt wurde, prüfen Sie, ob Griska es aufnehmen darf.",

    conversion_not_finished: "Die Umwandlung einer Aufnahme konnte nicht abgeschlossen werden. \
                              Das Audio wurde behalten. Schließen und öffnen Sie Griska erneut, \
                              um es noch einmal zu versuchen.",
    playback_failed: "Die Aufnahme konnte nicht abgespielt werden.",
    devices_lost: "Die Geräte wurden getrennt. \
                   Die Aufnahme endet in 1 Minute, wenn keines zurückkehrt.",
    microphone_returned: "Das Mikrofon ist zurück und wird wieder aufgenommen.",
    system_audio_returned: "Die Audioausgabe ist zurück und wird wieder aufgenommen.",
    stopped_low_disk: "Die Aufnahme wurde beendet, weil der Datenträger fast voll ist.",
    stopped_max_duration: "Die Aufnahme wurde nach Erreichen des Limits von 12 Stunden beendet.",
    stopped_devices_lost: "Die Aufnahme wurde beendet, weil die Geräte getrennt wurden.",
    stopped_write_failed: "Die Aufnahme wurde beendet, weil das Audio nicht auf dem Datenträger \
                           gespeichert werden konnte.",
    stopped_internal_error: "Die Aufnahme wurde wegen eines internen Fehlers beendet.",
    notification_started: "Aufnahme gestartet",
    notification_saved: "Aufnahme gespeichert",
    notification_interrupted: "Aufnahme unterbrochen",
    notification_open: "Öffnen",
    already_recording: "Es läuft bereits eine Aufnahme.",
    recording_not_started: "Die Aufnahme konnte nicht gestartet werden.",
    low_disk_to_start: "Zum Aufnehmen brauchen Sie mindestens 1 GB freien Speicherplatz.",
    no_device_opened: "Es konnte kein Audiogerät geöffnet werden.",
    devices_in_use: "Die Geräte werden gerade von einer Aufnahme oder einem Diktat verwendet.",

    model_no_space: "Nicht genug Speicherplatz, um das Transkriptionsmodell herunterzuladen.",
    model_offline: "Das Transkriptionsmodell konnte nicht heruntergeladen werden. \
                    Prüfen Sie Ihre Internetverbindung und versuchen Sie es erneut.",
    model_damaged: "Das Transkriptionsmodell ist beschädigt. Versuchen Sie es erneut.",
    transcription_cancelled: "Die Transkription wurde abgebrochen.",
    transcription_not_prepared: "Die Transkription konnte nicht vorbereitet werden: {error}",
    recording_not_transcribed: "Die Aufnahme konnte nicht transkribiert werden: {error}",
    recording_audio_unreadable: "Das Audio dieser Aufnahme kann nicht gelesen werden.",
    transcription_interrupted: "Eine Transkription wurde mehrmals unterbrochen \
                                und startet nicht von selbst neu.",
    transcription_failed: "Die Aufnahme konnte nicht transkribiert werden. \
                           Versuchen Sie es erneut.",

    dictation_while_recording: "Beenden Sie die laufende Aufnahme, um das Diktat zu nutzen.",
    microphone_not_opened: "Das Mikrofon konnte nicht geöffnet werden.",
    dictation_microphone_lost: "Das Mikrofon wurde getrennt. Das Diktat wurde beendet.",
    dictation_failed: "Das Diktat konnte nicht transkribiert werden. Versuchen Sie es erneut.",
    too_many_pinned: "Sie haben bereits {max} Diktate angeheftet. \
                      Lösen Sie eines, um ein anderes anzuheften.",
    history_not_saved: "Der Diktatverlauf konnte nicht gespeichert werden: {error}",
    history_not_read: "Der Diktatverlauf konnte nicht gelesen werden: {error}",

    export_choose_folder: "Speicherort für die Aufnahmen wählen",
    export_done: "Exportierte Aufnahmen: {count} von {total}. Ordner: {folder}.",
    copy_missing: "Nicht kopiert: {titles}.",
    copy_failed: "Die Dateien konnten nicht kopiert werden: {error}.",
    export_inside_library: "Wählen Sie einen Ordner außerhalb des Aufnahmeordners von Griska.",
    export_no_space:
        "Auf diesem Datenträger ist nicht genug Platz, um die Aufnahmen zu exportieren.",
    backup_choose_folder: "Speicherort für das Backup wählen",
    import_choose_folder: "Backup-Ordner wählen",
    backup_done: "Backup abgeschlossen: {count} von {total} Aufnahmen. Ordner: {folder}.",
    import_done: "Importierte Aufnahmen: {count}. Bereits vorhanden: {existing}.",
    import_not_found: "In diesem Ordner ist kein Griska-Backup. Als TXT exportierte Dateien können nicht importiert werden.",
    import_no_space: "Auf diesem Computer ist nicht genug Platz, um das Backup zu importieren.",
    speaker_microphone: "Sie",
    speaker_system: "Andere",
    no_speech: "Keine Sprache erkannt",
    markdown_date: "Datum",
    markdown_duration: "Dauer",
    markdown_transcript: "Transkript",
    transcript_choose_file: "Wählen Sie, wo das Transkript gespeichert werden soll",
    transcript_filter_text: "Text",
    transcript_saved: "Transkript gespeichert: {file}.",
    transcript_not_saved: "Das Transkript konnte nicht gespeichert werden: {error}.",

    recording_while_dictating: "Beenden Sie das aktuelle Diktat, um aufzunehmen.",
    shortcuts_not_available: "Globale Tastenkürzel sind auf diesem System nicht verfügbar.",
    shortcut_in_use: "{shortcut} wird bereits von einem anderen Programm verwendet.",
    shortcut_taken: "{shortcut} wird bereits von {program} verwendet: {action}.",
    shortcut_repeated: "Diese Kombination gehört bereits zu einem anderen Tastenkürzel von Griska.",
    shortcut_not_allowed: "Verwenden Sie Strg, Alt oder Meta mit einem Buchstaben oder eine Funktionstaste.",
    shortcut_refused: "Das System hat das Tastenkürzel nicht angenommen. Versuchen Sie eine andere Kombination.",
    shortcut_not_changed: "Das Tastenkürzel konnte nicht geändert werden: {error}",
    shortcut_record: "Aufnahme starten oder beenden",
    shortcut_pause: "Pausieren oder fortsetzen",
    shortcut_dictate: "Diktat starten oder beenden",

    tray_new_recording: "Neue Aufnahme",
    tray_stop_recording: "Aufnahme beenden",
    tray_pause_recording: "Aufnahme pausieren",
    tray_resume_recording: "Aufnahme fortsetzen",
    tray_mute_microphone: "Mikrofon ausschalten",
    tray_unmute_microphone: "Mikrofon einschalten",
    tray_mute_system: "Systemaudio ausschalten",
    tray_unmute_system: "Systemaudio einschalten",
    tray_new_dictation: "Neues Diktat",
    tray_pause_dictation: "Diktat pausieren",
    tray_resume_dictation: "Diktat fortsetzen",
    tray_finish_dictation: "Diktat beenden",
    tray_open: "Griska öffnen",
    tray_settings: "Einstellungen",
    tray_quit: "Beenden",
};
