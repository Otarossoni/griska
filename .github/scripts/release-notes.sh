#!/usr/bin/env bash
# Writes the notes of a version from the `feat` and `fix` commits since the previous tag.
# Usage: release-notes.sh v0.2.0
set -euo pipefail

tag=${1:?missing tag}
previous=$(git describe --tags --abbrev=0 --match 'v*' "$tag^" 2>/dev/null || true)
range=${previous:+$previous..}$tag

section() {
  local commits
  commits=$(git log --format=%s "$range" | sed -nE "s/^$2(\([^)]*\))?!?: /- /p")
  if [[ -n $commits ]]; then
    printf '## %s\n\n%s\n\n' "$1" "$commits"
  fi
}

section Novidades feat
section Correções fix

cat <<'NOTES'
## Qual arquivo baixar

- **Windows:** o que termina em `-setup.exe`. O `.msi` é uma alternativa.
- **Ubuntu e Debian:** `.deb`
- **Fedora:** `.rpm`
- **Arch:** o `.tar.gz` e o `PKGBUILD`, na mesma pasta. Depois, `makepkg -si`.
- **Outras distribuições:** `.AppImage`

Ao abrir, o app baixa o modelo de transcrição, de cerca de 670 MB.
NOTES
