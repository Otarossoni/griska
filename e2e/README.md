# Testes no app real

`app.e2e.mjs` usa o Griska compilado, com o Rust e o áudio de verdade, como uma pessoa usaria: grava, transcreve com o modelo, toca, renomeia e exclui com F2 e Del, desliga e liga cada fonte, desconecta e reconecta o microfone no meio, dita, troca as configurações, reabre o app, passa pelo onboarding e grava pela pílula.

Roda num Ubuntu 24.04 dentro do Distrobox. Cada execução tem tela (Xvfb), servidor de áudio (PipeWire) e dados próprios, então nada do computador é tocado: nem a biblioteca, nem as configurações, nem as placas de som. O microfone e os alto-falantes são virtuais, e a fala vem do `espeak-ng`.

Não cobre a bandeja, os atalhos globais, a pílula no Wayland nem o Windows.

## Montar o container

Uma vez só. Precisa do `distrobox` e do Docker ou do Podman.

```bash
distrobox create --name griska-e2e --image docker.io/library/ubuntu:24.04 \
  --home ~/.local/share/griska-e2e/home --volume "$PWD:/repo:ro" --no-entry
distrobox enter griska-e2e -- bash -lc '
  sudo apt-get update && sudo apt-get install -y --no-install-recommends build-essential curl \
    ca-certificates git file pkg-config libssl-dev libasound2-dev libayatana-appindicator3-dev \
    librsvg2-dev libwebkit2gtk-4.1-dev libgtk-layer-shell-dev webkit2gtk-driver xvfb xauth \
    dbus-x11 pipewire pipewire-pulse wireplumber pulseaudio-utils espeak-ng ffmpeg
  curl -fsSL https://nodejs.org/dist/v22.20.0/node-v22.20.0-linux-x64.tar.xz | \
    (mkdir -p ~/.local/node && tar -xJ -C ~/.local/node --strip-components=1)
  curl -fsSL https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain 1.90.0
  export PATH=$HOME/.local/node/bin:$HOME/.cargo/bin:$PATH
  npm i -g pnpm@10.18.3
  cargo install tauri-driver --version 2.1.0 --locked
  git clone /repo ~/griska'
```

Para testar a transcrição sem baixar o modelo, copie-o para `~/.local/share/griska-e2e/home/model-cache/`, com a pasta `parakeet-tdt-0.6b-v3-int8` dentro.

## Rodar

```bash
distrobox enter griska-e2e -- bash -lc '
  export PATH=$HOME/.local/node/bin:$HOME/.cargo/bin:$PATH
  cd ~/griska && git pull && pnpm install --frozen-lockfile && pnpm tauri build --debug --no-bundle
  /repo/e2e/run.sh'
```

Com `KEEP_RUN=1`, a pasta da execução fica em `~/e2e-run.*`, com os registros do app, do PipeWire e do `tauri-driver`.
