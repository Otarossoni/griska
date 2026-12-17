# 🎙️ Griska

![Tauri](https://img.shields.io/badge/Tauri-v2-24C8DB?logo=tauri&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-1.90+-000000?logo=rust&logoColor=white)
![React](https://img.shields.io/badge/React-19-61DAFB?logo=react&logoColor=black)
![TypeScript](https://img.shields.io/badge/TypeScript-7-3178C6?logo=typescript&logoColor=white)
![Plataforma](https://img.shields.io/badge/Plataforma-Linux%20%7C%20Windows-lightgrey)

Aplicativo desktop para **gravar reuniões** e **transformar voz em texto**, feito com **Tauri**, **Rust** e **React**.

Tudo acontece no seu computador: o áudio e os textos não são enviados para nenhum servidor.

## ✨ O que faz

- 🔴 **Grava** o microfone e o som do computador
- 📝 **Transcreve** as gravações
- 🎤 **Ditado**: você fala e o texto aparece na tela, pronto para copiar

## 🛠️ Tecnologias

- **Desktop:** [Tauri](https://tauri.app/)
- **Backend:** [Rust](https://www.rust-lang.org/)
- **Interface:** [React](https://react.dev/), [TypeScript](https://www.typescriptlang.org/) e [Tailwind CSS](https://tailwindcss.com/)
- **Build:** [Vite](https://vite.dev/) e [pnpm](https://pnpm.io/)

## 🚀 Como rodar

### Pré-requisitos

- [Git](https://git-scm.com/)
- [Node.js](https://nodejs.org/) 22.12 ou mais novo
- [pnpm](https://pnpm.io/installation) 10
- [Rust](https://www.rust-lang.org/tools/install) 1.90 ou mais novo
- [Dependências do Tauri](https://v2.tauri.app/start/prerequisites/) para o seu sistema
- No Linux, também os arquivos de desenvolvimento do ALSA: `libasound2-dev` no Debian e no Ubuntu, `alsa-lib-devel` no Fedora, `alsa-lib` no Arch

### Clonar e executar

```bash
git clone https://github.com/Otarossoni/griska.git
cd griska
pnpm install
pnpm tauri dev
```

A primeira execução demora mais, porque compila o backend. Com o app aberto, ele baixa o modelo de transcrição (cerca de 670 MB), e só essa parte precisa de internet.

## 📦 Comandos

| Comando            | O que faz                              |
| ------------------ | -------------------------------------- |
| `pnpm tauri dev`   | Abre o app em modo de desenvolvimento  |
| `pnpm tauri build` | Gera os instaladores do sistema atual  |
| `pnpm typecheck`   | Verifica os tipos da interface         |

Para testar o backend:

```bash
cd src-tauri
cargo test
```
