# Griska

Aplicativo desktop em Tauri, Rust e React. O `README.md` explica como rodar, e `docs/PENDENCIAS.md` lista o que falta.

## Branches e CI

Desenvolva na `develop`. A `main` só recebe o que está pronto, quando o usuário pedir: `git switch main`, `git merge --ff-only develop` e push. Depois, volte para a `develop`.

O GitHub Actions é gratuito enquanto o repositório for público. Se ele voltar a ser privado, os minutos são limitados, o Windows conta em dobro e o macOS, 10 vezes. O CI roda assim:

- **Push na `develop`:** não roda nada no GitHub. Antes dele, rode aqui `pnpm typecheck`, `pnpm test` e, em `src-tauri`, `cargo test`.
- **Push na `main`:** `.github/workflows/ci.yml` testa e compila no Windows, no Ubuntu e no Arch, sem gerar instaladores. Mudanças só em documentação não contam.
- **Botão "Run workflow" do CI, na página do Actions:** faz o mesmo em qualquer branch. Sugira ao usuário quando a mudança mexer em código próprio do Windows, que não dá para testar aqui.
- **Botão "Run workflow" do macOS (`macos.yml`):** é a única forma de testar e compilar no macOS. Fica separado porque o GitHub muitas vezes não tem máquina livre. Sugira quando a mudança mexer em código próprio do macOS. Se `macos-15` não pegar máquina em 15 minutos, tente `macos-15-intel`, que tem outra fila, mas só compila os testes.

## Licenças

O Griska é GPL-3.0-or-later. Só adicione uma dependência com licença compatível. Depois de mudar qualquer uma, rode `pnpm licenses:update`: sem isso, o `pnpm test` falha. Ao atualizar o `ort-sys`, confira também a versão do ONNX Runtime, que é escrita à mão em `scripts/licenses.mjs`, e o texto em `scripts/licenses/onnxruntime.txt`.

## Lançar uma versão

Uma tag `vX.Y.Z` dispara `.github/workflows/release.yml`, que testa, gera os instaladores e cria uma release em **rascunho**. Se algum sistema falhar, nenhuma release é criada. O macOS fica de fora: para juntar o `.dmg`, o usuário roda `macos.yml` com a tag, depois que o rascunho existir. Quando o arquivo entrar, acrescente a linha do macOS à tabela de downloads: macOS 14.6 ou mais novo, Apple Silicon, `Griska_X.Y.Z_aarch64.dmg`.

**Só crie uma tag quando o usuário pedir uma versão nova.** Terminar uma funcionalidade ou fazer push não é motivo para lançar.

Quando ele pedir:

1. Confirme o número da versão, se ele não disser. Com a última tag como base: correções aumentam o último número, e novidades aumentam o do meio.
2. Na `develop`, sem mudanças pendentes, ponha a versão em `package.json`, em `src-tauri/Cargo.toml` e no pacote `griska` de `src-tauri/Cargo.lock`. O `tauri.conf.json` lê a do `package.json`.
3. Rode `.github/scripts/check-version.sh vX.Y.Z`.
4. Se algo mudou, faça o commit `chore: release vX.Y.Z`. Leve a `develop` para a `main`, com push das duas, e espere o CI passar.
5. Na `main`, crie e envie só essa tag: `git tag -a vX.Y.Z -m "Griska vX.Y.Z"` e `git push origin vX.Y.Z`.
6. Acompanhe a execução até o fim.
7. Reescreva as notas do rascunho, como explicado abaixo, salve sem publicar e entregue o link.

Quem publica o rascunho é o usuário, depois de testar os instaladores. Versões `0.x` saem marcadas como pre-release.

### Notas da versão

São em inglês e para quem usa o app. O `.github/scripts/release-notes.sh` gera só o ponto de partida: a tabela de downloads e os commits `feat:` e `fix:` desde a tag anterior. No rascunho:

- Mantenha a tabela de downloads no topo.
- Junte os commits em poucos itens, separados por área (Recording, Transcription, Dictation, Library and player, Appearance). Tire os que só interessam a quem programa.
- Termine com "Good to know": limites conhecidos e sistemas ainda não testados.
- Confira no código o que for afirmar. Use `docs/NOTAS-v0.1.0.md` como modelo: é o texto pronto para a primeira versão, a atualizar com o que mudar até lá.

Se a execução falhar antes de criar a release, corrija, leve a correção para a `main` e pergunte ao usuário antes de apagar e recriar a tag. Nunca mova a tag de uma versão já publicada: lance outra.
