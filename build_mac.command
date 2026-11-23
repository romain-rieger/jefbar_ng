#!/bin/bash
# JEFBAR NG sur Mac.
#   bash build_mac.command           -> construit dist/JEFBAR_NG.app (si besoin) et la lance
#   bash build_mac.command --tests   -> tests automatiques
#   bash build_mac.command --universel -> dist/JEFBAR_NG.app universelle (Apple Silicon + Intel)
# Pendant Mac de build_windows.bat (dans Instab, le script Mac ne compile pas :
# run_simulation_mac.command lance la simulation). Un double-clic dans le
# Finder équivaut à la première ligne. Premier lancement : installe Rust (rustup, dans
# ~/.cargo) et demande les outils Apple (xcode-select) s'ils manquent.
APP="JEFBAR_NG"
cd "$(dirname "$0")" || exit 1
ROOT="$(pwd)"
pause() { [ -t 0 ] && read -r -p "Appuyez sur Entrée pour fermer…"; }

[ -f "$HOME/.cargo/env" ] && source "$HOME/.cargo/env"
if ! command -v cargo >/dev/null 2>&1; then
    echo "Installation de Rust (rustup)…"
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y || { pause; exit 1; }
    source "$HOME/.cargo/env"
fi
if ! xcode-select -p >/dev/null 2>&1; then
    echo "Les outils de développement Apple sont nécessaires : une fenêtre d'installation va s'ouvrir."
    xcode-select --install
    echo "Relancez ce fichier une fois l'installation terminée."
    pause
    exit 1
fi
# fichiers de compilation hors du dossier du projet (plusieurs centaines de Mo)
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$HOME/Library/Caches/jefbar-ng-build}"

if [ "${1:-}" = "--tests" ]; then
    cargo test --workspace
    status=$?
    pause
    exit $status
fi

construire() {
    set -e
    if [ "${1:-}" = "--universel" ]; then
        rustup target add aarch64-apple-darwin x86_64-apple-darwin
        cargo build --release -p jefbar-gui --target aarch64-apple-darwin
        cargo build --release -p jefbar-gui --target x86_64-apple-darwin
        mkdir -p "$CARGO_TARGET_DIR/universal"
        BIN="$CARGO_TARGET_DIR/universal/$APP"
        lipo -create -output "$BIN" \
            "$CARGO_TARGET_DIR/aarch64-apple-darwin/release/$APP" \
            "$CARGO_TARGET_DIR/x86_64-apple-darwin/release/$APP"
    else
        cargo build --release -p jefbar-gui
        BIN="$CARGO_TARGET_DIR/release/$APP"
    fi
    VERSION="$(grep -m1 '^version' Cargo.toml | cut -d'"' -f2)"
    BUNDLE="$ROOT/dist/$APP.app"
    rm -rf "$BUNDLE"
    mkdir -p "$BUNDLE/Contents/MacOS" "$BUNDLE/Contents/Resources"
    cp "$BIN" "$BUNDLE/Contents/MacOS/$APP"
    cp crates/jefbar-gui/assets/jefbar.icns "$BUNDLE/Contents/Resources/jefbar.icns"
    cat > "$BUNDLE/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key><string>JEFBAR NG</string>
    <key>CFBundleDisplayName</key><string>JEFBAR NG</string>
    <key>CFBundleIdentifier</key><string>fr.ec-lyon.jefbar-ng</string>
    <key>CFBundleExecutable</key><string>${APP}</string>
    <key>CFBundleIconFile</key><string>jefbar</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>CFBundleShortVersionString</key><string>${VERSION}</string>
    <key>CFBundleVersion</key><string>${VERSION}</string>
    <key>LSMinimumSystemVersion</key><string>11.0</string>
    <key>NSHighResolutionCapable</key><true/>
    <key>LSApplicationCategoryType</key><string>public.app-category.education</string>
    <key>NSHumanReadableCopyright</key><string>École Centrale de Lyon</string>
</dict>
</plist>
PLIST
    # signature ad hoc (indispensable sur Apple Silicon)
    codesign --force --deep --sign - "$BUNDLE"
    echo
    echo "Application créée : $BUNDLE"
    lipo -archs "$BUNDLE/Contents/MacOS/$APP" 2>/dev/null | sed 's/^/Architectures : /'
}

mkdir -p dist
echo "=== JEFBAR NG : construction de dist/$APP.app ==="
cargo --version
( construire "$@" ) 2>&1 | tee dist/construction_mac.log
if [ "${PIPESTATUS[0]}" -eq 0 ]; then
    echo
    echo "Lancement de JEFBAR NG…"
    open "dist/$APP.app"
else
    echo
    echo "La construction a échoué (voir dist/construction_mac.log)."
    pause
    exit 1
fi
