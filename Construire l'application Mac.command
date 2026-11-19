#!/bin/bash
# Double-cliquer sur ce fichier dans le Finder pour construire « JEFBAR NG.app » (dossier bin/).
cd "$(dirname "$0")"
echo "=== JEFBAR NG : construction de l'application macOS ==="
[ -f "$HOME/.cargo/env" ] && source "$HOME/.cargo/env"
if ! command -v cargo >/dev/null 2>&1; then
    echo "Installation de Rust (rustup)…"
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    source "$HOME/.cargo/env"
fi
if ! xcode-select -p >/dev/null 2>&1; then
    echo "Les outils de développement Apple sont nécessaires : une fenêtre d'installation va s'ouvrir."
    xcode-select --install
    echo "Relancez ce fichier une fois l'installation terminée."
    read -r -p "Appuyez sur Entrée pour fermer…"
    exit 1
fi
cargo --version
./macos/build-macos.sh "$@" 2>&1 | tee macos/derniere-construction.log
status=${PIPESTATUS[0]}
if [ "$status" -eq 0 ]; then
    echo
    echo "Terminé. Lancement de JEFBAR NG…"
    open "bin/JEFBAR NG.app"
else
    echo
    echo "La construction a échoué (voir macos/derniere-construction.log)."
fi
read -r -p "Appuyez sur Entrée pour fermer cette fenêtre…"
