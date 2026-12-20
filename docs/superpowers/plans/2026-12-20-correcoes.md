# Correções de nomes: plano

> **Para agentes:** use superpowers:subagent-driven-development ou superpowers:executing-plans, tarefa por tarefa. Marque os passos com `[x]`.

**Objetivo:** trocar, no texto novo do ditado e da transcrição, os pares "errado → certo" cadastrados pela pessoa.

**Design:** `docs/superpowers/specs/2026-12-20-correcoes-design.md`

**Arquitetura:** um módulo `corrections.rs` com a troca. O ditado a aplica a cada frase e o `Transcriber`, às linhas de `merge`, lendo a lista do `settings.json` no momento, por uma função recebida no construtor. A interface ganha a categoria "Transcrição", com o cartão "Correções".

**Tecnologias:** Rust (serde), React 19, TypeScript, Vitest, Tailwind.

## Limites

- Sem bibliotecas novas. Textos nos 7 idiomas, com as mesmas chaves (`src/i18n/catalogs.test.ts`).
- Textos já salvos não mudam.
- Palavra inteira, sem diferenciar maiúsculas, com acentos contando, em qualquer alfabeto. A pontuação ao redor fica. A mais longa vence. O texto certo entra como foi digitado.
- Antes do push: `pnpm typecheck`, `pnpm test` e, em `src-tauri`, `cargo test`.

## Casos que merecem atenção

- `to_lowercase` pode mudar o número de letras (`İ` vira duas). Nunca usar índices de bytes de um texto passado para minúsculas.
- Um "errado" com espaços a mais ("  Grisca   app ") precisa casar com "Grisca app" no texto, que vem com um espaço entre palavras.
- Um "errado" que é parte de uma palavra maior ("Grisca" em "Griscada") ou que termina antes de uma letra cirílica não pode trocar.
- O "certo" contendo o "errado" ("app → app Griska") não pode trocar de novo o próprio resultado.
- `settings.json` antigo, sem `corrections`, precisa abrir com a lista vazia.

## Tarefas

### 1. A troca

**Arquivos:** criar `src-tauri/src/corrections.rs`. Mudar `src-tauri/src/lib.rs` (`mod corrections;`) e `src-tauri/src/settings.rs`.

**Produz:**
- `#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)] pub struct Correction { pub from: String, pub to: String }`
- `pub fn apply(text: &str, corrections: &[Correction]) -> String`
- `pub type LoadCorrections = dyn Fn() -> Vec<Correction> + Send + Sync;`
- `Settings.corrections: Vec<Correction>`, com padrão vazio. No JSON: `"corrections": [{ "from": "...", "to": "..." }]`.

- [ ] Testes em `corrections.rs`, com `fn pairs(list: &[(&str, &str)]) -> Vec<Correction>`:
  - `replaces_whole_words`: `apply("Grisca e Griscada", [("Grisca","Griska")]) == "Griska e Griscada"`
  - `ignores_case`: `"grisca GRISCA"` vira `"Griska Griska"`
  - `keeps_accents_apart`: `apply("Gríska", [("Griska","X")]) == "Gríska"`
  - `keeps_punctuation`: `"Grisca, (Grisca)."` vira `"Griska, (Griska)."`
  - `works_in_cyrillic`: `apply("гриска гриски", [("Гриска","Griska")]) == "Griska гриски"`
  - `replaces_several_words`: `apply("abre o pull request", [("pull request","PR")]) == "abre o PR"`, e `("  pull   request ","PR")` dá o mesmo
  - `longest_wins`: com `[("pull","X"), ("pull request","PR")]`, `"pull request"` vira `"PR"`
  - `first_repeated_wins`: `[("Grisca","Griska"), ("grisca","Outro")]` dá `"Griska"`
  - `ignores_empty_sides`: `[("", "X"), ("Grisca", "  ")]` não muda o texto
  - `does_not_replace_its_own_result`: `apply("app", [("app","app Griska")]) == "app Griska"`
  - `changes_letters_of_other_lengths`: `apply("İstanbul", [("i̇stanbul","Istambul")]) == "Istambul"`
- [ ] Teste em `settings.rs`: `old_settings_have_no_corrections` (JSON sem o campo dá `corrections` vazio), e `round_trips_corrections`.
- [ ] Rode `cargo test corrections settings`. Esperado: falha de compilação, porque `corrections` não existe.
- [ ] Implemente. O algoritmo:
  1. Prepare a lista: `from` sem espaços nas pontas e com um espaço entre as palavras (`split_whitespace().join(" ")`). Descarte os pares com `from` vazio ou `to.trim()` vazio. Mantenha só o primeiro de cada `from`, comparando letra a letra sem maiúsculas. Ordene do `from` mais longo para o mais curto, em letras.
  2. Guarde cada `from` em minúsculas, como `Vec<char>`.
  3. Percorra `text` como `Vec<char>`. Numa posição `i` que começa palavra (`i == 0` ou `!chars[i-1].is_alphanumeric()`), tente cada `from`: avance `j` a partir de `i`, juntando `chars[j].to_lowercase()` num buffer, até o buffer ter o tamanho do `from`. Casa se o buffer for igual ao `from` e `j` terminar palavra (`j == len` ou `!chars[j].is_alphanumeric()`). Assim, letras que mudam de tamanho em minúsculas (`İ`) também casam. Se casar, escreva `to` e continue em `j`. Senão, copie a letra.
- [ ] Rode `cargo test`. Esperado: tudo passa.
- [ ] Commit: `feat: replace words with a list of corrections`.

### 2. Aplicar no ditado e na transcrição

**Arquivos:** `src-tauri/src/dictation/mod.rs`, `src-tauri/src/transcription/mod.rs`, `src-tauri/src/commands.rs`.

**Consome:** `corrections::apply`, `LoadCorrections` e `Settings.corrections`, da tarefa 1.

- [ ] Testes:
  - Em `dictation/mod.rs`, o `Setup` recebe a lista dos testes. Teste `corrects_each_phrase`: com o motor falso devolvendo `"Grisca"` e a lista `[("Grisca","Griska")]`, o observador recebe o texto `"Griska"`.
  - Em `transcription/mod.rs`, teste `corrects_the_lines`: com o `FakeEngine` devolvendo `"Grisca."` e a lista `[("Grisca","Griska")]`, `lines(id)` traz `"Griska."`.
  - Os demais testes passam `Box::new(Vec::new)`.
- [ ] Rode `cargo test`. Esperado: falha de compilação nos construtores.
- [ ] Mude os construtores:
  - `Dictation::new(observer, open, load, is_recording, corrections: Box<LoadCorrections>)`. Em `write`, chame `(self.corrections)()` a cada frase e envie `corrections::apply(text, &list)`. Ler a cada frase faz uma mudança valer na frase seguinte.
  - `Transcriber::new(library, observer, download, prepare, repair, is_recording, corrections: Box<LoadCorrections>)`. Em `transcribe`, aplique às `text` das linhas de `merge` antes de salvar. Não mude `plain_text`, `merge` nem a detecção de eco, que comparam palavras do modelo.
  - Em `commands.rs`, passe aos dois `Box::new(move || settings::load(&path).corrections)`, com uma cópia de `settings_path` para cada um.
- [ ] Rode `cargo test`. Esperado: tudo passa.
- [ ] Commit: `feat: correct dictations and transcripts`.

### 3. Tela de correções

**Arquivos:** criar `src/features/settings/components/CorrectionSettings.tsx` e `CorrectionSettings.test.tsx`. Mudar `src/lib/use-settings.ts`, `src/features/settings/Settings.tsx` e os 7 arquivos em `src/i18n/locales/`.

**Consome:** o campo `corrections` do JSON, da tarefa 1.

**Produz:**
- `export type Correction = { from: string; to: string };` e `corrections: Correction[]` em `Settings`, em `use-settings.ts`.
- `CorrectionSettings({ corrections, onChange }: { corrections: Correction[] | undefined; onChange: (next: Correction[]) => void })`.
- Categoria `"transcription"` em `categories`, depois de `"recording"`.

Textos em `pt-BR` (os outros 6 idiomas traduzidos, com as mesmas chaves):
- `settings.categories.transcription`: `{ title: "Transcrição", description: "Ajustes do texto do ditado e das gravações." }`
- `settings.corrections`: `{ title: "Correções", help: "Troca palavras que o modelo escreve errado, no ditado e nas gravações novas.", from: "Como sai", to: "Como deve ficar", add: "Adicionar correção", remove: "Excluir correção", repeated: "Já existe uma correção para esta palavra. Vale a primeira.", empty: "Nenhuma correção." }`

- [ ] Testes em `CorrectionSettings.test.tsx`, montando como em `TitlePatternRow.test.tsx`:
  - `adds_a_row`: clicar em "Adicionar correção" mostra uma linha vazia com o foco em "Como sai", sem chamar `onChange`.
  - `saves_on_leaving_the_field`: digitar "Grisca" e "Griska" e sair do campo chama `onChange([{ from: "Grisca", to: "Griska" }])`. Enter também salva.
  - `removes_a_row`: o botão "Excluir correção" chama `onChange` sem a linha.
  - `warns_repeated`: com `[{from:"Grisca",to:"A"},{from:" grisca ",to:"B"}]`, o aviso aparece só na segunda linha.
  - `keeps_partial_rows`: uma linha só com "Como sai" é salva como está, porque o Rust a ignora.
- [ ] Rode `pnpm test CorrectionSettings`. Esperado: falha, porque o componente não existe.
- [ ] Implemente. Uma `SettingsCard` com título, ajuda e uma linha por correção: dois campos de texto (`maxLength` 100, `spellCheck={false}`), uma seta entre eles e o botão de excluir com ícone `Trash2` do `lucide-react`. Rascunho local, salvo ao sair do campo ou com Enter, como `TitlePatternRow`. O aviso compara `from` sem espaços nas pontas e sem maiúsculas. Siga os tokens e as classes dos campos de `TitlePatternRow`.
- [ ] Em `Settings.tsx`, mostre `<CorrectionSettings corrections={settings?.corrections} onChange={(corrections) => save({ corrections })} />` para `"transcription"`.
- [ ] Rode `pnpm typecheck` e `pnpm test`. Esperado: tudo passa, inclusive `catalogs.test.ts`.
- [ ] Commit: `feat: edit the corrections in the settings`.

### 4. Conferir e documentar

- [ ] Com `pnpm tauri dev`: cadastrar "Grisca → Griska", ditar uma frase com "Grisca", transcrever uma gravação curta e conferir a troca. Reabrir o app e conferir que a lista continua.
- [ ] Marcar o item em `docs/PENDENCIAS.md` com `[x]` e uma linha curta. Mudar o estado do design para "feito".
- [ ] Commit: `docs: mark the corrections as done`.
