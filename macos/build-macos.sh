#!/bin/bash
# Construit « JEFBAR NG.app » (application macOS) dans le dossier bin/.
#   ./macos/build-macos.sh               architecture de ce Mac (Apple Silicon ou Intel)
#   ./macos/build-macos.sh --universal   binaire universel (Apple Silicon + Intel)
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
[ -f "$HOME/.cargo/env" ] && source "$HOME/.cargo/env"
if ! command -v cargo >/dev/null 2>&1; then
    echo "Rust n'est pas installé. Installez-le avec :"
    echo "  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
    exit 1
fi
# fichiers de compilation hors du dossier du projet (plusieurs centaines de Mo)
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$HOME/Library/Caches/jefbar-ng-build}"

if [ "${1:-}" = "--universal" ]; then
    rustup target add aarch64-apple-darwin x86_64-apple-darwin
    cargo build --release -p jefbar-gui --target aarch64-apple-darwin
    cargo build --release -p jefbar-gui --target x86_64-apple-darwin
    mkdir -p "$CARGO_TARGET_DIR/universal"
    BIN="$CARGO_TARGET_DIR/universal/JEFBAR_NG"
    lipo -create -output "$BIN" \
        "$CARGO_TARGET_DIR/aarch64-apple-darwin/release/JEFBAR_NG" \
        "$CARGO_TARGET_DIR/x86_64-apple-darwin/release/JEFBAR_NG"
else
    cargo build --release -p jefbar-gui
    BIN="$CARGO_TARGET_DIR/release/JEFBAR_NG"
fi

VERSION="$(grep -m1 '^version' Cargo.toml | cut -d'"' -f2)"
APP="$ROOT/bin/JEFBAR NG.app"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp "$BIN" "$APP/Contents/MacOS/JEFBAR_NG"
cp crates/jefbar-gui/assets/jefbar.icns "$APP/Contents/Resources/jefbar.icns"
cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key><string>JEFBAR NG</string>
    <key>CFBundleDisplayName</key><string>JEFBAR NG</string>
    <key>CFBundleIdentifier</key><string>fr.ec-lyon.jefbar-ng</string>
    <key>CFBundleExecutable</key><string>JEFBAR_NG</string>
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
codesign --force --deep --sign - "$APP"
echo
echo "Application créée : $APP"
lipo -archs "$APP/Contents/MacOS/JEFBAR_NG" 2>/dev/null | sed 's/^/Architectures : /'
