use super::{Catalog, Clock};

pub const CATALOG: Catalog = Catalog {
    recording_not_found: "No se encontró la grabación.",
    recording_corrupted: "El contenido de esta grabación está dañado.",
    empty_title: "El nombre no puede estar vacío.",
    recording_busy: "Espera a que la grabación termine de guardarse.",
    deletion_pending: "Algunos archivos de la grabación aún no se pudieron eliminar. \
                       Griska lo intentará de nuevo la próxima vez que se abra.",
    recording_not_accessed: "No se pudo acceder a la grabación: {error}",
    recording_data_damaged: "Los datos de esta grabación están dañados.",
    default_title: "Grabación {date}, {time}",
    date: "{day} {month}",
    months: [
        "ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sept", "oct", "nov", "dic",
    ],
    usual_clock: Clock::TwentyFourHour,

    settings_not_saved: "No se pudo guardar la configuración: {error}",
    startup_not_changed: "No se pudo cambiar el inicio con el sistema: {error}",
    audio_not_read: "No se pudo leer el audio: {error}",
    folder_not_opened: "No se pudo abrir la carpeta: {error}",
    link_not_opened: "No se pudo abrir el navegador: {error}",
    updates_not_checked: "No se pudo comprobar. Revisa la conexión a internet e inténtalo de nuevo.",
    stop_recording_to_listen: "Detén la grabación para escucharla.",
    finish_dictation_to_listen: "Termina el dictado para escucharlo.",
    audio_not_opened: "No se pudo abrir el audio: {error}",
    transcript_not_read: "No se pudo leer la transcripción. Vuelve a transcribirla.",
    model_not_downloaded: "El modelo de transcripción aún no se ha descargado.",
    text_not_copied: "No se pudo copiar el texto.",

    track_not_recovered: "No se pudo recuperar una de las pistas.",
    audio_not_recovered: "No se pudo recuperar el audio de esta grabación.",
    no_space_to_convert: "No hay espacio suficiente para convertir. El audio se mantuvo en WAV.",
    conversion_failed: "La conversión a FLAC falló. El audio se mantuvo en WAV.",
    microphone_lost: "El micrófono se desconectó. Su pista continúa en silencio.",
    system_audio_lost: "La salida de audio se desconectó. \
                        La pista del sistema continúa en silencio.",
    audio_dropped: "El equipo no pudo guardar todo el audio a tiempo. \
                    Algunas partes están en silencio.",
    microphone_not_recorded: "No se pudo grabar el micrófono.",
    system_audio_not_recorded: "No se pudo grabar el audio del sistema.",

    conversion_not_finished: "No se pudo terminar de convertir una grabación. \
                              El audio se conservó. Cierra y vuelve a abrir Griska \
                              para intentarlo de nuevo.",
    playback_failed: "No se pudo reproducir la grabación.",
    stopped_low_disk: "La grabación se detuvo porque el disco está casi lleno.",
    stopped_max_duration: "La grabación se detuvo al alcanzar el límite de 12 horas.",
    stopped_devices_lost: "La grabación se detuvo porque los dispositivos se desconectaron.",
    stopped_write_failed: "La grabación se detuvo porque el audio no se pudo guardar en el disco.",
    stopped_internal_error: "La grabación se detuvo por un error interno.",
    already_recording: "Ya hay una grabación en curso.",
    recording_not_started: "No se pudo iniciar la grabación.",
    low_disk_to_start: "Necesitas al menos 1 GB libre en el disco para grabar.",
    no_device_opened: "No se pudo abrir ningún dispositivo de audio.",
    devices_in_use: "Los dispositivos están en uso por una grabación o un dictado.",

    model_no_space: "No hay espacio suficiente en el disco \
                     para descargar el modelo de transcripción.",
    model_offline: "No se pudo descargar el modelo de transcripción. \
                    Revisa tu conexión a internet e inténtalo de nuevo.",
    model_damaged: "El modelo de transcripción está dañado. Inténtalo de nuevo.",
    transcription_cancelled: "La transcripción se canceló.",
    transcription_not_prepared: "No se pudo preparar la transcripción: {error}",
    recording_not_transcribed: "No se pudo transcribir la grabación: {error}",
    recording_audio_unreadable: "El audio de esta grabación no se puede leer.",
    transcription_interrupted: "Una transcripción se interrumpió varias veces \
                                y no volverá a empezar sola.",
    transcription_failed: "No se pudo transcribir la grabación. Inténtalo de nuevo.",

    dictation_while_recording: "Termina la grabación actual para usar el dictado.",
    microphone_not_opened: "No se pudo abrir el micrófono.",
    dictation_microphone_lost: "El micrófono se desconectó. El dictado terminó.",
    dictation_failed: "No se pudo transcribir el dictado. Inténtalo de nuevo.",
    too_many_pinned: "Ya fijaste {max} dictados. Desfija uno para fijar otro.",
    history_not_saved: "No se pudo guardar el historial de dictados: {error}",
    history_not_read: "No se pudo leer el historial de dictados: {error}",

    export_choose_folder: "Elige dónde guardar las grabaciones",
    export_done: "Grabaciones exportadas: {count} de {total}. Carpeta: {folder}.",
    copy_missing: "No copiadas: {titles}.",
    copy_failed: "No se pudieron copiar los archivos: {error}.",
    export_inside_library: "Elige una carpeta fuera de la carpeta de grabaciones de Griska.",
    export_no_space: "No hay espacio suficiente en ese disco para exportar las grabaciones.",
    backup_choose_folder: "Elige dónde guardar la copia de seguridad",
    import_choose_folder: "Elige la carpeta de la copia de seguridad",
    backup_done: "Copia de seguridad terminada: {count} de {total} grabaciones. Carpeta: {folder}.",
    import_done: "Grabaciones importadas: {count}. Ya estaban aquí: {existing}.",
    import_not_found: "No hay ninguna copia de seguridad de Griska en esa carpeta. Los archivos exportados en TXT no se pueden importar.",
    import_no_space: "No hay espacio suficiente en este equipo para importar la copia de seguridad.",
    speaker_microphone: "Tú",
    speaker_system: "Otros",
    no_speech: "No se detectó voz",

    tray_new_recording: "Nueva grabación",
    tray_stop_recording: "Detener grabación",
    tray_pause_recording: "Pausar grabación",
    tray_resume_recording: "Reanudar grabación",
    tray_new_dictation: "Nuevo dictado",
    tray_finish_dictation: "Terminar dictado",
    tray_open: "Abrir Griska",
    tray_quit: "Salir",
};
