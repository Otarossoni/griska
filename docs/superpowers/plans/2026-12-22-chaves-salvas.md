# Chaves salvas: plano de implementação

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Voltar a um provedor já usado sem colar a chave de novo.

**Architecture:** O cofre já guarda uma chave por provedor. Um comando novo diz se há uma, e `check_provider` passa a aceitar a que está salva. `ProviderDialog` escolhe entre a salva e uma digitada.

**Tech Stack:** Rust 1.90, Tauri 2, React 19, Vitest. Nenhuma dependência nova.

**Spec:** `docs/superpowers/specs/2026-12-22-chaves-salvas-design.md`

## Global Constraints

- A chave nunca vai para a interface.
- Textos nos 7 idiomas. Código, comentários e commits em inglês, na `develop`.

## Review Focus

1. Resposta lenta do cofre depois de mudar de provedor: vale a do provedor escolhido.
2. Chave salva que o provedor já não aceita: mostra o erro, e dá para usar outra.
3. Esquecer a chave do provedor em uso: não fica conectado sem chave.
4. Último modelo que saiu da lista: nada vem escolhido.
5. Quem já tem um modelo salvo antes desta versão: ele é lembrado na primeira troca.

### Task 1: Rust

**Files:** Modify `src-tauri/src/commands.rs`, `lib.rs`, `settings.rs`, `summary/mod.rs`.

**Interfaces, produces:** `has_provider_key(provider) -> Result<bool, String>`; `check_provider(provider, key: Option<&str>)`; `Settings::summary_models: BTreeMap<Provider, String>` (`summaryModels`).

- [ ] Testes das configurações, implementar, `cargo test --lib`: PASS.
- [ ] Commit `feat: tell whether a provider has a saved key`.

### Task 2: Interface

**Files:** Modify `ProviderDialog.tsx`, `SummarySettings.tsx`, `use-settings.ts`, `src/i18n/locales/*.ts` (`savedKey`, `useOtherKey`, `forgetKey`); test `SummarySettings.test.tsx`.

- [ ] Testes da spec e do Review Focus, ver falhar, implementar, `pnpm typecheck` e `pnpm test`: PASS.
- [ ] Conferir em um navegador. Atualizar `docs/PENDENCIAS.md`.
- [ ] Commit `feat: keep the key of each provider`.
