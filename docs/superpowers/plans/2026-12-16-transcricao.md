# Plano de implementação: transcrição

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Objetivo:** transcrever cada gravação no próprio computador, por um botão ou automaticamente, e mostrar o texto separado entre "Você" e "Participantes".

**Arquitetura:** uma thread própria consome uma fila de gravações. Ela garante o modelo em disco, lê cada faixa em trechos de até 30 segundos e salva `transcript.json`. O modelo fica atrás do trait `Engine`, e o download recebe a função de rede como parâmetro, o que permite testar tudo sem modelo nem internet. O React envia ids e reage a eventos.

**Stack:** Tauri 2, Rust 1.90, `transcribe-rs` 0.3.11 (`onnx`), `ureq` 3 (download), `sha2` (conferência), React 19, `lucide-react`.

**Spec:** `docs/superpowers/specs/2026-12-16-transcricao-design.md`

## Restrições globais

- `rust-version = "1.90"` não muda. `transcribe-rs` fixo em `=0.3.11`, só com `onnx`: sem placa de vídeo.
- O áudio nunca é alterado. A única conexão de rede é o download do modelo.
- Uma transcrição por vez. Com uma gravação em andamento, download e transcrição pausam.
- JSON gravado com `json_file::write`. O frontend só envia ids.
- Textos da interface e erros dos comandos em pt-BR; código e comentários em inglês.
- Tarefas Rust terminam com `cargo test`, `cargo clippy --all-targets` e `cargo fmt --check` limpos em `src-tauri/`. Tarefas de interface terminam com `pnpm build` limpo.

## Review Focus

1. **Excluir a gravação durante a transcrição:** a pasta não pode reaparecer, e no Windows o áudio aberto não pode impedir a exclusão. (Tarefas 1 e 5)
2. **`transcript.json` apagado ou danificado:** o botão volta para "Transcrever", em vez de travar em "Ver Transcrição". (Tarefa 6)
3. **Modelo danificado depois de baixado:** o arquivo ruim é apagado, e a próxima tentativa baixa de novo. (Tarefa 4)
4. **Faixa muda por horas:** não chama o modelo nem acumula áudio na memória. (Tarefa 3)
5. **Clique duplo em "Transcrever":** a gravação entra na fila uma só vez. (Tarefa 5)

## Arquivos

| Arquivo | Responsabilidade |
|---|---|
| `src-tauri/src/transcription/transcript.rs` | falas: frases, eco, ordem e agrupamento |
| `src-tauri/src/transcription/chunks.rs` | áudio em trechos de 16 kHz, cortados em pausas |
| `src-tauri/src/transcription/model.rs` | arquivos do modelo e download |
| `src-tauri/src/transcription/engine.rs` | trait `Engine` e Parakeet |
| `src-tauri/src/transcription/mod.rs` | `Transcriber`: fila, pausa, cancelamento e estado |
| `library.rs`, `settings.rs`, `commands.rs`, `lib.rs` | estado em disco, opção, comandos e eventos |
| `src/lib/use-transcription.ts` | ponte com o Rust |
| `src/features/recordings/components/TranscribeButton.tsx`, `TranscriptView.tsx` | botão e texto |
| `src/features/settings/Settings.tsx` | opção manual ou automática |

---

### Task 0: Separar o que já está pendente

- [ ] **1.** Commitar sozinhas as mudanças de interface já feitas (`RecordingDetail`, `EditableTitle`, `FileInfoDialog`, `TrackList`, `use-library`, `package.json`, `pnpm-lock.yaml`): `feat: simplify the recording screen`
- [ ] **2.** Commitar spec, plano e `docs/PENDENCIAS.md`: `docs: add the transcription design and plan`

### Task 1: Estado em disco e configuração

**Arquivos:** alterar `library.rs`, `settings.rs`; criar `transcription/mod.rs` e `transcription/transcript.rs`, só com os tipos.

**Interfaces, produz:**
```rust
// transcript.rs, serde camelCase
pub struct Line { pub kind: TrackKind, pub start: f64, pub end: f64, pub text: String } // seconds
pub struct Transcript { pub version: u32 /* 1 */, pub model: String, pub lines: Vec<Line> }
// library.rs, serde lowercase
pub enum TranscriptionState { None, Pending, Done } // Default: None
// Metadata ganha `#[serde(default)] pub transcription: TranscriptionState`
impl Library {
    pub fn save_transcript(&self, id: &str, transcript: &Transcript) -> Result<(), LibraryError>;
    pub fn load_transcript(&self, id: &str) -> Result<Transcript, LibraryError>;
}
// settings.rs, serde lowercase
pub enum TranscriptionMode { Manual, Automatic } // Default: Manual
// Settings ganha `pub transcription: TranscriptionMode`
```

- [ ] **1. Testes que falham:**
  - `old_metadata_has_no_transcription`: JSON sem o campo carrega com `None`, e a gravação não aparece como `Failed`.
  - `saving_a_transcript_marks_it_done`: `load_transcript` devolve o mesmo valor, e o estado é `Done`.
  - `transcript_does_not_revive_a_deleted_recording`: após `delete`, `save_transcript` retorna `NotFound` e a pasta não existe.
  - `transcript_is_not_counted_as_audio`: `size_bytes` não muda depois de `save_transcript`.
  - `old_settings_are_manual`: `{"audioFormat":"wav"}` carrega com `Wav` e `Manual`.
- [ ] **2.** `cargo test` falha por falta dos tipos.
- [ ] **3. Implementar.** `save_transcript` segura `write_lock` do início ao fim: confere `dir(id)`, grava `transcript.json` e depois o estado. `update` pega o mesmo lock, então não pode ser chamado de dentro dele.
- [ ] **4.** `cargo test` passa.
- [ ] **5. Commit:** `feat: store transcripts and the transcription mode`

### Task 2: Falas

**Arquivos:** `transcription/transcript.rs`.

**Interfaces, produz:**
```rust
pub struct Word { pub start: f64, pub end: f64, pub text: String }
pub fn sentences(kind: TrackKind, words: &[Word]) -> Vec<Line>;
pub fn merge(microphone: Vec<Line>, system: Vec<Line>) -> Vec<Line>; // removes echo, sorts by start
pub fn group(lines: Vec<Line>) -> Vec<Line>; // for display only
```

**Regras:**
- `sentences` termina a frase quando a palavra acaba em `.`, `?`, `!` ou `…`, ou quando a próxima começa mais de 2 s depois do início da atual.
- Espaço antes de número: inserido quando 4 ou mais letras minúsculas são seguidas de um dígito.
- Eco: a frase do microfone sai se tiver 3 ou mais palavras e pelo menos 70% delas aparecerem, na mesma ordem (maior subsequência comum), nas frases do sistema que cruzam o intervalo dela com 1,5 s de folga. A comparação ignora maiúsculas e pontuação.
- `group` junta frases seguidas da mesma faixa com menos de 2 s entre elas, até 60 s por bloco.

- [ ] **1. Testes que falham:**
  - `splits_on_punctuation_and_pauses`: "Custa 3.5 reais. Certo" gera 2 frases, sem cortar em "3.5"; uma pausa de 3 s sem pontuação também separa.
  - `adds_the_space_before_numbers`: "acabar22" vira "acabar 22"; "mp3" e "H264" não mudam.
  - `drops_the_echo`: com as falas reais do teste (microfone com "Esse ano eu vi o mundo acabar22 vezes." em 8,9–12,1 e sistema com a mesma frase em 8,7–12,1), sobra só a do sistema; "Show de bola!" em 18,9 permanece.
  - `keeps_what_is_not_an_echo`: permanecem a mesma frase dita 10 s depois, "Sim." dito junto com "Sim." e uma frase diferente no mesmo momento.
  - `merges_in_order_and_groups`: falas intercaladas saem por horário; duas seguidas de "Você" com 1 s entre elas viram um bloco; com 5 s, não.
- [ ] **2.** Falham. **3.** Implementar. **4.** `cargo test transcript` passa.
- [ ] **5. Commit:** `feat: turn words into transcript lines`

### Task 3: Trechos de áudio

**Arquivos:** criar `transcription/chunks.rs`.

**Interfaces, consome:** `Resampler`, `wav::SAMPLE_RATE`. **Produz:**
```rust
pub const MODEL_RATE: u32 = 16_000;
pub struct Chunk { pub start: f64, pub samples: Vec<f32> }
pub struct Chunks<R> { /* … */ }
impl<R: FnMut(&mut [f32]) -> io::Result<usize>> Chunks<R> { // R reads 48 kHz mono, 0 at the end
    pub fn new(read: R) -> io::Result<Self>;
    pub fn next(&mut self) -> io::Result<Option<Chunk>>;
}
```
Corta no quadro de 30 ms mais silencioso entre 24 s e 30 s. Um trecho em que nenhum quadro passa de RMS 0,003 é pulado sem ser devolvido.

- [ ] **1. Testes que falham**, com tom de 440 Hz e amplitude 0,3:
  - `cuts_at_the_pause`: 40 s de tom com silêncio entre 26 s e 27 s geram um corte entre 26 s e 27 s; a soma das durações é 40 s, com tolerância de 10 ms.
  - `never_exceeds_thirty_seconds`: 95 s de tom contínuo, nenhum trecho maior que 30 s.
  - `skips_silence`: 2 h de zeros não devolvem nada, e o buffer interno nunca passa de 31 s.
  - `keeps_the_start_after_silence`: 60 s de silêncio e 5 s de tom devolvem um trecho que contém o instante 60 s, com `start` coerente.
  - `empty_audio_has_no_chunks`.
- [ ] **2.** Falham. **3.** Implementar. **4.** `cargo test chunks` passa.
- [ ] **5. Commit:** `feat: split audio into chunks for transcription`

### Task 4: Modelo e motor

**Arquivos:** criar `transcription/model.rs` e `transcription/engine.rs`; alterar `Cargo.toml`.

**Interfaces, consome:** `Word`. **Produz:**
```rust
// model.rs
pub const NAME: &str = "parakeet-tdt-0.6b-v3-int8";
pub struct ModelFile { pub name: &'static str, pub size: u64, pub sha256: &'static str }
pub const FILES: [ModelFile; 4];
pub type Fetch<'a> = &'a dyn Fn(&str, Range<u64>) -> io::Result<Vec<u8>>;
pub enum ModelError { NoSpace, Offline, Damaged, Cancelled, Io(io::Error) } // Display in pt-BR
pub fn is_ready(dir: &Path, files: &[ModelFile]) -> bool; // names and sizes
pub fn ensure(dir: &Path, files: &[ModelFile], fetch: Fetch, free_space: &dyn Fn(&Path) -> io::Result<u64>,
    progress: &dyn Fn(f64), keep_going: &dyn Fn() -> bool) -> Result<(), ModelError>;
pub fn remove_damaged(dir: &Path, files: &[ModelFile]) -> io::Result<()>; // checks SHA-256
pub fn fetch(name: &str, range: Range<u64>) -> io::Result<Vec<u8>>; // ureq
// engine.rs
pub trait Engine { fn words(&mut self, samples: &[f32]) -> io::Result<Vec<Word>>; } // 16 kHz
pub struct Parakeet; // impl Engine
impl Parakeet { pub fn load(dir: &Path) -> io::Result<Self>; }
```

**Valores fixos.** Origem: `https://huggingface.co/istupakov/parakeet-tdt-0.6b-v3-onnx/resolve/743e48668fed59e6a048e6dfb00776385f4b9ee9/<nome>`

| Arquivo | Bytes | SHA-256 |
|---|---|---|
| `encoder-model.int8.onnx` | 636386400 | `e8d4ad9e39f32d3fa75d7b688bd125fb9e4e471f84ef633254d8407982c80642` |
| `decoder_joint-model.int8.onnx` | 30045854 | `f47653b884df8e3ff8fb8153140398c2e3cbc76ef90d1265e2051041e6822c2c` |
| `nemo128.onnx` | 139764 | `a9fde1486ebfcc08f328d75ad4610c67835fea58c73ba57e3209a6f6cf019e9f` |
| `vocab.txt` | 93939 | `d58544679ea4bc6ac563d1f545eb7d474bd6cfa467f0a6e2c1dc1c7d37e3c35d` |

- Baixa em blocos de 4 MiB com `Range`, cada um com limite de 120 s, para que uma conexão parada não prenda a fila. Cada bloco vai para `<nome>.part`; `keep_going` é consultado entre blocos.
- `fetch` aceita só a resposta 206 com o tamanho pedido. Falha de conexão vira `Offline`.
- Exige livre o que falta baixar mais 500 MiB.
- `Parakeet` usa `transcribe_with` com `TimestampGranularity::Word` e completa com zeros áudios menores que 1 s.

- [ ] **1. Testes que falham**, com arquivos pequenos e `fetch` falso:
  - `downloads_and_verifies`: conteúdo certo, nenhum `.part`, progresso crescente até 1,0; uma segunda chamada não usa a rede.
  - `resumes_a_partial_file`: com 4 MiB em `.part`, o primeiro pedido começa em 4 MiB.
  - `refuses_wrong_content`: retorna `Damaged`, sem arquivo final nem `.part`.
  - `offline_keeps_the_partial_file`: falha no segundo bloco retorna `Offline`, e o `.part` tem 4 MiB.
  - `stops_when_asked` retorna `Cancelled`; `needs_free_space` retorna `NoSpace` sem usar a rede.
  - `removes_only_damaged_files`: com um arquivo de tamanho certo e conteúdo errado, só ele é apagado.
  - `transcribes_the_sample`, com `#[ignore]`: lê as pastas de `GRISKA_MODEL_DIR` e `GRISKA_SAMPLE_WAV` (16 kHz) e confere que há palavras com início crescente.
- [ ] **2.** Falham. **3.** Implementar. **4.** `cargo test model` passa.
- [ ] **5.** Rodar o teste ignorado com o modelo e o áudio já baixados no teste descartável; se não existirem mais, baixar de novo.
- [ ] **6. Commit:** `feat: download and run the transcription model`

### Task 5: Fila

**Arquivos:** `transcription/mod.rs`.

**Interfaces, consome:** tarefas 1 a 4 e `TrackReader`. **Produz:**
```rust
#[serde(rename_all = "lowercase")] pub enum Phase { Waiting, Downloading, Transcribing }
#[serde(rename_all = "camelCase")] pub struct Active { pub id: String, pub phase: Phase, pub progress: f64 }
pub trait TranscriptionObserver: Send + Sync {
    fn state_changed(&self, active: Option<&Active>);
    fn library_changed(&self);
    fn notice(&self, message: &str);
}
/// Downloads if needed and loads. Receives the progress and `keep_going`.
pub type Prepare = Box<dyn Fn(&dyn Fn(f64), &dyn Fn() -> bool) -> Result<Box<dyn Engine>, ModelError> + Send>;
impl Transcriber {
    pub fn new(library: Library, observer: Arc<dyn TranscriptionObserver>, prepare: Prepare,
        is_recording: Box<dyn Fn() -> bool + Send + Sync>) -> Self;
    pub fn request(&self, id: &str) -> Result<(), String>;
    pub fn cancel(&self, id: &str);
    pub fn active(&self) -> Option<Active>;
}
```

**Regras:**
- `request` só aceita gravações `Ready`, marca `Pending` e ignora repetidas. Uma já `Done` não é refeita.
- Antes de cada trecho: se cancelada, para; se há gravação em andamento, solta o modelo da memória, passa a `Waiting` e verifica de novo a cada 500 ms.
- O modelo também sai da memória quando a fila esvazia.
- Qualquer erro, inclusive um `panic`, volta o estado para `None`, avisa e segue para a próxima da fila.
- `cancel` volta o estado para `None` e só retorna quando o áudio da gravação estiver fechado, com limite de 10 s.

- [ ] **1. Testes que falham**, com `Engine` e `Prepare` falsos:
  - `transcribes_both_tracks`: resultado `Done`, com falas das duas faixas em ordem, e `active()` volta a `None`.
  - `ignores_repeated_requests`: dois pedidos, um único processamento.
  - `refuses_a_recording_being_converted`: erro "Aguarde a gravação terminar de ser salva."
  - `failure_does_not_stop_the_queue`: a primeira falha, e outra entra em `panic`; ambas ficam `None`, com um aviso cada, e a terceira fica `Done`.
  - `pauses_while_recording`: fica em `Waiting` sem chamar o motor e termina depois.
  - `cancel_allows_deletion`: cancelar no meio e excluir não deixa pasta nem aviso.
  - `silent_recording_is_done_without_lines`: o motor não é chamado.
- [ ] **2.** Falham. **3.** Implementar. **4.** `cargo test transcription` passa.
- [ ] **5. Commit:** `feat: transcribe recordings in a queue`

### Task 6: Comandos e modo automático

**Arquivos:** `commands.rs`, `lib.rs`.

**Interfaces, produz:** comandos `transcribe_recording(id)`, `get_transcript(id) -> Vec<Line>` (agrupadas com `group`) e `get_transcription_state() -> Option<Active>`; evento `transcription-state` com `Option<Active>`.

- [ ] **1.** Criar o `Transcriber` em `setup`, com o modelo em `storage_dir(app)/models/<NAME>`. `prepare` chama `ensure` e `Parakeet::load`; se carregar falhar, chama `remove_damaged` e retorna o erro. `is_recording` usa `app.try_state::<AppState>()`, porque o `Recorder` é criado depois.
- [ ] **2.** Modo automático: com `Automatic`, chamar `request` depois de `convert_or_warn` e, em `finished`, quando a gravação já estiver `Ready` (WAV).
- [ ] **3.** Na abertura: guardar os ids em `Recording` ou `Converting` antes de `recover`. Depois da recuperação, retomar as `Pending` e, no modo automático, pedir também as guardadas que ficaram `Ready`.
- [ ] **4.** `delete_recording` chama `cancel` antes de excluir.
- [ ] **5. Teste que falha**, em `library.rs`, `damaged_transcript_can_be_redone`: com `transcript.json` inválido ou ausente, `load_transcript` retorna erro e o estado volta para `None`. Implementar e passar. `get_transcript` emite `library-changed` nesse caso.
- [ ] **6. Commit:** `feat: expose the transcription to the interface`

### Task 7: Interface

**Arquivos:** criar `use-transcription.ts`, `TranscribeButton.tsx`, `TranscriptView.tsx`; alterar `recording.ts`, `use-settings.ts`, `Settings.tsx`, `RecordingDetail.tsx`.

**Interfaces, produz:**
```ts
type TranscriptionStatus =
  | { phase: "none" | "waiting" | "transcribing" | "done" } | { phase: "downloading"; progress: number };
function useTranscription(recording: Recording, onError: (message: string) => void):
  { status: TranscriptionStatus; lines: TranscriptLine[] | undefined; start: () => void };
```
Uma gravação `pending` que não é a ativa está em `waiting`.

- [ ] **1.** `TranscribeButton`, à direita de "Abrir pasta", com `variant="primary"`. Textos: "Transcrever", "Baixando modelo 34%", "Aguardando", "Transcrevendo" e "Ver Transcrição". Nos três do meio, spinner (`LoaderCircle`) e botão desativado. Desativado também em `converting`; ausente em `failed`.
- [ ] **2.** `TranscriptView`, abaixo de `TrackList`, só em `done`: título "Transcrição", horário com `formatDuration`, "Você" ou "Participantes" e texto selecionável. Sem falas: "Nenhuma fala encontrada".
- [ ] **3.** "Ver Transcrição" rola até essa seção com `scrollIntoView`, suave, exceto com `prefers-reduced-motion`.
- [ ] **4.** Em `Settings`, grupo "Transcrição" no mesmo estilo do formato do arquivo, com o cartão extraído para um componente comum:
  - "Manual": "Você escolhe quando transcrever".
  - "Automática": "Começa quando a gravação termina de ser salva".
  - Abaixo: "Na primeira vez, baixa um modelo de cerca de 670 MB. O áudio não sai deste computador. Modelo Parakeet TDT 0.6B v3, da NVIDIA (CC-BY-4.0)."
  - `save` recebe as configurações completas, para uma opção não apagar a outra.
- [ ] **5.** `pnpm build` limpo.
- [ ] **6. Commit:** `feat: transcribe from the recording screen`

### Task 8: Verificação no app

- [ ] **1.** `pnpm tauri build --no-bundle` e abrir o app.
- [ ] **2.** Conferir e anotar o resultado de cada item: manual em FLAC; automático em FLAC e em WAV; download interrompido e retomado; sem internet; fechar no meio e reabrir; gravar durante uma transcrição; excluir durante uma transcrição.
- [ ] **3.** Anotar a maior versão de `GLIBC_` exigida pelo binário (`objdump -T`) e o tamanho dele.
- [ ] **4.** Em `docs/PENDENCIAS.md`, marcar os itens prontos e acrescentar os testes em Windows, em notebook básico e com reunião longa. No `README.md`, acrescentar a transcrição.
- [ ] **5. Commit:** `docs: update the transcription status`
