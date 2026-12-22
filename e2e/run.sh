#!/usr/bin/env bash
# Runs the real app against e2e/app.e2e.mjs, inside the Ubuntu container described in e2e/README.md.
# Each run has its own display, audio server and data, so nothing of the host is touched.
set -euo pipefail

E2E_DIR=$(cd "$(dirname "$0")" && pwd)
export APP=${APP:-$HOME/griska/src-tauri/target/debug/griska}
MODEL_CACHE=${MODEL_CACHE:-$HOME/model-cache}
RUN=$(mktemp -d "$HOME/e2e-run.XXXX")
export E2E_RUN=$RUN

export XDG_RUNTIME_DIR=$RUN/runtime XDG_DATA_HOME=$RUN/data XDG_CONFIG_HOME=$RUN/config
export XDG_CACHE_HOME=$RUN/cache
mkdir -p "$XDG_RUNTIME_DIR" "$XDG_DATA_HOME" "$XDG_CONFIG_HOME" "$XDG_CACHE_HOME"
chmod 700 "$XDG_RUNTIME_DIR"
# The host's display and audio stay out of it.
unset WAYLAND_DISPLAY DBUS_SESSION_BUS_ADDRESS PULSE_SERVER
# English, as the tests read the texts of the screen.
export LANG=en_US.UTF-8 LANGUAGE=en_US LC_ALL=
export DISPLAY=:99 GDK_BACKEND=x11 LIBGL_ALWAYS_SOFTWARE=1 WEBKIT_DISABLE_DMABUF_RENDERER=1

# A model already downloaded, so that the transcription can be tested offline.
if [[ -d $MODEL_CACHE ]]; then
  mkdir -p "$XDG_DATA_HOME/com.otarossoni.griska/models"
  cp -al "$MODEL_CACHE/." "$XDG_DATA_HOME/com.otarossoni.griska/models/"
fi

# The tests stop at once, transcribe when they ask and turn the pill on themselves.
mkdir -p "$XDG_CONFIG_HOME/com.otarossoni.griska"
echo '{"confirmStop":false,"transcription":"manual","pillMode":"busy","pillPosition":"bottom-right","shortcuts":false}' \
  >"$XDG_CONFIG_HOME/com.otarossoni.griska/settings.json"

# Instead of the programs of the system, which are not here. Keeps what the app asked to open.
mkdir -p "$RUN/bin"
printf '#!/bin/sh\necho "$1" >>"%s/opened"\n' "$RUN" >"$RUN/bin/xdg-open"
chmod +x "$RUN/bin/xdg-open"
export PATH="$RUN/bin:$PATH"

PIDS=()
cleanup() {
  for pid in "${PIDS[@]}"; do kill "$pid" 2>/dev/null || true; done
  wait 2>/dev/null || true
  [[ ${KEEP_RUN:-} == 1 ]] || rm -rf "$RUN"
}
trap cleanup EXIT

# Only the virtual devices: the sound cards of the host stay with the host. Before 90-enable-all.lua,
# which would already have opened them.
mkdir -p "$XDG_CONFIG_HOME/wireplumber/main.lua.d" "$XDG_CONFIG_HOME/wireplumber/bluetooth.lua.d"
echo 'alsa_monitor.enabled = false' >"$XDG_CONFIG_HOME/wireplumber/main.lua.d/80-no-alsa.lua"
echo 'bluez_monitor.enabled = false' >"$XDG_CONFIG_HOME/wireplumber/bluetooth.lua.d/80-no-bluez.lua"

Xvfb :99 -screen 0 1440x900x24 -nolisten tcp >"$RUN/xvfb.log" 2>&1 &
PIDS+=($!)
eval "$(dbus-launch --sh-syntax)"
PIDS+=("$DBUS_SESSION_BUS_PID")
pipewire >"$RUN/pipewire.log" 2>&1 &
PIDS+=($!)
wireplumber >"$RUN/wireplumber.log" 2>&1 &
PIDS+=($!)
PIPEWIRE_DEBUG=${PULSE_DEBUG:-2} pipewire-pulse >"$RUN/pipewire-pulse.log" 2>&1 &
PIDS+=($!)
for _ in $(seq 50); do pactl info >/dev/null 2>&1 && break; sleep 0.2; done

# A microphone fed by "mic_feed" and the speakers whose sound is recorded.
pactl load-module module-null-sink sink_name=speakers \
  sink_properties=device.description=Virtual_Speakers >/dev/null
pactl load-module module-null-sink sink_name=mic_feed \
  sink_properties=device.description=Mic_Feed >/dev/null
pactl load-module module-remap-source master=mic_feed.monitor source_name=virtual_mic \
  source_properties=device.description=Virtual_Microphone >/dev/null
pactl set-default-sink speakers
pactl set-default-source virtual_mic

tauri-driver --port 4444 >"$RUN/tauri-driver.log" 2>&1 &
PIDS+=($!)
for _ in $(seq 50); do curl -s localhost:4444/status >/dev/null && break; sleep 0.2; done

node --test --test-concurrency=1 "${E2E_FILE:-$E2E_DIR/app.e2e.mjs}" "$@"
