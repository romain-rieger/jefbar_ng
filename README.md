# JEFBAR NG

Calcul de structures à poutres droites en 3D par la méthode des déplacements. C'est une réécriture moderne de **JEFBAR 09** (Delphi 2006, ENTPE / École Centrale de Lyon), utilisée dans le TP GMtc2 « RdM et instabilités ».

- **Exécutables** : `bin/JEFBAR_NG.exe` pour Windows 10/11 64 bits, portable (pas d'installation, pas de droits administrateur) ; `bin/JEFBAR NG.app` pour macOS 11 ou plus récent.
- Dans le dépôt Git, le dossier `bin/` n'est pas versionné : les exécutables sont joints aux *Releases* du projet GitLab, ou se régénèrent (voir [COMPILATION.md](COMPILATION.md)).
- **Notice d'utilisation** : [NOTICE.md](NOTICE.md).
- **Compilation** : [COMPILATION.md](COMPILATION.md).

## Ce que fait le logiciel

| | JEFBAR 09 | JEFBAR NG |
|---|---|---|
| Poutres de Navier-Bernoulli 3D, 6 ddl/nœud, solution exacte | ✔ | ✔ (mêmes résultats, vérifiés sur le portique du TP) |
| Liaisons standard, non standard, déplacements imposés | ✔ | ✔ |
| Degrés de liberté internes (relâchements) | ✔ | ✔, avec diagnostic des mécanismes (nœud et ddl concernés) |
| Charges nodales, charges réparties linéaires, poids propre (3 cas) | ✔ | ✔ |
| Limites | 50 nœuds, 100 poutres | aucune limite fixe (calcul dense, ~1 000 nœuds en quelques secondes) |
| Convention des efforts intérieurs | action amont → aval, N > 0 en compression | **convention actuelle du cours** : action aval → amont, N > 0 en traction |
| Contraintes normales σ11 = N/S − Mf3·x2/J2 + Mf2·x3/J3 | — | ✔ (section la plus sollicitée, parts de N et de M) |
| Flambement linéaire (charges critiques, modes) | — | ✔ |
| Vue 3D interactive (rotation, zoom, sélection, infobulles) | axonométrie fixe | ✔ |
| Interface | fiches Windows XP | interface moderne : thèmes clair et sombre, barre de navigation, barres d'outils flottantes, inspecteur |
| Diagrammes N, T, M | problèmes plans uniquement | 3D, valeurs aux extrémités et extrema |
| Annuler / rétablir, calcul automatique | — | ✔ |
| Fichiers | binaires `.STR/.FOR/.RES` | projet JSON lisible `.jfb` ; **import des `.STR/.FOR` de JEFBAR 09** |
| Exports | impression | rapport `.txt`, tableaux `.csv`, image `.png` / `.svg` |

## Organisation du dossier

```
JEFBAR_NG/
├── bin/JEFBAR_NG.exe           exécutable Windows (64 bits)
├── bin/JEFBAR NG.app           application macOS (construite par macos/build-macos.sh)
├── macos/build-macos.sh        construction de l'application macOS
├── exemples/                   structures prêtes à ouvrir (.jfb), dont CONFIGURATION_TP
├── NOTICE.md                   guide d'utilisation
├── COMPILATION.md              compiler sur Windows (ou par compilation croisée)
├── Cargo.toml                  espace de travail Rust
├── crates/jefbar-core/         moteur de calcul (bibliothèque, sans interface)
│   ├── src/model.rs            données : nœuds, poutres, sections, liaisons, charges
│   ├── src/frame.rs            repères locaux
│   ├── src/element.rs          matrices élémentaires 12×12, charges équivalentes, K_G, condensation
│   ├── src/linalg.rs           Cholesky avec détection des mécanismes
│   ├── src/analysis.rs         assemblage, résolution, réactions, efforts intérieurs, déformée
│   ├── src/stress.rs           contraintes normales
│   ├── src/buckling.rs         flambement linéaire
│   ├── src/edit.rs             suppression / discrétisation avec renumérotation
│   ├── src/io/                 import JEFBAR 09, projet JSON, rapport et CSV
│   └── tests/                  tests (cas analytiques et non-régression JEFBAR 09)
├── crates/jefbar-gui/          interface graphique (egui 0.31, polices Inter et JetBrains Mono, icônes Phosphor)
└── tools/                      génération de l'icône, préparation des polices
```

## Vérification

Le moteur a été développé en TDD : 46 tests pour le moteur et 8 pour l'interface (`cargo test --workspace`). Ils couvrent :

- **Console** : flèche PL³/3EJ, rotation, réactions, efforts ; torsion CL/GI ; traction NL/ES.
- **Poutre sur appuis simples** sous charge uniforme : 5qL⁴/384EJ, qL²/8, extremum de Mf3 à mi-travée.
- **Poutre bi-encastrée** sous charge triangulaire : moments qL²/30 et qL²/20.
- **Charge axiale répartie**, **déplacement imposé** (tassement), **rotule interne** entre deux consoles.
- **Mécanismes** : détection et message d'erreur.
- **Poids propre** dans ses trois cas.
- **Équilibre global** d'un portique 3D quelconque.
- **Invariance par discrétisation** : la solution reste exacte.
- **Non-régression** : le portique `CONFIGURATION_TP` redonne les déplacements, réactions et efforts du rapport de JEFBAR 09 à 4 chiffres près, efforts intérieurs au signe près (changement de convention).
- **Contraintes** : rectangle 6PL/bh², section la plus sollicitée du TP (question d).
- **Flambement** : les quatre cas d'Euler (π²EJ/L², π²EJ/4L², 20,19 EJ/L², 4π²EJ/L², à moins de 0,03 %), mode en demi-sinusoïde, portique à nœuds déplaçables, rotules par ddl internes.
- **Fichiers** : import des binaires JEFBAR 09, aller-retour JSON, rapport, CSV.

## Limites connues

- **Format des ddl internes de JEFBAR 09** : il est déduit de la taille des enregistrements mais n'a pas pu être vérifié, faute de fichier `.FOR` qui en contienne. Après l'import d'une structure avec articulations internes, contrôlez la colonne « ddl int. ».
- **Flambement** : par flexion seulement. Pas de déversement, ni de flambement par torsion ou flexion-torsion. Matériau élastique et structure parfaite.
- **Contraintes** : évaluées aux coins du rectangle des fibres extrêmes. Valeur exacte pour les sections rectangulaires, en I, en H ou en caisson ; majorant pour une section circulaire.

## Licences tierces

Les polices Inter et JetBrains Mono (SIL Open Font License 1.1) sont intégrées à l'exécutable ; leurs licences sont dans `crates/jefbar-gui/assets/fonts/`. Les icônes Phosphor (licence MIT) proviennent de la crate `egui-phosphor`.
