# 🎙️ Griska

![Tauri](https://img.shields.io/badge/Tauri-v2-24C8DB?logo=tauri&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-1.90+-000000?logo=rust&logoColor=white)
![React](https://img.shields.io/badge/React-19-61DAFB?logo=react&logoColor=black)
![TypeScript](https://img.shields.io/badge/TypeScript-7-3178C6?logo=typescript&logoColor=white)
![Platform](https://img.shields.io/badge/Platform-Linux%20%7C%20Windows%20%7C%20macOS-lightgrey)

A desktop app that **records meetings** and **turns speech into text**, made with **Tauri**, **Rust** and **React**.

Everything happens on your computer: your audio and texts are not sent to a server. The one exception is optional: if you connect an AI provider to make summaries, it gets the title and the text of the transcript of each one, never the audio.

## ✨ What it does

- 🔴 **Records** your microphone and the computer's sound
- 📝 **Transcribes** the recordings
- ✨ **Summarizes** the transcripts with AI, if you connect your OpenAI, Claude, DeepSeek or OpenRouter account
- 🗒️ **Obsidian**: saves the transcripts and the summaries as notes in your vault, if you connect one
- 🎤 **Dictation**: you speak and the text appears on the screen, ready to copy
- ⌨️ **Global shortcuts**: record, pause and dictate from any program, with the keys you choose

Where the system does not offer global shortcuts to apps, create shortcuts in it for `griska --record`, `griska --pause` and `griska --dictate`. With Griska open, the first and the last one start or finish, and `--pause` pauses or resumes.

## 🛠️ Technologies

- **Desktop:** [Tauri](https://tauri.app/)
- **Backend:** [Rust](https://www.rust-lang.org/)
- **Interface:** [React](https://react.dev/), [TypeScript](https://www.typescriptlang.org/) and [Tailwind CSS](https://tailwindcss.com/)
- **Build:** [Vite](https://vite.dev/) and [pnpm](https://pnpm.io/)

## 🚀 How to run

### Requirements

- [Git](https://git-scm.com/)
- [Node.js](https://nodejs.org/) 22.12 or newer
- [pnpm](https://pnpm.io/installation) 10, available in the `PATH`: Tauri calls the `pnpm` command, so `corepack pnpm` alone is not enough. On Windows, install it with `npm install -g pnpm@10`, which does not need an administrator
- [Rust](https://www.rust-lang.org/tools/install) 1.90 or newer
- [Tauri's dependencies](https://v2.tauri.app/start/prerequisites/) for your system
- On Linux, also the ALSA development files: `libasound2-dev` on Debian and Ubuntu, `alsa-lib-devel` on Fedora, `alsa-lib` on Arch
- On Linux with Wayland, `gtk-layer-shell`, for the pill on the screen: `libgtk-layer-shell0` on Debian and Ubuntu, `gtk-layer-shell` on Fedora and Arch. Without it, the app works, but the pill stays off. Griska's packages already install it
- On Linux with Wayland, to try the global shortcuts in development, copy `src-tauri/linux/com.otarossoni.griska.desktop` to `~/.local/share/applications`. Griska's packages already install it

### Clone and run

```bash
git clone https://github.com/Otarossoni/griska.git
cd griska
pnpm install
pnpm tauri dev
```

The first run takes longer, because it compiles the backend. Once open, the app downloads the transcription model (about 670 MB), which needs the internet. AI summaries need it too, and the app contacts GitHub when you ask it to check for updates.

## 📦 Commands

| Command                | What it does                                                    |
| ---------------------- | --------------------------------------------------------------- |
| `pnpm tauri dev`       | Opens the app in development mode                               |
| `pnpm tauri build`     | Builds the installers for the current system                    |
| `pnpm typecheck`       | Checks the types of the interface                               |
| `pnpm test`            | Tests the interface                                             |
| `pnpm licenses:update` | Updates the app's list of licenses, after changing a dependency |

To test the backend:

```bash
cd src-tauri
cargo test
```

To test the real app, with audio, transcription and the pill, in an isolated Ubuntu 24.04, see [`e2e/README.md`](e2e/README.md).

## 📄 License

[GPL-3.0-or-later](LICENSE). You can use, modify and distribute Griska. Whoever distributes a modified version must publish its code under the same license.

The licenses of the libraries and of the transcription model are in the app, in Settings › Licenses.
