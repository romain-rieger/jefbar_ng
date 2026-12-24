# JEFBAR NG – calcul de portiques 3D et instabilités (TP GMtc2)

Calcul de structures à poutres droites en 3D par la méthode des déplacements. C'est une réécriture de **JEFBAR 09** (Delphi 2006, ENTPE / École Centrale de Lyon), utilisée dans le TP GMtc2 « RdM et instabilités ». Trois analyses, lancées par un seul bouton **Calculer** (F5) après le choix du cas de poids propre :

- **Statique** : déplacements, réactions, **efforts intérieurs** (N, T2, T3, Mt, Mf2, Mf3), déformée (partie « hyperstaticité d'un portique ») ;
- **Instabilité** : charges critiques et modes de **flambement** et de **déversement**, critère statique (partie « instabilités élastiques ») ;
- **Dynamique** : fréquences et modes propres à vide, puis sous une fraction de la charge critique, et courbe f(P) qui relie vibrations et instabilité (critère dynamique).

Les exemples intégrés reprennent les 4 essais du TP instabilités. La page *Théorie* affiche directement les parties théorie et exemples résolus de [NOTICE.md](NOTICE.md), formules mises en page comprises : la notice est la source unique.

Le logiciel ne calcule **pas les contraintes** : les étudiants les déduisent des efforts intérieurs.

- **Notice d'utilisation et théorie** : [NOTICE.md](NOTICE.md).
- **Exécutables** : `dist\JEFBAR_NG.exe` (Windows 10/11 64 bits, portable, sans installation ni droits administrateur) et `dist/JEFBAR_NG.app` (macOS 11 ou plus récent). Le dossier `dist/` n'est pas versionné : les exécutables sont joints aux [*Releases* du projet](https://github.com/romain-rieger/jefbar_ng/releases), ou se régénèrent comme ci-dessous.

## Interface utilisateur

La fenêtre comporte trois zones :

- **barre de gauche** : pages du logiciel (Modèle, Nœuds, Poutres, Charges, Statique, Instabilité, Dynamique, Rapport, Théorie) ;
- **panneau central** : saisie des données ou résultats de la page choisie ;
- **vue 3D** : structure, charges, liaisons, déformée ou mode, avec le choix du plan de vue (XY, XZ, YZ, 3D) et des éléments affichés.

![Page Statique, portique du TP, thème sombre](captures/interface_sombre.png)

*Page Statique, exemple `CONFIGURATION_TP` (portique du TP hyperstaticité), thème sombre : déformée amplifiée, déplacements des nœuds, réactions de liaison et contrôle de l'équilibre global.*

![Page Instabilité, flambement encastré-encastré, mode 2](captures/instabilite_flambement_EE_mode2.png)

*Page Instabilité, exemple `TP_flambement_EE` (poteau encastré-encastré, déplacement axial libre en tête). Le mode 2 est sélectionné : λ2 = 1205, soit environ 2,05 λ1 (λ1 = 589). La barre colorée de chaque mode donne la répartition de l'énergie de déformation, ici en flexion pure.*

![Page Dynamique, flambement encastré-encastré](captures/dynamique_flambement_EE.png)

*Page Dynamique, même exemple : 6 modes de vibration à vide (f1 = 59,83 Hz) ; le bouton « Sous P = 0,50 P_cr » affiche les modes sous charge (f1 = 42,66 Hz).*

## Windows : compiler l'exe et le déployer

Le script **`build_windows.bat`** a la même organisation et les mêmes numéros d'options que celui d'Instab et d'Extensometrie, mais il installe Rust au lieu de Python.

1. Sur un PC Windows **connecté à internet** : télécharger l'archive du dépôt (https://github.com/romain-rieger/jefbar_ng : bouton « Code », puis « Download ZIP »), la décompresser, puis double-cliquer sur `build_windows.bat`.
2. **Au premier lancement**, le script installe Rust **dans le dossier** (sous-dossiers `outils\rustup` et `outils\cargo`), sans rien toucher d'autre sur le PC. Il utilise la chaîne GNU autonome, qui ne demande ni Visual Studio ni droits administrateur.
3. Choisir **3** dans le menu. Les tests automatiques passent d'abord ; si l'un échoue, la compilation est annulée. La première compilation prend plusieurs minutes (téléchargement des bibliothèques). Le script produit `dist\JEFBAR_NG.exe`.
4. Copier `dist\JEFBAR_NG.exe` seul sur les postes de TP : Rust et internet y sont inutiles.

| Option | Rôle |
|---|---|
| 1 | Lancer l'application sans produire l'exe |
| 3 | Compiler l'exe : `dist\JEFBAR_NG.exe` |
| 5 | Tests automatiques |
| 7 | Réinstaller Rust |

Les options 2, 4 et 6 d'Instab (simulation, exe en dossier, modules NI) n'ont pas d'équivalent ici.

Si la compilation échoue avec la chaîne GNU (bibliothèque C manquante, par exemple), installer Rust de façon classique avec `rustup-init.exe` (<https://rustup.rs>, chaîne `stable-x86_64-pc-windows-msvc` et Visual Studio Build Tools, « Développement Desktop en C++ »), puis dans PowerShell : `cargo build --release -p jefbar-gui`. L'exe est alors dans `target\release\`.

## Sur Mac : application et tests

- `bash build_mac.command`, ou double-clic dans le Finder : construit `dist/JEFBAR_NG.app` puis la lance. Le premier lancement installe Rust (rustup, dans `~/.cargo`) et, s'ils manquent, les outils Apple (`xcode-select --install`). Les fichiers de compilation vont dans `~/Library/Caches/jefbar-ng-build`.
- `bash build_mac.command --tests` : tests automatiques.
- `bash build_mac.command --universel` : application universelle (Apple Silicon + Intel), à copier sur n'importe quel Mac.
- Le journal de la dernière construction est `dist/construction_mac.log`.

Sans signature Apple Developer, au premier lancement sur un autre Mac : clic droit sur l'app, *Ouvrir*, puis confirmer. Ou bien, dans le Terminal : `xattr -dr com.apple.quarantine dist/JEFBAR_NG.app`.

## Linux : compilation croisée de l'exe Windows

`tools/build_windows_from_linux.sh` produit `dist/JEFBAR_NG.exe` depuis Linux (prérequis en tête du script : MinGW et la cible `x86_64-pc-windows-gnu`).

## Options de l'exécutable

| Option | Effet |
|---|---|
| `JEFBAR_NG.exe fichier.jfb` (ou `.STR`) | ouvre le fichier au démarrage |
| `JEFBAR_NG.exe --opengl` | rendu OpenGL au lieu de Direct3D 12 / Vulkan (équivalent : variable `JEFBAR_RENDERER=opengl`) |
| `JEFBAR_NG.exe --exporter-exemples DOSSIER` | écrit les exemples intégrés au format `.jfb`, puis quitte |

## Ce que fait le logiciel

| | JEFBAR 09 | JEFBAR NG |
|---|---|---|
| Poutres de Navier-Bernoulli 3D, 6 ddl/nœud, solution exacte | ✔ | ✔ (mêmes résultats, vérifiés sur le portique du TP) |
| Liaisons standard, non standard, déplacements imposés | ✔ | ✔ |
| Degrés de liberté internes (relâchements) | ✔ | ✔, avec diagnostic des mécanismes (nœud et ddl concernés) |
| Charges nodales, charges réparties linéaires, poids propre (3 cas) | ✔ | ✔ |
| Limites | 50 nœuds, 100 poutres | aucune limite fixe (calcul dense, ~1 000 nœuds en quelques secondes) |
| Convention des efforts intérieurs | action amont → aval, N > 0 en compression | **convention actuelle du cours** : action aval → amont, N > 0 en traction |
| Contraintes | — | — (à déduire des efforts par les étudiants) |
| Flambement (charges critiques, modes) | — | ✔ |
| Déversement (flexion-torsion par les moments) | — | ✔ |
| Vibrations libres (matrice de masse cohérente) | — | ✔ |
| Vibrations sous charge, courbe f(P) | — | ✔ |
| Nature des modes (flexion, flexion-torsion, torsion) | — | ✔ (répartition de l'énergie de déformation) |
| Exemples du TP instabilités, page Théorie | — | ✔ |
| Diagrammes N, T, M | problèmes plans uniquement | 3D, valeurs aux extrémités et extrema |
| Vue 3D interactive, annuler / rétablir, calcul automatique | — | ✔ |
| Fichiers | binaires `.STR/.FOR/.RES` | projet JSON lisible `.jfb` ; **import des `.STR/.FOR` de JEFBAR 09** |
| Exports | impression | rapport `.txt`, tableaux `.csv`, image `.png` / `.svg` |

## Organisation du dossier

```
JEFBAR_NG/
├── build_windows.bat           Windows : installe Rust dans outils\, lance, compile dist\JEFBAR_NG.exe, tests
├── build_mac.command           Mac : construit et lance dist/JEFBAR_NG.app, tests
├── README.md                   ce fichier
├── NOTICE.md                   notice d'utilisation et théorie (source unique de la page Théorie)
├── docs/figures/               figures SVG de la notice
├── exemples/                   structures prêtes à ouvrir (.jfb), dont CONFIGURATION_TP
├── captures/                   copies d'écran (section « Interface utilisateur »)
├── tools/                      compilation croisée Linux, icône, préparation des polices ;
│                               figures_notice/ : scripts des figures (SVG de la notice, PNG du logiciel)
├── Cargo.toml                  espace de travail Rust (version de l'application)
├── crates/jefbar-core/         moteur de calcul (bibliothèque, sans interface)
│   ├── src/model.rs            données : nœuds, poutres, sections, liaisons, charges
│   ├── src/frame.rs            repères locaux
│   ├── src/element.rs          matrices 12×12 : rigidité, masse, K_G (quadrature de Gauss), condensation
│   ├── src/linalg.rs           Cholesky avec détection des mécanismes
│   ├── src/analysis.rs         assemblage, résolution, réactions, efforts intérieurs, déformée
│   ├── src/modal.rs            modèle subdivisé, assemblage, valeurs propres, énergie et nature des modes
│   ├── src/buckling.rs         instabilité : flambement et déversement (K + λ·K_G)
│   ├── src/dynamics.rs         vibrations à vide et sous charge, courbe f(P)
│   ├── src/edit.rs             suppression / discrétisation avec renumérotation
│   ├── src/io/                 import JEFBAR 09, projet JSON, rapport et CSV
│   └── tests/                  tests (cas analytiques, non-régression JEFBAR 09, défauts corrigés)
├── crates/jefbar-gui/          interface graphique (egui 0.31, polices Inter et JetBrains Mono, icônes Phosphor)
│   ├── src/shell.rs            en-tête, navigation, panneaux
│   ├── src/editor.rs           panneaux de saisie et de résultats (statique, instabilité, dynamique)
│   ├── src/notice.rs           NOTICE.md intégrée à la compilation, découpée en chapitres et analysée
│   ├── src/math.rs             mise en page des formules LaTeX de la notice (fractions, matrices, indices…)
│   ├── src/theory.rs           page Théorie : rendu de la notice, figures (assets/figures/*.png)
│   ├── src/jobs.rs             calculs en arrière-plan
│   └── src/view3d.rs           vue 3D, modes animés et nervures de torsion
└── dist/, build/, outils/      produits par les scripts, non versionnés
```

Pour le développement : `cargo run -p jefbar-gui` (interface ; `JEFBAR_PANNEAU=instabilite|dynamique|theorie|rapport` ouvre ce panneau et lance l'analyse au démarrage, `JEFBAR_THEME=sombre` force le thème sombre, pour les copies d'écran), `cargo test --workspace` (tests), `cargo run -p jefbar-core --example rapport -- STRUCTURE.STR` (rapport texte d'un fichier JEFBAR 09), `cargo run -p jefbar-core --example convertir -- *.STR` (conversion `.STR` → `.jfb`). Version minimale de Rust : 1.85.

## Vérification

Le moteur est développé en TDD : 65 tests pour le moteur et 50 pour l'interface (`cargo test --workspace`, ou option 5). Ils couvrent :

- **Console** : flèche PL³/3EJ, rotation, réactions, efforts ; torsion CL/GI ; traction NL/ES.
- **Poutre sur appuis simples** sous charge uniforme : 5qL⁴/384EJ, qL²/8, extremum de Mf3 à mi-travée.
- **Poutre bi-encastrée** sous charge triangulaire : moments qL²/30 et qL²/20.
- **Charge axiale répartie**, **déplacement imposé** (tassement), **rotule interne** entre deux consoles.
- **Mécanismes** : détection et message d'erreur.
- **Poids propre** dans ses trois cas ; **équilibre global** d'un portique 3D quelconque.
- **Invariance par discrétisation** : la solution reste exacte.
- **Non-régression** : le portique `CONFIGURATION_TP` redonne les déplacements, réactions et efforts du rapport de JEFBAR 09 à 4 chiffres près, efforts intérieurs au signe près (changement de convention).
- **Page Théorie** : chaque chapitre est retrouvé dans NOTICE.md, toutes les formules de la notice sont reconnues, chaque figure citée est intégrée ; mise en page des formules (fractions, indices, matrices, délimiteurs, coupure des formules larges).
- **Flambement** : les quatre cas d'Euler (π²EJ/L², π²EJ/4L², 20,19 EJ/L², 4π²EJ/L², à moins de 0,03 %), mode en demi-sinusoïde, portique à nœuds déplaçables, rotules par ddl internes.
- **Déversement** d'une lame : moment uniforme sur appuis à fourche (π/L)√(EJz GJt) et extrémités bloquées (2π/L)√(EJz GJt), charge centrée 16,94 √(EJz GJt)/L², console de Prandtl–Michell 4,013 √(EJz GJt)/L² ; indépendance au signe de la charge ; pas d'instabilité en traction pure.
- **Vibrations** : masses de corps rigide de la matrice de masse, fréquences de la poutre bi-articulée dans les deux plans, g selon l'unité de longueur, erreurs (pas de masse, unité inconnue, charge au-delà de la critique).
- **Dynamique sous charge** : f² = f0² (1 − P/P_cr) pour le poteau bi-articulé ; f² ≈ f0² (1 − (M/M_cr)²) pour le déversement.
- **Exemples du TP** : les 4 essais instabilités redonnent les forces critiques de l'énoncé (589, 282, 129 et 449 N).
- **Fichiers** : import des binaires JEFBAR 09, aller-retour JSON, rapport, CSV.
- **Défauts corrigés en 1.1.0** (`tests/regressions.rs`) : voir ci-dessous.

## Historique

**En cours (22/11/2026)**
- Scripts renommés pour dire leur rôle et leur système : `build_windows.bat` (anciennement `build_exe.bat`), `build_mac.command` (anciennement `lancer_mac.command`), `tools/build_windows_from_linux.sh` (anciennement `tools/build_exe_linux.sh`) : « build » pour tout script qui compile. Dans Instab : `build_windows.bat` et `run_simulation_mac.command`, qui lance la simulation sans rien compiler.
- Notice réécrite pour être pédagogique : schémas, encadrés « Approfondir » et « Notion clé », démarche complète de l'équilibre déformé à (K + λK_G)φ = 0, exemples résolus à la main (poutre hyperstatique, flambement à 1 et 2 éléments).
- La page *Théorie* affiche directement NOTICE.md (intégrée à la compilation) ; formules LaTeX mises en page.

**1.2.0 (20/11/2026)**
- **Déversement** : rigidité géométrique complète, avec le couplage flexion latérale – torsion par les moments fléchissants, intégrée par quadrature de Gauss. Le flambement par flexion est inchangé.
- **Vibrations** (matrice de masse cohérente, ρ = ρg/g) et **vibrations sous charge** (courbe f(P), modes sous une fraction de P_cr) : lien entre critère statique et critère dynamique de stabilité.
- Nature de chaque mode (flexion, flexion-torsion, torsion, axial) d'après la répartition de son énergie de déformation.
- Interface : un seul bouton **Calculer** (F5), précédé du cas de poids propre, avec un menu ▾ qui fixe les analyses lancées (statique toujours, instabilité, dynamique) et leurs réglages ; trois panneaux de résultats en lecture seule (*Statique*, *Instabilité*, *Dynamique*) avec une pastille d'état (à jour, périmé, échec) ; page *Théorie* ; boutons homogènes ; même icône pour une analyse dans le menu, la navigation et la vue ; modes animés avec nervures de torsion ; passage automatique en vue 3D pour un mode hors plan.
- Exemples des 4 essais du TP instabilités ; menu *Exemples* classé par partie du TP.
- Rapport : sections instabilité, vibrations à vide et vibrations sous charge.
- La vue suit le panneau de résultats : déformée en statique, mode fixe en instabilité, modes animés en dynamique.
- Symboles : nœud rigide = point plein ; rond creux réservé aux articulations (appuis libres en rotation, ddl internes libérés, affichés sur la poutre) ; liaisons non standard affichées en clair (« libre : UY WZ ») au lieu d'un code.
- 32 sous-éléments par poutre par défaut (au lieu de 8) : la torsion, interpolée linéairement, converge en 1/n². Les fichiers `.jfb` existants gardent leur réglage.
- Correction : en traction pure, des résidus d'arrondi positifs pouvaient être pris pour des valeurs propres ; le seuil est maintenant rapporté à la plus grande valeur propre en valeur absolue.

**1.1.0 (20/11/2026)**
- Calcul des contraintes supprimé (moteur, interface, rapport) : le logiciel ne donne que les efforts. Les anciens fichiers `.jfb` (champ « fibres ») s'ouvrent toujours ; le champ est ignoré.
- Corrections, chacune couverte par un test écrit avant la correction :
  - extremum des moments en travée sous charge quasi uniforme : formule des racines numériquement instable (extremum mal placé, voire absent) ;
  - déformée des modes de flambement des poutres à ddl internes : tracée avec la rotation des nœuds au lieu de celle des extrémités libérées ;
  - données non finies (NaN, infini) acceptées sans message ;
  - `.FOR` de JEFBAR 09 non trouvé quand la casse de son extension diffère de celle du `.STR` ;
  - indicateur « Équilibre global à vérifier » affiché à tort sous charges réparties seules ;
  - plantage du rapport sur une valeur non finie ; tableau vide des extrema en travée.
- Noms des fichiers alignés sur Instab et Extensometrie : `build_exe.bat`, `lancer_mac.command`, exécutables dans `dist/` (anciennement `bin/`, `build-windows.sh`, `macos/build-macos.sh`, « Construire l'application Mac.command », `COMPILATION.md`).

**1.0.0** : première version.

## Limites connues

- **Format des ddl internes de JEFBAR 09** : il est déduit de la taille des enregistrements mais n'a pas pu être vérifié, faute de fichier `.FOR` qui en contienne. Après l'import d'une structure avec articulations internes, contrôlez la colonne « ddl int. ».
- **Instabilité** : section bisymétrique (centre de torsion en G), gauchissement libre (sections pleines, lames), charges appliquées au centre de gravité. L'effet de la hauteur du point d'application sur le déversement n'est pas représenté, et le couplage par le moment de torsion (instabilité de Greenhill) est négligé. Matériau élastique, structure parfaite, charges conservatives (pas de flottement).
- **Vibrations** : inertie de rotation des sections négligée en flexion ; pas d'amortissement ; masses ponctuelles non prévues (ajouter une poutre ou augmenter ρg).
- **Icône de l'exe Windows** : avec la chaîne GNU de `build_windows.bat`, l'icône du fichier `.exe` n'est intégrée que si `windres` est disponible (la fenêtre a toujours son icône).

## Licences tierces

Les polices Inter et JetBrains Mono (SIL Open Font License 1.1) sont intégrées à l'exécutable ; leurs licences sont dans `crates/jefbar-gui/assets/fonts/`. Les icônes Phosphor (licence MIT) proviennent de la crate `egui-phosphor`.
