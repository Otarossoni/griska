Griska is a desktop app that records meetings and turns speech into text. Everything happens on your computer: your audio and texts are not sent to a server. The one exception is optional: if you connect an AI provider to make summaries, it gets the title and the text of the transcript of each one, never the audio.

**This is a test version**, to try the installers on each system before 0.1.0. Expect bugs, and keep a copy of any recording that matters.

## Download

| System | File |
| --- | --- |
| **Windows** | `Griska_0.0.1_x64-setup.exe` (or the `.msi`) |
| **macOS** 14.6 or newer, Apple Silicon | `Griska_0.0.1_aarch64.dmg` |
| **Ubuntu, Debian** | `Griska_0.0.1_amd64.deb` |
| **Fedora** | `Griska-0.0.1-1.x86_64.rpm` |
| **Arch Linux** | `Griska_0.0.1_x86_64.tar.gz` and `PKGBUILD`, in the same folder. Then run `makepkg -si`. |
| **Other Linux** | `Griska_0.0.1_amd64.AppImage` |

When it first opens, Griska downloads the transcription model (about 670 MB). Other than that, only AI summaries and checking for updates need the internet.

## Highlights

### Recording
- Record your microphone and the computer's sound, on separate tracks
- Pause and resume, name the recording while it happens, or discard it
- Turn the microphone or the computer's sound off for a while, and keep recording the other
- Unplug a device by accident and plug it back in: it is recorded again
- Recover recordings that were interrupted
- Start and stop from the system tray

### First run
- See the transcription model download while you choose and test your microphone and speakers

### Transcription
- Transcribe recordings on your own computer
- Queue several recordings
- Summarize a transcript with AI, using your own OpenAI, Claude, DeepSeek or OpenRouter account and the model you choose. The summary can be saved as Markdown or text.
- Save transcripts and summaries as notes in your Obsidian vault, by hand or automatically.

### Dictation
- Speak and see the text appear at each pause, ready to copy
- Find your latest dictations in the history, and pin the ones you want to keep

### Library and player
- Search, filter, sort and delete many recordings at once
- Mute each track, and change the speed without changing the pitch

### Appearance
- Dark, light, obsidian and graphite themes, or the theme of your system
- Seven languages: English, Portuguese, Spanish, French, German, Italian and Russian
- 12-hour or 24-hour clock

## Good to know

- This is an early version, used mostly on Linux with KDE. On Windows, recording, playback and dictation worked in a first test. GNOME has not been tested.
- On macOS, no part of the app has been tested yet. macOS blocks it the first time, because Apple has not verified it: allow it in System Settings, under Privacy & Security.
- Windows may show a SmartScreen warning, because the installer is not signed.
- The Linux files are built on Ubuntu 24.04 and may not open on older distributions.
- Transcribing uses about 2 GB of memory.
