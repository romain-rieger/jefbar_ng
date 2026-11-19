# Compiler JEFBAR NG

Le programme est écrit en **Rust**. L'interface utilise egui/eframe 0.31 ; le calcul s'appuie sur nalgebra et sur une factorisation de Cholesky propre au projet. Un exécutable Windows déjà compilé est fourni dans `bin/`. Ce document sert à le régénérer.

## A. Sur la machine Windows (méthode recommandée)

1. **Installer Rust** : télécharger et lancer `rustup-init.exe` depuis <https://rustup.rs>, puis choisir l'installation par défaut (chaîne `stable-x86_64-pc-windows-msvc`).
   - rustup propose d'installer les **Visual Studio Build Tools**, avec la charge de travail « Développement Desktop en C++ » (éditeur de liens MSVC et SDK Windows). Accepter.
2. Ouvrir un terminal (PowerShell) dans le dossier `JEFBAR_NG` :

   ```powershell
   cargo test -p jefbar-core          # 46 tests du moteur (facultatif)
   cargo build --release -p jefbar-gui
   ```

   La première compilation prend quelques minutes et nécessite Internet (téléchargement des dépendances depuis crates.io).
3. L'exécutable est créé ici : `target\release\JEFBAR_NG.exe`. Il est autonome et peut être copié seul.

Version minimale de Rust : 1.85.

### Variante sans Visual Studio (chaîne GNU)

```powershell
rustup toolchain install stable-x86_64-pc-windows-gnu
cargo +stable-x86_64-pc-windows-gnu build --release -p jefbar-gui
```

Si l'éditeur de liens `x86_64-w64-mingw32-gcc` est introuvable, supprimer le fichier `.cargo\config.toml` : il ne sert qu'à la compilation croisée depuis Linux.

## B. Compilation croisée depuis Linux

C'est la méthode qui a servi à produire `bin/JEFBAR_NG.exe`. Avec rustup :

```bash
sudo apt install gcc-mingw-w64-x86-64
rustup target add x86_64-pc-windows-gnu
cargo build --release -p jefbar-gui --target x86_64-pc-windows-gnu
```

Le fichier `.cargo/config.toml` désigne l'éditeur de liens MinGW. L'icône est intégrée par `build.rs` (crate `winresource`, outil `x86_64-w64-mingw32-windres`).

Le script `build-windows.sh` sert dans un environnement où la bibliothèque standard Windows ne peut pas être téléchargée par rustup. Il recompile `std` à partir des sources de la distribution (`-Z build-std`, paquet `rust-1.97-src` d'Ubuntu, avec la dépendance `windows-link` rétablie).

## C. Application macOS (« JEFBAR NG.app »)

Sur le Mac, avec Rust installé (rustup, voir A, et les outils Apple : `xcode-select --install`) :

```bash
cd ~/Enseignements/GMtc2/Applications_TP_GM/JEFBAR_NG
./macos/build-macos.sh               # pour ce Mac (Apple Silicon ou Intel)
./macos/build-macos.sh --universal   # binaire universel, à copier sur n'importe quel Mac
```

Le script compile en mode release, construit `bin/JEFBAR NG.app` (icône, Info.plist) et le signe ad hoc. Les fichiers de compilation vont dans `~/Library/Caches/jefbar-ng-build`.

Pour diffuser l'application à d'autres Mac, il faut en principe une signature Apple Developer et une notarisation. Sans elles, au premier lancement sur un autre Mac : clic droit sur l'app, *Ouvrir*, puis confirmer. Ou bien, dans le Terminal :

```bash
xattr -dr com.apple.quarantine "JEFBAR NG.app"
```

## D. Sous Linux / macOS (développement)

```bash
cargo run -p jefbar-gui                 # interface
cargo test --workspace                  # tous les tests
cargo run -p jefbar-core --example rapport -- chemin/STRUCTURE.STR   # rapport texte d'un fichier JEFBAR 09
cargo run -p jefbar-core --example convertir -- *.STR                # conversion .STR → .jfb
```

## Options de l'exécutable

| Option | Effet |
|---|---|
| `JEFBAR_NG.exe fichier.jfb` (ou `.STR`) | ouvre le fichier au démarrage |
| `JEFBAR_NG.exe --opengl` | rendu OpenGL au lieu de Direct3D 12 / Vulkan |
| `JEFBAR_NG.exe --exporter-exemples DOSSIER` | écrit les exemples intégrés au format `.jfb`, puis quitte |
