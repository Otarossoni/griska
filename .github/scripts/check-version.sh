#!/usr/bin/env bash
# Fails unless the tag and every file that states the version agree.
# Usage: check-version.sh v0.2.0
set -euo pipefail
cd "$(dirname "$0")/../.."

tag=${1:?missing tag}
expected=${tag#v}
status=0

check() {
  if [[ $2 == "$expected" ]]; then
    echo "ok: $1 $2"
  else
    echo "error: $1 is ${2:-missing}, but the tag is $tag" >&2
    status=1
  fi
}

check package.json "$(sed -nE 's/^  "version": "([^"]+)",?$/\1/p' package.json)"
check src-tauri/Cargo.toml "$(sed -nE '/^\[package\]/,/^\[lib\]/s/^version = "([^"]+)"$/\1/p' src-tauri/Cargo.toml)"
check src-tauri/Cargo.lock "$(sed -nE '/^name = "griska"$/{n;s/^version = "([^"]+)"$/\1/p}' src-tauri/Cargo.lock)"
exit $status
