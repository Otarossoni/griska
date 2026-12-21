# Exportar a transcrição em Markdown: plano de implementação

> **Substituído:** este plano gerava o `.md` na exportação de gravações. O usuário pediu uma ação manual na tela da gravação. O design atualizado descreve o que foi feito.

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Cada pasta exportada passa a ter um `transcript.md` ao lado do `transcript.txt`.

**Architecture:** Uma função `as_markdown`, irmã de `as_text`, em `src-tauri/src/export.rs`. O `export_one` grava os dois arquivos na mesma pasta parcial, antes de `finish`. Três textos novos no catálogo de `src-tauri/src/i18n/`.

**Tech Stack:** Rust (Tauri), testes com `cargo test`.

**Spec:** `docs/superpowers/specs/2026-12-21-markdown-export-design.md`

## Global Constraints

- Não muda o `transcript.txt` nem a tela.
- O `.md` só existe quando a gravação tem transcrição (`TranscriptionState::Done`), como o TXT.
- Sem cabeçalho YAML.
- Rótulos no idioma do app, via `tr()`.
- Antes do push: `pnpm typecheck`, `pnpm test` e, em `src-tauri`, `cargo test`. Nenhuma dependência nova.

## Review Focus

- Título ou fala com `*`, `_`, `` ` ``, `[`, `]`, `<` ou `\`: o Markdown mostra o texto igual ao dito. Teste em Task 1, `markdown_escapes_formatting`.
- Transcrição sem falas: a seção mostra o aviso `no_speech`. Teste em Task 1, `markdown_without_speech`.
- Gravação sem transcrição: a pasta não tem nem `.txt` nem `.md`. Já coberto pelos testes de `export`, ajustar a lista de nomes em Task 1.
- Falha ao gravar o `.md`: a pasta parcial é apagada, como hoje. Coberto pelo `and_then` existente, sem teste novo.
- Duração acima de 1 hora: sai `h:mm:ss`, via `format_duration`. Coberto em `copies_the_audio_and_the_transcript`.

---

### Task 1: Gerar o `transcript.md`

**Files:**
- Modify: `src-tauri/src/i18n/mod.rs:303-306` (struct `Catalog`, junto de `speaker_microphone`)
- Modify: `src-tauri/src/i18n/{pt_br,en,de,es,fr,it,ru}.rs` (junto de `no_speech`)
- Modify: `src-tauri/src/export.rs` (constante, `export_one`, nova `as_markdown`, nova `escape_markdown`, testes)
- Modify: `docs/PENDENCIAS.md`

**Interfaces:**
- Produces: `const MARKDOWN_FILE: &str = "transcript.md";`
- Produces: `fn as_markdown(metadata: &Metadata, transcript: &Transcript) -> String`
- Produces: `fn escape_markdown(text: &str) -> String`
- Produces: campos `markdown_date`, `markdown_duration`, `markdown_transcript: &'static str` em `Catalog`

- [ ] **Step 1: Escrever os testes que falham**

Em `copies_the_audio_and_the_transcript`, antes de `export`, pôr a duração:

```rust
library.update(&id, |metadata| metadata.duration_seconds = 3726.0).unwrap();
```

E trocar a lista de nomes, acrescentando a conferência do `.md`:

```rust
assert_eq!(names(&folder), ["microphone.flac", "transcript.md", "transcript.txt"]);
assert_eq!(
    fs::read_to_string(folder.join("transcript.md")).unwrap(),
    "# Reunião 14:30\n\n- **Data:** 2026-12-18 14:30\n- **Duração:** 1:02:06\n\n\
     ## Transcrição\n\n**[0:05] Você:** Bom dia.\n\n\
     **[1:02:05] Participantes:** Até mais.\n"
);
```

Testes novos no mesmo módulo, chamando `as_markdown` direto com um `Metadata` de `add` + `library.list()`:

```rust
#[test]
fn markdown_without_speech() {
    // transcript com lines: vec![]
    assert!(markdown.ends_with("## Transcrição\n\nNenhuma fala encontrada\n"), "{markdown}");
}

#[test]
fn markdown_escapes_formatting() {
    assert_eq!(escape_markdown(r"a*b_c`d[e]f<g\h"), r"a\*b\_c\`d\[e\]f\<g\\h");
    assert_eq!(escape_markdown("Até 22 vezes."), "Até 22 vezes.");
}
```

Num deles, conferir também que um título `*Pauta*` sai como `# \*Pauta\*`.

- [ ] **Step 2: Rodar e ver falhar**

Run: `cd src-tauri && cargo test export::`
Expected: erro de compilação (`as_markdown`, `escape_markdown` não existem).

- [ ] **Step 3: Acrescentar os textos ao catálogo**

Em `Catalog`, depois de `no_speech`, com o comentário `/// Labels of the exported Markdown.`:

| Campo | pt_br | en | de | es | fr | it | ru |
|---|---|---|---|---|---|---|---|
| `markdown_date` | Data | Date | Datum | Fecha | Date | Data | Дата |
| `markdown_duration` | Duração | Duration | Dauer | Duración | Durée | Durata | Длительность |
| `markdown_transcript` | Transcrição | Transcript | Transkript | Transcripción | Transcription | Trascrizione | Расшифровка |

- [ ] **Step 4: Implementar `escape_markdown` e `as_markdown` em `export.rs`, logo abaixo de `as_text`**

`escape_markdown`: põe `\` antes de cada `\`, `*`, `_`, `` ` ``, `[`, `]`, `<`. O `#` fica de fora: título e falas nunca começam uma linha, porque vêm depois de `# ` e de `**[tempo] Quem:** `.

`as_markdown` segue `as_text`: mesma data (extrair o cálculo para uma `fn recorded_date(metadata: &Metadata) -> String` usada pelas duas), mesmos rótulos de quem fala, `format_duration` para o tempo e a duração. Formato exato:

```
# {título escapado}

- **{markdown_date}:** {data}
- **{markdown_duration}:** {duração}

## {markdown_transcript}

**[{tempo}] {quem}:** {fala escapada}
```

Uma linha em branco entre falas. Sem falas, `{no_speech}` no lugar delas. Termina com um único `\n`.

Em `export_one`, gravar o `.md` logo depois do TXT, no mesmo `Some(transcript)`:

```rust
fs::write(partial.join(TRANSCRIPT_FILE), as_text(metadata, transcript))
    .and_then(|()| fs::write(partial.join(MARKDOWN_FILE), as_markdown(metadata, transcript)))
```

Atualizar o comentário do topo do arquivo: "the transcript as text and as Markdown".

- [ ] **Step 5: Rodar e ver passar**

Run: `cd src-tauri && cargo test`
Expected: todos passam.

- [ ] **Step 6: Atualizar `docs/PENDENCIAS.md`**

Trocar `- [ ] Exportar também para Markdown e SRT` por `- [x] Exportar também para Markdown`. No item "Exportar gravações" da seção Gravação, trocar "com o áudio e a transcrição em TXT" por "com o áudio e a transcrição em TXT e em Markdown".

- [ ] **Step 7: Verificar tudo**

Run: `pnpm typecheck && pnpm test && (cd src-tauri && cargo fmt --check && cargo test)`
Expected: sem erros.

- [ ] **Step 8: Commit**

```bash
git add src-tauri/src/export.rs src-tauri/src/i18n docs/PENDENCIAS.md docs/superpowers
git commit -m "feat: export the transcript as Markdown"
```
