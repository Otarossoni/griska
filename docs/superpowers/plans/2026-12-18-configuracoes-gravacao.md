# Configurações de gravação: plano

**Objetivo:** nome padrão das gravações com `{date}` e `{time}`, e confirmação opcional antes de parar.

**Design:** `docs/superpowers/specs/2026-12-18-configuracoes-gravacao-design.md`

**Arquitetura:** o Rust monta o nome, tanto o da gravação quanto o do exemplo. A interface guarda só o texto digitado. A pergunta ao parar fica em `useRecorder`, por onde passam todos os botões, e a bandeja a pede por um evento.

## Limites

- Sem bibliotecas novas. Textos nos 7 idiomas.
- `titlePattern` vazio segue o nome inicial, no idioma do app. `confirmStop` começa desligado.
- Nome final com no máximo 120 caracteres.

## Casos que merecem atenção

- `{day}` digitado pela pessoa fica como texto, mesmo sendo usado por dentro para montar a data.
- Um nome só com espaços equivale a vazio.
- A pergunta aberta quando a gravação termina sozinha não pode reaparecer na gravação seguinte.
- O duplo clique em "Iniciar gravação" não pode abrir a pergunta.
- Esc no campo desfaz a edição, e sair do campo depois não a salva.

## Tarefas

### 1. Nome no Rust

Arquivos: `i18n/*.rs`, `library.rs`, `recorder/mod.rs`, `settings.rs`, `commands.rs`, `lib.rs`.

- [x] Testes: variáveis, vazio, desconhecida, limite, configurações antigas e ida e volta no arquivo.
- [x] `Catalog.date` (`{day} {month}`), e `default_title` com `{date}` e `{time}`.
- [x] `library::title_for(pattern: &str, date: DateTime<Local>) -> String`.
- [x] `Library::create(now, format, title_pattern: &str)` e `Recorder::start(request, format, title_pattern: &str)`.
- [x] `Settings.title_pattern: String` e `Settings.confirm_stop: bool`.
- [x] Comando `preview_title(pattern) -> { title, defaultPattern, date, time }`.

### 2. Pergunta ao parar

Arquivos: `tray.rs`, `commands.rs`, `use-recorder.ts`, `StopDialog.tsx`, `AppShell.tsx`, `App.tsx`.

- [x] Testes em `use-recorder.test.tsx`: ligada, desligada, pela bandeja e gravação que termina sozinha.
- [x] A bandeja, com a opção ligada, abre a janela e emite `stop-requested`.
- [x] `useRecorder(audioSources, confirmStop, onError)` devolve também `stopQuestion: { isOpen, confirm, cancel }`.

### 3. Aba Gravação

Arquivos: `TitlePatternRow.tsx`, `RecordingSettings.tsx`, `SettingsCard.tsx`, `use-settings.ts`, `locales/*.ts`.

- [x] Testes em `TitlePatternRow.test.tsx`: Enter, sair do campo, Esc, vazio e inserir uma variável.
- [x] Linha com campo, exemplo e balão do "i", e a chave "Confirmar antes de parar".

### 4. Conferir

- [x] `pnpm typecheck`, `pnpm test` e `cargo test`.
