use super::{Catalog, Clock};

pub const CATALOG: Catalog = Catalog {
    recording_not_found: "Registrazione non trovata.",
    recording_corrupted: "Il contenuto di questa registrazione è danneggiato.",
    empty_title: "Il nome non può essere vuoto.",
    recording_busy: "Attendi che la registrazione finisca di essere salvata.",
    deletion_pending: "Alcuni file della registrazione non sono ancora stati eliminati. \
                       Griska riproverà alla prossima apertura.",
    recording_not_accessed: "Impossibile accedere alla registrazione: {error}",
    recording_data_damaged: "I dati di questa registrazione sono danneggiati.",
    default_title: "Registrazione {date}, {time}",
    date: "{day} {month}",
    months: [
        "gen", "feb", "mar", "apr", "mag", "giu", "lug", "ago", "set", "ott", "nov", "dic",
    ],
    usual_clock: Clock::TwentyFourHour,

    settings_not_saved: "Impossibile salvare le impostazioni: {error}",
    startup_not_changed: "Impossibile modificare l'avvio all'accesso: {error}",
    audio_not_read: "Impossibile leggere l’audio: {error}",
    folder_not_opened: "Impossibile aprire la cartella: {error}",
    link_not_opened: "Impossibile aprire il browser: {error}",
    updates_not_checked: "Impossibile verificare. Controlla la connessione a internet e riprova.",
    stop_recording_to_listen: "Interrompi la registrazione per ascoltarla.",
    finish_dictation_to_listen: "Termina la dettatura per ascoltarla.",
    audio_not_opened: "Impossibile aprire l’audio: {error}",
    transcript_not_read: "Impossibile leggere la trascrizione. Trascrivila di nuovo.",
    model_not_downloaded: "Il modello di trascrizione non è ancora stato scaricato.",
    text_not_copied: "Impossibile copiare il testo.",

    track_not_recovered: "Non è stato possibile recuperare una delle tracce.",
    audio_not_recovered: "Non è stato possibile recuperare l’audio di questa registrazione.",
    no_space_to_convert: "Spazio insufficiente per la conversione. \
                          L’audio è stato mantenuto in WAV.",
    conversion_failed: "La conversione in FLAC non è riuscita. L’audio è stato mantenuto in WAV.",
    microphone_lost: "Il microfono è stato scollegato. La sua traccia continua in silenzio.",
    system_audio_lost: "L’uscita audio è stata scollegata. \
                        La traccia di sistema continua in silenzio.",
    audio_dropped: "Il computer non è riuscito a salvare tutto l’audio in tempo. \
                    Alcune parti sono silenziose.",
    microphone_not_recorded: "Impossibile registrare il microfono.",
    system_audio_not_recorded: "Impossibile registrare l’audio di sistema.",

    conversion_not_finished: "Impossibile completare la conversione di una registrazione. \
                              L’audio è stato conservato. Chiudi e riapri Griska per riprovare.",
    playback_failed: "Impossibile riprodurre la registrazione.",
    stopped_low_disk: "La registrazione si è interrotta perché il disco è quasi pieno.",
    stopped_max_duration: "La registrazione si è interrotta dopo aver raggiunto \
                           il limite di 12 ore.",
    stopped_devices_lost: "La registrazione si è interrotta perché i dispositivi \
                           sono stati scollegati.",
    stopped_write_failed: "La registrazione si è interrotta perché non è stato possibile \
                           salvare l’audio sul disco.",
    stopped_internal_error: "La registrazione si è interrotta a causa di un errore interno.",
    already_recording: "È già in corso una registrazione.",
    recording_not_started: "Impossibile avviare la registrazione.",
    low_disk_to_start: "Per registrare serve almeno 1 GB di spazio libero su disco.",
    no_device_opened: "Impossibile aprire un dispositivo audio.",
    devices_in_use: "I dispositivi sono in uso da una registrazione o una dettatura.",

    model_no_space: "Spazio su disco insufficiente per scaricare il modello di trascrizione.",
    model_offline: "Impossibile scaricare il modello di trascrizione. \
                    Controlla la connessione a internet e riprova.",
    model_damaged: "Il modello di trascrizione è danneggiato. Riprova.",
    transcription_cancelled: "La trascrizione è stata annullata.",
    transcription_not_prepared: "Impossibile preparare la trascrizione: {error}",
    recording_not_transcribed: "Impossibile trascrivere la registrazione: {error}",
    recording_audio_unreadable: "L’audio di questa registrazione non è leggibile.",
    transcription_interrupted: "Una trascrizione è stata interrotta più volte \
                                e non ripartirà da sola.",
    transcription_failed: "Impossibile trascrivere la registrazione. Riprova.",

    dictation_while_recording: "Termina la registrazione in corso per usare la dettatura.",
    microphone_not_opened: "Impossibile aprire il microfono.",
    dictation_microphone_lost: "Il microfono è stato scollegato. La dettatura è terminata.",
    dictation_failed: "Impossibile trascrivere la dettatura. Riprova.",
    too_many_pinned: "Hai già fissato {max} dettature. Sbloccane una per fissarne un’altra.",
    history_not_saved: "Impossibile salvare la cronologia delle dettature: {error}",
    history_not_read: "Impossibile leggere la cronologia delle dettature: {error}",

    export_choose_folder: "Scegli dove salvare le registrazioni",
    export_done: "Registrazioni esportate: {count} di {total}. Cartella: {folder}.",
    copy_missing: "Non copiate: {titles}.",
    copy_failed: "Impossibile copiare i file: {error}.",
    export_inside_library: "Scegli una cartella esterna a quella delle registrazioni di Griska.",
    export_no_space: "Non c’è spazio sufficiente su questo disco per esportare le registrazioni.",
    backup_choose_folder: "Scegli dove salvare il backup",
    import_choose_folder: "Scegli la cartella del backup",
    backup_done: "Backup completato: {count} di {total} registrazioni. Cartella: {folder}.",
    import_done: "Registrazioni importate: {count}. Già presenti: {existing}.",
    import_not_found: "In questa cartella non c’è alcun backup di Griska. I file esportati in TXT non si possono importare.",
    import_no_space: "Non c’è spazio sufficiente su questo computer per importare il backup.",
    speaker_microphone: "Tu",
    speaker_system: "Altri",
    no_speech: "Nessun parlato rilevato",

    recording_while_dictating: "Termina la dettatura in corso per registrare.",
    shortcuts_not_available: "Le scorciatoie globali non sono disponibili su questo sistema.",
    shortcut_in_use: "{shortcut} è già in uso da un altro programma.",
    shortcut_taken: "{shortcut} è già in uso da {program}: {action}.",
    shortcut_repeated: "Questa combinazione è già l’altra scorciatoia di Griska.",
    shortcut_not_allowed: "Usa Ctrl, Alt o Meta con una lettera, oppure un tasto funzione.",
    shortcut_refused: "Il sistema non ha accettato la scorciatoia. Prova un’altra combinazione.",
    shortcut_not_changed: "Impossibile cambiare la scorciatoia: {error}",
    shortcut_record: "Avvia o ferma la registrazione",
    shortcut_dictate: "Avvia o termina la dettatura",

    tray_new_recording: "Nuova registrazione",
    tray_stop_recording: "Interrompi registrazione",
    tray_pause_recording: "Metti in pausa la registrazione",
    tray_resume_recording: "Riprendi registrazione",
    tray_new_dictation: "Nuova dettatura",
    tray_pause_dictation: "Metti in pausa la dettatura",
    tray_resume_dictation: "Riprendi dettatura",
    tray_finish_dictation: "Termina dettatura",
    tray_open: "Apri Griska",
    tray_quit: "Esci",
};
