# Abas Sobre e Licenças: plano

**Objetivo:** terminar as configurações com as abas Sobre e Licenças, e publicar o Griska sob a GPL-3.0-or-later.

**Design:** `docs/superpowers/specs/2026-12-19-sobre-e-licencas-design.md`

**Arquitetura:** `updates.rs` consulta as releases e compara as versões. Os links abrem por um comando que só aceita destinos fixos. Um script em Node grava `src/features/settings/licenses.json`, carregado só ao abrir a aba.

## Limites

- Sem bibliotecas novas no app. Textos nos 7 idiomas.
- A interface continua sem acesso à internet e não escolhe endereços.
- A consulta só acontece com um clique.

## Casos que merecem atenção

- `0.10.0` é mais nova que `0.9.0`, e `1.0.0` é mais nova que `1.0.0-beta`.
- Uma tag que não é versão, um rascunho ou uma lista vazia não contam como atualização nem como erro.
- O limite de consultas do GitHub (403) é um erro, não "versão mais recente".
- Mudar só a versão do Griska não pode invalidar a lista de licenças.
- Sair da aba durante a consulta não pode causar erro.

## Tarefas

### 1. Atualizações e links no Rust

Arquivos: `updates.rs`, `commands.rs`, `lib.rs`, `i18n/*.rs`.

- [x] Testes: comparação de versões, rascunho, lista vazia, tag inválida e JSON inválido.
- [x] `updates::newer(current: &str, releases: &[u8]) -> io::Result<Option<String>>`.
- [x] Comandos `check_for_updates() -> Option<String>` e `open_link(link)`, com `repository` e `releases`.

### 2. Licença do Griska

- [x] `LICENSE` oficial, e `GPL-3.0-or-later` no `package.json`, `Cargo.toml`, `tauri.conf.json` e README.

### 3. Lista de licenças

Arquivos: `scripts/licenses.mjs`, `scripts/licenses/`, `src/features/settings/licenses.json`, `licenses.test.ts`.

- [x] Teste: o resumo dos arquivos de lock confere, e todo item tem um texto.
- [x] `pnpm licenses:update` gera `{ lockHash, texts: string[], items: { name, version, license, text }[] }`.

### 4. Abas

Arquivos: `Settings.tsx`, `AboutSettings.tsx`, `LicensesSettings.tsx`, `locales/*.ts`.

- [x] Testes de Sobre: não consulta sem clique, versão nova, sem versão nova e erro.
- [x] Testes de Licenças: busca, busca sem resultado e abertura do texto.
- [x] Remover Privacidade e corrigir a descrição de Integrações.

### 5. Conferir

- [x] `pnpm typecheck`, `pnpm test`, `pnpm build` e `cargo test`.
- [x] Olhar as duas abas em execução.
- [x] Atualizar `docs/PENDENCIAS.md` e o `CLAUDE.md`, com o comando da lista.
