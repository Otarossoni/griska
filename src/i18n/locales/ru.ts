import type { Messages } from "./pt-BR";

/** One of three forms, as Russian needs: 1 запись, 2 записи, 5 записей. 11 to 14 take the last. */
function plural(count: number, one: string, few: string, many: string): string {
  const last = count % 10;
  const lastTwo = count % 100;
  if (last === 1 && lastTwo !== 11) return one;
  if (last >= 2 && last <= 4 && (lastTwo < 12 || lastTwo > 14)) return few;
  return many;
}

/** Texts in Russian. */
export const ru: Messages = {
  formats: {
    dateOrder: "dmy",
    dateSeparator: ".",
    datePlaceholder: "дд.мм.гггг",
    day: (day, month, year) =>
      year === undefined ? `${day} ${month}` : `${day} ${month} ${year}`,
    today: (time) => `Сегодня, ${time}`,
    yesterday: (time) => `Вчера, ${time}`,
    shortensSameMonth: true,
    range: (from, to) => `${from} – ${to}`,
    since: (from) => `С ${from}`,
    upTo: (to) => `До ${to}`,
    orMore: (from) => `${from} и более`,
    words: (count) => `${count} ${plural(count, "слово", "слова", "слов")}`,
    units: {
      bytes: ["Б", "КБ", "МБ", "ГБ", "ТБ", "ПБ"],
      hour: "ч",
      minute: "мин",
      second: "с",
    },
  },

  screens: {
    home: "Главная",
    recordings: "Записи",
    dictation: "Диктовка",
    settings: "Настройки",
  },

  common: {
    cancel: "Отмена",
    close: "Закрыть",
    delete: "Удалить",
    clear: "Очистить",
    copy: "Копировать",
    saving: "Сохранение…",
    searching: "Поиск…",
    disconnected: "Отключено",
    available: "Доступно",
    unavailable: "Недоступно",
    off: "Выключено",
    offInSettings: "Выключено в настройках",
    comingSoon: "Скоро",
    waitForConversion: "Дождитесь окончания конвертации",
    stopRecordingToListen: "Остановите запись, чтобы прослушать её.",
  },

  audioSources: {
    microphone: { direction: "Вход", name: "Микрофон" },
    system: { direction: "Выход", name: "Системный звук" },
  },

  window: {
    collapseSidebar: "Свернуть боковую панель",
    expandSidebar: "Развернуть боковую панель",
    minimize: "Свернуть",
    maximize: "Развернуть или восстановить",
    close: "Закрыть",
    dismissNotice: "Скрыть уведомление",
    resizeSidebar: "Изменить ширину боковой панели",
    closeChoice: {
      title: "Закрыть окно",
      description:
        "В системном трее Griska остаётся готовой к записи. Чтобы этот вопрос больше не появлялся, выберите действие в разделе Настройки › Общие.",
      quit: "Выйти",
      toTray: "Свернуть в трей",
    },
    stopRecording: {
      title: "Остановить запись?",
      description: "Она будет сохранена, но продолжить её позже нельзя.",
      cancel: "Продолжить запись",
      confirm: "Остановить запись",
    },
    closeWhileRecording: {
      title: "Остановить запись и закрыть?",
      description: "Запись будет сохранена перед закрытием Griska.",
      cancel: "Продолжить запись",
      confirm: "Остановить и закрыть",
    },
  },

  topBar: {
    newRecording: "Новая запись",
    search: "Поиск по записям",
    clearSearch: "Очистить поиск",
  },

  sidebar: {
    mainNavigation: "Основная навигация",
    missingDevice: (label) => `${label} · Не хватает аудиоустройства`,
    dictating: "Идёт диктовка",
    devices: "Устройства",
    recent: "Недавние",
    noDevice: "Нет устройства",
    clickToChange: (name) => `${name} (нажмите, чтобы сменить)`,
    systemDefault: (name) => `По умолчанию в системе: ${name}`,
    appDefault: (name) => `По умолчанию: ${name}`,
    model: {
      title: "Расшифровка",
      tooltip: (percent, detail) => `Расшифровка: ${percent} %. ${detail}`,
      progress: "Загрузка модели расшифровки",
      downloading: "Модель загружается. Записывать уже можно.",
      paused: "Приостановлено на время записи.",
      offline: "Нет подключения. Скоро будет новая попытка.",
    },
    storage: {
      title: "Хранилище",
      tooltip: (available, total) => `Хранилище: свободно ${available} из ${total}`,
      unavailable: "Хранилище недоступно",
      usedSuffix: " занято",
      used: "Занято",
      free: "Свободно",
    },
  },

  recordingBar: {
    label: "Идёт запись",
    stop: "Стоп",
    clock: "Время записи",
  },

  home: {
    hero: "Запись",
    readiness: {
      all: "Всё готово к",
      some: "Готово к",
      none: "Нет устройств для",
    },
    action: "записи",
    recording: "Идёт запись",
    stopRecording: "Остановить запись",
    startRecording: "Начать запись",
    devices: "Аудиоустройства",
    notInRecording: "Не участвует в этой записи",
    noDeviceFound: "Устройства не найдены",
    change: "Сменить",
    changeDevice: (name) => `Сменить: ${name}`,
    recent: "Недавние записи",
    seeAll: "Все записи",
    empty: "Записей пока нет. Первая появится здесь.",
  },

  recordings: {
    badges: {
      failed: "Ошибка",
      converting: "Конвертация",
      recovered: "Восстановлена",
    },
    nothingFound: "Ничего не найдено",
    nothingMatches: "Ни одна запись не соответствует текущему поиску и фильтрам.",
    resetSearch: "Сбросить поиск и фильтры",
    count: (shown, total) => `${shown} из ${total} ${plural(total, "записи", "записей", "записей")}`,
    empty: {
      title: "Библиотека пуста",
      description: "Здесь появятся записанные встречи. Они хранятся только на этом компьютере.",
      start: "Сделать первую запись",
    },
    select: (title) => `Выбрать: ${title}`,
    sortBy: "Сортировка",
    sorts: { date: "Дата", name: "Название", duration: "Длительность" },
    view: "Вид",
    views: { grid: "Сетка", list: "Список" },
    export: { start: "Экспортировать", running: "Экспорт…" },
    selection: {
      label: "Выбор",
      cancel: "Отменить выбор",
      cancelHint: "Отменить выбор (Esc)",
      selected: (count) => `Выбрано: ${count}`,
      selectAll: (count) => `Выбрать все (${count})`,
      confirmTitle: (count) =>
        count === 1
          ? "Удалить эту запись?"
          : `Удалить ${count} ${plural(count, "запись", "записи", "записей")}?`,
      confirmDescription:
        "Аудио и расшифровка будут удалены с этого компьютера. Это действие нельзя отменить.",
    },
    filters: {
      label: "Фильтры",
      custom: "Свой вариант",
      remove: (label) => `Убрать фильтр: ${label}`,
      groups: {
        period: "Дата",
        duration: "Длительность",
        transcription: "Расшифровка",
      },
      options: {
        today: "Сегодня",
        week: "Последние 7 дней",
        month: "Последние 30 дней",
        "up-to-1": "До 1 мин",
        "1-to-15": "1 – 15 мин",
        "15-to-45": "15 – 45 мин",
        "over-45": "Более 45 мин",
        "not-transcribed": "Не расшифрованы",
        queued: "В очереди",
        transcribed: "Расшифрованы",
      },
      from: "С",
      to: "по",
      startDate: "Дата начала",
      endDate: "Дата окончания",
      previousMonth: "Предыдущий месяц",
      nextMonth: "Следующий месяц",
      minDuration: "Минимальная длительность",
      maxDuration: "Максимальная длительность",
    },
  },

  recording: {
    openFolder: "Открыть папку",
    delete: "Удалить запись",
    rename: "Переименовать",
    renameTitle: (title) => `Переименовать: ${title}`,
    name: "Название записи",
    fileDetails: "Сведения о файле",
    details: {
      location: "Расположение",
      format: "Формат",
      channels: "Каналы",
      oneTrack: "1 дорожка · моно",
      twoTracks: "2 дорожки · моно",
      size: "Размер",
      created: "Создана",
      bits: "16 бит",
    },
    confirmDelete: {
      title: "Удалить эту запись?",
      description: "Аудио будет удалено с этого компьютера. Это действие нельзя отменить.",
    },
    corrupted: {
      title: "Эта запись повреждена",
      description:
        "Содержимое повреждено и не может быть восстановлено. Удалить эту запись? Удаление нельзя отменить.",
      keep: "Оставить",
    },
    transcribe: {
      start: "Расшифровать",
      waiting: "В ожидании",
      downloading: (percent) => `Загрузка модели ${percent} %`,
      transcribing: "Расшифровка",
      show: "Показать расшифровку",
    },
    transcript: {
      title: "Расшифровка",
      empty: "Речь не обнаружена",
      playFrom: (time) => `Воспроизвести с ${time}`,
      speakers: { microphone: "Вы", system: "Собеседники" },
    },
    player: {
      label: "Аудиоплеер",
      position: "Позиция воспроизведения",
      back: "Назад на 10 секунд",
      backHint: "Назад на 10 с",
      forward: "Вперёд на 10 секунд",
      forwardHint: "Вперёд на 10 с",
      play: "Воспроизвести",
      pause: "Пауза",
      speed: "Скорость воспроизведения",
      volume: "Громкость",
    },
    tracks: {
      title: "Источники звука",
      separate: "Дорожки хранятся отдельно",
      single: "Записано на одну дорожку",
      mute: (name) => `Выключить звук: ${name}`,
      unmute: (name) => `Включить звук: ${name}`,
      volume: (name) => `Громкость: ${name}`,
    },
  },

  dictation: {
    label: "Диктовка",
    listening: "Слушаю",
    paused: "Диктовка приостановлена",
    finishing: "Завершение расшифровки…",
    whileRecording: "Завершите текущую запись, чтобы использовать диктовку.",
    modelMissing: "Модель расшифровки не загружена.",
    offline: "Нет подключения. Скоро будет новая попытка.",
    downloading: (percent) => `Загрузка модели ${percent} %`,
    noMicrophone: "Нет доступного микрофона. Подключите устройство, чтобы диктовать.",
    continueOrNew: "Начните новую диктовку или продолжите этот текст",
    speak: "Говорите, и текст появится ниже",
    clock: "Время диктовки",
    new: "Новая диктовка",
    start: "Начать диктовку",
    continue: "Продолжить",
    pause: "Пауза",
    resume: "Возобновить",
    finish: "Завершить",
    downloadModel: "Загрузить модель",
    text: "Надиктованный текст",
    placeholder:
      "Нажмите «Начать диктовку» и говорите. Текст появляется здесь после каждой паузы, и его можно исправить в любой момент.",
    transcribing: "Расшифровка",
    copied: "Текст скопирован",
    noText: "Текста пока нет",
    history: {
      title: "История",
      label: "История диктовок",
      copied: "Скопировано",
      pinned: "Закреплено",
      edit: "Изменить",
      finishToEdit: "Завершите диктовку, чтобы изменить этот текст",
      pin: "Закрепить",
      unpin: "Открепить",
      empty: "Диктовок пока нет. Каждый текст появляется здесь, когда уходит с экрана.",
      clear: "Очистить историю",
      confirmTitle: "Очистить историю?",
      confirmDescription: "Недавние диктовки будут удалены. Закреплённые останутся.",
    },
  },

  settings: {
    categoriesLabel: "Разделы",
    categories: {
      general: {
        title: "Общие",
        description: "Язык, оформление и поведение окна.",
      },
      audio: {
        title: "Звук",
        description: "Устройства, которые записывают ваш голос и звук компьютера.",
      },
      recording: {
        title: "Запись",
        description: "Формат новых файлов и расшифровка.",
      },
      storage: {
        title: "Хранилище",
        description: "Где на этом компьютере хранятся записи.",
      },
      integrations: {
        title: "Интеграции",
        description:
          "Подключите Griska к приложениям на этом компьютере. Ничего не отправляется в интернет.",
      },
      privacy: {
        title: "Конфиденциальность",
        description: "Как Griska обращается с записью и вашими данными.",
      },
      about: { title: "О программе", description: "Версия, лицензии и обновления." },
    },
    language: "Язык",
    languageHelp: "Выберите язык, на котором отображается Griska.",
    followSystem: "Как в системе",
    clock: "Формат времени",
    clockHelp: "Для времени на экране и в названиях новых записей.",
    clocks: { system: "Как в системе", "12h": "12-часовой", "24h": "24-часовой" },
    theme: "Тема",
    themeHelp: "Цвета приложения. «Как в системе» переключает между тёмной и светлой.",
    themes: {
      obsidian: "Обсидиан",
      dark: "Тёмная",
      graphite: "Графит",
      light: "Светлая",
      system: "Как в системе",
    },
    startup: "Запускать при входе",
    startupHelp: "Открывает Griska свёрнутой при входе в систему.",
    tray: "Сворачивать в системный трей",
    trayHelp: "Приложение всегда под рукой через значок в трее.",
    onClose: "При закрытии окна",
    onCloseWithoutTray: "Без значка в трее закрытие окна завершает Griska.",
    closeActions: {
      tray: "Свернуть в трей",
      quit: "Выйти из приложения",
      ask: "Всегда спрашивать",
    },
    microphone: "Микрофон по умолчанию",
    output: "Устройство вывода по умолчанию",
    outputHelp: "Звук этого устройства записывается как системный.",
    captureSystem: "Записывать системный звук",
    captureSystemHelp: "Записывает не только ваш микрофон, но и речь других участников.",
    deviceMissing:
      "Выбранное устройство отключено. Пока оно не вернётся, Griska использует другое.",
    deviceTest: {
      title: "Проверка устройств",
      help:
        "Скажите что-нибудь и включите звук на компьютере, чтобы проверить уровни. Ничего не записывается.",
      locked: "Доступно после окончания записи или диктовки.",
      start: "Начать проверку",
      stop: "Остановить проверку",
      failed: "Не удалось открыть это устройство, или оно было отключено.",
    },
    format: "Формат файла",
    formats: {
      flac: "Без потерь и примерно вдвое меньше WAV.",
      wav: "Без сжатия; файлы больше, без конвертации при остановке.",
    },
    titlePattern: "Название записей по умолчанию",
    titleExample: (title) => `Например: ${title}`,
    titleVariables: {
      label: "Переменные названия",
      help: "Нажмите, чтобы вставить в название.",
      date: "День начала записи",
      time: "Время начала записи",
    },
    autoTranscribe: "Расшифровывать автоматически",
    autoTranscribeHelp: "Начинается, когда запись сохранена.",
    confirmStop: "Подтверждать остановку",
    confirmStopHelp: "Спрашивает, прежде чем остановить запись.",
    recordingsFolder: {
      label: "Папка с записями",
      help: "Чтобы прослушать или скопировать исходные файлы.",
      open: "Открыть папку",
      warning: {
        title: "Осторожно с этой папкой",
        description:
          "Копировать файлы безопасно. Если переместить, переименовать, изменить или удалить что-либо в ней, записи могут повредиться. Чтобы переименовать или удалить запись, используйте Griska.",
      },
    },
    exportAll: {
      label: "Экспорт для использования вне Griska",
      help: "Копирует аудио и расшифровки в TXT, чтобы открыть их в любой программе. Не заменяет резервную копию.",
    },
    backup: {
      label: "Создать резервную копию",
      help: "Копирует записи целиком, чтобы сохранить их или импортировать в Griska на другом компьютере.",
      start: "Создать копию",
      running: "Копирование…",
    },
    importBackup: {
      label: "Импортировать резервную копию",
      help: "Добавляет записи из резервной копии Griska. Уже имеющиеся записи не меняются.",
      start: "Импортировать",
      running: "Копирование…",
    },
    underConstruction: "В разработке",
    underConstructionHelp:
      "Настройки этого раздела ещё разрабатываются и появятся в будущей версии.",
  },
};
