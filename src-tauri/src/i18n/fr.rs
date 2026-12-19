use super::{Catalog, Clock};

pub const CATALOG: Catalog = Catalog {
    recording_not_found: "Enregistrement introuvable.",
    recording_corrupted: "Le contenu de cet enregistrement est corrompu.",
    empty_title: "Le nom ne peut pas être vide.",
    recording_busy: "Attendez que l’enregistrement ait fini d’être sauvegardé.",
    deletion_pending: "Certains fichiers de l’enregistrement n’ont pas encore pu être supprimés. \
                       Griska réessaiera à sa prochaine ouverture.",
    recording_not_accessed: "Impossible d’accéder à l’enregistrement : {error}",
    recording_data_damaged: "Les données de cet enregistrement sont endommagées.",
    default_title: "Enregistrement du {date}, {time}",
    date: "{day} {month}",
    months: [
        "janv", "févr", "mars", "avr", "mai", "juin", "juil", "août", "sept", "oct", "nov", "déc",
    ],
    usual_clock: Clock::TwentyFourHour,

    settings_not_saved: "Impossible de sauvegarder les paramètres : {error}",
    startup_not_changed: "Impossible de modifier le lancement au démarrage : {error}",
    audio_not_read: "Impossible de lire l’audio : {error}",
    folder_not_opened: "Impossible d’ouvrir le dossier : {error}",
    link_not_opened: "Impossible d’ouvrir le navigateur : {error}",
    updates_not_checked: "Impossible de vérifier. Vérifiez votre connexion internet et réessayez.",
    stop_recording_to_listen: "Arrêtez l’enregistrement pour l’écouter.",
    finish_dictation_to_listen: "Terminez la dictée pour l’écouter.",
    audio_not_opened: "Impossible d’ouvrir l’audio : {error}",
    transcript_not_read: "Impossible de lire la transcription. Relancez la transcription.",
    model_not_downloaded: "Le modèle de transcription n’a pas encore été téléchargé.",
    text_not_copied: "Impossible de copier le texte.",

    track_not_recovered: "L’une des pistes n’a pas pu être récupérée.",
    audio_not_recovered: "L’audio de cet enregistrement n’a pas pu être récupéré.",
    no_space_to_convert: "Espace insuffisant pour la conversion. L’audio a été conservé en WAV.",
    conversion_failed: "La conversion en FLAC a échoué. L’audio a été conservé en WAV.",
    microphone_lost: "Le micro a été déconnecté. Sa piste continue en silence.",
    system_audio_lost: "La sortie audio a été déconnectée. La piste système continue en silence.",
    audio_dropped: "L’ordinateur n’a pas pu sauvegarder tout l’audio à temps. \
                    Certains passages sont silencieux.",
    microphone_not_recorded: "Impossible d’enregistrer le micro.",
    system_audio_not_recorded: "Impossible d’enregistrer l’audio système.",

    conversion_not_finished: "Impossible de terminer la conversion d’un enregistrement. \
                              L’audio a été conservé. Fermez puis rouvrez Griska pour réessayer.",
    playback_failed: "Impossible de lire l’enregistrement.",
    stopped_low_disk: "L’enregistrement s’est arrêté car le disque est presque plein.",
    stopped_max_duration: "L’enregistrement s’est arrêté après avoir atteint \
                           la limite de 12 heures.",
    stopped_devices_lost: "L’enregistrement s’est arrêté car les appareils ont été déconnectés.",
    stopped_write_failed: "L’enregistrement s’est arrêté car l’audio n’a pas pu être sauvegardé \
                           sur le disque.",
    stopped_internal_error: "L’enregistrement s’est arrêté à cause d’une erreur interne.",
    already_recording: "Un enregistrement est déjà en cours.",
    recording_not_started: "Impossible de démarrer l’enregistrement.",
    low_disk_to_start: "Il faut au moins 1 Go d’espace libre sur le disque pour enregistrer.",
    no_device_opened: "Impossible d’ouvrir un appareil audio.",
    devices_in_use: "Les appareils sont utilisés par un enregistrement ou une dictée.",

    model_no_space: "Espace disque insuffisant pour télécharger le modèle de transcription.",
    model_offline: "Impossible de télécharger le modèle de transcription. \
                    Vérifiez votre connexion internet et réessayez.",
    model_damaged: "Le modèle de transcription est endommagé. Réessayez.",
    transcription_cancelled: "La transcription a été annulée.",
    transcription_not_prepared: "Impossible de préparer la transcription : {error}",
    recording_not_transcribed: "Impossible de transcrire l’enregistrement : {error}",
    recording_audio_unreadable: "L’audio de cet enregistrement est illisible.",
    transcription_interrupted: "Une transcription a été interrompue plusieurs fois \
                                et ne redémarrera pas d’elle-même.",
    transcription_failed: "Impossible de transcrire l’enregistrement. Réessayez.",

    dictation_while_recording: "Terminez l’enregistrement en cours pour utiliser la dictée.",
    microphone_not_opened: "Impossible d’ouvrir le micro.",
    dictation_microphone_lost: "Le micro a été déconnecté. La dictée est terminée.",
    dictation_failed: "Impossible de transcrire la dictée. Réessayez.",
    too_many_pinned: "Vous avez déjà épinglé {max} dictées. \
                      Détachez-en une pour en épingler une autre.",
    history_not_saved: "Impossible de sauvegarder l’historique des dictées : {error}",
    history_not_read: "Impossible de lire l’historique des dictées : {error}",

    export_choose_folder: "Choisissez où sauvegarder les enregistrements",
    export_done: "Enregistrements exportés : {count} sur {total}. Dossier : {folder}.",
    copy_missing: "Non copiés : {titles}.",
    copy_failed: "Impossible de copier les fichiers : {error}.",
    export_inside_library:
        "Choisissez un dossier en dehors du dossier des enregistrements de Griska.",
    export_no_space: "Il n’y a pas assez d’espace sur ce disque pour exporter les enregistrements.",
    backup_choose_folder: "Choisissez où enregistrer la sauvegarde",
    import_choose_folder: "Choisissez le dossier de la sauvegarde",
    backup_done: "Sauvegarde terminée : {count} enregistrements sur {total}. Dossier : {folder}.",
    import_done: "Enregistrements importés : {count}. Déjà présents : {existing}.",
    import_not_found: "Ce dossier ne contient aucune sauvegarde de Griska. Les fichiers exportés en TXT ne peuvent pas être importés.",
    import_no_space: "Il n’y a pas assez d’espace sur cet ordinateur pour importer la sauvegarde.",
    speaker_microphone: "Vous",
    speaker_system: "Les autres",
    no_speech: "Aucune parole détectée",

    tray_new_recording: "Nouvel enregistrement",
    tray_stop_recording: "Arrêter l’enregistrement",
    tray_pause_recording: "Mettre l’enregistrement en pause",
    tray_resume_recording: "Reprendre l’enregistrement",
    tray_new_dictation: "Nouvelle dictée",
    tray_pause_dictation: "Mettre la dictée en pause",
    tray_resume_dictation: "Reprendre la dictée",
    tray_finish_dictation: "Terminer la dictée",
    tray_open: "Ouvrir Griska",
    tray_quit: "Quitter",
};
