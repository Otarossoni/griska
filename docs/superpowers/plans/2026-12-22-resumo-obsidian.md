# Resumo no Obsidian: plano de implementação

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Enviar o resumo de uma gravação ao Obsidian como uma nota própria, com as mesmas funções da transcrição e envio automático independente.

**Architecture:** `obsidian.rs` passa a receber um `NoteKind`, que decide o conteúdo, o nome, o identificador, o modelo e o campo do `Metadata` que guarda a nota. O fluxo de envio, substituição e pendência continua um só. Na interface, o hook, o botão e as perguntas da transcrição são reaproveitados na aba Resumo.

**Tech Stack:** Rust 1.90, Tauri 2, React 19, Radix, Vitest. Nenhuma dependência nova.

**Spec:** `docs/superpowers/specs/2026-12-22-resumo-obsidian-design.md`

## Global Constraints

- Nenhuma nota é substituída sem `replace: true`, que só vem da confirmação da pessoa.
- `obsidian_summary_auto` começa `false`. `obsidian_auto` continua `true` e só vale para a transcrição.
- Identificadores: `griska_id:` na transcrição e `griska_summary_id:` no resumo.
- Nome do resumo: `{nome da nota da transcrição} - {tr().summary_name}`.
- Gravações e configurações salvas antes desta versão continuam abrindo: campos novos com valor padrão.
- Os testes atuais do Obsidian mudam só na chamada. O resultado esperado da transcrição não muda.
- Textos nos 7 idiomas: `src-tauri/src/i18n/*.rs` e `src/i18n/locales/*.ts`.
- Código e comentários em inglês, no estilo dos arquivos vizinhos. Commits em inglês, na `develop`, terminando com `Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>`.

## Review Focus

1. Só o resumo automático ligado, com transcrições pendentes de antes: elas não são enviadas (Tarefa 3).
2. Gravação chamada "X - Resumo" ao lado de uma "X" com resumo: nenhuma nota toma o lugar da outra (Tarefa 2).
3. Modelo do resumo copiado de uma nota da transcrição, já com `griska_id`: a nota não fica com o identificador da outra (Tarefa 1).
4. Nota da transcrição movida, apagada ou em outro vault: o resumo é enviado sem link quebrado (Tarefa 2).
5. "Gerar de novo" com a nota já enviada e editada: a edição continua lá (Tarefa 3).

## Antes de começar

Há mudanças sem commit em `export.rs`, `i18n/mod.rs`, `openai.rs` e `SummaryView.tsx`. A Tarefa 1 usa `summary_title`, que está nelas. Faça o commit delas primeiro.

---

### Task 1: O modelo de nota aceita o resumo

**Files:**
- Modify: `src-tauri/src/note_template.rs` (`Values`, `render`, `fill_property`, `value`)
- Modify: `src-tauri/src/obsidian.rs` (`templated_text`, só a construção de `Values`)
- Test: `src-tauri/src/note_template.rs`

**Interfaces:**
- Produces:

```rust
pub struct Values<'a> {
    pub title: &'a str,
    pub date: Option<DateTime<FixedOffset>>,
    /// The variable that `content` takes the place of: `transcript` or `summary`.
    pub variable: &'a str,
    /// Markdown.
    pub content: &'a str,
    pub heading: &'a str,
    /// The ones that the note always has, as `name: value`.
    pub properties: &'a [String],
    /// Names of properties of the app that the template must not bring.
    pub reserved: &'a [&'a str],
}
```

- [ ] **Step 1: Escrever os testes que falham**, com um auxiliar `render_summary(template)` que usa `variable: "summary"`, `content: "Texto.\n"`, `heading: "Resumo"`, `properties: ["griska_summary_id: \"a\""]` e `reserved: ["griska_id", "griska_summary_id", "transcript"]`:

```rust
#[test]
fn fills_the_summary() {
    assert_eq!(
        render_summary("# {{title}}\n\n{{summary}}\n\nFim"),
        "---\ngriska_summary_id: \"a\"\n---\n# Pauta\n\nTexto.\n\nFim\n"
    );
    assert!(render_summary("Olá").ends_with("Olá\n\n## Resumo\n\nTexto.\n"));
}

#[test]
fn the_other_variable_stays_as_it_is() {
    assert!(render_summary("{{summary}} {{transcript}}").ends_with("Texto. {{transcript}}\n"));
}

#[test]
fn a_template_never_brings_an_id_of_the_app() {
    let note = render_summary("---\ngriska_id: \"b\"\ntranscript: \"[[x]]\"\nmood: ok\n---\n{{summary}}");
    assert_eq!(note, "---\nmood: ok\ngriska_summary_id: \"a\"\n---\nTexto.\n");
}
```

- [ ] **Step 2: Rodar** `cargo test --lib note_template` em `src-tauri`. Expected: não compila, porque `Values` não tem os campos.
- [ ] **Step 3: Implementar.** A transcrição passa `variable: "transcript"`, `properties: [griska_id]` e `reserved: ["griska_id"]`. Assim, uma propriedade `transcript` que a pessoa já tenha no modelo da transcrição continua como está. Dentro de uma propriedade, nem `transcript` nem `summary` são preenchidos.
- [ ] **Step 4: Rodar** `cargo test --lib note_template` e `cargo test --lib obsidian`. Expected: PASS, sem mudar o esperado de nenhum teste antigo.
- [ ] **Step 5: Commit** `refactor: let a note template take a summary`

---

### Task 2: Enviar a nota do resumo

**Files:**
- Modify: `src-tauri/src/library.rs` (`Metadata`, importação que limpa `obsidian`, criação)
- Modify: `src-tauri/src/obsidian.rs`
- Modify: `src-tauri/src/export.rs` (`summary_title` e `summary_body` passam a `pub(crate)`)
- Modify: `src-tauri/src/commands.rs` (só para compilar: `NoteKind::Transcript`)
- Test: `src-tauri/src/obsidian.rs`, `src-tauri/src/library.rs`

**Interfaces:**
- Consumes: `Values` da Tarefa 1; `Library::load_summary(&self, id) -> Option<Summary>`.
- Produces:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NoteKind { Transcript, Summary }

pub struct Target { pub vault: PathBuf, pub folder: String, pub template: Option<PathBuf>, pub summary_template: Option<PathBuf> }

pub fn send(library: &Library, target: &Target, kind: NoteKind, id: &str, replace: bool) -> Result<Sending, SendError>;
pub fn existing_note(metadata: &Metadata, kind: NoteKind) -> Option<PathBuf>;
// Metadata, with #[serde(default)]:
pub obsidian_summary: Option<ObsidianNote>,
impl Metadata {
    pub fn note(&self, kind: NoteKind) -> Option<&ObsidianNote>;
    pub fn note_mut(&mut self, kind: NoteKind) -> &mut Option<ObsidianNote>;
}
```

- [ ] **Step 1: Escrever os testes que falham** em `obsidian.rs`. `add_summary(&setup, id)` salva um resumo com visão geral `Texto $1.`, uma seção `Decisões` e o item `Lançar`:

```rust
#[test]
fn writes_the_note_of_the_summary() {
    // Only the summary goes: the transcript was never sent.
    assert_eq!(setup.send_summary(&id, false).unwrap(), SENT);
    assert_eq!(names(&setup.folder()), ["2026-12-21 Pauta - Resumo.md"]);
    let note = fs::read_to_string(setup.note("2026-12-21 Pauta - Resumo.md")).unwrap();
    assert!(note.contains("title: \"Resumo - Pauta\"\n"));
    assert!(note.contains(&format!("griska_summary_id: \"{id}\"\n")));
    assert!(!note.contains("transcript:"));
    assert!(note.ends_with("---\n\nTexto \\$1.\n\n## Decisões\n\n- Lançar\n"));
}
```

  Os outros, um por comportamento:
  - `links_to_the_transcript`: envia a transcrição e depois o resumo. A nota contém `transcript: "[[Griska/2026-12-21 Pauta]]"`.
  - `leaves_out_a_link_that_would_break`: com a nota da transcrição apagada e, em outro caso, enviada a outro vault, a nota do resumo não contém `transcript:`.
  - `the_two_notes_do_not_mix`: a gravação A, "Pauta", tem resumo, e a B se chama "Pauta - Resumo". Envia o resumo de A e a transcrição de B. São dois arquivos, o segundo com ` (2)`, e `existing_note` de cada uma aponta para o seu.
  - `asks_before_replacing_a_summary`: o segundo envio dá `Sending::Exists { renames: false }` e mantém o texto editado. Com `replace`, troca o texto e continua com um arquivo só.
  - `renames_the_summary_with_the_recording`: depois de renomear a gravação, dá `Exists { renames: true }`. Com `replace`, só resta o nome novo.
  - `without_a_summary_nothing_is_written`: dá `SendError::Library(LibraryError::NotFound)`, e a pasta não é criada.
  - `the_summary_has_its_own_template`: `summary_template` com `{{summary}}` é usado no resumo, e a transcrição continua com o dela.

  Em `library.rs`: um `metadata.json` sem `obsidianSummary` abre com `None`, e uma gravação importada volta com `obsidian_summary: None`.
- [ ] **Step 2: Rodar** `cargo test --lib obsidian`. Expected: não compila, porque `NoteKind` não existe.
- [ ] **Step 3: Implementar.** O link usa o caminho relativo ao vault, sem `.md` e sempre com `/`. É omitido se o caminho tiver `[`, `]`, `#`, `^` ou `|`. O corpo vem de `summary_body` com `escape` e quebras de linha retiradas. `id_in` e `unrecorded_note` recebem o nome da propriedade do tipo. No resumo com modelo, `reserved` é `griska_id`, `griska_summary_id` e `transcript`.
- [ ] **Step 4: Rodar** `cargo test --lib`. Expected: PASS.
- [ ] **Step 5: Commit** `feat: write the summary as a note of its own`

---

### Task 3: Envio automático e comandos

**Files:**
- Modify: `src-tauri/src/settings.rs`
- Modify: `src-tauri/src/obsidian.rs` (`mark_pending`, `send_pending`)
- Modify: `src-tauri/src/commands.rs` (`notes_target`, `automatic_notes`, `transcribed`, `SummaryEvents::saved`, `send_to_obsidian`, `open_in_obsidian`)
- Test: `src-tauri/src/settings.rs`, `src-tauri/src/obsidian.rs`

**Interfaces:**
- Consumes: `NoteKind`, `Target` e `send` da Tarefa 2.
- Produces:

```rust
// Settings (camelCase in JSON)
pub obsidian_summary_template: Option<PathBuf>, // None
pub obsidian_summary_auto: bool,                // false

pub fn mark_pending(library: &Library, kind: NoteKind, id: &str, vault: &Path) -> Result<(), LibraryError>;
/// Only of `kinds`, the ones that the user wants to send without asking.
pub fn send_pending(library: &Library, target: &Target, kinds: &[NoteKind]) -> Option<String>;

#[tauri::command(async)] pub fn send_to_obsidian(app, state, id: &str, kind: NoteKind, replace: bool) -> Result<Sending, String>;
#[tauri::command(async)] pub fn open_in_obsidian(state, id: &str, kind: NoteKind) -> Result<bool, String>;
```

- [ ] **Step 1: Escrever os testes que falham:**
  - `settings.rs`: um arquivo só com `{"obsidianAuto":true}` abre com `obsidian_summary_auto == false` e `obsidian_summary_template == None`.
  - `sends_only_the_kinds_that_the_user_wants`: transcrição e resumo pendentes. Com `&[NoteKind::Summary]`, só a nota do resumo existe, e `metadata.obsidian` continua `Pending`. O contrário também.
  - `the_transcript_goes_before_its_summary`: os dois pendentes e os dois tipos pedidos. A nota do resumo tem o link.
  - `a_new_summary_does_not_touch_a_note_already_sent`: envia o resumo, edita a nota, salva outro resumo e chama `mark_pending` e `send_pending`. O texto editado continua lá.
  - `a_pending_summary_that_is_gone_waits`: pendente sem `summary.json`. `send_pending` dá `None` e não escreve nada.
  - `a_summary_waits_for_the_vault`: com `disconnect()`, devolve a mensagem de vault não encontrado. Depois de `reconnect()`, a nota é criada.
- [ ] **Step 2: Rodar** `cargo test --lib obsidian settings` (um filtro por vez). Expected: não compila.
- [ ] **Step 3: Implementar.** `automatic_notes` devolve também os tipos ligados, e `None` quando não há nenhum. `SummaryEvents::saved` emite `summary-saved` **primeiro**. Depois, com a opção ligada, marca como pendente e chama `send_notes_later`. Um erro ao marcar vira `notice`. O resumo já está salvo nesse ponto.
- [ ] **Step 4: Rodar** `cargo test --lib` e `cargo clippy --lib`. Expected: PASS, sem avisos novos.
- [ ] **Step 5: Commit** `feat: send summaries to Obsidian by themselves when asked to`

---

### Task 4: Botões na aba Resumo

**Files:**
- Create: `src/components/ui/ObsidianButton.tsx`, `src/features/recordings/components/NoteQuestions.tsx`
- Modify: `src/lib/recording.ts`, `src/lib/use-obsidian-note.ts`, `TranscriptToolbar.tsx`, `SummaryView.tsx`, `RecordingDetail.tsx`
- Test: `src/features/recordings/RecordingDetail.test.tsx`

**Interfaces:**
- Consumes: os comandos da Tarefa 3, com `kind: "transcript" | "summary"`.
- Produces:

```ts
export type NoteKind = "transcript" | "summary";
// Recording
obsidianSummary?: Recording["obsidian"];
export function useObsidianNote(recording: Recording, kind: NoteKind, vault: string | null, onNotice: Notify): ObsidianNote | undefined;
export function ObsidianButton(props: { note: ObsidianNote }): JSX.Element;   // enviar ou abrir
export function SendAgainItem(props: { note: ObsidianNote }): JSX.Element | null; // filho do ExportMenu
export function NoteQuestions(props: { note: ObsidianNote | undefined }): JSX.Element; // os dois ConfirmDialog
```

- [ ] **Step 1: Atualizar os testes atuais** para esperar `kind: "transcript"` em `send_to_obsidian` e `open_in_obsidian`, e **escrever os novos**, na aba Resumo:
  - `sends only the summary`: clicar em "Send to Obsidian" chama uma vez `send_to_obsidian` com `{ id: "a", kind: "summary", replace: false }`.
  - `opens the note of the summary`: com `obsidianSummary` enviada, o botão é "Open in Obsidian", e o comando recebe `kind: "summary"`. A aba da transcrição continua com "Send to Obsidian".
  - `asks before replacing the note of the summary`: a resposta `exists` abre a pergunta, e confirmar envia `{ id: "a", kind: "summary", replace: true }`.
  - `a summary goes to Obsidian without a provider`: com `provider: null` e um resumo salvo, o botão aparece.
  - `no summary, nothing to send`: sem resumo, a aba não tem "Send to Obsidian".
- [ ] **Step 2: Rodar** `npx vitest run RecordingDetail`. Expected: FAIL nos novos e nos que esperam `kind`.
- [ ] **Step 3: Implementar.** O botão fica no topo do cartão, entre "Gerar de novo" e "Exportar". O de `TranscriptToolbar` passa a ser o mesmo componente, sem mudar de aparência.
- [ ] **Step 4: Rodar** `npx vitest run RecordingDetail TranscriptToolbar` e `pnpm typecheck`. Expected: PASS.
- [ ] **Step 5: Commit** `feat: send a summary to Obsidian from its tab`

---

### Task 5: Configurações e textos

**Files:**
- Modify: `src/lib/use-settings.ts`, `IntegrationSettings.tsx`, `src/i18n/locales/*.ts`
- Test: `src/features/settings/components/IntegrationSettings.test.tsx`

**Interfaces:**
- Consumes: `obsidianSummaryTemplate: string | null` (padrão `null`) e `obsidianSummaryAuto: boolean` (padrão `false`), da Tarefa 3; `choose_obsidian_template`, sem mudança.

Textos em pt-BR, a traduzir nos outros 6:

| Chave | Texto |
|---|---|
| `help` | Salve as transcrições e os resumos como notas no seu vault. |
| `cloudHelp` | Se o vault for sincronizado com a nuvem, as notas também serão. |
| `template` | Modelo da transcrição |
| `summaryTemplate` | Modelo do resumo |
| `variables.summary` | Resumo. Sem esta tag, ele vai para o fim da nota |
| `auto` / `autoHelp` | Enviar transcrições automaticamente / Cria a nota quando a transcrição termina. |
| `summaryAuto` / `summaryAutoHelp` | Enviar resumos automaticamente / Cria a nota quando o resumo fica pronto. |

- [ ] **Step 1: Escrever os testes que falham:**
  - `each kind is sent alone or not`: ligar "Send summaries automatically" salva só `{ obsidianSummaryAuto: true }`, e desligar "Send transcripts automatically" salva só `{ obsidianAuto: false }`.
  - `the summary has its own template`: escolher salva `{ obsidianSummaryTemplate: "/v/T/Summary.md" }`, e "Use default" salva `{ obsidianSummaryTemplate: null }`.
  - `explains the tag of each template`: a ajuda do modelo do resumo mostra `{{summary}}` e não `{{transcript}}`.
- [ ] **Step 2: Rodar** `npx vitest run IntegrationSettings`. Expected: FAIL nos três. O teste antigo "explains the tags and the cloud only when asked to" já é instável: confira se uma falha dele é a de sempre.
- [ ] **Step 3: Implementar.** A linha do modelo vira um componente local, `TemplateRow`, usado duas vezes. Ordem: vault, pasta, modelo da transcrição, modelo do resumo, envio das transcrições, envio dos resumos.
- [ ] **Step 4: Rodar** `npx vitest run --retry 3` e `pnpm typecheck`. Expected: PASS.
- [ ] **Step 5: Commit** `feat: choose what goes to Obsidian by itself`

---

### Task 6: Documentos e conferência

**Files:**
- Modify: `README.md`, `docs/PENDENCIAS.md`, `docs/NOTAS-v0.1.0.md`

- [ ] **Step 1: Atualizar os textos.**
  - `README.md`: "salva as transcrições e os resumos como notas no seu vault, se você conectar um".
  - `docs/PENDENCIAS.md`: marcar "Enviar o resumo ao Obsidian" e trocar a descrição para "o resumo vira uma nota própria, com link para a da transcrição". Acrescentar o resumo ao item de teste no Windows e no macOS.
  - `docs/NOTAS-v0.1.0.md`: uma linha sobre transcrições e resumos no Obsidian.
- [ ] **Step 2: Rodar em paralelo** `pnpm typecheck`, `npx vitest run --retry 3` e `cargo test` em `src-tauri`. Expected: PASS.
- [ ] **Step 3: Conferir no app, em um vault de teste:**
  1. Enviar só o resumo: uma nota, sem link.
  2. Enviar a transcrição e reenviar o resumo: a pergunta aparece, e o link abre a nota certa.
  3. Só o envio automático dos resumos ligado: transcrever não cria nota, e gerar o resumo cria uma.
  4. Editar a nota e gerar de novo: a edição continua lá.
  5. Renomear a pasta do vault, gerar um resumo, desfazer e reabrir o app: a nota aparece.
- [ ] **Step 4: Commit** `docs: tell that summaries go to Obsidian too`
