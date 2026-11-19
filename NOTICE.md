# JEFBAR NG — notice d'utilisation

## 1. Démarrage

Double-cliquer sur `JEFBAR_NG.exe` (Windows) ou sur `JEFBAR NG.app` (macOS). Au démarrage, le portique du TP (`CONFIGURATION_TP`) est chargé et calculé.

La fenêtre se compose de cinq zones :

- **En-tête**, de gauche à droite :
  - fichier courant (un point orange signale des modifications non enregistrées) ;
  - menus *Fichier* et *Exemples* ;
  - annuler / rétablir ;
  - **Calculer** (F5) et choix du cas de poids propre ;
  - **Flambement** (F6) ;
  - état du calcul : « Résultats à jour », « À recalculer » ou « Calcul impossible » ;
  - thème clair ou sombre (icône soleil / lune) ;
  - aide.
- **Barre de navigation** à gauche : chaque icône ouvre un panneau latéral (*Modèle*, *Nœuds*, *Poutres*, *Charges*, *Résultats*, *Flambement*, *Rapport*). Un nouveau clic sur l'icône active, ou la croix du panneau, le referme pour agrandir la vue. L'icône en bas de la barre rouvre le dernier panneau.
- **Vue 3D**, avec des barres flottantes :
  - en haut à gauche : vues prédéfinies et cadrage ;
  - en haut au centre : outils *Sélection*, *Nouvelle poutre* et suppression ;
  - en haut à droite : éléments affichés ;
  - en bas : couche de résultats.
- **Inspecteur** : il apparaît à droite de la vue quand un nœud ou une poutre est sélectionné, pour modifier l'élément et lire ses résultats.
- **Barre d'état** en bas : messages, erreurs, taille du modèle et unités.

Le **calcul automatique** est actif par défaut (menu *Fichier*) : les résultats sont recalculés après chaque modification.

## 2. Vue 3D

| Action | Effet |
|---|---|
| glisser (bouton gauche) | rotation |
| glisser (bouton droit ou molette), ou Maj + glisser | déplacement |
| molette | zoom centré sur le pointeur |
| double-clic | cadrer la structure |
| clic | sélectionner un nœud ou une poutre (ouvre l'inspecteur) |
| clic droit | menu contextuel : discrétiser, ajouter une charge, supprimer… |
| survol d'une poutre | infobulle : efforts intérieurs et σ11 à l'abscisse pointée |

Barre en haut à gauche : `XY`, `XZ`, `YZ` et `3D` donnent les vues de face, de dessus, de côté et axonométrique ; la dernière icône recadre. Tant que vous n'avez pas déplacé la vue, elle se recadre seule quand la fenêtre ou les panneaux changent de taille.

Barre en haut à droite (icônes à bascule) : numéros des nœuds, numéros des poutres, liaisons, charges, repères locaux (x1 rouge, x2 vert, x3 bleu), grille.

Barre du bas, choix de la couche de résultats :

- **Structure** : géométrie seule ;
- **Déformée** : le curseur règle l'amplification, dont le facteur réel s'affiche en haut à gauche ;
- **N, T2, T3, Mt, Mf2, Mf3** : diagrammes, bleu pour les valeurs positives, orange pour les négatives. Le curseur règle l'échelle ; l'icône T affiche ou masque les valeurs ;
- **σ11** : poutres colorées selon |σ11| maximal dans la section (fibres extrêmes requises) ;
- **Flambement** (après un calcul de flambement) : mode, amplitude, animation.

## 3. Saisir une structure

1. **Fichier → Nouvelle structure** (Ctrl+N).
2. **Panneau Modèle** :
   - **Unités** : ce sont de simples libellés. Toutes les données doivent être cohérentes entre elles (N et mm ⇒ E en MPa et ρg en N/mm³ ; kN et m ⇒ E en kPa).
   - **Matériaux** : E, ν, ρg.
   - **Sections** : S, J2 = ∫x2² dS (flexion Mf3), J3 = ∫x3² dS (flexion Mf2), I (torsion). Le bouton *Rectangle* calcule tout, fibres extrêmes comprises. Les **fibres extrêmes** (x2 et x3 min/max) sont nécessaires aux contraintes.
3. **Panneau Nœuds** : coordonnées globales et liaison. L'icône ⚙ ouvre la saisie ddl par ddl : liaison non standard ou déplacement imposé non nul.
4. **Panneau Poutres** : nœuds amont et aval, section, angle ψ, degrés de liberté internes (menu de la colonne *ddl int.* : 1 = libéré). On peut aussi utiliser l'outil *Nouvelle poutre* de la vue, puis cliquer sur deux nœuds.
5. **Panneau Charges** : poids propre, forces et couples nodaux en repère global, charges réparties en repère local (variation linéaire).

Pour une charge concentrée en travée, ou pour obtenir des résultats en un point intermédiaire, discrétisez la poutre : ciseaux dans la liste, *Discrétiser* dans l'inspecteur ou clic droit dans la vue. La solution reste exacte.

Les nombres utilisent le point décimal : `1.75632e3`, `1756.32`. Pour modifier une valeur, cliquez dessus, tapez, puis Entrée.

## 4. Conventions

### Repères

- **Repère global OXYZ** : OY est la verticale ascendante (le poids propre agit selon −Y).
- **Repère local (x1, x2, x3)** : x1 va de l'amont vers l'aval.
  - Par défaut, x2 = Z × x1 normé, donc x2 reste dans le plan OXY pour une structure plane, et x3 = x1 × x2.
  - Pour une poutre parallèle à Z, x2 = Y.
  - ψ fait tourner (x2, x3) autour de x1.

### Efforts intérieurs (convention actuelle du cours)

Les efforts intérieurs sont le torseur des actions de la partie **aval** sur la partie **amont**, réduit en G :

- résultante (N, T2, T3) ;
- moment (Mt, Mf2, Mf3).

La contrainte normale vaut :

```
σ11 = N/S − Mf3·x2/J2 + Mf2·x3/J3        N > 0 en traction
```

> **Différence avec JEFBAR 09.** L'ancien logiciel utilisait l'action amont → aval (N > 0 en compression). Tous les efforts intérieurs de JEFBAR NG sont donc **de signe opposé** à ceux de JEFBAR 09 ; déplacements et réactions sont identiques. Correspondance des inerties : Iz (JEFBAR 09) = J2, Iy = J3, Kt = I.

Dans les diagrammes, N, T2 et Mt sont reportés selon x2, T3 et Mf2 selon x3, et Mf3 selon −x2, c'est-à-dire du côté des fibres tendues.

## 5. Contraintes normales

Dès que les fibres extrêmes d'une section sont définies, le panneau *Résultats* indique la **section la plus sollicitée** (poutre, abscisse, fibre), σ11, et les contributions séparées de l'effort normal (N/S) et de la flexion, en valeur et en pourcentage. C'est la question (d) du TP.

L'inspecteur d'une poutre donne σ11 maximal et minimal à l'abscisse choisie par le curseur `s`, et sur toute la poutre.

## 6. Flambement linéaire

*Flambement* (F6) résout (K + λ·K_G(N))·φ = 0, où N est l'effort normal du calcul statique sous le chargement courant (cas de poids propre compris).

- **λ** est le coefficient critique : la **charge critique vaut λ × le chargement appliqué**. Pour obtenir directement P_cr, appliquer une charge unitaire.
- Les modes sont triés par λ croissant. Dans le panneau *Flambement*, un clic sur un mode l'affiche ; la couche *Flambement* de la barre du bas permet de l'animer.
- Réglages (panneau *Flambement*) : nombre de modes, sous-éléments par poutre (8 par défaut ; l'erreur sur λ est d'environ 0,01 %).
- Exemple fourni : *Fichier → Exemples → Poteau d'Euler bi-articulé*. On obtient λ1 = π²EJ/L² = 4935 N pour une charge de 1 N.

Limites : flexion seulement (pas de déversement, ni de torsion ou flexion-torsion des profils minces) ; matériau élastique ; structure parfaite.

## 7. Fichiers

| Fichier | Contenu |
|---|---|
| `.jfb` | projet JEFBAR NG (texte JSON lisible) : *Enregistrer* (Ctrl+S) |
| `.STR` (+ `.FOR`) | fichiers JEFBAR 09, ouverts par *Ouvrir* (Ctrl+O) ; le `.FOR` de même nom est lu automatiquement. Enregistrez ensuite au format `.jfb`. |
| `.txt` | rapport complet (mise en page proche de JEFBAR 09) |
| `.csv` | efforts le long des poutres (21 points par poutre) ou déplacements et réactions ; option « virgule décimale » pour Excel en français |
| `.png` / `.svg` | image de la vue. Le SVG est vectoriel et s'insère tel quel dans un rapport. |

On peut aussi ouvrir un fichier en le glissant sur la fenêtre ou sur l'icône de l'exécutable. Le dossier `exemples/` contient les structures de démonstration au format `.jfb`.

## 8. Raccourcis

| Raccourci | Action |
|---|---|
| Ctrl+N / Ctrl+O / Ctrl+S | nouveau / ouvrir / enregistrer |
| Ctrl+Z / Ctrl+Y | annuler / rétablir |
| F5 | calcul statique |
| F6 | flambement |
| Suppr | supprimer la sélection |
| Échap | désélectionner, quitter l'outil *Poutre* |

## 9. En cas de problème d'affichage

L'exécutable utilise Direct3D 12 / Vulkan, via wgpu. Si la fenêtre reste noire ou ne s'ouvre pas (machine virtuelle, pilote graphique ancien), lancez-le en mode OpenGL :

```
JEFBAR_NG.exe --opengl
```

Pour que ce mode soit permanent, créez un raccourci avec cet argument, ou définissez la variable d'environnement `JEFBAR_RENDERER=opengl`.
