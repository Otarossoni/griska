# Tela da gravação: abas, busca e exportar. Plano de implementação

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Abas Transcrição e Áudio abaixo do player, busca com Ctrl+F na transcrição, menu Exportar (Markdown e Texto) e barra fina do player ao rolar.

**Architecture:** O Rust ganha `save_transcript(id, format)`. No React, um hook puro `useTranscriptSearch` calcula as ocorrências. `TranscriptView` destaca e rola até elas. Um componente `TranscriptToolbar` traz a busca e o menu, e um `MiniPlayer` aparece quando o `Player` sai de vista. `RecordingDetail` organiza tudo em abas com `@radix-ui/react-tabs`.

**Tech Stack:** Rust (Tauri), React 19, Tailwind 4, Vitest, `@radix-ui/react-tabs` 1.2.6 (MIT), `@radix-ui/react-dropdown-menu` (já no app).

**Spec:** `docs/superpowers/specs/2026-12-21-recording-tabs-search-design.md`

## Global Constraints

- Não mudar `Player`, `TrackList`, cabeçalho nem o visual das falas. Componentes novos usam os tokens e as classes que o app já usa (`Button`, menus de `RecordingMenu`, `bg-surface-translucent`, `border-line`).
- Nenhum texto "em breve". Sem aba Resumo.
- Abas só quando `transcription.lines` existe. A aberta ao entrar é a Transcrição.
- Busca ignora maiúsculas e acentos (`normalize("NFD")` sem `\p{M}`). Pular não mexe no áudio.
- Textos novos nos 7 idiomas.
- Depois de adicionar a dependência: `pnpm licenses:update`.
- Antes do push: `pnpm typecheck`, `pnpm test`, `cargo test`.

## Review Focus

- Termo com acento ou maiúscula diferente da fala: acha do mesmo jeito. Teste na Task 2.
- Termo que aparece duas vezes na mesma fala: duas ocorrências, cada uma destacada. Teste na Task 2 e na Task 3.
- Termo com caracteres de regex (`.`, `(`, `+`): busca literal, sem quebrar. Teste na Task 2.
- Uma letra que vira duas na normalização (como `ﬁ`): o destaque não pode sair deslocado. A comparação é feita por caractere da fala, normalizando cada um. Teste na Task 2.
- Ctrl+F com o foco num campo de texto, como o título em edição: abre a busca do mesmo jeito. Sem teste, conferir no app.

---

### Task 1: Salvar a transcrição em Markdown ou texto

**Files:**
- Modify: `src-tauri/src/export.rs`, `src-tauri/src/commands.rs`, `src-tauri/src/lib.rs`, `src-tauri/src/i18n/{mod,pt_br,en,de,es,fr,it,ru}.rs`, `src/lib/use-folder-action.ts`

**Interfaces:**
- Produces (em `export.rs`):
  ```rust
  #[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
  #[serde(rename_all = "camelCase")]
  pub enum TranscriptFormat { Markdown, Text }
  impl TranscriptFormat { pub fn extension(self) -> &'static str } // "md", "txt"
  pub fn save_transcript(library: &Library, id: &str, format: TranscriptFormat, file: &Path) -> Result<(), LibraryError>;
  pub fn transcript_file_name(title: &str, id: &str, format: TranscriptFormat) -> String;
  ```
  Substituem `save_markdown` e `markdown_file_name`.
- Comando `save_transcript(window, state, id: &str, format: TranscriptFormat) -> Result<Option<Report>, String>`, no lugar de `save_markdown`. Filtro do diálogo "Markdown" ou "Text".
- Textos: `markdown_saved` vira `transcript_saved` ("Transcrição salva: {file}."), `markdown_not_saved` vira `transcript_not_saved`, `markdown_choose_file` vira `transcript_choose_file`.
- `FolderCommand`: `"save_markdown"` vira `"save_transcript"`.

- [ ] **Step 1:** Em `export.rs`, renomear os testes de Markdown para usar `save_transcript(.., TranscriptFormat::Markdown, ..)` e `transcript_file_name(.., TranscriptFormat::Markdown)` (`"a-b- c.md"`). Teste novo `saves_the_transcript_as_text`: com a transcrição de `saves_the_transcript_as_markdown`, `TranscriptFormat::Text` grava exatamente o que `as_text` gera, e `transcript_file_name("A", "id", TranscriptFormat::Text)` é `"A.txt"`.
- [ ] **Step 2:** `cd src-tauri && cargo test export::` → falha de compilação.
- [ ] **Step 3:** Implementar, trocar o comando, registrar em `lib.rs`, renomear os textos e o `FolderCommand`. Em `RecordingDetail.tsx`, a chamada passa a ser `start({ id, format: "markdown" })`, até a Task 4.
- [ ] **Step 4:** `cargo test && cd .. && pnpm typecheck && pnpm test` → passa.
- [ ] **Step 5:** Commit `feat: save the transcript as Markdown or text`.

### Task 2: Achar o termo nas falas

**Files:**
- Create: `src/lib/transcript-search.ts`, `src/lib/transcript-search.test.ts`

**Interfaces:**
- Produces:
  ```ts
  /** Where the term is, in the original text of a line. */
  export type Hit = { line: number; start: number; end: number };
  export function findHits(texts: string[], term: string): Hit[];
  export function useTranscriptSearch(texts: string[]): {
    term: string; setTerm: (term: string) => void;
    hits: Hit[]; current: number; // -1 without hits
    next: () => void; previous: () => void; clear: () => void;
  };
  ```
  `findHits` com termo vazio ou só espaços devolve `[]`. Mudar o termo volta `current` para 0. `next` e `previous` dão a volta.

- [ ] **Step 1:** Testes de `findHits`:
  - `findHits(["Reunião de pauta"], "reuniao")` → `[{ line: 0, start: 0, end: 7 }]`.
  - `findHits(["a ba BA"], "ba")` → duas ocorrências, `start` 2 e 5.
  - `findHits(["custa 1.5 (mil)"], "1.5 (")` → uma, `start` 6. `findHits(["x"], "(")` → `[]`, sem erro.
  - `findHits(["ﬁm do ﬁm"], "fim")` → `start` 0 e 7, `end` 1 e 8 (a ligadura é um caractere da fala).
  - `findHits(["a"], "  ")` → `[]`.
  Testes do hook com `renderHook` do React Testing Library se o projeto tiver, senão com um componente de teste: `next` três vezes com 2 ocorrências volta a 1, `previous` a partir de 0 vai à última, `setTerm` volta `current` a 0, `clear` zera o termo.
- [ ] **Step 2:** `pnpm vitest run src/lib/transcript-search.test.ts` → falha (módulo não existe).
- [ ] **Step 3:** Implementar. Normalizar cada caractere da fala separadamente (`[...text]`), guardando o índice original de cada caractere normalizado. Comparar com `indexOf` na string normalizada, sem regex, e traduzir de volta para índices da fala.
- [ ] **Step 4:** Rodar → passa.
- [ ] **Step 5:** Commit `feat: find a term in the transcript`.

### Task 3: Destacar e rolar até as ocorrências

**Files:**
- Modify: `src/features/recordings/components/TranscriptView.tsx`, `TranscriptView.test.tsx`

**Interfaces:**
- Consumes: `Hit` (Task 2).
- `TranscriptView` perde `isSavingMarkdown`, `onSaveMarkdown` e o cabeçalho com `.md`, que vão para a Task 4. Ganha `hits: Hit[]` e `current: number`.
- Ocorrências em `<mark data-hit={index}>`, com `bg-warning/25 text-foreground rounded-xs`. A atual com `bg-warning/70 text-background`. Quando `current` muda, a atual chama `scrollIntoView({ block: "center" })` (sem `smooth` com `prefers-reduced-motion`).

- [ ] **Step 1:** Testes: com `hits` de duas ocorrências na mesma fala, há dois `mark` com os textos certos, e só o de `current` tem `aria-current="true"`. Clicar num `mark` ainda toca a fala. Mudar `current` chama `scrollIntoView` no novo `mark` (espiar `Element.prototype.scrollIntoView`). Tirar o teste do botão `.md`.
- [ ] **Step 2:** `pnpm vitest run src/features/recordings/components/TranscriptView.test.tsx` → falha.
- [ ] **Step 3:** Implementar.
- [ ] **Step 4:** Rodar → passa.
- [ ] **Step 5:** Commit `feat: highlight the terms found in the transcript`.

### Task 4: Barra da transcrição, abas e barra fina

**Files:**
- Create: `src/features/recordings/components/TranscriptToolbar.tsx`, `TranscriptToolbar.test.tsx`, `src/features/recordings/components/MiniPlayer.tsx`, `MiniPlayer.test.tsx`
- Modify: `src/features/recordings/RecordingDetail.tsx`, `src/i18n/locales/*.ts`, `package.json`, licenças geradas

**Interfaces:**
- Consumes: `useTranscriptSearch` (Task 2), `TranscriptView` com `hits` e `current` (Task 3), `"save_transcript"` com `{ id, format }` (Task 1).
- `TranscriptToolbar({ search, onExport, isExporting, inputRef })`:
  - `search` é o retorno de `useTranscriptSearch`.
  - `onExport: (format: "markdown" | "text") => void`.
  - Campo com `aria-label` e placeholder `texts.search.placeholder`. Contagem em `aria-live="polite"`: `texts.search.count(current + 1, total)` ou `texts.search.none`. Botões ↑ e ↓ (`ChevronUp`, `ChevronDown`) com `aria-label`, desativados sem ocorrências.
  - Enter chama `next`, Shift+Enter `previous`, Esc `clear`.
  - "Exportar" é um `DropdownMenu` no estilo do `RecordingMenu`, com "Markdown (.md)" e "Texto (.txt)".
- `MiniPlayer({ player, levels, durationSeconds, isLocked, isVisible })`: barra com play e pause, `SeekBar` baixa e o tempo. Fica escondida (`aria-hidden`, `invisible`) quando `isVisible` é falso.
- `RecordingDetail`:
  - `IntersectionObserver` sobre o `Player` decide `isVisible`.
  - Abas com `@radix-ui/react-tabs`, `defaultValue="transcript"`, no estilo das abas de Configurações se existirem, senão texto `text-muted` com sublinhado `border-primary` na ativa.
  - Ctrl+F (ou Cmd+F) em `window` muda para a aba Transcrição e foca o campo, com `preventDefault`.
  - A barra da transcrição fica `sticky`, logo abaixo do `MiniPlayer`.
- Textos em `t.recording`: `tabs: { transcript, audio }`, `search: { placeholder, count(n, total), none, previous, next }`, `export: { label, markdown, text }`. O antigo `transcript.saveMarkdown` sai.

- [ ] **Step 1:** `pnpm add @radix-ui/react-tabs@^1.2.6`, depois `pnpm licenses:update`.
- [ ] **Step 2:** Testes de `TranscriptToolbar`: digitar chama `setTerm`. Enter chama `next`, Shift+Enter `previous`, Esc `clear`. A contagem mostra "1 of 2" em inglês ou "No results". Os botões ficam desativados sem ocorrências. Escolher "Text (.txt)" chama `onExport("text")`. Testes de `MiniPlayer`: com `isVisible` falso, tem `aria-hidden="true"`. Com verdadeiro, o botão de tocar chama `player.toggle`.
- [ ] **Step 3:** `pnpm vitest run src/features/recordings` → falha.
- [ ] **Step 4:** Implementar os dois componentes, os textos e a organização do `RecordingDetail`.
- [ ] **Step 5:** `pnpm typecheck && pnpm test && (cd src-tauri && cargo fmt --check && cargo test)` → passa.
- [ ] **Step 6:** Em `docs/PENDENCIAS.md`, trocar o item do `.md` por `- [x] Exportar a transcrição em Markdown ou texto, pelo menu Exportar da aba Transcrição` e acrescentar `- [x] Buscar na transcrição com Ctrl+F`. Commit `feat: organize the recording in tabs, with search`.
