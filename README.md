# Griska

Aplicação desktop (Windows e Linux) para gravação de reuniões. Grava o microfone e o áudio do sistema em faixas separadas, em FLAC ou WAV, e permite ouvir, transcrever, renomear e excluir as gravações. Também transforma voz em texto na tela "Ditado". Tudo fica no computador: a transcrição também é feita nele, com um modelo de cerca de 670 MB, baixado na primeira vez que o app é aberto.

O que falta está em [`docs/PENDENCIAS.md`](docs/PENDENCIAS.md).

## Stack

Tauri v2, Rust, React, TypeScript, Vite, Tailwind CSS v4 e Lucide.

## Pré-requisitos

- Node.js 22.12+ e pnpm 10
- Rust 1.90+
- [Dependências de sistema do Tauri](https://v2.tauri.app/start/prerequisites/)

## Comandos

```bash
pnpm install        # instala as dependências
pnpm tauri dev      # executa a aplicação desktop
pnpm dev            # executa só a interface, em http://localhost:1420
pnpm typecheck      # verifica os tipos
pnpm build          # verifica os tipos e gera o frontend em dist/
pnpm tauri build    # gera os instaladores do sistema atual

cd src-tauri
cargo test          # testa o backend
```

## Estrutura

```text
src/
├── components/
│   ├── layout/     # janela, barra de título, sidebar e barra superior
│   └── ui/         # componentes reutilizáveis
├── features/       # telas: home, recordings, dictation e settings
├── lib/            # funções utilitárias e ponte com o Rust
└── styles/         # tokens de design e estilos globais
docs/               # pendências, design e planos
src-tauri/          # backend nativo, permissões, ícones e empacotamento
```

As gravações ficam em uma pasta por reunião, dentro de `recordings/`, na pasta de dados do app:

- Linux: `~/.local/share/com.otarossoni.griska/`
- Windows: `%LOCALAPPDATA%\com.otarossoni.griska\`

Cores, fontes, raios e gradientes ficam em `src/styles/tokens.css`.

Para recriar os ícones: `pnpm tauri icon src-tauri/app-icon.svg`.
