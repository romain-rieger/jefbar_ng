#!/usr/bin/env bash
# construire_windows_depuis_linux.sh : compilation croisée Linux -> Windows 64 bits : produit dist/JEFBAR_NG.exe.
# Prérequis (une fois) :
#   sudo apt install gcc-mingw-w64-x86-64
#   rustup target add x86_64-pc-windows-gnu
# L'icône de l'exe est intégrée par crates/jefbar-gui/build.rs (x86_64-w64-mingw32-windres).
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-build-win}"
cargo test --workspace
cargo build --release -p jefbar-gui --target x86_64-pc-windows-gnu "$@"
mkdir -p dist
cp "$CARGO_TARGET_DIR/x86_64-pc-windows-gnu/release/JEFBAR_NG.exe" dist/
ls -la dist/JEFBAR_NG.exe
