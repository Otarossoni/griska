#!/usr/bin/env bash
# Writes the first draft of the notes of a version: the downloads, and the `feat` and `fix` commits
# since the previous tag. Someone rewrites the commits for the users before publishing.
# Usage: release-notes.sh v0.2.0
set -euo pipefail

tag=${1:?missing tag}
previous=$(git describe --tags --abbrev=0 --match 'v*' "$tag^" 2>/dev/null || true)
range=${previous:+$previous..}$tag

section() {
  local commits
  # The first letter becomes a capital.
  commits=$(git log --format=%s "$range" | sed -nE "s/^$2(\([^)]*\))?!?: (.)/- \u\2/p")
  if [[ -n $commits ]]; then
    printf '\n## %s\n\n%s\n' "$1" "$commits"
  fi
}

sed "s/VERSION/${tag#v}/g" <<'NOTES'
## Download

| System | File |
| --- | --- |
| **Windows** | `Griska_VERSION_x64-setup.exe` (or the `.msi`) |
| **macOS** 14.6 or newer, Apple Silicon | `Griska_VERSION_aarch64.dmg` |
| **Ubuntu, Debian** | `Griska_VERSION_amd64.deb` |
| **Fedora** | `Griska-VERSION-1.x86_64.rpm` |
| **Arch Linux** | `Griska_VERSION_x86_64.tar.gz` and `PKGBUILD`, in the same folder. Then run `makepkg -si`. |
| **Other Linux** | `Griska_VERSION_amd64.AppImage` |

When it first opens, Griska downloads the transcription model (about 670 MB). Only this step needs the internet.
NOTES

section "What's new" feat
section Fixes fix
