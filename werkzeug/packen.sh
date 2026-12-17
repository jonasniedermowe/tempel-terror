#!/bin/bash
# Baut die Pakete fuer Windows und Mac nach paket/
set -e; cd "$(dirname "$0")/.."; V=$(sed -n 's/^version = "\(.*\)"/\1/p' spiel/Cargo.toml | head -1); mkdir -p paket
werkzeug/cargo.sh zigbuild --release -q -p tempelterror --target x86_64-pc-windows-gnu
rm -rf paket/Tempelterror; mkdir -p paket/Tempelterror; cp target/x86_64-pc-windows-gnu/release/tempelterror.exe daten/spiel.ron ANLEITUNG.txt paket/Tempelterror/
(cd paket && rm -f Tempelterror-windows.zip && zip -qr -X Tempelterror-windows.zip Tempelterror)
werkzeug/cargo.sh build --release -q -p tempelterror
A=paket/Tempelterror.app/Contents; rm -rf paket/Tempelterror.app; mkdir -p $A/MacOS; cp target/release/tempelterror daten/spiel.ron $A/MacOS/
printf '<?xml version="1.0" encoding="UTF-8"?><plist version="1.0"><dict><key>CFBundleExecutable</key><string>tempelterror</string><key>CFBundleIdentifier</key><string>local.tempelterror</string><key>CFBundleName</key><string>Tempelterror</string><key>CFBundleShortVersionString</key><string>%s</string><key>NSHighResolutionCapable</key><true/></dict></plist>' "$V" > $A/Info.plist
codesign -s - --force paket/Tempelterror.app 2>/dev/null; ls -la paket; shasum -a 256 paket/*.zip
