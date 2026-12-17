#!/bin/bash
# Baut den letzten Commit fuer Windows, ohne den Arbeitsordner anzufassen. Ergebnis: paket/Tempelterror-windows.zip
set -e; cd "$(dirname "$0")/.."; W="$PWD"; B="$W/target/bau"; mkdir -p paket
[ -d "$B" ] || git worktree add -f --detach "$B" HEAD >/dev/null 2>&1; git -C "$B" checkout -q --detach "$(git rev-parse HEAD)"
cd "$B"; CARGO_TARGET_DIR="$W/target" "$W/werkzeug/cargo.sh" zigbuild --release -q -p tempelterror --target x86_64-pc-windows-gnu
T=$(mktemp -d); mkdir "$T/Tempelterror"; cp "$W/target/x86_64-pc-windows-gnu/release/tempelterror.exe" daten/spiel.ron ANLEITUNG.txt "$T/Tempelterror/"
[ -d "$W/spiel/musik" ] && cp -R "$W/spiel/musik" "$T/Tempelterror/musik"
(cd "$T" && zip -qr -X neu.zip Tempelterror) && mv "$T/neu.zip" "$W/paket/Tempelterror-windows.zip"; rm -rf "$T"; shasum -a 256 "$W/paket/Tempelterror-windows.zip"
