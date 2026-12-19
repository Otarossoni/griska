use super::{Catalog, Clock};

pub const CATALOG: Catalog = Catalog {
    recording_not_found: "Запись не найдена.",
    recording_corrupted: "Содержимое этой записи повреждено.",
    empty_title: "Название не может быть пустым.",
    recording_busy: "Дождитесь окончания сохранения записи.",
    deletion_pending: "Некоторые файлы записи пока не удалось удалить. \
                       Griska попробует снова при следующем запуске.",
    recording_not_accessed: "Не удалось получить доступ к записи: {error}",
    recording_data_damaged: "Данные этой записи повреждены.",
    default_title: "Запись {date}, {time}",
    date: "{day} {month}",
    // In the genitive, as after a day: "9 мая".
    months: [
        "янв", "фев", "мар", "апр", "мая", "июн", "июл", "авг", "сен", "окт", "ноя", "дек",
    ],
    usual_clock: Clock::TwentyFourHour,

    settings_not_saved: "Не удалось сохранить настройки: {error}",
    startup_not_changed: "Не удалось изменить запуск при входе: {error}",
    audio_not_read: "Не удалось прочитать аудио: {error}",
    folder_not_opened: "Не удалось открыть папку: {error}",
    stop_recording_to_listen: "Остановите запись, чтобы прослушать её.",
    finish_dictation_to_listen: "Завершите диктовку, чтобы прослушать её.",
    audio_not_opened: "Не удалось открыть аудио: {error}",
    transcript_not_read: "Не удалось прочитать расшифровку. Расшифруйте запись заново.",
    model_not_downloaded: "Модель расшифровки ещё не загружена.",
    text_not_copied: "Не удалось скопировать текст.",

    track_not_recovered: "Одну из дорожек не удалось восстановить.",
    audio_not_recovered: "Аудио этой записи не удалось восстановить.",
    no_space_to_convert: "Недостаточно места для конвертации. Аудио сохранено в WAV.",
    conversion_failed: "Не удалось конвертировать в FLAC. Аудио сохранено в WAV.",
    microphone_lost: "Микрофон отключён. Его дорожка продолжается в тишине.",
    system_audio_lost: "Аудиовыход отключён. Системная дорожка продолжается в тишине.",
    audio_dropped: "Компьютер не успел сохранить всё аудио. Некоторые фрагменты беззвучны.",
    microphone_not_recorded: "Не удалось записать микрофон.",
    system_audio_not_recorded: "Не удалось записать системный звук.",

    conversion_not_finished: "Не удалось завершить конвертацию записи. Аудио сохранено. \
                              Закройте и снова откройте Griska, чтобы повторить попытку.",
    playback_failed: "Не удалось воспроизвести запись.",
    stopped_low_disk: "Запись остановлена: диск почти заполнен.",
    stopped_max_duration: "Запись остановлена: достигнут предел в 12 часов.",
    stopped_devices_lost: "Запись остановлена: устройства отключены.",
    stopped_write_failed: "Запись остановлена: не удалось сохранить аудио на диск.",
    stopped_internal_error: "Запись остановлена из-за внутренней ошибки.",
    already_recording: "Запись уже идёт.",
    recording_not_started: "Не удалось начать запись.",
    low_disk_to_start: "Для записи нужно не менее 1 ГБ свободного места на диске.",
    no_device_opened: "Не удалось открыть ни одно аудиоустройство.",
    devices_in_use: "Устройства заняты записью или диктовкой.",

    model_no_space: "Недостаточно места на диске для загрузки модели расшифровки.",
    model_offline: "Не удалось загрузить модель расшифровки. \
                    Проверьте подключение к интернету и попробуйте снова.",
    model_damaged: "Модель расшифровки повреждена. Попробуйте снова.",
    transcription_cancelled: "Расшифровка отменена.",
    transcription_not_prepared: "Не удалось подготовить расшифровку: {error}",
    recording_not_transcribed: "Не удалось расшифровать запись: {error}",
    recording_audio_unreadable: "Аудио этой записи невозможно прочитать.",
    transcription_interrupted: "Расшифровка прерывалась несколько раз \
                                и не будет перезапущена автоматически.",
    transcription_failed: "Не удалось расшифровать запись. Попробуйте снова.",

    dictation_while_recording: "Завершите текущую запись, чтобы использовать диктовку.",
    microphone_not_opened: "Не удалось открыть микрофон.",
    dictation_microphone_lost: "Микрофон отключён. Диктовка завершена.",
    dictation_failed: "Не удалось расшифровать диктовку. Попробуйте снова.",
    // The form of the noun after {max} changes with the number, so the number stands alone.
    too_many_pinned: "Закреплено максимальное число диктовок: {max}. \
                      Открепите одну, чтобы закрепить другую.",
    history_not_saved: "Не удалось сохранить историю диктовок: {error}",
    history_not_read: "Не удалось прочитать историю диктовок: {error}",

    export_choose_folder: "Выберите, куда сохранить записи",
    export_done: "Экспортировано записей: {count} из {total}. Папка: {folder}.",
    copy_missing: "Не скопированы: {titles}.",
    copy_failed: "Не удалось скопировать файлы: {error}.",
    export_inside_library: "Выберите папку вне папки записей Griska.",
    export_no_space: "На этом диске недостаточно места для экспорта записей.",
    backup_choose_folder: "Выберите, куда сохранить резервную копию",
    import_choose_folder: "Выберите папку резервной копии",
    backup_done: "Резервная копия создана. Записей: {count} из {total}. Папка: {folder}.",
    import_done: "Импортировано записей: {count}. Уже были здесь: {existing}.",
    import_not_found: "В этой папке нет резервной копии Griska. Файлы, экспортированные в TXT, импортировать нельзя.",
    import_no_space: "На этом компьютере недостаточно места для импорта резервной копии.",
    speaker_microphone: "Вы",
    speaker_system: "Собеседники",
    no_speech: "Речь не обнаружена",

    tray_new_recording: "Новая запись",
    tray_stop_recording: "Остановить запись",
    tray_new_dictation: "Новая диктовка",
    tray_finish_dictation: "Завершить диктовку",
    tray_open: "Открыть Griska",
    tray_quit: "Выйти",
};
