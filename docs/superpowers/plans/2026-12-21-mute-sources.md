# Ligar e desligar uma fonte durante a gravação: plano de implementação

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Um botão por fonte, que silencia a faixa dela sem parar a gravação.

**Architecture:** Cada faixa da `Session` ganha um `Clock` próprio, cujas pausas são os períodos desligados. O áudio desses períodos vira zeros antes de chegar ao `TrackWriter`. O estado `isMuted` vai em `SourceStatus`, pelo evento `recorder-state` que já existe, e a interface e a bandeja só o leem.

**Tech Stack:** Rust (Tauri), React 19, Tailwind, Vitest. Nenhuma dependência nova.

**Spec:** `docs/superpowers/specs/2026-12-21-mute-sources-design.md`

## Global Constraints

- Nada ouvido com a fonte desligada vai para o disco.
- O tamanho das faixas não muda: as duas terminam iguais.
- Religar usa `at + DEVICE_DELAY` (50 ms), como `Resume`.
- O comando recebe o valor desejado (`muted: bool`), nunca "inverter", para um clique duplo não desfazer.
- Textos nos 7 idiomas. Comentários em inglês, no estilo do código.
- Antes do push: `pnpm typecheck`, `pnpm test` e, em `src-tauri`, `cargo test`.

## Review Focus

- Áudio na fila, captado antes de desligar e gravado depois: deve ser mantido. Captado com a fonte desligada e gravado depois de religar: deve ser zero. Teste na Task 1.
- Bloco que começou com a fonte desligada e terminou com ela ligada: só o fim é gravado. Teste na Task 1.
- Desligar durante a pausa e retomar: a fonte segue desligada. Teste na Task 1.
- Fonte desconectada enquanto desligada: aparece "Desconectado", sem botão. Teste na Task 3.
- Pílula em pé, com cinco botões e dois ícones riscados: não pode ser cortada pela janela de 320 px do Linux. Task 4 aumenta a altura. Conferir no app.

---

### Task 1: Silenciar uma faixa no gravador

**Files:**
- Modify: `src-tauri/src/recorder/session.rs`, `src-tauri/src/recorder/mod.rs`
- Test: os módulos `tests` dos dois arquivos

**Interfaces:**
- Produces:
  ```rust
  // SourceStatus: novo campo, `isMuted` no JSON
  pub is_muted: bool,
  // Recorder. Não faz nada sem gravação.
  pub fn set_muted(&self, kind: TrackKind, muted: bool)
  // Session. Não faz nada se a fonte não existe ou foi perdida.
  pub fn set_muted(&mut self, kind: TrackKind, muted: bool, at: Instant)
  // Session. Troca por zeros o que foi ouvido com a fonte desligada. `at` é o fim do bloco.
  pub fn silence_muted(&mut self, kind: TrackKind, samples: &mut [f32], at: Instant)
  ```

- [ ] **Step 1: Testes que falham.** Em `session.rs`, com blocos de 1 s a 48 kHz, mono, e instantes calculados a partir de `Instant::now()`:
  - `silences_what_was_heard_while_muted`: desliga em 10 s e religa em 20 s. Bloco que termina em 9 s fica intacto, em 15 s vira zeros, e em 20,25 s tem zeros nos primeiros 36.000 samples e som nos últimos 12.000 (tolerância de 1).
  - `mutes_only_one_source`: com o microfone desligado, um bloco do sistema fica intacto e `sources()` traz `is_muted` só no microfone.
  - `does_not_warn_of_a_microphone_turned_off`: pelo ajudante `warnings_after`, microfone com zeros por 2 s, desligado em algum momento → sem avisos.
  - `ignores_a_lost_source`: `lose` e depois `set_muted(.., true, ..)` → `is_muted` falso.

  Em `mod.rs`:
  - `a_muted_source_goes_on_in_silence`: grava, `set_muted(Microphone, true)`, espera o estado mudar, `say(&events, 0.5)`, `stop`. `microphone.wav` só tem zeros, `system.wav` tem som, e os dois têm o mesmo tamanho.
  - `stays_muted_after_a_pause`: `pause`, `set_muted(Microphone, true)`, `resume`, espera 200 ms, `say`, `stop` → `microphone.wav` só tem zeros.
- [ ] **Step 2:** `cd src-tauri && cargo test recorder` → falha de compilação (`set_muted` não existe).
- [ ] **Step 3: Implementar.**
  - `SessionTrack` ganha `heard: Clock` e `was_muted: bool`. `set_muted` chama `heard.pause(at)` ou `heard.resume(at)`. O `Clock` começa no instante em que a `Session` é criada.
  - `silence_muted`: se `!heard.includes(at)`, zera tudo. Senão, zera o que é anterior a `heard.stretch(at)`, com a mesma conta de `Session::last`. Só age se `was_muted`, para não mexer no começo de uma gravação comum.
  - `finish` pula `silence_message` quando `was_muted`.
  - `Command::SetMuted(TrackKind, bool, Instant)`. `Recorder::set_muted` passa `Instant::now()`, e `obey` soma `DEVICE_DELAY` ao religar.
  - `write_event` chama `silence_muted` depois de `includes` e antes de `last`, para o bloco inteiro ainda ter o fim em `at`.
- [ ] **Step 4:** `cargo test` → passa.
- [ ] **Step 5:** Commit `feat: silence one source of the recording in progress`.

### Task 2: Comando e menu da bandeja

**Files:**
- Modify: `src-tauri/src/commands.rs`, `src-tauri/src/lib.rs`, `src-tauri/src/tray.rs`, `src-tauri/src/i18n/mod.rs` e os 7 catálogos

**Interfaces:**
- Consumes: `Recorder::set_muted`, `SourceStatus::is_muted` (Task 1)
- Produces:
  ```rust
  #[tauri::command(async)]
  pub fn mute_source(state: State<'_, AppState>, kind: TrackKind, muted: bool)
  /// `None` se a fonte não está na gravação ou foi perdida.
  pub fn is_source_muted(app: &AppHandle, kind: TrackKind) -> Option<bool>
  pub fn toggle_source_in_background(app: &AppHandle, kind: TrackKind)
  ```
- Textos novos em `Catalog`: `tray_mute_microphone`, `tray_unmute_microphone`, `tray_mute_system`, `tray_unmute_system`.

| | mute_microphone | unmute_microphone | mute_system | unmute_system |
|---|---|---|---|---|
| en | Turn off microphone | Turn on microphone | Turn off system audio | Turn on system audio |
| pt_br | Desligar microfone | Ligar microfone | Desligar áudio do sistema | Ligar áudio do sistema |
| es | Desactivar micrófono | Activar micrófono | Desactivar audio del sistema | Activar audio del sistema |
| fr | Désactiver le micro | Activer le micro | Désactiver l’audio système | Activer l’audio système |
| it | Disattiva microfono | Attiva microfono | Disattiva audio di sistema | Attiva audio di sistema |
| de | Mikrofon ausschalten | Mikrofon einschalten | Systemaudio ausschalten | Systemaudio einschalten |
| ru | Выключить микрофон | Включить микрофон | Выключить системный звук | Включить системный звук |

- [ ] **Step 1:** Criar o comando e registrá-lo em `lib.rs`. `toggle_source_in_background` segue `toggle_pause_in_background`: lê o estado antes e chama o gravador em outra thread.
- [ ] **Step 2:** Pôr os textos nos catálogos.
- [ ] **Step 3:** Na bandeja, itens `microphone` e `system` entre `pause` e `dictate`. Os três só entram no menu quando servem: `pause` durante uma gravação ou um ditado, e cada fonte quando `is_source_muted` é `Some`. `Some(true)` mostra "Ligar" e `Some(false)`, "Desligar".
- [ ] **Step 4:** `cargo test` → passa. A bandeja não tem testes: conferir no app, na Task 5.
- [ ] **Step 5:** Commit `feat: turn a source off from the tray`.

### Task 3: Início e barra de gravação

**Files:**
- Create: `src/components/ui/MuteButton.tsx`, `src/components/layout/RecordingBar.test.tsx`
- Modify: `src/lib/use-recorder.ts`, `src/lib/use-recorder.test.tsx`, `src/components/ui/DeviceIcon.tsx`, `src/features/home/components/Hero.tsx`, `src/features/home/components/HeroSource.tsx`, `src/components/layout/RecordingBar.tsx`, `src/App.test.tsx` (campo novo nos dados), os 7 arquivos de `src/i18n/locales`

**Interfaces:**
- Consumes: comando `mute_source` com `{ kind, muted }` (Task 2)
- Produces:
  ```ts
  // SourceStatus
  isMuted: boolean;
  // Recorder
  setMuted: (kind: keyof AudioSources, muted: boolean) => void;
  // DeviceIcon: riscado quando `isOff`
  // MuteButton
  type MuteButtonProps = { source: SourceStatus; onChange: (muted: boolean) => void; isDisabled: boolean };
  ```
- Textos em `recordingBar`: `turnOff(name)` e `turnOn(name)`, para `aria-label` e `title`. O texto visível "Desligado" é o `t.common.off` que já existe.

| | turnOff | turnOn |
|---|---|---|
| en | `Turn off ${name}` | `Turn on ${name}` |
| pt-BR | `Desligar ${name}` | `Ligar ${name}` |
| es | `Desactivar ${name}` | `Activar ${name}` |
| fr | `Désactiver ${name}` | `Activer ${name}` |
| it | `Disattiva ${name}` | `Attiva ${name}` |
| de | `${name} ausschalten` | `${name} einschalten` |
| ru | `Выключить: ${name}` | `Включить: ${name}` |

- [ ] **Step 1: Testes que falham.**
  - `use-recorder.test.tsx`: `setMuted("microphone", true)` chama `invoke("mute_source", { kind: "microphone", muted: true })`.
  - `RecordingBar.test.tsx`: com o microfone ligado, há um botão "Desligar Microfone", e o clique chama `setMuted("microphone", true)`. Com `isMuted`, o botão é "Ligar Microfone" e aparece "Desligado". Com `isLost` e `isMuted`, aparece "Desconectado" e não há botão.
- [ ] **Step 2:** `pnpm test` → os novos falham.
- [ ] **Step 3: Implementar.**
  - `setMuted` usa `request`, como `pause`.
  - `MuteButton` é um botão só de ícone (`DeviceIcon`), que devolve `null` se a fonte foi perdida.
  - No Início, ele ocupa o lugar do botão "Alterar", à direita. A onda fica apagada com `isMuted`, e "Desligado" substitui o nome do dispositivo.
  - Na barra, ele substitui o ícone à esquerda de cada fonte. "Desligado" substitui o medidor.
- [ ] **Step 4:** `pnpm typecheck && pnpm test` → passa.
- [ ] **Step 5:** Commit `feat: turn a source off while recording`.

### Task 4: Pílula

**Files:**
- Modify: `src/features/pill/Pill.tsx`, `src-tauri/src/pill.rs` (`WINDOW` no Linux)

**Interfaces:**
- Consumes: `SourceStatus.isMuted`, `recordingBar.turnOff/turnOn`, `mute_source`

- [ ] **Step 1:** Nos `controls` da gravação, um `PillButton` por fonte não perdida, antes de Pausar. Clique: `unlessDoubleClick`, e a falha vai para `failNow`, como em `ask` (que passa a aceitar argumentos).
- [ ] **Step 2:** Em `RecordingLevels`, um ícone riscado em `text-warning` para cada fonte desligada, com `title` e texto `sr-only` "Nome: Desligado". O microfone perdido continua como está. As barras mostram a primeira fonte nem perdida nem desligada. Sem nenhuma, ficam paradas.
- [ ] **Step 3:** Em `pill.rs`, `WINDOW` do Linux passa de `(480.0, 320.0)` para `(480.0, 400.0)`. `cargo test pill` → passa.
- [ ] **Step 4:** `pnpm typecheck && pnpm test` → passa.
- [ ] **Step 5:** Commit `feat: turn a source off from the pill`.

### Task 5: Conferir no app e fechar a pendência

**Files:**
- Modify: `docs/PENDENCIAS.md`

- [ ] **Step 1:** Abrir o app e gravar com som nas duas fontes. Desligar e ligar cada uma pelo Início, pela barra, pela pílula (deitada e em pé) e pela bandeja. Todos devem mudar juntos.
- [ ] **Step 2:** Parar e ouvir: silêncio só na faixa e no trecho desligados, com as faixas ainda em sincronia.
- [ ] **Step 3:** Marcar o item com `[x]`. Acrescentar em Gravação a pendência de testar os botões no Windows, com a pílula incluída.
- [ ] **Step 4:** Commit `docs: mark turning a source off as done`.
