# Griska

Aplicação desktop (Windows e Linux) para gravação de reuniões. Estágio atual: fundação técnica e interface da Home. Armazenamento e dispositivos de áudio são lidos do sistema; a gravação ainda não existe.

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
```

## Estrutura

```text
src/
├── components/
│   ├── layout/     # janela, barra de título, sidebar e barra superior
│   └── ui/         # componentes reutilizáveis
├── data/           # gravações (uma fictícia, por enquanto)
├── features/       # telas: home e recordings
├── lib/            # funções utilitárias
└── styles/         # tokens de design e estilos globais
mocks/              # áudio fictício, fora do pacote final
src-tauri/          # backend nativo, permissões, ícones e empacotamento
```

Cores, fontes, raios e gradientes ficam em `src/styles/tokens.css`.

Para recriar os ícones: `pnpm tauri icon src-tauri/app-icon.svg`.
