# Griska

Aplicativo desktop em Tauri, Rust e React. O `README.md` explica como rodar, e `docs/PENDENCIAS.md` lista o que falta.

## CI

`.github/workflows/ci.yml` roda a cada push em qualquer branch: testa e compila no Windows, no Ubuntu e no Arch, sem gerar instaladores. Para economizar os minutos do GitHub Actions, junte commits em um só push.

## Lançar uma versão

Uma tag `vX.Y.Z` dispara `.github/workflows/release.yml`, que testa, gera os instaladores e cria uma release em **rascunho**. Se algum sistema falhar, nenhuma release é criada.

**Só crie uma tag quando o usuário pedir uma versão nova.** Terminar uma funcionalidade ou fazer push não é motivo para lançar.

Quando ele pedir:

1. Confirme o número da versão, se ele não disser. Com a última tag como base: correções aumentam o último número, e novidades aumentam o do meio.
2. Na `main`, sem mudanças pendentes, ponha a versão em `package.json`, em `src-tauri/Cargo.toml` e no pacote `griska` de `src-tauri/Cargo.lock`. O `tauri.conf.json` lê a do `package.json`.
3. Rode `.github/scripts/check-version.sh vX.Y.Z`.
4. Se algo mudou, faça o commit `chore: release vX.Y.Z` e o push da `main`. Espere o CI passar.
5. Crie e envie só essa tag: `git tag -a vX.Y.Z -m "Griska vX.Y.Z"` e `git push origin vX.Y.Z`.
6. Acompanhe a execução até o fim e entregue o link do rascunho.

Quem publica o rascunho é o usuário, depois de testar os instaladores. Versões `0.x` saem marcadas como pre-release.

As notas da versão vêm dos commits `feat:` e `fix:` desde a tag anterior, então a primeira linha desses commits é lida por quem usa o app.

Se a execução falhar antes de criar a release, corrija na `main` e pergunte ao usuário antes de apagar e recriar a tag. Nunca mova a tag de uma versão já publicada: lance outra.
