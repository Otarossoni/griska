use super::{Catalog, Clock};

pub const CATALOG: Catalog = Catalog {
    recording_not_found: "Gravação não encontrada.",
    recording_corrupted: "O conteúdo desta gravação foi corrompido.",
    empty_title: "O nome não pode ficar vazio.",
    recording_busy: "Aguarde a gravação terminar de ser salva.",
    deletion_pending: "Alguns arquivos da gravação ainda não puderam ser apagados. \
                       O Griska tentará de novo na próxima abertura.",
    recording_not_accessed: "Não foi possível acessar a gravação: {error}",
    recording_data_damaged: "Os dados desta gravação estão danificados.",
    default_title: "Gravação {date}, {time}",
    date: "{day} {month}",
    months: [
        "jan", "fev", "mar", "abr", "mai", "jun", "jul", "ago", "set", "out", "nov", "dez",
    ],
    usual_clock: Clock::TwentyFourHour,

    settings_not_saved: "Não foi possível salvar as configurações: {error}",
    startup_not_changed: "Não foi possível mudar a inicialização junto ao sistema: {error}",
    audio_not_read: "Não foi possível ler o áudio: {error}",
    folder_not_opened: "Não foi possível abrir a pasta: {error}",
    stop_recording_to_listen: "Pare a gravação para ouvir.",
    finish_dictation_to_listen: "Finalize o ditado para ouvir.",
    audio_not_opened: "Não foi possível abrir o áudio: {error}",
    transcript_not_read: "Não foi possível ler a transcrição. Transcreva de novo.",
    model_not_downloaded: "O modelo de transcrição ainda não foi baixado.",
    text_not_copied: "Não foi possível copiar o texto.",

    track_not_recovered: "Uma das faixas não pôde ser recuperada.",
    audio_not_recovered: "O áudio desta gravação não pôde ser recuperado.",
    no_space_to_convert: "Sem espaço para converter. O áudio foi mantido em WAV.",
    conversion_failed: "A conversão para FLAC falhou. O áudio foi mantido em WAV.",
    microphone_lost: "O microfone foi desconectado. A faixa dele segue em silêncio.",
    system_audio_lost: "A saída de áudio foi desconectada. A faixa do sistema segue em silêncio.",
    audio_dropped: "O computador não conseguiu salvar todo o áudio a tempo. \
                    Alguns trechos ficaram em silêncio.",
    microphone_not_recorded: "Não foi possível gravar o microfone.",
    system_audio_not_recorded: "Não foi possível gravar o áudio do sistema.",

    conversion_not_finished: "Não foi possível concluir a conversão de uma gravação. \
                              O áudio foi mantido. Feche e abra o Griska para tentar de novo.",
    playback_failed: "Não foi possível tocar a gravação.",
    stopped_low_disk: "A gravação parou porque o disco está quase cheio.",
    stopped_max_duration: "A gravação parou ao atingir o limite de 12 horas.",
    stopped_devices_lost: "A gravação parou porque os dispositivos foram desconectados.",
    stopped_write_failed: "A gravação parou porque não foi possível salvar o áudio no disco.",
    stopped_internal_error: "A gravação parou por causa de um erro interno.",
    already_recording: "Já existe uma gravação em andamento.",
    recording_not_started: "Não foi possível iniciar a gravação.",
    low_disk_to_start: "É preciso ter pelo menos 1 GB livre no disco para gravar.",
    no_device_opened: "Não foi possível abrir nenhum dispositivo de áudio.",
    devices_in_use: "Os dispositivos estão em uso por uma gravação ou um ditado.",

    model_no_space: "Sem espaço em disco para baixar o modelo de transcrição.",
    model_offline: "Não foi possível baixar o modelo de transcrição. \
                    Confira a internet e tente de novo.",
    model_damaged: "O modelo de transcrição está danificado. Tente de novo.",
    transcription_cancelled: "A transcrição foi cancelada.",
    transcription_not_prepared: "Não foi possível preparar a transcrição: {error}",
    recording_not_transcribed: "Não foi possível transcrever a gravação: {error}",
    recording_audio_unreadable: "O áudio desta gravação não pode ser lido.",
    transcription_interrupted: "Uma transcrição foi interrompida várias vezes \
                                e não vai recomeçar sozinha.",
    transcription_failed: "Não foi possível transcrever a gravação. Tente de novo.",

    dictation_while_recording: "Finalize a gravação em andamento para usar o ditado.",
    microphone_not_opened: "Não foi possível abrir o microfone.",
    dictation_microphone_lost: "O microfone foi desconectado. O ditado foi finalizado.",
    dictation_failed: "Não foi possível transcrever o ditado. Tente de novo.",
    too_many_pinned: "Você já fixou {max} ditados. Desafixe um para fixar outro.",
    history_not_saved: "Não foi possível salvar o histórico do ditado: {error}",
    history_not_read: "Não foi possível ler o histórico do ditado: {error}",

    tray_new_recording: "Nova gravação",
    tray_stop_recording: "Parar gravação",
    tray_new_dictation: "Novo ditado",
    tray_finish_dictation: "Finalizar ditado",
    tray_open: "Abrir o Griska",
    tray_quit: "Sair",
};
