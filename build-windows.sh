#!/usr/bin/env bash
# Compilation croisée Linux -> Windows (x86_64-pc-windows-gnu) avec la chaîne Rust de la distribution
# (std recompilée avec -Z build-std, voir COMPILATION.md).
set -euo pipefail
cd "$(dirname "$0")"
export RUSTC=/usr/bin/rustc-1.97 RUSTC_BOOTSTRAP=1 __CARGO_TESTS_ONLY_SRC_ROOT=/home/claude/rustsrc/library
export CARGO_TARGET_DIR=target-win
cargo-1.97 build --release -p jefbar-gui --target x86_64-pc-windows-gnu -Z build-std=std,panic_abort "$@"
ls -la target-win/x86_64-pc-windows-gnu/release/JEFBAR_NG.exe
