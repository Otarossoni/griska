# Avisos no canto da janela: plano de implementação

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Trocar a faixa amarela por caixas no canto inferior direito, com sucesso que some e problema que fica.

**Architecture:** Os quatro comandos de pasta e arquivo devolvem `{ message, isComplete }`. No React, uma lista de avisos em `App.tsx` alimenta um componente `Notices`, feito com `@radix-ui/react-toast`. Quem só tem texto continua chamando a mesma função, e o aviso vira problema.

**Tech Stack:** Rust (Tauri), React 19, Tailwind, Vitest, `@radix-ui/react-toast` 1.3.6 (MIT).

**Spec:** `docs/superpowers/specs/2026-12-21-toast-notices-design.md`

## Global Constraints

- Sucesso some em 5000 ms. Problema não some sozinho (`duration={Infinity}`).
- No máximo 3 avisos. O quarto tira o mais antigo.
- Largura máxima de 360 px, `text-sm`, 16 px da borda, 8 px entre caixas, canto inferior direito.
- Sem animação com `prefers-reduced-motion`.
- Trocar o idioma limpa a lista.
- Depois de adicionar a dependência: `pnpm licenses:update`.
- Antes do push: `pnpm typecheck`, `pnpm test`, `cargo test`.

## Review Focus

- Exportação com algo de fora ("1 de 2…"): aviso de problema, não de sucesso. Teste na Task 1 (`isComplete` falso) e na Task 3.
- Aviso que chega com a janela no Início, nas Configurações ou numa gravação: aparece igual, porque o componente fica no `AppShell`. Coberto pela posição, sem teste.
- Quatro avisos seguidos: só os 3 últimos. Teste na Task 2.
- Leitor de tela: o Radix usa uma região `aria-live`. Problemas com `type="foreground"`, sucessos com `type="background"`. Teste na Task 2.
- Texto longo, como um caminho: quebra em linhas (`break-words`), sem passar de 360 px. Sem teste, conferir no app.

---

### Task 1: Comandos de pasta dizem se deu tudo certo

**Files:**
- Modify: `src-tauri/src/export.rs` (`export`, `Outcome`, testes), `src-tauri/src/backup.rs` (`back_up`, `import`, testes), `src-tauri/src/commands.rs` (os 4 comandos)

**Interfaces:**
- Produces (em `export.rs`):
  ```rust
  #[derive(Debug, Clone, Serialize)]
  #[serde(rename_all = "camelCase")]
  pub struct Report { pub message: String, pub is_complete: bool }
  ```
- `export`, `back_up` e `import` passam a devolver `Result<Report, String>`. `is_complete` é `problems` vazio.
- `export_recordings`, `back_up_recordings`, `import_backup` e `save_markdown` devolvem `Result<Option<Report>, String>`. `save_markdown` sempre com `is_complete: true`.

- [ ] **Step 1:** Em `explains_what_was_left_out` (`export.rs`), trocar `report.contains(..)` por `report.message.contains(..)` e acrescentar `assert!(!report.is_complete);`. Em `copies_the_audio_and_the_transcript`, guardar o retorno e acrescentar `assert!(report.is_complete);`. Em `backup.rs`, acrescentar `assert!(import(&other, &disk).unwrap().is_complete);` no primeiro teste de importação.
- [ ] **Step 2:** `cd src-tauri && cargo test` → falha de compilação (`message`, `is_complete` não existem).
- [ ] **Step 3:** Criar `Report` e mudar as três funções e os quatro comandos.
- [ ] **Step 4:** `cargo test` → passa.
- [ ] **Step 5:** Commit `feat: say whether a copy left something out`.

### Task 2: Componente de avisos

**Files:**
- Create: `src/lib/notices.ts`, `src/components/layout/Notices.tsx`, `src/components/layout/Notices.test.tsx`
- Modify: `src/App.tsx`, `src/components/layout/AppShell.tsx`, `package.json`, arquivos de licença gerados
- Delete: `src/components/layout/NoticeBar.tsx`

**Interfaces:**
- Produces (em `src/lib/notices.ts`):
  ```ts
  export type NoticeKind = "success" | "problem";
  export type Notice = { id: number; kind: NoticeKind; message: string };
  /** Shows a message. Without a kind, it is a problem. */
  export type Notify = (message: string, kind?: NoticeKind) => void;
  export const MAX_NOTICES = 3;
  export const SUCCESS_MS = 5000;
  export function addNotice(notices: Notice[], message: string, kind: NoticeKind): Notice[];
  ```
  `addNotice` dá um `id` crescente e mantém os últimos `MAX_NOTICES`.
- Produces: `Notices({ notices, onDismiss }: { notices: Notice[]; onDismiss: (id: number) => void })`.
- `AppShell` troca `notice` e `onDismissNotice` por `notices: Notice[]` e `onDismissNotice: (id: number) => void`.
- `App.tsx`: `notify: Notify` substitui `setNotice`, e é passado onde hoje vai `setNotice`. `report` chama `notify(message)`.

- [ ] **Step 1:** `pnpm add @radix-ui/react-toast@^1.3.6`, depois `pnpm licenses:update`.
- [ ] **Step 2:** Testes em `Notices.test.tsx`:
  - `addNotice` com 4 mensagens guarda só as 3 últimas, com `id`s distintos.
  - Renderiza um sucesso e um problema: os dois textos aparecem, e cada um tem um botão com o rótulo de `t.window.dismissNotice`.
  - Clicar em fechar chama `onDismiss` com o `id`.
  - Com `vi.useFakeTimers()`, o sucesso chama `onDismiss` depois de 5000 ms, e o problema não.
- [ ] **Step 3:** `pnpm vitest run src/components/layout/Notices.test.tsx` → falha (módulo não existe).
- [ ] **Step 4:** Implementar. Radix: `Toast.Provider` com `swipeDirection="right"`, `Toast.Root` com `duration` de `SUCCESS_MS` ou `Infinity`, `type` `background` ou `foreground`, `onOpenChange(false)` chama `onDismiss`. `Toast.Viewport` fixo em `bottom-4 right-4`, `flex flex-col gap-2`, `w-[360px] max-w-[calc(100vw-2rem)]`, `z-50`. Caixa: `rounded-lg border border-line bg-surface px-3 py-2.5 text-sm shadow-lg`, ícone `CircleCheck` em `text-primary` ou `TriangleAlert` em `text-warning`, texto `break-words text-soft`, botão `X` de 14 px. Animação: `data-[state=open]:animate-in` só com `motion-safe:`.
- [ ] **Step 5:** Ligar no `App.tsx` e no `AppShell`, e apagar `NoticeBar.tsx`. Trocar o idioma chama `setNotices([])`.
- [ ] **Step 6:** `pnpm typecheck && pnpm test` → passa.
- [ ] **Step 7:** Commit `feat: show the notices in the corner of the window`.

### Task 3: Sucesso nas ações de pasta e arquivo

**Files:**
- Modify: `src/lib/use-folder-action.ts`, `src/components/ui/FolderActionButton.tsx`, `src/components/ui/FolderActionButton.test.tsx`, `src/features/recordings/components/RecordingMenu.tsx`, `RecordingMenu.test.tsx`, e os tipos de `onError` e `onNotice` em `SelectionBar.tsx`, `Recordings.tsx`, `RecordingDetail.tsx`, `StorageSettings.tsx`, `Settings.tsx` e em quem os renderiza

**Interfaces:**
- Consumes: `Notify`, `NoticeKind` (Task 2), `Report` (Task 1).
- `useFolderAction(command: FolderCommand, onNotice: Notify)` chama `onNotice(report.message, report.isComplete ? "success" : "problem")`. Um erro continua `onNotice(String(error))`.
- As props que levam a função até lá passam de `(message: string) => void` para `Notify`.

- [ ] **Step 1:** Em `FolderActionButton.test.tsx`: o comando resolve `{ message: "done", isComplete: true }` e `onNotice` recebe `("done", "success")`. Um teste novo com `isComplete: false` espera `("1 de 2", "problem")`. Em `RecordingMenu.test.tsx`, o mesmo ajuste para `"done"`.
- [ ] **Step 2:** `pnpm vitest run src/components/ui src/features/recordings` → falha.
- [ ] **Step 3:** Implementar e ajustar os tipos.
- [ ] **Step 4:** `pnpm typecheck && pnpm test && (cd src-tauri && cargo fmt --check && cargo test)` → passa.
- [ ] **Step 5:** Em `docs/PENDENCIAS.md`, nada muda: não havia item para isso. Commit `feat: show copies that worked as a success`.
