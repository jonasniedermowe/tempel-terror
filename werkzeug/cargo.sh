#!/bin/bash
# Immer dieselbe Rust-Fassung benutzen (die von rustup, mit den Zielen fuer Windows und Linux)
export PATH="$(dirname "$(rustup which cargo)"):$HOME/.cargo/bin:$PATH"
cd "$(dirname "$0")/.." && exec cargo "$@"
