/** Texts in Portuguese. The other catalogs must have the same keys, as `Messages` requires. */
export const ptBR = {
  formats: {
    /** Order of a typed date, as in `09/12/2026`. */
    dateOrder: "dmy" as "dmy" | "mdy",
    /** Between the fields of a typed date. Any of them is read, this one is written. */
    dateSeparator: "/" as "/" | ".",
    datePlaceholder: "dd/mm/aaaa",
    /** `9 dez`, or `9 dez 2025` in another year. */
    day: (day: number, month: string, year?: number) =>
      year === undefined ? `${day} ${month}` : `${day} ${month} ${year}`,
    today: (time: string) => `Hoje, ${time}`,
    yesterday: (time: string) => `Ontem, ${time}`,
    /** Whether `1 a 10 dez` leaves the month out of the start. */
    shortensSameMonth: true,
    range: (from: string | number, to: string) => `${from} a ${to}`,
    since: (from: string) => `Desde ${from}`,
    upTo: (to: string) => `Até ${to}`,
    orMore: (from: string) => `${from} ou mais`,
    words: (count: number) => (count === 1 ? "1 palavra" : `${count} palavras`),
    units: {
      /** From bytes up, in steps of 1024. */
      bytes: ["B", "KB", "MB", "GB", "TB", "PB"],
      hour: "h",
      minute: "min",
      second: "s",
    },
  },

  screens: {
    home: "Início",
    recordings: "Gravações",
    dictation: "Ditado",
    settings: "Configurações",
  },

  common: {
    cancel: "Cancelar",
    close: "Fechar",
    delete: "Excluir",
    clear: "Limpar",
    copy: "Copiar",
    saving: "Salvando…",
    searching: "Procurando…",
    disconnected: "Desconectado",
    available: "Disponível",
    unavailable: "Indisponível",
    /** A source left out of the recordings, in short and in full. */
    off: "Desligado",
    offInSettings: "Desligado nas configurações",
    comingSoon: "Em breve",
    waitForConversion: "Aguarde o fim da conversão",
    stopRecordingToListen: "Pare a gravação para ouvir.",
  },

  audioSources: {
    microphone: { direction: "Entrada", name: "Microfone" },
    system: { direction: "Saída", name: "Áudio do sistema" },
  },

  window: {
    collapseSidebar: "Recolher barra lateral",
    expandSidebar: "Expandir barra lateral",
    minimize: "Minimizar",
    maximize: "Maximizar ou restaurar",
    close: "Fechar",
    dismissNotice: "Dispensar aviso",
    resizeSidebar: "Redimensionar barra lateral",
    closeChoice: {
      title: "Fechar a janela",
      description:
        "Na bandeja, o Griska continua pronto para gravar. Para não ver esta pergunta, escolha o que fazer em Configurações › Geral.",
      quit: "Encerrar",
      toTray: "Minimizar para a bandeja",
    },
    stopRecording: {
      title: "Parar a gravação?",
      description: "Ela será salva, mas não dá para retomá-la depois.",
      cancel: "Continuar gravando",
      confirm: "Parar gravação",
    },
    closeWhileRecording: {
      title: "Parar a gravação e fechar?",
      description: "A gravação será salva antes de o Griska fechar.",
      cancel: "Continuar gravando",
      confirm: "Parar e fechar",
    },
  },

  topBar: {
    newRecording: "Nova gravação",
    search: "Buscar gravações",
    clearSearch: "Limpar busca",
  },

  sidebar: {
    mainNavigation: "Navegação principal",
    missingDevice: (label: string) => `${label} · Falta um dispositivo de áudio`,
    dictating: "Ditado em andamento",
    devices: "Dispositivos",
    recent: "Recentes",
    noDevice: "Nenhum dispositivo",
    clickToChange: (name: string) => `${name} (clique para alterar)`,
    systemDefault: (name: string) => `Padrão do sistema: ${name}`,
    /** The one chosen in the settings. */
    appDefault: (name: string) => `Padrão: ${name}`,
    model: {
      title: "Transcrição",
      tooltip: (percent: number, detail: string) => `Transcrição: ${percent}%. ${detail}`,
      progress: "Download do modelo de transcrição",
      downloading: "Baixando o modelo. Você já pode gravar.",
      paused: "Pausado durante a gravação.",
      offline: "Sem conexão. Tentando de novo em breve.",
    },
    storage: {
      title: "Armazenamento",
      tooltip: (available: string, total: string) =>
        `Armazenamento: ${available} livres de ${total}`,
      unavailable: "Armazenamento indisponível",
      usedSuffix: " usado",
      used: "Usado",
      free: "Livre",
    },
  },

  recordingBar: {
    label: "Gravação em andamento",
    stop: "Parar",
    clock: "Tempo de gravação",
  },

  home: {
    hero: "Gravação",
    /** Each one comes before `action`, in larger letters below. */
    readiness: {
      all: "Tudo pronto para",
      some: "Pronto para",
      none: "Sem dispositivos para",
    },
    action: "gravar",
    recording: "Gravando",
    stopRecording: "Parar gravação",
    startRecording: "Iniciar gravação",
    devices: "Dispositivos de áudio",
    notInRecording: "Fora desta gravação",
    noDeviceFound: "Nenhum dispositivo encontrado",
    change: "Alterar",
    changeDevice: (name: string) => `Alterar ${name}`,
    recent: "Gravações recentes",
    seeAll: "Ver todas",
    empty: "Nenhuma gravação ainda. A primeira aparecerá aqui.",
  },

  recordings: {
    badges: {
      failed: "Com erro",
      converting: "Convertendo",
      recovered: "Recuperada",
    },
    nothingFound: "Nada encontrado",
    nothingMatches: "Nenhuma gravação corresponde à busca e aos filtros atuais.",
    resetSearch: "Limpar busca e filtros",
    count: (shown: number, total: number) =>
      `${shown} de ${total} ${total === 1 ? "gravação" : "gravações"}`,
    empty: {
      title: "Sua biblioteca está vazia",
      description: "As reuniões que você gravar aparecem aqui, salvas apenas neste computador.",
      start: "Iniciar primeira gravação",
    },
    select: (title: string) => `Selecionar ${title}`,
    sortBy: "Ordenar por",
    sorts: { date: "Data", name: "Nome", duration: "Duração" },
    view: "Visualização",
    views: { grid: "Grade", list: "Lista" },
    export: { start: "Exportar", running: "Exportando…" },
    selection: {
      label: "Seleção",
      cancel: "Cancelar seleção",
      cancelHint: "Cancelar seleção (Esc)",
      selected: (count: number) => `${count} ${count === 1 ? "selecionada" : "selecionadas"}`,
      selectAll: (count: number) => `Selecionar todas (${count})`,
      confirmTitle: (count: number) =>
        count === 1 ? "Excluir esta gravação?" : `Excluir ${count} gravações?`,
      confirmDescription:
        "O áudio e a transcrição serão apagados deste computador. Não é possível desfazer.",
    },
    filters: {
      label: "Filtros",
      custom: "Personalizado",
      remove: (label: string) => `Remover filtro ${label}`,
      groups: {
        period: "Período",
        duration: "Duração",
        transcription: "Transcrição",
      },
      options: {
        today: "Hoje",
        week: "Últimos 7 dias",
        month: "Últimos 30 dias",
        "up-to-1": "Até 1 min",
        "1-to-15": "1 a 15 min",
        "15-to-45": "15 a 45 min",
        "over-45": "Mais de 45 min",
        "not-transcribed": "Sem transcrição",
        queued: "Na fila",
        transcribed: "Transcrita",
      },
      from: "De",
      to: "até",
      startDate: "Data inicial",
      endDate: "Data final",
      previousMonth: "Mês anterior",
      nextMonth: "Próximo mês",
      minDuration: "Duração mínima",
      maxDuration: "Duração máxima",
    },
  },

  recording: {
    openFolder: "Abrir pasta",
    delete: "Excluir gravação",
    rename: "Renomear",
    renameTitle: (title: string) => `Renomear ${title}`,
    name: "Nome da gravação",
    fileDetails: "Detalhes do arquivo",
    details: {
      location: "Local",
      format: "Formato",
      channels: "Canais",
      oneTrack: "1 faixa · mono",
      twoTracks: "2 faixas · mono",
      size: "Tamanho",
      created: "Criada em",
      bits: "16 bits",
    },
    confirmDelete: {
      title: "Excluir esta gravação?",
      description: "O áudio será apagado deste computador. Não é possível desfazer.",
    },
    corrupted: {
      title: "Esta gravação está corrompida",
      description:
        "O conteúdo foi corrompido e não é possível recuperá-lo. Deseja excluir esta gravação? A exclusão não pode ser desfeita.",
      keep: "Manter",
    },
    transcribe: {
      start: "Transcrever",
      waiting: "Aguardando",
      downloading: (percent: number) => `Baixando modelo ${percent}%`,
      transcribing: "Transcrevendo",
      show: "Ver Transcrição",
    },
    transcript: {
      title: "Transcrição",
      empty: "Nenhuma fala encontrada",
      speakers: { microphone: "Você", system: "Participantes" },
    },
    player: {
      label: "Player de áudio",
      position: "Posição da reprodução",
      back: "Retroceder 10 segundos",
      backHint: "Retroceder 10 s",
      forward: "Avançar 10 segundos",
      forwardHint: "Avançar 10 s",
      play: "Tocar",
      pause: "Pausar",
      speed: "Velocidade de reprodução",
      volume: "Volume",
    },
    tracks: {
      title: "Fontes de áudio",
      separate: "Faixas armazenadas separadamente",
      single: "Gravada em faixa única",
      mute: (name: string) => `Silenciar ${name.toLowerCase()}`,
      unmute: (name: string) => `Ativar ${name.toLowerCase()}`,
      volume: (name: string) => `Volume: ${name}`,
    },
  },

  dictation: {
    label: "Ditado",
    listening: "Ouvindo",
    paused: "Ditado pausado",
    finishing: "Finalizando transcrição…",
    whileRecording: "Finalize a gravação em andamento para usar o ditado.",
    modelMissing: "O modelo de transcrição não foi baixado.",
    offline: "Sem conexão. Tentando de novo em breve.",
    downloading: (percent: number) => `Baixando modelo ${percent}%`,
    noMicrophone: "Nenhum microfone disponível. Conecte um dispositivo para ditar.",
    continueOrNew: "Comece outro ou continue este texto",
    speak: "Fale e o texto aparece abaixo",
    clock: "Tempo de ditado",
    new: "Novo ditado",
    start: "Iniciar ditado",
    continue: "Continuar",
    pause: "Pausar",
    resume: "Retomar",
    finish: "Finalizar",
    downloadModel: "Baixar modelo",
    text: "Texto do ditado",
    placeholder:
      "Clique em “Iniciar ditado” e comece a falar. O texto aparece aqui a cada pausa e pode ser corrigido a qualquer momento.",
    transcribing: "Transcrevendo",
    copied: "Texto copiado",
    noText: "Nenhum texto ainda",
    history: {
      title: "Histórico",
      label: "Histórico do ditado",
      copied: "Copiado",
      pinned: "Fixado",
      edit: "Editar",
      finishToEdit: "Finalize o ditado para editar este texto",
      pin: "Fixar",
      unpin: "Desafixar",
      empty: "Nenhum ditado ainda. Cada texto aparece aqui quando sai da tela.",
      clear: "Limpar histórico",
      confirmTitle: "Limpar o histórico?",
      confirmDescription: "Os ditados recentes serão apagados. Os fixados ficam.",
    },
  },

  settings: {
    categoriesLabel: "Categorias",
    categories: {
      general: { title: "Geral", description: "Idioma, aparência e comportamento da janela." },
      audio: {
        title: "Áudio",
        description: "Dispositivos usados para capturar sua voz e o som do computador.",
      },
      recording: { title: "Gravação", description: "Formato dos novos arquivos e transcrição." },
      storage: {
        title: "Armazenamento",
        description: "Onde as gravações ficam salvas neste computador.",
      },
      integrations: {
        title: "Integrações",
        description:
          "Conecte o Griska a aplicativos instalados neste computador. Nada é enviado pela internet.",
      },
      privacy: { title: "Privacidade", description: "Como o Griska trata a captura e os seus dados." },
      about: { title: "Sobre", description: "Versão, licenças e atualizações." },
    },
    language: "Idioma",
    languageHelp: "Escolha o idioma que o Griska deve exibir.",
    followSystem: "Seguir o sistema",
    clock: "Formato de hora",
    clockHelp: "Dos horários na tela e no título das novas gravações.",
    clocks: { system: "Seguir o sistema", "12h": "12 horas", "24h": "24 horas" },
    theme: "Tema",
    themeHelp: "Cores do aplicativo. “Seguir o sistema” alterna entre escuro e claro.",
    themes: {
      obsidian: "Obsidiana",
      dark: "Escuro",
      graphite: "Grafite",
      light: "Claro",
      system: "Seguir o sistema",
    },
    startup: "Inicializar junto ao sistema",
    startupHelp: "Abre o Griska minimizado ao entrar na sua sessão.",
    tray: "Minimizar para a bandeja do sistema",
    trayHelp: "Mantém o aplicativo acessível pelo ícone na bandeja.",
    onClose: "Ao fechar a janela",
    onCloseWithoutTray: "Sem o ícone na bandeja, fechar a janela encerra o Griska.",
    closeActions: {
      tray: "Minimizar para a bandeja",
      quit: "Encerrar o aplicativo",
      ask: "Perguntar sempre",
    },
    microphone: "Microfone padrão",
    output: "Dispositivo de saída padrão",
    outputHelp: "O som deste dispositivo é capturado como áudio do sistema.",
    captureSystem: "Capturar áudio do sistema",
    captureSystemHelp: "Grava o que os outros participantes falam, além do seu microfone.",
    deviceMissing:
      "O dispositivo escolhido está desconectado. Até ele voltar, o Griska usa outro.",
    deviceTest: {
      title: "Teste dos dispositivos",
      help: "Fale algo e reproduza um som no computador para conferir os níveis. Nada é gravado.",
      locked: "Disponível quando a gravação ou o ditado terminar.",
      start: "Iniciar teste",
      stop: "Parar teste",
      failed: "Não foi possível abrir este dispositivo, ou ele foi desconectado.",
    },
    format: "Formato do arquivo",
    formats: {
      flac: "Sem perdas e cerca de metade do tamanho de WAV.",
      wav: "Sem compressão; arquivos maiores, sem conversão ao parar.",
    },
    titlePattern: "Nome padrão das gravações",
    titleExample: (title: string) => `Ex.: ${title}`,
    titleVariables: {
      label: "Variáveis do nome",
      help: "Clique para inserir no nome.",
      date: "Dia em que a gravação começou",
      time: "Hora em que a gravação começou",
    },
    autoTranscribe: "Transcrever automaticamente",
    autoTranscribeHelp: "Começa quando a gravação termina de ser salva.",
    confirmStop: "Confirmar antes de parar",
    confirmStopHelp: "Pergunta antes de parar uma gravação.",
    recordingsFolder: {
      label: "Pasta das gravações",
      help: "Para ouvir ou copiar os arquivos originais.",
      open: "Abrir pasta",
      warning: {
        title: "Cuidado ao mexer nesta pasta",
        description:
          "Copiar os arquivos é seguro. Mover, renomear, editar ou apagar algo nela pode corromper suas gravações. Para renomear ou excluir, use o Griska.",
      },
    },
    exportAll: {
      label: "Exportar para usar fora do Griska",
      help: "Copia o áudio e as transcrições em TXT, para abrir em qualquer programa. Não serve como backup.",
    },
    backup: {
      label: "Fazer backup",
      help: "Copia as gravações completas, para guardar ou importar no Griska de outro computador.",
      start: "Fazer backup",
      running: "Copiando…",
    },
    importBackup: {
      label: "Importar backup",
      help: "Traz as gravações de um backup do Griska. As que já estão aqui não mudam.",
      start: "Importar",
      running: "Copiando…",
    },
    underConstruction: "Em construção",
    underConstructionHelp:
      "As opções desta categoria ainda estão sendo feitas e chegam numa próxima versão.",
  },
};

/** Every text of the interface. Functions take what changes in the text. */
export type Messages = typeof ptBR;
