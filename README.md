# 🎙️ Griska

![Tauri](https://img.shields.io/badge/Tauri-v2-24C8DB?logo=tauri&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-1.90+-000000?logo=rust&logoColor=white)
![React](https://img.shields.io/badge/React-19-61DAFB?logo=react&logoColor=black)
![TypeScript](https://img.shields.io/badge/TypeScript-7-3178C6?logo=typescript&logoColor=white)
![Plataforma](https://img.shields.io/badge/Plataforma-Linux%20%7C%20Windows-lightgrey)

Aplicativo desktop para **gravar reuniões** e **transformar voz em texto**, feito com **Tauri**, **Rust** e **React**.

Tudo acontece no seu computador: o áudio e os textos não são enviados para nenhum servidor. A exceção é opcional: se você conectar um provedor de IA para gerar resumos, ele recebe o título e o texto da transcrição de cada resumo, nunca o áudio.

## ✨ O que faz

- 🔴 **Grava** o microfone e o som do computador
- 📝 **Transcreve** as gravações
- ✨ **Resume** as transcrições com IA, se você conectar a sua conta da OpenAI, do Claude, da DeepSeek ou da OpenRouter
- 🗒️ **Obsidian**: salva as transcrições e os resumos como notas no seu vault, se você conectar um
- 🎤 **Ditado**: você fala e o texto aparece na tela, pronto para copiar
- ⌨️ **Atalhos globais**: grave, pause e dite de qualquer programa, com as teclas que você escolher

Onde o sistema não oferece atalhos globais para aplicativos, crie nele atalhos para `griska --record`, `griska --pause` e `griska --dictate`. Com o Griska aberto, o primeiro e o último iniciam ou terminam, e `--pause` pausa ou retoma.

## 🛠️ Tecnologias

- **Desktop:** [Tauri](https://tauri.app/)
- **Backend:** [Rust](https://www.rust-lang.org/)
- **Interface:** [React](https://react.dev/), [TypeScript](https://www.typescriptlang.org/) e [Tailwind CSS](https://tailwindcss.com/)
- **Build:** [Vite](https://vite.dev/) e [pnpm](https://pnpm.io/)

## 🚀 Como rodar

### Pré-requisitos

- [Git](https://git-scm.com/)
- [Node.js](https://nodejs.org/) 22.12 ou mais novo
- [pnpm](https://pnpm.io/installation) 10, disponível no `PATH`: o Tauri chama o comando `pnpm`, e só `corepack pnpm` não basta. No Windows, instale com `npm install -g pnpm@10`, que não precisa de administrador
- [Rust](https://www.rust-lang.org/tools/install) 1.90 ou mais novo
- [Dependências do Tauri](https://v2.tauri.app/start/prerequisites/) para o seu sistema
- No Linux, também os arquivos de desenvolvimento do ALSA: `libasound2-dev` no Debian e no Ubuntu, `alsa-lib-devel` no Fedora, `alsa-lib` no Arch
- No Linux com Wayland, a `gtk-layer-shell`, para a pílula na tela: `libgtk-layer-shell0` no Debian e no Ubuntu, `gtk-layer-shell` no Fedora e no Arch. Sem ela, o app funciona, mas a pílula fica desligada. Os pacotes do Griska já a instalam

- No Linux com Wayland, para testar os atalhos globais em desenvolvimento, copie `src-tauri/linux/com.otarossoni.griska.desktop` para `~/.local/share/applications`. Os pacotes do Griska já o instalam

### Clonar e executar

```bash
git clone https://github.com/Otarossoni/griska.git
cd griska
pnpm install
pnpm tauri dev
```

A primeira execução demora mais, porque compila o backend. Com o app aberto, ele baixa o modelo de transcrição (cerca de 670 MB), e essa parte precisa de internet. Os resumos com IA também precisam, e o app consulta o GitHub quando você pede para verificar atualizações.

## 📦 Comandos

| Comando            | O que faz                              |
| ------------------ | -------------------------------------- |
| `pnpm tauri dev`   | Abre o app em modo de desenvolvimento  |
| `pnpm tauri build` | Gera os instaladores do sistema atual  |
| `pnpm typecheck`   | Verifica os tipos da interface         |
| `pnpm test`        | Testa a interface                      |
| `pnpm licenses:update` | Atualiza a lista de licenças do app, depois de mudar uma dependência |

Para testar o backend:

```bash
cd src-tauri
cargo test
```

Para testar o app de verdade, com áudio, transcrição e a pílula, num Ubuntu 24.04 isolado, veja [`e2e/README.md`](e2e/README.md).

## 📄 Licença

[GPL-3.0-or-later](LICENSE). Você pode usar, modificar e distribuir o Griska. Quem distribuir uma versão modificada precisa publicar o código dela sob a mesma licença.

As licenças das bibliotecas e do modelo de transcrição estão no app, em Configurações › Licenças.
