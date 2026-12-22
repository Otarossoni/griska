# OpenRouter como provedor: plano de implementação

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Gerar resumos com qualquer modelo do OpenRouter que sirva, com uma lista fácil de percorrer.

**Architecture:** `summary/openrouter.rs` cuida do pedido, da resposta e dos erros, com o que já existe em `summary/common.rs`. `Select` ganha uma busca opcional, que `ModelSelect` liga em listas longas.

**Tech Stack:** Rust 1.90, `ureq`, Tauri 2, React 19, Radix, Vitest. Nenhuma dependência nova.

**Spec:** `docs/superpowers/specs/2026-12-22-openrouter-design.md`

## Global Constraints

- Todo pedido de resumo leva `provider.data_collection: "deny"`.
- Nenhum nome de modelo no código.
- O texto de um erro da API nunca vai para a tela nem para o log.
- Textos nos 7 idiomas. Código, comentários e commits em inglês, na `develop`.

## Review Focus

1. Erro com status 200: vira a mensagem certa (Tarefa 1).
2. Modelo sem empresa que aceite a privacidade: manda trocar de modelo (Tarefa 1).
3. A lista chega com o menu já aberto: a busca aparece sem fechar o menu (Tarefa 2).
4. Busca sem resultado: diz isso, e Enter não escolhe nada (Tarefa 2).
5. Rolar a lista dentro da janela de conexão funciona (Tarefa 2, no navegador).

### Task 1: Cliente do OpenRouter

**Files:** Create `src-tauri/src/summary/openrouter.rs`; modify `summary/mod.rs`, `secrets.rs` (`"openrouter"`), `commands.rs` (`Link::OpenRouterKeys`, `Link::OpenRouterPricing`), `i18n/*.rs` (`summary_no_host`).

**Interfaces, produces:** `Provider::OpenRouter` (`"openrouter"` em JSON); `SummaryError::NoHost`, com `needs_model`; `list_models(key)`; `summarize(key, model, title, lines)`.

- [ ] Testes: pedido inteiro, resposta, lista e a tabela de erros da spec.
- [ ] Ver falhar, implementar, `cargo test --lib`: PASS.
- [ ] Commit `feat: ask OpenRouter for a summary`.

### Task 2: Busca no menu de modelos

**Files:** Modify `src/components/ui/Select.tsx` (`search?: { label: string; empty: string }`), `ModelSelect.tsx`, `src/i18n/locales/*.ts` (`searchModel`, `noModels`); test `src/components/ui/Select.test.tsx`.

- [ ] Testes: filtra por palavras, Enter escolhe o primeiro, lista vazia, setas, e a busca que aparece com o menu aberto.
- [ ] Ver falhar, implementar, conferir em um navegador.
- [ ] Commit `feat: search in a long list of models`.

### Task 3: Interface do provedor

**Files:** Modify `src/lib/use-summary.ts`, `src/i18n/locales/*.ts`; test `SummarySettings.test.tsx`.

- [ ] Teste: conectar o OpenRouter, com o aviso e os links dele.
- [ ] Commit `feat: connect OpenRouter in the settings`.

### Task 4: Documentação e verificação

- [ ] `README.md`, `docs/NOTAS-v0.1.0.md` e `docs/PENDENCIAS.md` citam o OpenRouter.
- [ ] `cargo test`, `cargo clippy`, `cargo fmt --check`, `pnpm typecheck`, `pnpm test`.
- [ ] Commit `docs: tell that OpenRouter makes summaries too`.
