# JEFBAR NG — notice d'utilisation et théorie

JEFBAR NG calcule les structures à poutres droites en 3D (portiques, treillis rigides, grillages) par la méthode des déplacements. Il propose trois analyses :

- **Statique** : déplacements, réactions, efforts intérieurs (N, T2, T3, Mt, Mf2, Mf3) ;
- **Instabilité** : charges critiques et modes de flambement et de déversement (critère statique) ;
- **Dynamique** : fréquences et modes propres de la structure à vide, puis sous charge. La fréquence fondamentale, suivie en fonction de la charge, fait le lien avec l'instabilité (critère dynamique).

Il ne calcule pas les contraintes : on les déduit des efforts intérieurs.

- **Partie A, utilisation** : démarrage, saisie, lecture des résultats, exemples du TP, fichiers.
- **Partie B, théorie** : hypothèses, équations et formalisme du calcul. Chaque section donne l'essentiel, puis des encadrés repliés **▸ Approfondir** développent les démonstrations comme dans un cours. Les parties B et C sont affichées telles quelles dans le logiciel (page *Théorie*), qui lit directement cette notice.
- **Partie C, exemples résolus** : une poutre hyperstatique calculée à la main par la méthode des déplacements, puis le flambement d'un poteau calculé avec 1 et 2 éléments. Ils montrent pas à pas ce que fait le logiciel.

Les encadrés **▸ Approfondir** s'ouvrent d'un clic (GitLab, GitHub, VS Code et la plupart des visionneuses Markdown). Les notes **📌 Notion clé**, toujours visibles, définissent en quelques lignes les termes importants à leur première apparition ; l'index B.13 les recense.

---

# Partie A — Utilisation

## A.1 Démarrage

Double-cliquer sur `JEFBAR_NG.exe` (Windows) ou sur `JEFBAR_NG.app` (macOS). Au démarrage, le portique du TP (`CONFIGURATION_TP`) est chargé et calculé.

La fenêtre se compose de cinq zones :

- **En-tête**, de gauche à droite :
  - fichier courant (un point orange signale des modifications non enregistrées) ;
  - menus *Fichier* et *Exemples* (classés par partie du TP) ;
  - annuler / rétablir ;
  - groupe de **calcul** : cas de poids propre (ignoré, pris en compte, seul), puis bouton **Calculer** (F5) et son menu ▾ (voir ci-dessous) ;
  - état du calcul des analyses demandées : « Résultats à jour », « Calcul en cours… », « À recalculer (F5) » ou « Calcul impossible » ;
  - thème clair ou sombre (icône soleil / lune) ;
  - aide.
- **Barre de navigation** à gauche, en trois groupes. Chaque icône ouvre un panneau latéral :
  - données : *Modèle*, *Nœuds*, *Poutres*, *Charges* ;
  - résultats : *Statique*, *Instabilité*, *Dynamique*. Une pastille indique l'état du résultat : verte à jour, orange périmé (données ou réglages modifiés depuis le calcul), rouge échec ; pas de pastille : pas encore calculé ;
  - documents : *Rapport*, *Théorie*.

  Un nouveau clic sur l'icône active, ou la croix du panneau, le referme pour agrandir la vue. L'icône en bas de la barre rouvre le dernier panneau. Une analyse en cours est signalée par une icône animée.
- **Vue 3D**, avec des barres flottantes :
  - en haut à gauche : vues prédéfinies et cadrage ;
  - en haut au centre : outils *Sélection*, *Nouvelle poutre* et suppression ;
  - en haut à droite : éléments affichés ;
  - en bas : couche de résultats.
- **Inspecteur** : il apparaît à droite de la vue quand un nœud ou une poutre est sélectionné, pour modifier l'élément et lire ses résultats.
- **Barre d'état** en bas : messages, erreurs, taille du modèle et unités.

### Calculer

Tout calcul part du bouton **Calculer** (F5), dans l'en-tête. On choisit d'abord, juste à sa gauche, le **cas de poids propre**. Le menu ▾ accolé au bouton fixe ce que Calculer lance, ainsi que les réglages :

| Analyse | Lancée par Calculer | Réglages dans le menu ▾ |
|---|---|---|
| Statique | toujours | — |
| Instabilité | si cochée (par défaut) | nombre de modes |
| Dynamique | si cochée | nombre de modes, charge P/P_cr des modes sous charge (0,5 par défaut) |

Le menu contient aussi le nombre de **sous-éléments par poutre** (commun aux deux analyses modales, 32 par défaut) et le **calcul statique automatique**, actif par défaut : la statique est alors recalculée après chaque modification. Les analyses Instabilité et Dynamique tournent en arrière-plan, et seules celles qui ne sont pas déjà à jour sont relancées.

Les panneaux de résultats ne contiennent pas de réglages ; ils les rappellent en tête. Si le résultat manque ou est périmé, le panneau propose un bouton qui ne lance que son analyse. Un résultat ne s'affiche que s'il correspond aux données et aux réglages courants ; annuler une modification le fait réapparaître.

## A.2 Vue 3D

| Action | Effet |
|---|---|
| glisser (bouton gauche) | rotation |
| glisser (bouton droit ou molette), ou Maj + glisser | déplacement |
| molette | zoom centré sur le pointeur |
| double-clic | cadrer la structure |
| clic | sélectionner un nœud ou une poutre (ouvre l'inspecteur) |
| clic droit | menu contextuel : discrétiser, ajouter une charge, supprimer… |
| survol d'une poutre | infobulle : abscisse s et efforts intérieurs à l'endroit pointé |

Barre en haut à gauche : `XY`, `XZ`, `YZ` et `3D` donnent les vues de face, de dessus, de côté et axonométrique ; la dernière icône recadre. Tant que vous n'avez pas déplacé la vue, elle se recadre seule quand la fenêtre ou les panneaux changent de taille.

Barre en haut à droite (icônes à bascule) : numéros des nœuds, numéros des poutres, liaisons, charges, repères locaux (x1 rouge, x2 vert, x3 bleu), grille.

Symboles (convention usuelle du dessin de structure) :

| Symbole | Signification |
|---|---|
| point plein | nœud : assemblage rigide des poutres qui y aboutissent |
| rond creux sur une poutre, au ras du nœud | articulation interne : rotation de flexion libérée à cette extrémité (ddl interne) |
| bâti hachuré | encastrement |
| triangle et rond creux | appui articulé (rotule, articulation) |
| triangle, rond creux et rouleaux | appui simple sur un plan |
| losange et texte « libre : … » ou « bloqué : … » | liaison non standard, avec ses ddl en clair ; rond creux si une rotation est libre |

La vue suit le panneau de résultats ouvert : *Statique* (et les panneaux de données) affiche la déformée et les diagrammes, *Instabilité* le mode d'instabilité, **fixe** (équilibre voisin), *Dynamique* les modes de vibration, **animés**. La fin d'un calcul en arrière-plan ne change pas la vue d'un autre panneau.

Barre du bas, selon le panneau ; choix de la couche de résultats :

- **Structure** : géométrie seule ;
- **Déformée** : le curseur règle l'amplification, dont le facteur réel s'affiche en haut à gauche ;
- **N, T2, T3, Mt, Mf2, Mf3** : diagrammes, bleu pour les valeurs positives, orange pour les négatives. Le curseur règle l'échelle ; l'icône T affiche ou masque les valeurs ;
- **Instabilité** (panneau Instabilité) : choix du mode, amplitude ; **Vibration à vide** / **sous charge** (panneau Dynamique) : choix du mode, amplitude, animation. L'icône en forme de flèches circulaires affiche des **nervures** perpendiculaires à la poutre, qui tournent avec la section : elles rendent visible la rotation de torsion, essentielle pour le déversement.

Quand le mode d'une structure plane sort de son plan (déversement, flambement hors plan), la vue passe automatiquement en axonométrie.

## A.3 Saisir une structure

1. **Fichier → Nouvelle structure** (Ctrl+N).
2. **Panneau Modèle** :
   - **Unités** : ce sont de simples libellés. Toutes les données doivent être cohérentes entre elles (N et mm ⇒ E en MPa et ρg en N/mm³ ; kN et m ⇒ E en kPa et ρg en kN/m³).
   - **Matériaux** : E, ν, ρg.
   - **Sections** : S, J2 = ∫x2² dS (flexion Mf3), J3 = ∫x3² dS (flexion Mf2), I (inertie de torsion). Le bouton *Rectangle* calcule S, J2, J3 et I d'une section h × b (h selon x2).
3. **Panneau Nœuds** : coordonnées globales et liaison. L'icône ⚙ ouvre la saisie ddl par ddl : liaison non standard ou déplacement imposé non nul.
4. **Panneau Poutres** : nœuds amont et aval, section, angle ψ, degrés de liberté internes (menu de la colonne *ddl int.* : 1 = libéré). On peut aussi utiliser l'outil *Nouvelle poutre* de la vue, puis cliquer sur deux nœuds.
5. **Panneau Charges** : poids propre, forces et couples nodaux en repère global, charges réparties en repère local (variation linéaire de l'amont à l'aval).

Pour une charge concentrée en travée, ou pour obtenir des résultats en un point intermédiaire, discrétisez la poutre : ciseaux dans la liste, *Discrétiser* dans l'inspecteur ou clic droit dans la vue. La solution reste exacte (voir B.6).

Les nombres utilisent le point décimal : `1.75632e3`, `1756.32`. Pour modifier une valeur, cliquez dessus, tapez, puis Entrée. Une valeur non numérique est refusée au calcul avec un message qui désigne la donnée en cause.

Liaisons standard proposées :

| Liaison | ddl bloqués (repère global) |
|---|---|
| Encastrement | les 6 |
| Rotule 3D | UX, UY, UZ |
| Articulation // OX (OY, OZ) | tout sauf la rotation autour de OX (OY, OZ) |
| Appui sur plan // OXY (OYZ, OXZ) | la seule translation normale au plan : UZ (UX, UY) |
| Liaison non standard | au choix, ddl par ddl, avec valeur imposée éventuellement non nulle |

Une liaison élastique se modélise par une poutre supplémentaire, fixée au milieu extérieur, dont la rigidité représente celle de la liaison.

## A.4 Conventions

### Repères

- **Repère global OXYZ** : OY est la verticale ascendante (le poids propre agit selon −Y).
- **Repère local (x1, x2, x3)** : x1 va de l'amont vers l'aval.
  - Par défaut, x2 = Z × x1 normé, donc x2 reste dans le plan OXY pour une structure plane, et x3 = x1 × x2.
  - Pour une poutre parallèle à Z, x2 = Y.
  - ψ fait tourner (x2, x3) autour de x1.

![Repère global et repère local d'une poutre](docs/figures/fig_reperes.svg)

*Repère global OXYZ et repère local (x1, x2, x3) d'une poutre AB (détails en B.2).*

### Efforts intérieurs (convention actuelle du cours)

Les efforts intérieurs sont le torseur des actions de la partie **aval** sur la partie **amont**, réduit au centre de gravité G de la section :

- résultante (N, T2, T3), avec **N > 0 en traction** ;
- moment (Mt, Mf2, Mf3).

![Convention des efforts intérieurs](docs/figures/fig_efforts_interieurs.svg)

*Sens positifs des efforts intérieurs (détails en B.4).*

> **Différence avec JEFBAR 09.** L'ancien logiciel utilisait l'action amont → aval (N > 0 en compression). Tous les efforts intérieurs de JEFBAR NG sont donc **de signe opposé** à ceux de JEFBAR 09 ; déplacements et réactions sont identiques. Correspondance des inerties : Iz (JEFBAR 09) = J2, Iy = J3, Kt = I.

Dans les diagrammes, N, T2 et Mt sont reportés selon x2, T3 et Mf2 selon x3, et Mf3 selon −x2, c'est-à-dire du côté des fibres tendues.

## A.5 Statique

**Panneau Statique** :

- quatre tuiles de synthèse : déplacement maximal, effort normal extrême, moment fléchissant maximal |(Mf2, Mf3)|, effort tranchant maximal |(T2, T3)|, avec la poutre ou le nœud concerné ;
- **contrôle d'équilibre global** : la résultante et le moment résultant en O de toutes les actions extérieures (charges et réactions) doivent être nuls. L'indicateur vert « Équilibre global vérifié » le confirme (voir B.8) ;
- tableaux des déplacements nodaux, des réactions et des efforts intérieurs aux extrémités des poutres ;
- **moments extrêmes en travée** : position et valeur des extrema de Mf2 et Mf3 strictement à l'intérieur des poutres (là où l'effort tranchant correspondant s'annule). Sans charge répartie, les moments sont linéaires et leurs extrema sont aux extrémités ;
- export CSV, avec l'option « virgule décimale » pour Excel en français.

**Inspecteur d'une poutre** : le curseur `s` donne les six efforts intérieurs à l'abscisse choisie, ainsi que les extrema en travée.

Pour exploiter les résultats (contraintes, dimensionnement), relevez les efforts intérieurs dans la section voulue : dans l'inspecteur, dans le tableau des extrémités, ou dans le CSV des efforts le long des poutres (21 points par poutre). Pour une section précise, discrétisez la poutre à cet endroit.

## A.6 Instabilité : flambement et déversement

L'analyse *Instabilité* résout (K + λ·K_G)·φ = 0 (critère statique de bifurcation). B.9 explique d'où vient cette équation, à partir de l'équilibre d'un poteau sur sa configuration déformée ; l'exemple C.2 la résout à la main. K_G dépend des efforts intérieurs du calcul statique sous le chargement courant, cas de poids propre compris :

- l'**effort normal** N provoque le flambement par flexion ;
- les **moments fléchissants** Mf2 et Mf3, couplés à la torsion, provoquent le déversement.

Lecture des résultats :

- **λ** est le coefficient critique : la **charge critique vaut λ × le chargement appliqué**. Pour l'obtenir directement, appliquer une charge unitaire. Quand le chargement est une force unique, le panneau affiche aussi la force critique.
- Les modes sont triés par λ croissant. Chacun porte une pastille de **nature**, déduite de la répartition de son énergie de déformation : *flexion* (flambement), *flexion-torsion* (déversement), *torsion*. La barre colorée détaille cette répartition : traction, flexion dans le plan (x1, x2), flexion dans le plan (x1, x3), torsion.
- Un clic sur un mode l'affiche dans la vue ; la couche *Instabilité* de la barre du bas permet de l'animer.

Réglages (menu ▾ de Calculer) : nombre de modes ; sous-éléments par poutre (32 par défaut). L'erreur sur λ est inférieure à 0,001 % pour le flambement et à 0,2 % pour le déversement.

Limites : section bisymétrique, gauchissement libre (sections pleines, lames), charges appliquées au centre de gravité (l'effet de la hauteur du point d'application d'une charge sur le déversement n'est pas représenté), structure parfaite, matériau élastique.

## A.7 Dynamique : vibrations à vide et sous charge

L'analyse *Dynamique* comprend deux parties, affichées dans le même panneau.

**Vibrations à vide.** Fréquences et modes propres de la structure non chargée : (K − ω²·M)·φ = 0 (voir B.10). La masse vient du poids volumique ρg des matériaux, ρ = ρg / g, avec g déduit de l'unité de longueur (m, dm, cm ou mm). Un poids volumique nul ou une autre unité de longueur sont signalés par un message. Le panneau donne la fréquence fondamentale f0 (et ω0 = 2π f0), puis la liste des modes avec leur fréquence, leur nature et la répartition de leur énergie. La couche *Vibration à vide* de la vue les anime.

**Sous charge.** Ce n'est pas une analyse de plus, mais les vibrations de la structure **chargée**, autour de son équilibre sous une fraction de la charge critique : (K + Λ·K_G − ω²·M)·φ = 0 (voir B.11). S'il existe une charge critique sous le chargement courant, le panneau donne :

- le coefficient critique λ1 ;
- la **courbe fréquence–charge** : la plus basse fréquence f1 pour P / P_cr = 0 ; 0,1 ; … ; 0,995, tracée en (f1/f0)² en fonction de P/P_cr, avec deux références : la droite 1 − P/P_cr (flambement d'un poteau bi-articulé) et la parabole 1 − (P/P_cr)² (déversement) ;
- les **modes de vibration sous P** = (fraction) × P_cr, fraction réglée dans le menu ▾ de Calculer (0,5 par défaut), animés par la couche *Vibration sous charge*.

La fréquence s'annule à la charge critique : c'est le critère dynamique de stabilité. En pratique, extrapoler la courbe mesurée à f1 = 0 donne la charge critique sans atteindre l'instabilité. Sans charge critique (traction pure, par exemple), seule la partie à vide est donnée, avec une explication.

## A.8 Exemples du TP

Le menu *Exemples* contient les données du TP GMtc2 :

| Exemple | Données | Résultat attendu |
|---|---|---|
| Portique du TP (CONFIGURATION_TP) | portique articulé, F1 = F2 = 10 N, section 8 × 25 mm | efforts du TP « hyperstaticité » |
| Flambement encastrée–encastrée | polycarbonate 9,70 × 19,65 mm, E = 2,3 GPa, L = 480 mm, 1 N en tête | λ1 = 4π²EJ/L² ≈ 589 N |
| Flambement encastrée–articulée | idem, L = 496 mm | λ1 = 20,19 EJ/L² ≈ 282 N |
| Flambement articulée–articulée | idem, L = 512 mm | λ1 = π²EJ/L² ≈ 129 N |
| Déversement encastrée–encastrée | lame acier 3 × 30 mm, E = 210 GPa, ν = 0,28, L = 800 mm, couples ±310 N·mm (bras de levier de 310 mm pour 1 N) | λ1 = (2π/L)√(E Jz G Jt) / 310 mm ≈ 449 N |

Les poteaux sont verticaux (axe Y), avec l'épaisseur de 9,70 mm dans le plan OXY : ils flambent dans ce plan. La lame de déversement est horizontale, sa hauteur de 30 mm selon Y. Ses extrémités sont bloquées en flexion latérale et en torsion, et libres en rotation dans le plan de chargement, où les couples sont appliqués. L'inertie de torsion est celle des profils minces, Jt = h e³/3, comme dans l'énoncé.

Le coefficient de Poisson (0,37) et la masse volumique (1 200 kg/m³) du polycarbonate ne figurent pas sur la fiche de salle : ce sont des valeurs usuelles, qui n'interviennent que dans les vibrations et la torsion.

## A.9 Fichiers

| Fichier | Contenu |
|---|---|
| `.jfb` | projet JEFBAR NG (texte JSON lisible) : *Enregistrer* (Ctrl+S) |
| `.STR` (+ `.FOR`) | fichiers JEFBAR 09, ouverts par *Ouvrir* (Ctrl+O) ; le `.FOR` de même nom est lu automatiquement, quelle que soit la casse de son extension. Enregistrez ensuite au format `.jfb`. |
| `.txt` | rapport complet (mise en page proche de JEFBAR 09) : données, statique et, s'ils sont calculés, instabilité et dynamique (vibrations à vide et sous charge) |
| `.csv` | efforts le long des poutres (21 points par poutre) ou déplacements et réactions |
| `.png` / `.svg` | image de la vue. Le SVG est vectoriel et s'insère tel quel dans un rapport. |

On peut aussi ouvrir un fichier en le glissant sur la fenêtre ou sur l'icône de l'exécutable. Le dossier `exemples/` contient les structures de démonstration au format `.jfb`, dont `poutre_hyperstatique.jfb`, l'exemple résolu à la main en C.1. Les fichiers `.jfb` de la version 1.0, qui contenaient des « fibres extrêmes » de section, s'ouvrent sans modification.

## A.10 Raccourcis

| Raccourci (⌘ au lieu de Ctrl sur Mac) | Action |
|---|---|
| Ctrl+N / Ctrl+O / Ctrl+S | nouveau / ouvrir / enregistrer |
| Ctrl+Z / Ctrl+Y | annuler / rétablir |
| F5 | Calculer : statique et analyses cochées |
| Suppr | supprimer la sélection |
| Échap | désélectionner, quitter l'outil *Poutre* |

## A.11 Messages d'erreur fréquents

| Message | Cause et remède |
|---|---|
| « La structure est un mécanisme : le déplacement UZ du nœud 3 n'est pas retenu » | la rigidité est nulle pour ce ddl. Cas typique : structure plane sans blocage hors plan, ou articulations internes trop nombreuses autour du nœud. Bloquer le ddl (liaison non standard) ou supprimer un relâchement. |
| « Les degrés de liberté internes de la poutre 2 la rendent instable » | la poutre seule est un mécanisme : par exemple la rotation de torsion θ1 libérée aux deux extrémités. |
| « Aucune instabilité sous ce chargement » | aucune poutre n'est comprimée ni suffisamment fléchie (traction pure, par exemple) : pas de charge critique. |
| « Pas de masse » | le poids volumique ρg des matériaux est nul : le définir dans le panneau *Modèle* pour calculer les vibrations. |
| « Données invalides » | liste des données incohérentes : E ≤ 0, ν hors de ]−1 ; 0,5[, section nulle, nœud ou section inexistant, valeur non numérique… |
| Fenêtre noire au démarrage | pilote graphique ancien ou machine virtuelle : lancer `JEFBAR_NG.exe --opengl`, ou définir la variable d'environnement `JEFBAR_RENDERER=opengl`. |

---

# Partie B — Théorie

Chaque section donne d'abord l'essentiel : hypothèses, équations, résultat utilisé par le logiciel. Les encadrés repliés **▸ Approfondir** développent les démonstrations, à la manière d'un cours. On peut les sauter en première lecture. La partie C reprend ces notions sur deux exemples calculés entièrement à la main.

## B.1 Hypothèses

1. **Poutres droites** à section constante, reliées en des **nœuds** ; un nœud commun à plusieurs poutres est un assemblage **rigide**, sauf relâchement explicite (ddl interne, B.7).
2. **Théorie de Navier-Bernoulli** : les sections droites restent planes et perpendiculaires à la fibre moyenne déformée. La déformation d'effort tranchant est négligée (élancement suffisant).
3. **Matériau élastique linéaire isotrope** (E, ν, G = E/2(1+ν)).
4. **Petites perturbations** : équilibre écrit sur la configuration initiale, sauf pour l'instabilité (B.9), où l'équilibre est écrit sur la configuration déformée.
5. **Axes principaux** : x2 et x3 sont les axes principaux d'inertie de la section, issus de G ; le centre de torsion est confondu avec G. Flexion, torsion et traction sont donc **découplées**.
6. **Torsion de Saint-Venant** uniforme : le gauchissement est libre ; I est l'inertie (constante) de torsion.

Sous ces hypothèses, la méthode des déplacements donne la **solution exacte** de la théorie des poutres (B.6) : les résultats ne dépendent pas d'un maillage.

<details>
<summary><b>▸ Approfondir : domaine de validité des hypothèses</b></summary>

- **Élancement.** Navier-Bernoulli néglige la déformation d'effort tranchant. Pour une console rectangulaire de longueur L et de hauteur h chargée en bout, la flèche due au tranchant rapportée à celle de flexion vaut 3EJ/(κGSL²) = 0,3 (E/G)(h/L)² (κ = 5/6), soit environ 0,8 (h/L)² pour un acier (E/G ≈ 2,6). Elle reste sous 1 % dès que L/h > 9 environ. En deçà (poutres courtes, sandwichs, matériaux très anisotropes), il faudrait une théorie de Timoshenko.
- **Petites perturbations.** L'équilibre est écrit sur la géométrie initiale : on confond configurations initiale et déformée. C'est exactement ce qui interdit de voir le flambement, qui naît du bras de levier que la déformée donne à l'effort normal. B.9 lève cette hypothèse, au second ordre seulement.
- **Axes principaux et centre de torsion en G.** Vrai pour toute section bisymétrique (rectangle, cercle, I symétrique). Pour une cornière ou un U, le centre de torsion est excentré : flexion et torsion se couplent, ce que JEFBAR NG ne représente pas.
- **Gauchissement libre.** Correct pour les sections pleines et les lames ; pour un profilé ouvert mince (I, H), le gauchissement empêché aux appuis ajoute une rigidité EI_ω qui augmente sensiblement la charge de déversement.

</details>

## B.2 Repères et changement de base

![Repère global et repère local d'une poutre](docs/figures/fig_reperes.svg)

*Figure B.1 — À gauche, le repère global OXYZ et le repère local (G, x1, x2, x3) d'une poutre AB. À droite, la section vue de l'aval : l'angle ψ fait tourner (x2⁰, x3⁰) autour de x1.*

Le repère local d'une poutre AB est construit à partir des positions des nœuds :

$$
\mathbf{x}_1 = \frac{\mathbf{AB}}{\lVert\mathbf{AB}\rVert},\qquad
\mathbf{x}_2^0 = \frac{\mathbf{Z}\wedge\mathbf{x}_1}{\lVert\mathbf{Z}\wedge\mathbf{x}_1\rVert}\ \ (\text{ou } \mathbf{Y} \text{ si } \mathbf{x}_1 \parallel \mathbf{Z}),\qquad
\mathbf{x}_3^0 = \mathbf{x}_1\wedge\mathbf{x}_2^0
$$

puis l'angle ψ fait tourner (x2, x3) autour de x1 :

$$
\mathbf{x}_2 = \cos\psi\,\mathbf{x}_2^0 + \sin\psi\,\mathbf{x}_3^0,\qquad
\mathbf{x}_3 = -\sin\psi\,\mathbf{x}_2^0 + \cos\psi\,\mathbf{x}_3^0 .
$$

La matrice de passage **R** (3×3) a pour lignes les composantes globales de x1, x2, x3 : un vecteur global **v** a pour composantes locales **R v**. Pour les 12 ddl d'une poutre (translation et rotation en A, puis en B), **T** = diag(**R**, **R**, **R**, **R**).

<details>
<summary><b>▸ Approfondir : pourquoi Kₑ = Tᵀ k T</b></summary>

Les déplacements locaux des extrémités s'obtiennent à partir des déplacements globaux par **q** = **T** **U**ₑ. Les actions locales **f** = **k q** sont des vecteurs (forces et couples) : leurs composantes globales sont **F**ₑ = **T**ᵀ**f**, car **T** est orthogonale (**T**⁻¹ = **T**ᵀ). D'où

$$
\mathbf{F}_e = \mathbf{T}^T\mathbf{k}\,\mathbf{T}\,\mathbf{U}_e = \mathbf{K}_e\,\mathbf{U}_e .
$$

Autre lecture : l'énergie de déformation ½ **q**ᵀ**k q** est un scalaire, indépendant du repère. En y reportant **q** = **T U**ₑ, on obtient ½ **U**ₑᵀ(**T**ᵀ**k T**)**U**ₑ.

Exemple : pour une poutre dans le plan OXY, inclinée de α sur OX, x1 = (cos α, sin α, 0), x2 = (−sin α, cos α, 0) et x3 = Z. La rotation autour de Z est la même dans les deux repères (θ3 = θZ) : seules les translations se projettent.

</details>

## B.3 Cinématique et déformations

On note, dans le repère local et en fonction de l'abscisse s ∈ [0, L] :

- u1(s), u2(s), u3(s) : déplacement du centre de gravité ;
- θ1(s), θ2(s), θ3(s) : rotation de la section.

L'hypothèse de Navier-Bernoulli impose

$$
\theta_3 = u_2',\qquad \theta_2 = -u_3' .
$$

Le déplacement axial d'un point (x2, x3) de la section vaut u1 − x2 θ3 + x3 θ2, d'où la déformation axiale

$$
\varepsilon_{11} = u_1' - x_2\,u_2'' - x_3\,u_3'' .
$$

Dans les exemples plans (flexion dans le plan (x1, x2)), on note simplement v = u2, d'où θ3 = v' et ε11 = u1' − x2 v''.

<details>
<summary><b>▸ Approfondir : origine des relations θ3 = u2′ et θ2 = −u3′</b></summary>

La section reste perpendiculaire à la fibre moyenne. La tangente à la fibre déformée a pour pente u2' dans le plan (x1, x2) : la section tourne donc de θ3 = u2' autour de x3, dans le sens direct (de x1 vers x2).

Dans le plan (x1, x3), une pente u3' > 0 fait tourner la section de x1 vers x3. Autour de x2, le sens direct va de x3 vers x1 (car x3 ∧ x1 = x2) : la rotation vaut donc −u3'. Ce signe moins se retrouve dans la loi de comportement Mf2 = −EJ3 u3'' et dans la matrice de flexion (x1, x3), où les termes en 6L changent de signe.

Le point (x2, x3) de la section se déplace de **u** + **θ** ∧ (x2 **x**2 + x3 **x**3). Sa composante sur x1 vaut u1 + θ2 x3 − θ3 x2, d'où ε11 = du1/ds + x3 θ2' − x2 θ3' = u1' − x3 u3'' − x2 u2''.

</details>

## B.4 Efforts intérieurs et lois de comportement

![Convention des efforts intérieurs](docs/figures/fig_efforts_interieurs.svg)

*Figure B.2 — Efforts intérieurs : action de la partie aval sur la partie amont, réduite en G. À gauche, sens positifs dans le plan (x1, x2) : en gris, les efforts opposés exercés par l'amont sur l'aval. À droite, sur la facette de l'amont, les trois composantes de la résultante (N, T2, T3) et celles du moment (Mt, Mf2, Mf3), selon x1, x2, x3.*

En la section d'abscisse s, le torseur des actions de la partie aval (s' > s) sur la partie amont (s' < s), réduit en G et projeté sur (x1, x2, x3), a pour éléments de réduction :

$$
\mathbf{R} = N\,\mathbf{x}_1 + T_2\,\mathbf{x}_2 + T_3\,\mathbf{x}_3,\qquad
\mathbf{M}_G = M_t\,\mathbf{x}_1 + M_{f2}\,\mathbf{x}_2 + M_{f3}\,\mathbf{x}_3 .
$$

> 📌 **Notion clé — torseur des efforts intérieurs.**
> Un **torseur** représente un ensemble d'actions mécaniques par deux vecteurs : sa résultante et son moment en un point. Les **efforts intérieurs** sont le torseur des actions de cohésion qu'une partie de la poutre exerce sur l'autre à travers une coupure fictive. Leur signe dépend de la convention choisie : ici, action de l'aval sur l'amont, réduite au centre de gravité G de la section.


Avec σ11 = E ε11, N = ∫σ11 dS, Mf2 = ∫x3 σ11 dS, Mf3 = −∫x2 σ11 dS, et les inerties principales J2 = ∫x2² dS, J3 = ∫x3² dS (∫x2 dS = ∫x3 dS = ∫x2x3 dS = 0), on obtient les **lois de comportement** :

$$
N = ES\,u_1',\qquad M_t = GI\,\theta_1',\qquad M_{f2} = EJ_3\,\theta_2' = -EJ_3\,u_3'',\qquad M_{f3} = EJ_2\,\theta_3' = EJ_2\,u_2'' .
$$

Mf3 est donc associé à la flexion dans le plan (x1, x2), de rigidité EJ2, et Mf2 à la flexion dans le plan (x1, x3), de rigidité EJ3. En notation plane : **Mf3 = EJ v''**, positif quand les fibres inférieures (x2 < 0) sont tendues.

<details>
<summary><b>▸ Approfondir : calcul des intégrales et découplage</b></summary>

Avec ε11 = u1' − x2 u2'' − x3 u3'' :

$$
N = \int_S E\varepsilon_{11}\,dS = E\left(u_1'\!\int dS - u_2''\!\int x_2\,dS - u_3''\!\int x_3\,dS\right) = ES\,u_1' ,
$$

$$
M_{f3} = -\int_S x_2\,E\varepsilon_{11}\,dS = E\left(-u_1'\!\int x_2\,dS + u_2''\!\int x_2^2\,dS + u_3''\!\int x_2x_3\,dS\right) = EJ_2\,u_2'' .
$$

Les termes croisés disparaissent parce que G est le centre de gravité (∫x2 dS = ∫x3 dS = 0) et que x2, x3 sont principaux (∫x2x3 dS = 0) : c'est l'origine du **découplage** traction / flexion (x1, x2) / flexion (x1, x3). Le signe moins de la définition de Mf3 vient de ce que le moment en G d'une contrainte σ11 x1 appliquée au point x2 x2 vaut (x2 x2) ∧ (σ11 x1) = −x2 σ11 x3.

Pour le TP, la contrainte normale se déduit des efforts par σ11 = N/S − Mf3 x2/J2 + Mf2 x3/J3 : JEFBAR NG ne la calcule pas, c'est une partie du travail demandé.

</details>

## B.5 Équations d'équilibre

Pour une charge répartie **p**(s) = p1 x1 + p2 x2 + p3 x3 (par unité de longueur, linéaire en s), l'équilibre d'un tronçon élémentaire donne

$$
\frac{d\mathbf{R}}{ds} + \mathbf{p} = \mathbf{0},\qquad
\frac{d\mathbf{M}_G}{ds} + \mathbf{x}_1\wedge\mathbf{R} = \mathbf{0},
$$

soit, en composantes (JEFBAR NG ne prend pas de couple réparti) :

$$
N' + p_1 = 0,\quad T_2' + p_2 = 0,\quad T_3' + p_3 = 0,\quad M_t' = 0,\quad M_{f2}' - T_3 = 0,\quad M_{f3}' + T_2 = 0 .
$$

En combinant avec B.4 :

$$
ES\,u_1'' = -p_1,\qquad GI\,\theta_1'' = 0,\qquad EJ_2\,u_2'''' = p_2,\qquad EJ_3\,u_3'''' = p_3 .
$$

<details>
<summary><b>▸ Approfondir : équilibre du tronçon [s, s + ds]</b></summary>

Le tronçon reçoit l'action de l'aval en s + ds, (**R**(s+ds), **M**(s+ds)), celle de l'amont en s, (−**R**(s), −**M**(s)), et la charge **p** ds. Résultante :

$$
\mathbf{R}(s+ds) - \mathbf{R}(s) + \mathbf{p}\,ds = \mathbf{0}\ \Rightarrow\ \mathbf{R}' + \mathbf{p} = \mathbf{0}.
$$

Moment en G(s) : le point d'application de **R**(s+ds) est en G(s) + ds **x**1, d'où

$$
\mathbf{M}(s+ds) - \mathbf{M}(s) + ds\,\mathbf{x}_1\wedge\mathbf{R}(s+ds) = \mathbf{0}\ \Rightarrow\ \mathbf{M}' + \mathbf{x}_1\wedge\mathbf{R} = \mathbf{0},
$$

au premier ordre (la charge répartie donne un terme d'ordre ds²). Comme x1 ∧ x2 = x3 et x1 ∧ x3 = −x2, on trouve Mf3' + T2 = 0 et Mf2' − T3 = 0. Avec Mf3 = EJ2 u2'', on en tire T2 = −EJ2 u2''', puis EJ2 u2'''' = −T2' = p2.

**À retenir pour B.9.** Ici, le bras de levier de **R**(s+ds) est ds **x**1 : la géométrie *initiale*. Si on le remplace par le vecteur réel entre les deux sections déformées, ds **x**1 + du2 **x**2 + du3 **x**3, l'effort normal crée un moment supplémentaire N du2. C'est l'origine du flambement.

</details>

## B.6 Méthode des déplacements

> 📌 **Notion clé — degré de liberté et méthode des déplacements.**
> Un **degré de liberté** (ddl) est un paramètre indépendant qui décrit la position de la structure : ici, les 3 translations et les 3 rotations de chaque nœud.
> La **méthode des déplacements** prend ces ddl pour inconnues, écrit l'équilibre de chaque nœud et en déduit tout le reste (réactions, efforts intérieurs). Elle s'oppose à la **méthode des forces** de la RdM, qui prend pour inconnues les réactions surabondantes et écrit des conditions de compatibilité des déplacements (comparaison en C.1).


### Matrice de rigidité élémentaire

![Élément de flexion et fonctions de forme](docs/figures/fig_element_hermite.svg)

*Figure B.3 — En haut, les quatre ddl d'un élément de flexion plane : les translations u2A et u2B, et les rotations θ3A et θ3B, qui sont les pentes de la déformée aux extrémités (angle entre l'horizontale et la tangente). En bas, chaque fonction de forme d'Hermite est la déformée obtenue en imposant un ddl égal à 1 et les trois autres nuls.*

> 📌 **Notion clé — fonctions de forme et interpolation d'Hermite.**
> Une **fonction de forme** décrit comment le déplacement varie entre les nœuds en fonction des ddl : v(s) = Σ Nᵢ(s) qᵢ. Chaque Nᵢ vaut 1 pour son ddl et 0 pour les autres.
> L'**interpolation d'Hermite** impose en chaque extrémité la valeur **et** la dérivée : ici v et θ = v'. Deux nœuds × deux conditions = quatre conditions, d'où un polynôme de degré 3 (une cubique). Contrairement à l'interpolation de Lagrange, qui n'impose que des valeurs, elle assure la continuité de la pente d'un élément à l'autre : pas de « pli » dans la déformée, ce qu'exige Navier-Bernoulli.


Une poutre AB a 12 ddl locaux, rangés dans l'ordre (u1, u2, u3, θ1, θ2, θ3) en A puis en B. Sans charge répartie, les solutions de B.5 sont linéaires (u1, θ1) ou cubiques (u2, u3) : les fonctions de forme correspondantes sont **exactes**. Les actions **f** des nœuds sur les extrémités de la poutre sont reliées aux déplacements **q** des extrémités par **f** = **k q**, où **k** (12×12) se décompose en quatre blocs découplés :

- traction (u1A, u1B) et torsion (θ1A, θ1B) :

$$
\frac{ES}{L}\begin{pmatrix}1&-1\\-1&1\end{pmatrix},\qquad \frac{GI}{L}\begin{pmatrix}1&-1\\-1&1\end{pmatrix}
$$

- flexion dans le plan (x1, x2), ddl (u2A, θ3A, u2B, θ3B) :

$$
\frac{EJ_2}{L^3}\begin{pmatrix}12&6L&-12&6L\\6L&4L^2&-6L&2L^2\\-12&-6L&12&-6L\\6L&2L^2&-6L&4L^2\end{pmatrix}
$$

- flexion dans le plan (x1, x3), ddl (u3A, θ2A, u3B, θ2B) : même matrice avec EJ3 et des signes opposés sur les termes en 6L, puisque θ2 = −u3'.

> 📌 **Notion clé — matrice de rigidité.**
> Le terme k_ij de la **matrice de rigidité** est l'action à exercer sur le ddl i quand on impose q_j = 1, tous les autres ddl étant bloqués. Une colonne de **k** est donc un « cas de déplacement unité ». La matrice est symétrique (théorème de réciprocité de Maxwell-Betti) et positive : ½ **q**ᵀ**k q** est l'énergie de déformation, jamais négative.


<details>
<summary><b>▸ Approfondir : d'où vient la matrice de flexion</b></summary>

**Fonctions de forme.** Sans charge, EJ v'''' = 0 : v est un polynôme de degré 3, entièrement déterminé par ses quatre valeurs aux extrémités, v(0) = vA, v'(0) = θA, v(L) = vB, v'(L) = θB. Avec ξ = s/L :

$$
v(s) = N_1(\xi)\,v_A + N_2(\xi)\,\theta_A + N_3(\xi)\,v_B + N_4(\xi)\,\theta_B ,
$$

$$
N_1 = 1 - 3\xi^2 + 2\xi^3,\quad N_2 = L(\xi - 2\xi^2 + \xi^3),\quad N_3 = 3\xi^2 - 2\xi^3,\quad N_4 = L(-\xi^2 + \xi^3).
$$

Chaque Nᵢ vaut 1 pour « son » ddl et 0 pour les trois autres (figure B.3).

**Matrice par l'énergie.** L'énergie de flexion vaut ½∫EJ v''² ds. En y reportant v = **N** **q**, avec **N** = (N1, N2, N3, N4) :

$$
\tfrac12\int_0^L EJ\,v''^2\,ds = \tfrac12\,\mathbf{q}^T\mathbf{k}\,\mathbf{q},\qquad k_{ij} = \int_0^L EJ\,N_i''\,N_j''\,ds .
$$

Par exemple N1'' = (−6 + 12ξ)/L², d'où k11 = EJ/L³ ∫₀¹(−6 + 12ξ)² dξ = 12 EJ/L³. On retrouve la matrice ci-dessus terme à terme.

**Matrice par l'équilibre.** On peut aussi l'obtenir comme en RdM : on impose un déplacement unité sur un ddl, les autres étant bloqués, et on calcule les actions aux extrémités. Par exemple θA = 1 seul donne la poutre bi-encastrée à rotation imposée : moments 4EJ/L en A et 2EJ/L en B (coefficient de transmission ½), et efforts ±6EJ/L². C'est la 2ᵉ colonne de **k**.

</details>

### Charges réparties : forces nodales équivalentes

Une charge répartie est remplacée par les forces nodales **f⁰** opposées aux réactions d'une poutre bi-encastrée sous la même charge. Pour une variation linéaire de pa (en A) à pb (en B) :

$$
f^0_{1A} = \frac{L(2p_{1a}+p_{1b})}{6},\quad f^0_{1B} = \frac{L(p_{1a}+2p_{1b})}{6},
$$

$$
f^0_{2A} = \frac{L(7p_{2a}+3p_{2b})}{20},\quad f^0_{2B} = \frac{L(3p_{2a}+7p_{2b})}{20},\quad
f^0_{\theta 3A} = \frac{L^2(3p_{2a}+2p_{2b})}{60},\quad f^0_{\theta 3B} = -\frac{L^2(2p_{2a}+3p_{2b})}{60},
$$

et de même pour p3 (couples en θ2 de signes opposés). Pour une charge uniforme p, on retrouve pL/2 et ±pL²/12.

<details>
<summary><b>▸ Approfondir : forces nodales équivalentes et travaux virtuels</b></summary>

Les forces nodales **f⁰** sont celles qui travaillent comme la charge répartie dans tout déplacement de l'élément décrit par les fonctions de forme :

$$
\mathbf{q}^{*T}\mathbf{f}^0 = \int_0^L p_2\,v^*\,ds\quad\forall\,\mathbf{q}^*\quad\Rightarrow\quad f^0_i = \int_0^L p_2\,N_i\,ds .
$$

Pour p2 = p uniforme : f⁰_vA = p∫N1 ds = pL/2 et f⁰_θA = p∫N2 ds = pL²/12. Ces valeurs sont aussi les opposées des réactions de la poutre bi-encastrée : ce n'est pas une coïncidence. Les Nᵢ étant les déformées exactes de la poutre bi-encastrée sous déplacements d'extrémité, le théorème de réciprocité de Maxwell-Betti relie les deux calculs.

</details>

### Assemblage et résolution

Les matrices et vecteurs élémentaires sont exprimés en repère global, **K**ₑ = **T**ᵀ **k** **T** et **F**ₑ = **T**ᵀ **f⁰**, puis assemblés (6 ddl par nœud) en **K U = F**. **F** contient les forces et couples nodaux et les forces équivalentes des charges réparties.

Les ddl sont partagés en ddl **libres** (L) et **imposés** (I : liaisons, valeur nulle, ou déplacement imposé non nul) :

$$
\mathbf{K}_{LL}\,\mathbf{U}_L = \mathbf{F}_L - \mathbf{K}_{LI}\,\mathbf{U}_I,\qquad
\mathbf{R}_I = \mathbf{K}_{IL}\,\mathbf{U}_L + \mathbf{K}_{II}\,\mathbf{U}_I - \mathbf{F}_I ,
$$

où **R**_I sont les **réactions de liaison**. **K**_LL, symétrique, est factorisée par **Cholesky** (**K**_LL = **L Lᵀ**). Un pivot nul ou négatif, inférieur à 10⁻¹⁰ fois le terme diagonal initial, signale un **mécanisme** : le ddl correspondant (nœud et composante) est indiqué à l'utilisateur.

> 📌 **Notion clé — matrice définie positive, Cholesky, mécanisme.**
> Une matrice symétrique **K** est **définie positive** si **U**ᵀ**K U** > 0 pour tout **U** ≠ **0** : physiquement, toute déformation coûte de l'énergie.
> La **factorisation de Cholesky** écrit une telle matrice **K** = **L Lᵀ**, avec **L** triangulaire inférieure. Résoudre **K U** = **F** revient alors à deux systèmes triangulaires, faciles à résoudre (**L y** = **F**, puis **Lᵀ U** = **y**).
> Un **mécanisme** est un mouvement possible sans déformation (structure mal tenue) : l'énergie est nulle pour ce mouvement, la matrice n'est plus définie positive et la factorisation échoue.


L'exemple C.1 déroule toutes ces étapes à la main sur une poutre hyperstatique.

<details>
<summary><b>▸ Approfondir : assemblage, équilibre des nœuds et mécanismes</b></summary>

**Assemblage = équilibre des nœuds.** Au nœud n, la force extérieure appliquée équilibre la somme des actions du nœud sur les poutres qui y aboutissent : **F**ₙ = Σₑ **f**ₑ,ₙ. Chaque **f**ₑ s'exprimant en fonction des déplacements nodaux par **K**ₑ **U**ₑ, on additionne les termes de **K**ₑ dans les lignes et colonnes des ddl correspondants. Une ligne de **K U = F** est donc l'équilibre d'un ddl de nœud.

**Pourquoi partitionner.** Sur un ddl imposé, le déplacement est connu mais pas la force (la réaction est inconnue). On résout d'abord les lignes libres (inconnues : déplacements), puis on lit les réactions sur les lignes imposées.

**Pourquoi Cholesky.** **K**_LL est symétrique ; elle est définie positive si la structure est cinématiquement bloquée, car l'énergie ½ **U**ᵀ**K U** est alors strictement positive pour tout déplacement non nul. Cholesky est la factorisation naturelle de ces matrices, deux fois moins coûteuse que LU. Un pivot nul révèle un mode de déplacement d'énergie nulle, c'est-à-dire un **mécanisme** : la structure peut bouger sans se déformer.

</details>

### Pourquoi la solution est exacte

Aux nœuds, la méthode donne la solution exacte, car les fonctions de forme sont des solutions exactes des équations homogènes et les forces équivalentes sont exactes. Le long de chaque poutre, le déplacement est reconstitué par superposition :

- de l'interpolation (linéaire ou cubique d'Hermite) des déplacements des extrémités ;
- de la solution particulière de la poutre bi-encastrée sous la charge répartie, par exemple pour u2 :

$$
EJ_2\,u_2^{p}(s) = \frac{p_{2a}\,s^4}{24} + \frac{(p_{2b}-p_{2a})\,s^5}{120\,L} + c_3 s^3 + c_2 s^2 ,
$$

avec c2 et c3 tels que u2ᵖ et sa dérivée soient nuls en s = 0 et s = L.

Discrétiser une poutre en plusieurs éléments ne change donc pas les résultats : cela crée seulement des nœuds où appliquer une charge concentrée ou lire des valeurs.

Ce n'est **plus vrai pour l'instabilité et les vibrations** (B.9, B.10) : les modes ne sont pas des cubiques, et la subdivision des poutres y devient une vraie approximation (voir la convergence en C.2).

## B.7 Degrés de liberté internes (relâchements)

Un ddl interne libère une composante de l'extrémité de la poutre par rapport au nœud (repère local) : par exemple θ3 libéré en A pour une articulation d'axe x3. L'effort correspondant est alors nul à cette extrémité.

Les ddl libérés (indice c) sont éliminés au niveau de l'élément par **condensation statique** ; les autres (indice r) restent liés aux nœuds :

> 📌 **Notion clé — condensation statique.**
> **Condenser** des ddl, c'est les éliminer en les exprimant en fonction des autres, grâce aux équations où ils apparaissent (ici : l'effort correspondant est nul). L'élément condensé ne garde que les ddl reliés aux nœuds, avec une rigidité modifiée **k**\*.


$$
\mathbf{k}^* = \mathbf{k}_{rr} - \mathbf{k}_{rc}\,\mathbf{k}_{cc}^{-1}\,\mathbf{k}_{cr},\qquad
\mathbf{f}^{0*} = \mathbf{f}^0_r - \mathbf{k}_{rc}\,\mathbf{k}_{cc}^{-1}\,\mathbf{f}^0_c,\qquad
\mathbf{q}_c = \mathbf{k}_{cc}^{-1}\left(\mathbf{f}^0_c - \mathbf{k}_{cr}\,\mathbf{q}_r\right).
$$

Si **k**_cc n'est pas définie positive, la poutre seule est un mécanisme (par exemple θ1 libéré aux deux bouts) : le calcul est refusé avec un message.

<details>
<summary><b>▸ Approfondir : démonstration de la condensation, et un exemple</b></summary>

On écrit **f** = **k q** − **f⁰** par blocs. L'action sur un ddl libéré est nulle : **f**_c = **0**, soit **k**_cr **q**_r + **k**_cc **q**_c − **f⁰**_c = **0**, d'où **q**_c. En reportant dans la ligne des ddl conservés, **f**_r = **k**_rr **q**_r + **k**_rc **q**_c − **f⁰**_r, on obtient **f**_r = **k**\* **q**_r − **f⁰**\*.

Exemple : flexion plane, θ3 libéré en B (poutre articulée en B). Avec q_c = θB :

$$
\theta_B = -\frac{1}{4L^2}\left(6L\,v_A + 2L^2\,\theta_A - 6L\,v_B\right),\qquad
\mathbf{k}^* = \frac{3EJ}{L^3}\begin{pmatrix}1&L&-1\\L&L^2&-L\\-1&-L&1\end{pmatrix}
$$

pour les ddl (vA, θA, vB). On reconnaît la rigidité 3EJ/L³ de la console et la raideur en rotation 3EJ/L de la poutre encastrée–articulée.

</details>

## B.8 Post-traitement

### Actions aux extrémités et efforts intérieurs

Une fois **U** connu, on reconstitue pour chaque poutre les déplacements locaux de ses extrémités **q** (ddl libérés compris), puis les actions des nœuds sur la poutre :

$$
\mathbf{f} = \mathbf{k}\,\mathbf{q} - \mathbf{f}^0 .
$$

L'équilibre du tronçon [0, s] (action du nœud A, notée (**F**_A, **M**_A), charge répartie sur [0, s], et action de l'aval sur l'amont en s) donne les efforts intérieurs. En notant

$$
Q_k(s) = \int_0^s p_k\,dt,\qquad I_k(s) = \int_0^s (s-t)\,p_k\,dt ,
$$

$$
N = -F_{A1} - Q_1,\quad T_2 = -F_{A2} - Q_2,\quad T_3 = -F_{A3} - Q_3,\quad M_t = -M_{A1},
$$

$$
M_{f2} = -M_{A2} - s\,F_{A3} - I_3,\qquad M_{f3} = -M_{A3} + s\,F_{A2} + I_2 .
$$

<details>
<summary><b>▸ Approfondir : pourquoi ces signes</b></summary>

Isolons le tronçon [0, s] (partie amont de la coupure). Il reçoit l'action du nœud A, (**F**_A, **M**_A), la charge répartie sur [0, s], et l'action de l'aval en s, qui est par définition (**R**(s), **M**(s)). Résultante : **F**_A + ∫₀ˢ**p** dt + **R**(s) = **0**, d'où N = −F_A1 − Q1, etc.

Moments en G(s) : la force **F**_A est appliquée en A = G(s) − s **x**1, son moment en G(s) vaut (−s **x**1) ∧ **F**_A. Sa composante sur x3 vaut −s F_A2 et sa composante sur x2 vaut +s F_A3. L'équilibre donne Mf3 = −M_A3 + s F_A2 + I2 et Mf2 = −M_A2 − s F_A3 − I3. L'exemple C.1 applique ces formules.

</details>

### Moments extrêmes en travée

D'après B.5, Mf3 est extrémal là où T2 s'annule, et Mf2 là où T3 s'annule. Pour une charge linéaire, T est un polynôme du second degré en s : ses racines sont calculées par la forme numériquement stable

$$
q = -\tfrac12\left(b + \operatorname{sgn}(b)\sqrt{b^2-4ac}\right),\qquad s_1 = q/a,\quad s_2 = c/q ,
$$

qui reste précise quand la charge est presque uniforme (a ≈ 0). Seules les racines strictement comprises entre 0 et L sont retenues.

### Contrôle d'équilibre global

La résultante et le moment résultant en O de toutes les actions extérieures (forces nodales, charges réparties, réactions) doivent être nuls. JEFBAR NG les compare à la somme des intensités de ces actions (et, pour le moment, à cette somme multipliée par la dimension de la structure) ; l'équilibre est déclaré vérifié en dessous d'un rapport de 10⁻⁸.

### Poids propre

Il est traité comme une charge répartie uniforme ρg·S selon −Y, projetée sur le repère local de chaque poutre. Trois cas : ignoré, ajouté aux autres charges, ou seul.

## B.9 Instabilité : de l'équilibre déformé à (K + λK_G)φ = 0

JEFBAR NG calcule les charges critiques en résolvant le problème aux valeurs propres

$$
\left(\mathbf{K} + \lambda\,\mathbf{K}_G\right)\boldsymbol{\varphi} = \mathbf{0},
$$

où **K** est la rigidité élastique (B.6), **K**_G la **rigidité géométrique**, construite sur les efforts intérieurs du calcul statique, et λ le **coefficient critique** : la charge critique vaut λ fois le chargement appliqué.

> 📌 **Notion clé — équilibre fondamental, bifurcation, rigidité géométrique.**
> L'**équilibre fondamental** est la solution qui existe pour toute charge : poteau droit, seulement comprimé. Une **bifurcation** est une charge à partir de laquelle une autre famille d'équilibres (fléchis) se sépare de la solution fondamentale. La **charge critique** est la première bifurcation.
> La **rigidité géométrique** ne dépend pas du matériau mais des efforts intérieurs et de la géométrie. Une corde tendue (N > 0) résiste latéralement grâce à sa tension ; un poteau comprimé (N < 0) perd au contraire de la rigidité latérale. Quand cette perte compense la rigidité élastique, la structure flambe.


Cette section montre d'où vient cette équation. On part de l'équilibre d'un poteau écrit sur sa configuration déformée, comme en RdM, puis on passe par trois étapes : l'équilibre voisin, la forme énergétique, la discrétisation.

| Étape | Ce qu'on écrit | Résultat |
|---|---|---|
| 1. Équilibre déformé (B.9.1) | équilibre d'un tronçon dx, inertie comprise | EJ v'''' + P v'' + ρS v̈ = 0 |
| 2. Équilibre voisin (B.9.2) | on cherche une solution statique, ω = 0 | EJ v'''' + P v'' = 0, valeurs propres P_n |
| 3. Forme énergétique (B.9.3) | forme faible de l'étape 2 | Π₂(v) = ½∫EJ v''² − ½P∫v'² ; stabilité ⇔ Π₂ > 0 |
| 4. Discrétisation (B.9.4) | v approché par des cubiques d'Hermite | (**K** − P**G**)**φ** = **0**, soit (**K** + λ**K**_G)**φ** = **0** |
| 5. Généralisation 3D (B.9.5) | N variable, flexion déviée, torsion | flambement et déversement de toute la structure |

Les trois premières étapes donnent exactement les mêmes charges critiques : ce sont trois écritures du même problème. L'étape 4 est une approximation, qui converge vers la valeur exacte quand on subdivise (exemple C.2).

### B.9.1 Équilibre sur la configuration déformée

![Poteau comprimé et tronçon dx sur la configuration déformée](docs/figures/fig_poteau_deforme.svg)

*Figure B.4 — (a) Poteau articulé–articulé sous une charge P de direction fixe, dans une configuration fléchie voisine de l'équilibre droit. (b) Tronçon [x, x + dx] isolé : P est vertical, V est la composante horizontale (perpendiculaire à l'axe initial) de l'effort intérieur, M le moment.*

Le poteau, d'axe x vertical, est comprimé par une force P > 0 de direction fixe (charge morte). On cherche s'il peut s'écarter de la configuration droite d'une flèche v(x), avec y orienté de façon que (x, y, z) soit direct. On isole le tronçon [x, x + dx] **dans sa position déformée** (figure B.4b) :

- en x + dx, la partie supérieure exerce une force verticale −P (l'équilibre vertical donne un effort normal constant), une force horizontale V + dV et un moment M + dM ;
- en x, la partie inférieure exerce les actions opposées P, −V et −M ;
- on garde provisoirement l'inertie de translation du tronçon, ρS dx v̈ (l'inertie de rotation est négligée, comme en Navier-Bernoulli).

Équilibre (principe fondamental de la dynamique) :

$$
\text{selon } y :\quad dV = \rho S\,dx\,\ddot v ,\qquad\qquad
\text{moments en } O_1 :\quad dM + V\,dx + P\,dv = 0 .
$$

Le terme **P dv** est le seul ajout par rapport à la RdM : c'est le moment de l'effort normal sur le bras de levier dv que crée la déformée. Avec M = EJ v'' (B.4) :

$$
V = -EJ\,v''' - P\,v' \quad\Rightarrow\quad \boxed{\,EJ\,v'''' + P\,v'' + \rho S\,\ddot v = 0\,}
$$

C'est l'équation des vibrations transversales d'une poutre comprimée.

> 📌 **Notion clé — linéarisation (analyse au second ordre).**
> On écrit l'équilibre sur la géométrie déformée, mais on ne garde que les termes du premier ordre en v : P dv est conservé, les termes en dv² sont négligés (sin v' ≈ v', cos v' ≈ 1). On parle d'analyse **linéarisée**, ou **au second ordre** quand on raisonne sur l'énergie (termes en v²). Elle donne la charge critique et la forme du mode, mais pas l'amplitude de la flèche.


<details>
<summary><b>▸ Approfondir : variante d'ordre 2 en isolant la partie supérieure</b></summary>

Pour le poteau articulé–articulé, on peut isoler toute la partie au-dessus de la coupure x. La réaction horizontale de l'appui de tête est nulle (moment en pied de l'ensemble du poteau : P × v(L) = 0 et H × L = 0). Le moment en x de la force P, appliquée en tête sur l'axe initial, vaut alors −P v(x), d'où

$$
EJ\,v'' + P\,v = 0 .
$$

On retrouve l'équation d'ordre 4 en dérivant deux fois. Cette variante n'est commode que si l'on peut écrire le moment par isolement, donc pour un poteau **isostatique**. Pour un poteau encastré–encastré ou encastré–articulé, le moment dépend de réactions hyperstatiques inconnues : on utilise l'équation d'ordre 4 avec ses quatre conditions aux limites.

</details>

### B.9.2 Équilibre voisin : la recherche d'une solution statique

On cherche des solutions de la forme v(x, t) = φ(x) cos ωt :

$$
EJ\,\varphi'''' + P\,\varphi'' - \rho S\,\omega^2\varphi = 0 .
$$

La structure est à la limite de stabilité quand une solution **statique** non nulle existe, c'est-à-dire pour ω = 0 :

$$
EJ\,\varphi'''' + P\,\varphi'' = 0,\qquad \varphi(x) = A\cos kx + B\sin kx + Cx + D,\qquad k^2 = \frac{P}{EJ} .
$$

Poser ω = 0 revient exactement à chercher un **équilibre voisin** de l'équilibre droit : l'inertie a servi à établir l'équation, puis disparaît. C'est le **critère statique** d'Euler. Pour le poteau articulé–articulé, φ(0) = φ''(0) = φ(L) = φ''(L) = 0 donne A = C = D = 0 et B sin kL = 0. Une solution non nulle exige kL = nπ :

$$
P_n = \frac{n^2\pi^2 EJ}{L^2},\qquad \varphi_n(x) = B\sin\frac{n\pi x}{L}\quad(B \text{ arbitraire}).
$$

On a obtenu un **problème aux valeurs propres** : les charges critiques sont les valeurs propres, les modes de flambement les vecteurs propres. Leur amplitude B reste indéterminée, car l'équation est linéarisée.

> 📌 **Notion clé — problème aux valeurs propres, mode.**
> Un **problème aux valeurs propres** consiste à trouver un scalaire (ici P) et une fonction ou un vecteur φ **non nul** tels qu'une équation linéaire homogène soit satisfaite : EJ φ'''' + P φ'' = 0, ou (**K** − P **G**)**φ** = **0**. La condition « non nul » est essentielle : φ = 0 est toujours solution, et l'on cherche les valeurs de P pour lesquelles il en existe d'autres. Ces valeurs sont les **valeurs propres**. φ n'est défini qu'à un facteur près : seule sa forme compte, d'où le nom de **mode**.

> 📌 **Notion clé — trois critères de stabilité.**
> - **Statique** (Euler) : existe-t-il un autre équilibre infiniment voisin ?
> - **Énergétique** (Lagrange–Dirichlet) : l'équilibre est-il un minimum de l'énergie potentielle ? (B.9.3)
> - **Dynamique** (Lyapunov) : une petite perturbation reste-t-elle bornée dans le temps ?
>
> Pour des **charges conservatives**, qui dérivent d'un potentiel (poids, force de direction et d'intensité fixes), les trois critères donnent la même charge critique. Pour une **force suiveuse**, dont la direction suit la déformée, seul le critère dynamique est valable.


![Modes de flambement et longueurs de flambement](docs/figures/fig_flambement_cl.svg)

*Figure B.5 — Modes de flambement des quatre conditions aux limites classiques. La longueur de flambement L_f est la distance entre deux points d'inflexion (moment nul) consécutifs, réels ou fictifs : P_cr = π²EJ/L_f².*

| Liaisons (pied–tête) | Conditions aux limites | Équation caractéristique | P_cr |
|---|---|---|---|
| articulé–articulé | v = v'' = 0 aux deux bouts | sin kL = 0 | π²EJ/L² |
| encastré–encastré | v = v' = 0 aux deux bouts | sin(kL/2) = 0 (mode symétrique) | 4π²EJ/L² |
| encastré–articulé | v = v' = 0 en pied, v = v'' = 0 en tête | tan kL = kL, kL = 4,4934 | 20,19 EJ/L² |
| encastré–libre | v = v' = 0 en pied, v'' = 0 et EJ v''' + P v' = 0 en tête | cos kL = 0 | π²EJ/4L² |

<details>
<summary><b>▸ Approfondir : ce que dit vraiment le critère dynamique</b></summary>

Gardons ω. Pour le poteau articulé–articulé, φ = sin(nπx/L) satisfait aussi les conditions aux limites, et l'équation donne

$$
\rho S\,\omega_n^2 = \frac{n^4\pi^4 EJ}{L^4} - P\,\frac{n^2\pi^2}{L^2}
\quad\Rightarrow\quad
\omega_n^2 = \omega_{n,0}^2\left(1 - \frac{P}{P_n}\right),
$$

où ωn,0 est la pulsation propre sans charge. Tant que P < P1, toutes les pulsations sont réelles : une petite perturbation reste une oscillation bornée, l'équilibre est stable. À P = P1, ω1 s'annule ; au-delà, ω1² < 0, la solution contient exp(|ω1| t) et la perturbation croît exponentiellement : l'équilibre est instable. C'est le **critère dynamique** (Lyapunov). Le critère statique (ω = 0) en donne la frontière.

Deux conséquences :

- **Mesurer pour prédire.** La fréquence propre baisse quand la charge augmente. En la mesurant sous des charges croissantes et en extrapolant (f/f0)² à zéro, on obtient P_cr sans atteindre l'instabilité (méthode VCT, B.11).
- **Limite du critère statique.** Pour une force **suiveuse** (qui tourne avec l'extrémité, comme la poussée d'un moteur), le système n'est plus conservatif. Deux fréquences peuvent alors se rejoindre et devenir complexes sans jamais passer par zéro (flottement, colonne de Beck). Poser ω = 0 ne voit pas cette instabilité ; seul le critère dynamique complet la détecte. JEFBAR NG ne traite que des charges de direction fixe, pour lesquelles les deux critères coïncident.

</details>

<details>
<summary><b>▸ Approfondir : condition en tête libre et longueur de flambement</b></summary>

**Tête libre.** En tête libre, l'effort horizontal est nul : V = 0. D'après B.9.1, V = −EJ v''' − P v' : la condition est EJ v''' + P v' = 0, et non EJ v''' = 0. Ce terme P v' vient de ce que P garde sa direction alors que la section a tourné de v'. C'est l'exemple typique d'une condition aux limites « naturelle » que la forme énergétique (B.9.3) fournit automatiquement.

**Longueur de flambement.** Dans chaque cas, le mode contient une demi-sinusoïde complète entre deux points de moment nul (v'' = 0). Le tronçon correspondant se comporte comme un poteau articulé–articulé de longueur L_f, d'où P_cr = π²EJ/L_f². Pour le cas encastré–articulé, le point d'inflexion est en x = L(1 − π/4,4934) = 0,301 L, d'où L_f = 0,699 L. Le facteur 20,19 = 2,046 π² est souvent arrondi à 2π² (L_f = L/√2), ce qui va dans le sens de la sécurité.

</details>

### B.9.3 De l'équation différentielle à l'énergie potentielle

> 📌 **Notion clé — formulation forte et formulation faible.**
> - **Formulation forte** : l'équation différentielle elle-même, EJ v'''' + P v'' = 0, vérifiée **en chaque point** x, avec ses conditions aux limites. Elle exige une solution quatre fois dérivable. En mécanique, c'est l'**équilibre local** (PFS sur un tronçon dx).
> - **Formulation faible** (ou variationnelle) : l'équation est imposée seulement « en moyenne », pondérée par tout déplacement virtuel δv : ∫(EJ v'' δv'' − P v' δv') dx = 0 pour tout δv admissible. Elle ne fait intervenir que des dérivées secondes. En mécanique, c'est le **principe des travaux virtuels**.
> - On passe de l'une à l'autre par **intégrations par parties**. Elles ont les mêmes solutions exactes, mais seule la formulation faible se prête à une approximation par des polynômes par morceaux (éléments finis), qui ne sont pas dérivables quatre fois aux nœuds.


L'équation EJ v'''' + P v'' = 0 est la forme « forte » du problème. On la transforme en forme « faible » : on la multiplie par un déplacement virtuel δv compatible avec les liaisons, on intègre sur la poutre et on intègre par parties. Les termes de bord disparaissent, et il reste

$$
\int_0^L EJ\,v''\,\delta v''\,dx - P\int_0^L v'\,\delta v'\,dx = 0\qquad\forall\,\delta v \text{ admissible.}
$$

> 📌 **Notion clé — déplacement virtuel admissible, conditions aux limites essentielles et naturelles.**
> Un **déplacement virtuel admissible** δv est un champ fictif, aussi petit qu'on veut, qui respecte les liaisons : δv = 0 là où v est imposé, δv' = 0 là où la rotation est bloquée. On ne lui demande rien sur les efforts.
> Les **conditions aux limites essentielles** (ou cinématiques) portent sur v et v' : on les impose aux déplacements admissibles. Les **conditions naturelles** (ou statiques) portent sur M et V : inutile de les imposer, la formulation faible les contient (encadré « intégrations par parties » ci-dessous).


C'est la condition de stationnarité (δΠ₂ = 0) de la fonctionnelle quadratique

$$
\boxed{\;\Pi_2(v) = \frac12\int_0^L EJ\,v''^2\,dx \;-\; \frac12\,P\int_0^L v'^2\,dx\;}
$$

qui a un sens physique simple : c'est la **variation de l'énergie potentielle totale**, au second ordre, quand on passe de la configuration droite à la configuration fléchie v.

- Le premier terme est l'**énergie de flexion** U.
- Le second est le **travail de P** : en fléchissant, une tige inextensible rapproche ses extrémités de Δ = ½∫v'² dx, et P travaille de P Δ.

> 📌 **Notion clé — énergie potentielle totale et stationnarité.**
> L'**énergie potentielle totale** est l'énergie de déformation moins le travail des charges, supposées de direction et d'intensité fixes. Elle est **stationnaire** (sa variation au premier ordre est nulle pour tout δv) si et seulement si la structure est en équilibre. C'est un **minimum** si et seulement si l'équilibre est stable.


D'où le **critère énergétique de stabilité** (Lagrange–Dirichlet) : l'équilibre droit est stable tant que Π₂(v) > 0 pour toute déformée admissible v, c'est-à-dire tant que toute perturbation demande un apport d'énergie. La charge critique est la plus petite charge pour laquelle Π₂ peut s'annuler :

$$
P_{cr} = \min_{v \text{ admissible}}\ \frac{\displaystyle\int_0^L EJ\,v''^2\,dx}{\displaystyle\int_0^L v'^2\,dx}\qquad\text{(quotient de Rayleigh).}
$$

> 📌 **Notion clé — quotient de Rayleigh.**
> Rapport entre l'énergie de flexion d'une déformée et le raccourcissement qu'elle produit. On peut le calculer pour **n'importe quelle** déformée admissible et plausible : le résultat est toujours supérieur ou égal à P_cr, et lui est égal pour le vrai mode. Une déformée « à l'œil » donne souvent une très bonne estimation (12 EJ/L² avec une parabole au lieu de 9,87 EJ/L², exemple C.2).


<details>
<summary><b>▸ Approfondir : les intégrations par parties, pas à pas</b></summary>

On multiplie EJ v'''' + P v'' = 0 par δv et on intègre sur [0, L]. Deux intégrations par parties pour le premier terme, une pour le second :

$$
\int_0^L EJ\,v''''\,\delta v\,dx = \Big[EJ\,v'''\,\delta v - EJ\,v''\,\delta v'\Big]_0^L + \int_0^L EJ\,v''\,\delta v''\,dx ,
$$

$$
\int_0^L P\,v''\,\delta v\,dx = \Big[P\,v'\,\delta v\Big]_0^L - \int_0^L P\,v'\,\delta v'\,dx .
$$

En sommant :

$$
\int_0^L \left(EJ\,v''\,\delta v'' - P\,v'\,\delta v'\right)dx + \Big[\left(EJ\,v''' + P\,v'\right)\delta v - EJ\,v''\,\delta v'\Big]_0^L = 0 .
$$

Le crochet vaut [−V δv − M δv']₀ᴸ (B.9.1). À chaque extrémité :

- soit le déplacement est imposé (δv = 0), soit l'effort horizontal est nul (V = 0) ;
- soit la rotation est imposée (δv' = 0), soit le moment est nul (M = 0).

Le crochet est donc nul pour toutes les liaisons usuelles. Réciproquement, partir de la forme faible et intégrer par parties redonne l'équation différentielle **et** les conditions aux limites naturelles (M = 0 ou V = 0 aux extrémités libres), dont la condition EJ v''' + P v' = 0 en tête libre.

</details>

<details>
<summary><b>▸ Approfondir : interprétation énergétique, autre dérivation</b></summary>

**Raccourcissement.** Un élément dx inextensible incliné de v' sur l'axe initial n'en couvre plus que dx cos v' ≈ dx (1 − ½v'²). Le point d'application de P descend donc de

$$
\Delta = \frac12\int_0^L v'^2\,dx ,
$$

et l'énergie potentielle de la charge (de direction et d'intensité fixes) varie de −P Δ. La variation d'énergie potentielle totale est Π₂ = U − PΔ.

**Par la déformation de Green–Lagrange.** C'est ainsi qu'on le fait dans un code. La déformation axiale de la fibre moyenne, à l'ordre 2 en rotation, vaut ε = u1' + ½v'². L'énergie de traction ½∫ES ε² dx contient le terme croisé ∫ES u1' · ½v'² dx = ½∫N v'² dx, où N = ES u1' est l'effort normal de l'état fondamental (N = −P en compression). On obtient donc la forme générale, valable pour un effort normal variable :

$$
\Pi_2(v) = \frac12\int_0^L EJ\,v''^2\,dx + \frac12\int_0^L N(x)\,v'^2\,dx .
$$

Une traction (N > 0) rigidifie, une compression (N < 0) assouplit. Avec N(x) variable, l'équation forte devient EJ v'''' − (N v')' = 0, qu'on sait rarement résoudre à la main, alors que la forme énergétique se discrétise sans difficulté.

**Lien avec la dynamique.** Avec l'énergie cinétique T = ½∫ρS v̇² dx, l'énergie T + Π₂ est conservée. Si Π₂ est définie positive, elle borne T : le mouvement reste borné (stabilité au sens de Lyapunov). C'est le théorème de Lagrange–Dirichlet, qui relie le critère énergétique au critère dynamique de B.9.2.

</details>

<details>
<summary><b>▸ Pour aller plus loin : le problème non linéaire (elastica)</b></summary>

Tout ce qui précède est **linéarisé** : on étudie des flèches infiniment petites autour de la configuration droite. Le problème exact, traité par Euler en 1744, porte sur l'angle tangent α(s) d'une tige inextensible ; pour la console comprimée, il s'écrit EI α'' + F sin α = 0.

- La configuration droite α ≡ 0 est solution pour toute charge. Le flambement correspond à la **perte d'unicité** de la solution : au-delà de la charge critique, d'autres configurations d'équilibre existent.
- Les **points de bifurcation** s'obtiennent en linéarisant (sin α ≈ α) : on retrouve exactement le problème aux valeurs propres de B.9.2. Ces points sont exacts ; les modes et les branches linéarisés ne sont que des approximations.
- L'étude de la **stabilité** par le critère énergétique montre que la configuration droite devient instable au-delà de F0 et que la première branche bifurquée est stable : la bifurcation est **supercritique**. La flèche croît alors continûment avec F − F0.
- Avec une **imperfection** (excentricité e, défaut de rectitude), il n'y a plus de bifurcation : la flèche croît dès le début du chargement et tend vers l'infini à l'approche de P_cr. C'est ce qu'on observe sur le banc du TP, et c'est le principe du tracé de Southwell.

Référence : J.-J. Marigo, *Mécanique des milieux continus I*, École polytechnique : §4.5.1 (problème d'Euler, bifurcation) et §5.5 (critère énergétique de stabilité).

</details>

### B.9.4 Discrétisation : de Π₂ à (K + λK_G)φ = 0

> 📌 **Notion clé — méthode de Rayleigh–Ritz et éléments finis.**
> La **méthode de Rayleigh–Ritz** cherche le minimum d'une énergie non plus parmi toutes les fonctions possibles, mais parmi les combinaisons d'un nombre fini de fonctions choisies : ici v = Σ Nᵢ qᵢ, avec les fonctions d'Hermite. L'énergie devient une forme quadratique des qᵢ, et les intégrales deviennent des matrices (**k**, **k**_G, **m**). La **méthode des éléments finis** est une méthode de Ritz dont les fonctions sont définies par morceaux, élément par élément.


Le minimum du quotient de Rayleigh est cherché parmi les déformées décrites par les fonctions de forme d'Hermite (méthode de **Rayleigh–Ritz**). Sur chaque sous-élément de longueur h, v = **N q** (B.6) :

$$
\frac12\int EJ\,v''^2\,dx = \frac12\,\mathbf{q}^T\mathbf{k}\,\mathbf{q},\qquad
\frac12\int N\,v'^2\,dx = \frac12\,\mathbf{q}^T\mathbf{k}_G\,\mathbf{q},\qquad
(\mathbf{k}_G)_{ij} = \int_0^h N\,N_i'\,N_j'\,dx .
$$

Pour N constant, l'intégrale se calcule à la main :

$$
\mathbf{k}_G = \frac{N}{30\,h}\begin{pmatrix}36&3h&-36&3h\\3h&4h^2&-3h&-h^2\\-36&-3h&36&-3h\\3h&-h^2&-3h&4h^2\end{pmatrix}
= \frac{N}{h}\begin{pmatrix}\tfrac65&\tfrac{h}{10}&-\tfrac65&\tfrac{h}{10}\\[2pt]\tfrac{h}{10}&\tfrac{2h^2}{15}&-\tfrac{h}{10}&-\tfrac{h^2}{30}\\[2pt]-\tfrac65&-\tfrac{h}{10}&\tfrac65&-\tfrac{h}{10}\\[2pt]\tfrac{h}{10}&-\tfrac{h^2}{30}&-\tfrac{h}{10}&\tfrac{2h^2}{15}\end{pmatrix}.
$$

Après assemblage, Π₂ = ½ **q**ᵀ(**K** + **K**_G)**q**. Si toutes les charges sont multipliées par λ, les efforts intérieurs le sont aussi, et **K**_G devient λ**K**_G (**K**_G étant calculée pour le chargement de référence) :

$$
\Pi_2 = \tfrac12\,\mathbf{q}^T\left(\mathbf{K} + \lambda\,\mathbf{K}_G\right)\mathbf{q}.
$$

L'équilibre droit reste stable tant que **K** + λ**K**_G est **définie positive**. Elle cesse de l'être pour la plus petite valeur de λ qui rend cette matrice singulière :

$$
\left(\mathbf{K} + \lambda\,\mathbf{K}_G\right)\boldsymbol{\varphi} = \mathbf{0}.
$$

λ1 est le coefficient critique, **φ**1 le mode d'instabilité. Pour un poteau sous une charge P de référence, N = −P et cette équation s'écrit (**K** − P_cr **G**)**φ** = **0**, avec **G** = **K**_G/(−P).

<details>
<summary><b>▸ Approfondir : pourquoi la charge discrète est toujours trop forte</b></summary>

La charge critique exacte est le **minimum** du quotient de Rayleigh sur toutes les déformées admissibles. La discrétisation restreint la recherche aux déformées polynomiales par morceaux : le minimum trouvé est donc **supérieur ou égal** au minimum exact. La charge critique calculée converge **par excès** quand on subdivise.

Une déformée approchée a toujours trop peu de souplesse : on « oblige » la poutre à fléchir selon une forme imparfaite, ce qui lui coûte plus d'énergie que la forme exacte. C'est pourquoi la parabole donne 12 EJ/L² au lieu de π² EJ/L² ≈ 9,87 EJ/L² (exemple C.2). Avec des cubiques d'Hermite, l'erreur décroît en 1/n⁴, n étant le nombre de sous-éléments.

</details>

### B.9.5 Généralisation : flambement et déversement d'une structure 3D

Pour une poutre quelconque de la structure, avec ses efforts N, Mf2, Mf3 issus du calcul statique, l'énergie du second ordre devient (section bisymétrique, centre de torsion en G, gauchissement libre) :

$$
\tfrac12\,\boldsymbol{\varphi}^T\mathbf{K}_G\,\boldsymbol{\varphi} = \tfrac12\int N\left(u_2'^2 + u_3'^2 + \frac{I_p}{S}\,\theta_1'^2\right)ds + \int \left(M_{f2}\,u_2'' + M_{f3}\,u_3''\right)\theta_1\,ds ,\qquad I_p = J_2 + J_3 .
$$

- Le terme en N donne le **flambement par flexion** dans les deux plans (et le terme de Wagner N·I_p/S pour la torsion).
- Les termes en Mf2, Mf3 couplent la flexion latérale et la torsion : c'est le **déversement**.

![Déversement d'une lame](docs/figures/fig_deversement.svg)

*Figure B.6 — Déversement d'une lame sous moment uniforme Mf3 = M : le mode associe une flexion latérale u3 et une rotation de torsion θ1. Quand la section tourne de θ1, le moment Mf3 a une composante Mf3·θ1 sur l'axe x2' de la section tournée, qui fléchit la lame dans son plan de faible inertie.*

D'où les équations du déversement (Timoshenko), qui couplent flexion latérale et torsion :

$$
EJ_3\,u_3'' + M_{f3}\,\theta_1 = 0,\qquad GI\,\theta_1'' = M_{f3}\,u_3'' .
$$

<details>
<summary><b>▸ Approfondir : le déversement d'une lame sous moment uniforme</b></summary>

Pour Mf3 = M constant, on élimine u3'' entre les deux équations :

$$
GI\,\theta_1'' + \frac{M^2}{EJ_3}\,\theta_1 = 0 .
$$

C'est la même structure que l'équation d'Euler, avec k² = M²/(EJ3·GI). Extrémités à fourche (θ1 = 0, rotation de flexion latérale libre) : θ1 = sin(πs/L), d'où kL = π et

$$
M_{cr} = \frac{\pi}{L}\sqrt{E J_3\,G I} .
$$

Extrémités bloquées en flexion latérale et en torsion (banc du TP) : le mode est en 1 − cos(2πs/L), d'où M_cr = (2π/L)√(E J3 G I), deux fois plus.

Le moment critique fait intervenir le **produit** des rigidités de flexion latérale et de torsion : une lame haute et mince, très rigide dans son plan, déverse parce que ces deux rigidités sont faibles. On retrouve dans la forme énergétique le terme M θ1 u3'' du couplage.

</details>

### B.9.6 Mise en œuvre dans JEFBAR NG

Pour une section rectangulaire, flexion (x1, x2), ddl (u2A, θ3A, u2B, θ3B), le terme en N redonne la matrice **k**_G de B.9.4. JEFBAR NG intègre l'ensemble des termes par quadrature de Gauss (4 points) sur chaque sous-élément, avec les efforts N, Mf2, Mf3 évalués aux points de Gauss.

> 📌 **Notion clé — quadrature de Gauss.**
> Intégration numérique de la forme ∫₋₁¹ f(ξ) dξ ≈ Σ wᵢ f(ξᵢ), où les points ξᵢ et les poids wᵢ sont choisis pour la meilleure précision possible : n points intègrent exactement tout polynôme de degré 2n − 1, soit 7 pour les 4 points utilisés ici.


1. Calcul statique sous le chargement de référence, qui donne N, Mf2 et Mf3 dans chaque poutre.
2. Chaque poutre est subdivisée en n sous-éléments (32 par défaut). L'erreur sur λ décroît en 1/n⁴ pour le flambement par flexion (cubiques d'Hermite) et en 1/n² dès que la torsion intervient (interpolation linéaire de θ1) : moins de 0,2 % pour le déversement avec n = 32.
3. Avec **K** = **L Lᵀ** (Cholesky), le problème devient le problème symétrique standard **A y** = μ **y**, avec **A** = **L**⁻¹(−**K**_G)**L**⁻ᵀ, μ = 1/λ et **φ** = **L**⁻ᵀ **y** ; seules les valeurs propres μ > 0 (au-delà du bruit d'arrondi) sont retenues.
4. Chaque mode est normé à une translation maximale égale à 1 et classé d'après la répartition de son énergie de déformation **φ**ᵀ**K φ** : traction, flexion (x1, x2), flexion (x1, x3), torsion. Il est classé *flexion-torsion* si la torsion et la flexion en portent chacune au moins 5 %.

Les ddl internes sont pris en compte par la même condensation que **k** (B.7), qui sert aussi à tracer la déformée des extrémités libérées.

<details>
<summary><b>▸ Approfondir : pourquoi passer par μ = 1/λ</b></summary>

**K** est définie positive (structure bloquée), **K**_G est seulement symétrique : elle peut avoir des valeurs propres des deux signes (parties comprimées et tendues). Avec **K** = **L Lᵀ** et **φ** = **L**⁻ᵀ**y**, (**K** + λ**K**_G)**φ** = **0** devient **y** + λ **L**⁻¹**K**_G**L**⁻ᵀ **y** = **0**, soit **A y** = μ **y** avec μ = 1/λ et **A** = **L**⁻¹(−**K**_G)**L**⁻ᵀ, symétrique.

Les plus petits λ > 0, ceux qui nous intéressent, correspondent aux **plus grands** μ > 0 : ce sont les valeurs propres que les algorithmes trouvent le plus facilement et le plus précisément. Les μ ≤ 0 correspondent à des chargements qu'il faudrait inverser pour obtenir une instabilité : ils sont écartés.

</details>

Cas de validation (tests automatiques) :

| Cas | Valeur théorique |
|---|---|
| poteau articulé–articulé, encastré–libre, encastré–articulé, encastré–encastré | π²EJ/L², π²EJ/4L², 20,19 EJ/L², 4π²EJ/L² |
| lame, moment uniforme, extrémités libres en rotation (fourche) | M_cr = (π/L)√(E J_z G J_t) |
| lame, moment uniforme, extrémités bloquées (banc du TP) | M_cr = (2π/L)√(E J_z G J_t) |
| lame sur appuis à fourche, charge centrée au centre de gravité | P_cr = 16,94 √(E J_z G J_t)/L² |
| console, charge en bout au centre de gravité (Prandtl–Michell) | P_cr = 4,013 √(E J_z G J_t)/L² |

J_z est l'inertie de flexion latérale (J3 dans JEFBAR NG) et J_t l'inertie de torsion I.

## B.10 Vibrations libres

Petits mouvements sans amortissement autour de l'équilibre, **u**(t) = **φ** cos ωt :

$$
\mathbf{M}\ddot{\mathbf{u}} + \mathbf{K}\mathbf{u} = \mathbf{0}\quad\Rightarrow\quad\left(\mathbf{K} - \omega^2\mathbf{M}\right)\boldsymbol{\varphi} = \mathbf{0},\qquad f = \frac{\omega}{2\pi} .
$$

La **matrice de masse cohérente** est construite avec les mêmes fonctions de forme que la rigidité :

$$
\mathbf{m} = \int \rho\left[S\left(\mathbf{N}_1^T\mathbf{N}_1 + \mathbf{N}_2^T\mathbf{N}_2 + \mathbf{N}_3^T\mathbf{N}_3\right) + I_p\,\mathbf{N}_\theta^T\mathbf{N}_\theta\right]ds .
$$

Elle donne, pour la flexion dans le plan (x1, x2), la matrice classique ρSL/420 [156, 22L, 54, −13L ; 22L, 4L², 13L, −3L² ; 54, 13L, 156, −22L ; −13L, −3L², −22L, 4L²]. Elle donne ρSL/6 [2 1 ; 1 2] en traction et ρI_pL/6 [2 1 ; 1 2] en torsion. L'inertie de rotation des sections est négligée en flexion, ce qui est cohérent avec Navier-Bernoulli.

<details>
<summary><b>▸ Approfondir : origine de la matrice de masse</b></summary>

On procède comme pour **k** (B.6) et **k**_G (B.9.4), mais avec l'énergie cinétique. Pour la flexion plane, v(s, t) = **N**(s) **q**(t) donne

$$
T = \frac12\int_0^L \rho S\,\dot v^2\,ds = \frac12\,\dot{\mathbf{q}}^T\mathbf{m}\,\dot{\mathbf{q}},\qquad m_{ij} = \int_0^L \rho S\,N_i\,N_j\,ds .
$$

Par exemple m11 = ρSL ∫₀¹(1 − 3ξ² + 2ξ³)² dξ = 156 ρSL/420. Les équations de Lagrange appliquées à T − ½ **q**ᵀ**K q** donnent **M q̈** + **K q** = **0**. La matrice est dite **cohérente** parce qu'elle utilise les mêmes fonctions de forme que la rigidité ; une matrice « concentrée » (masses ponctuelles aux nœuds) serait plus simple mais moins précise.

Comme pour le flambement, les fréquences calculées convergent **par excès** quand on subdivise (quotient de Rayleigh ∫EJ v''² / ∫ρS v², minimisé sur un espace restreint).

</details>

La masse volumique vient du poids volumique saisi : ρ = ρg/g, g étant exprimé dans l'unité de longueur du modèle (9 806,65 mm/s² ou 9,806 65 m/s²). Les unités restent cohérentes : en N et mm, ρ est en t/mm³ ; en kN et m, en t/m³.

Fréquences de référence (poutre de Navier-Bernoulli) :

$$
\text{bi-articulée : } f_n = \frac{n^2\pi}{2L^2}\sqrt{\frac{EJ}{\rho S}},\qquad
\text{console : } f_1 = \frac{1{,}8751^2}{2\pi L^2}\sqrt{\frac{EJ}{\rho S}},\qquad
\text{bi-encastrée : } f_1 = \frac{4{,}7300^2}{2\pi L^2}\sqrt{\frac{EJ}{\rho S}} .
$$

Pour le poteau encastré–encastré du TP, la dernière formule donne 59,83 Hz, valeur retrouvée par le logiciel. La résolution est celle de B.9, avec **M** à la place de −**K**_G : μ = 1/ω².

## B.11 Statique et dynamique : deux critères de stabilité

- **Critère statique** (bifurcation, Euler) : existe-t-il un équilibre voisin ? C'est (**K** + λ**K**_G)**φ** = **0** (B.9), l'approche du TP où la charge est appliquée lentement.
- **Critère dynamique** (Lyapunov, Ziegler) : une petite perturbation autour de l'équilibre chargé reste-t-elle bornée ? On étudie les vibrations sous la charge Λ :

$$
\left(\mathbf{K} + \Lambda\,\mathbf{K}_G - \omega^2\mathbf{M}\right)\boldsymbol{\varphi} = \mathbf{0} .
$$

Tant que **K** + Λ**K**_G est définie positive, toutes les fréquences sont réelles : l'équilibre est stable. Quand Λ atteint λ1, la plus basse fréquence s'annule (ω1 → 0) : la structure perd sa raideur vis-à-vis du mode d'instabilité. Pour des charges **conservatives** (poids, forces de direction fixe), les deux critères donnent la même charge critique. Pour des forces suiveuses, non conservatives, seul le critère dynamique est valable (instabilité par flottement) ; ce cas n'est pas traité par JEFBAR NG.

Cette équation est la version discrétisée de l'équation EJ v'''' + P v'' + ρS v̈ = 0 établie en B.9.1 : la matrice **K** + Λ**K**_G vient de l'énergie Π₂ (B.9.3 et B.9.4), **M** de l'énergie cinétique (B.10). Le panneau *Instabilité* en résout le cas ω = 0 ; le panneau *Dynamique* garde ω et suit la fréquence en fonction de la charge.

Les modes de vibration à vide et les modes d'instabilité sont en général différents. Ils coïncident pour le poteau bi-articulé : la demi-sinusoïde est solution des deux problèmes, et l'équation EJ v'''' + P v'' + ρS v̈ = 0 donne exactement

$$
\omega^2 = \omega_0^2\left(1 - \frac{P}{P_{cr}}\right) .
$$

Pour d'autres conditions aux limites, la courbe (f1/f0)² en fonction de P/P_cr reste proche de cette droite.

**Déversement.** À vide, le premier mode est la flexion latérale seule (ω_b) ; la torsion seule a une fréquence ω_t beaucoup plus élevée. Le moment couple les deux modes :

$$
\left(\omega_b^2 - \omega^2\right)\left(\omega_t^2 - \omega^2\right) = \left(\frac{M}{M_{cr}}\right)^2\omega_b^2\,\omega_t^2
\quad\Rightarrow\quad
\omega_1^2 \approx \omega_b^2\left[1 - \left(\frac{M}{M_{cr}}\right)^2\right]\quad (\omega_t \gg \omega_b) .
$$

La courbe est une parabole et non une droite. Le logiciel le retrouve sur la lame du banc de déversement : (f1/f0)² = 0,755 pour M = 0,5 M_cr et 0,195 pour M = 0,9 M_cr. Le mode sous charge mêle flexion latérale et torsion (environ 80 % et 20 % de l'énergie à mi-charge).

**Intérêt pratique.** Mesurer la fréquence propre sous des charges croissantes, puis extrapoler à f = 0, donne la charge critique sans atteindre l'instabilité. C'est la méthode de corrélation vibratoire (VCT), le pendant dynamique du tracé de Southwell utilisé avec les mesures statiques force–déplacement du TP.

## B.12 Récapitulatif des notations

| Symbole | Signification |
|---|---|
| OXYZ | repère global, OY vertical ascendant |
| x1, x2, x3 | repère local : axe de la poutre (amont → aval) et axes principaux de la section |
| ψ | rotation de (x2, x3) autour de x1 |
| S, J2, J3, I | aire, inerties principales J2 = ∫x2² dS et J3 = ∫x3² dS, inertie de torsion |
| E, ν, G, ρg | module d'Young, coefficient de Poisson, module de Coulomb, poids volumique |
| u1, u2, u3 ; θ1, θ2, θ3 | déplacements et rotations, repère local |
| v | flèche dans le plan (x1, x2) des exemples plans (v = u2, θ3 = v') |
| N, T2, T3 ; Mt, Mf2, Mf3 | efforts intérieurs (action aval → amont), N > 0 en traction |
| p1, p2, p3 | charge répartie par unité de longueur, repère local |
| **k**, **k**_G, **f⁰** | rigidité élastique, rigidité géométrique, forces nodales équivalentes (élément) |
| **K**, **U**, **F**, **R** | rigidité, déplacements, forces et réactions (structure, repère global) |
| **M**, **m** | matrice de masse (structure, élément) |
| ρ, ρg, g | masse volumique, poids volumique, pesanteur |
| P, P_cr | charge de compression (P > 0) et charge critique d'un poteau |
| Π₂ | énergie potentielle au second ordre (B.9.3) |
| λ, Λ | coefficient critique d'instabilité, multiplicateur courant du chargement |
| ω, f | pulsation et fréquence propres (f = ω/2π) |
| J_z, J_t | notations de l'énoncé du TP : inertie de flexion latérale (J3) et de torsion (I) |

## B.13 Index des notions clés

| Notion | Où |
|---|---|
| torseur des efforts intérieurs | B.4 |
| degré de liberté, méthode des déplacements, méthode des forces | B.6, C.1 |
| fonctions de forme, interpolation d'Hermite | B.6 |
| matrice de rigidité | B.6 |
| matrice définie positive, factorisation de Cholesky, mécanisme | B.6 |
| forces nodales équivalentes | B.6 |
| condensation statique | B.7 |
| équilibre fondamental, bifurcation, rigidité géométrique | B.9 |
| linéarisation, analyse au second ordre | B.9.1 |
| problème aux valeurs propres, mode | B.9.2 |
| critères de stabilité statique, énergétique, dynamique ; charges conservatives et suiveuses | B.9.2 |
| longueur de flambement | B.9.2 |
| formulation forte et formulation faible | B.9.3 |
| déplacement virtuel admissible ; conditions aux limites essentielles et naturelles | B.9.3 |
| énergie potentielle totale, stationnarité | B.9.3 |
| quotient de Rayleigh | B.9.3 |
| méthode de Rayleigh–Ritz, éléments finis, convergence par excès | B.9.4 |
| déversement | B.9.5 |
| quadrature de Gauss | B.9.6 |
| matrice de masse cohérente | B.10 |
| critère dynamique, méthode de corrélation vibratoire (VCT) | B.11 |
| degré d'hyperstaticité | C.1 |


---

# Partie C — Exemples résolus pas à pas

Les deux exemples se font entièrement à la main ; ils reprennent les étapes que JEFBAR NG effectue sur des structures plus grandes. Le premier illustre le calcul statique (B.6 à B.8), le second le calcul d'instabilité (B.9).

## C.1 Statique : poutre hyperstatique à deux éléments

### Données

![Poutre encastrée–appuyée chargée en son milieu](docs/figures/fig_exemple_poutre.svg)

*Figure C.1 — Poutre AC encastrée en A, posée sur un appui simple en C, chargée en son milieu B par une force F. Deux éléments de longueur a ; trois ddl libres q1, q2, q3.*

- Poutre AC de longueur 2a, de rigidité de flexion EJ constante, dans le plan OXY.
- Encastrement en A, appui simple en C (seul v_C est bloqué), force F vers le bas en B, au milieu.
- La structure est **hyperstatique de degré 1** : 4 inconnues de liaison dans le plan (X_A, Y_A, M_A, Y_C) pour 3 équations d'équilibre.
- Valeurs numériques : a = 400 mm, F = 100 N, acier E = 210 000 MPa, section rectangulaire 25 × 8 mm (25 mm selon Y), d'où J = 8 × 25³/12 = 10 417 mm⁴ et EJ = 2,188 × 10⁹ N·mm².

Le fichier `exemples/poutre_hyperstatique.jfb` contient cette structure : ouvrez-le pour comparer avec le logiciel.

> 📌 **Notion clé — degré d'hyperstaticité.**
> Nombre d'inconnues de liaison qui excèdent les équations d'équilibre de la statique. Une structure **isostatique** (degré 0) se résout par la statique seule. Une structure **hyperstatique** demande en plus de connaître sa déformation, donc sa rigidité : c'est exactement ce que fait la méthode des déplacements, qui traite les deux cas de la même façon.


### Étape 1 : ddl et conditions aux limites

On met un nœud en B, là où la force est appliquée : la poutre est découpée en deux éléments ① = AB et ② = BC. On ne considère que la flexion plane : 2 ddl par nœud (v, θ), soit 6 ddl. Les liaisons bloquent vA, θA et vC. Il reste trois ddl libres :

$$
\mathbf{q} = \left(q_1, q_2, q_3\right) = \left(v_B,\ \theta_B,\ \theta_C\right).
$$

L'effort normal est nul ici (aucune charge selon X) : la traction se découple et ne joue aucun rôle.

### Étape 2 : matrices élémentaires

Les deux éléments ont la même longueur a et le même repère local que le repère global (x1 = X, x2 = Y, x3 = Z) : **K**ₑ = **k**. Pour les ddl (v, θ) aux deux extrémités :

$$
\mathbf{k} = \frac{EJ}{a^3}\begin{pmatrix}12&6a&-12&6a\\6a&4a^2&-6a&2a^2\\-12&-6a&12&-6a\\6a&2a^2&-6a&4a^2\end{pmatrix}
\qquad\begin{matrix}\leftarrow v_\text{début}\\ \leftarrow \theta_\text{début}\\ \leftarrow v_\text{fin}\\ \leftarrow \theta_\text{fin}\end{matrix}
$$

- Élément ① (A → B) : ddl (vA, θA, vB, θB). vA et θA sont bloqués : seul le bloc (vB, θB) contribue à **K**_LL.
- Élément ② (B → C) : ddl (vB, θB, vC, θC). vC est bloqué : seules les lignes et colonnes (vB, θB, θC) contribuent.

### Étape 3 : assemblage

On additionne les contributions des deux éléments dans les lignes et colonnes des ddl libres :

| | vB | θB | θC |
|---|---|---|---|
| **vB** | 12 (①) + 12 (②) = 24 | −6a (①) + 6a (②) = 0 | 6a (②) |
| **θB** | 0 | 4a² (①) + 4a² (②) = 8a² | 2a² (②) |
| **θC** | 6a | 2a² | 4a² (②) |

$$
\mathbf{K}_{LL} = \frac{EJ}{a^3}\begin{pmatrix}24&0&6a\\0&8a^2&2a^2\\6a&2a^2&4a^2\end{pmatrix},\qquad
\mathbf{F}_L = \begin{pmatrix}-F\\0\\0\end{pmatrix}.
$$

Chaque ligne est l'équilibre d'un ddl : la 1ʳᵉ ligne dit que la force −F appliquée en B est équilibrée par les efforts tranchants des deux poutres qui y aboutissent. Le terme nul (vB, θB) vient de la symétrie des deux éléments autour de B.

### Étape 4 : résolution

$$
\begin{cases}
24\,v_B + 6a\,\theta_C = -Fa^3/EJ & (1)\\
8a^2\,\theta_B + 2a^2\,\theta_C = 0 & (2)\\
6a\,v_B + 2a^2\,\theta_B + 4a^2\,\theta_C = 0 & (3)
\end{cases}
$$

(2) donne θC = −4θB. Dans (3) : 6 vB + 2aθB − 16aθB = 0, d'où vB = (7/3) a θB. Dans (1) : 56 aθB − 24 aθB = 32 aθB = −Fa³/EJ. Finalement :

$$
\theta_B = -\frac{Fa^2}{32\,EJ},\qquad \theta_C = \frac{Fa^2}{8\,EJ},\qquad v_B = -\frac{7\,Fa^3}{96\,EJ} .
$$

Numériquement : vB = −0,2133 mm, θB = −2,286 × 10⁻⁴ rad, θC = 9,143 × 10⁻⁴ rad.

### Étape 5 : réactions

Les réactions sont les lignes des ddl bloqués de **K U** − **F** :

$$
Y_A = \frac{EJ}{a^3}\left(-12\,v_B + 6a\,\theta_B\right) = \frac{11F}{16},\qquad
M_A = \frac{EJ}{a^3}\left(-6a\,v_B + 2a^2\,\theta_B\right) = \frac{3Fa}{8},
$$

$$
Y_C = \frac{EJ}{a^3}\left(-12\,v_B - 6a\,\theta_B - 6a\,\theta_C\right) = \frac{5F}{16}.
$$

Vérification de l'équilibre global : Y_A + Y_C = F, et en A, M_A + 2a Y_C − a F = (6/16 + 10/16 − 1) Fa = 0.

### Étape 6 : efforts intérieurs

On calcule les actions des nœuds sur chaque poutre, **f** = **k q** (pas de charge répartie, **f⁰** = **0**) :

- élément ①, **q** = (0, 0, vB, θB) : **f** = (11F/16, 3Fa/8, −11F/16, 5Fa/16) ;
- élément ②, **q** = (vB, θB, 0, θC) : **f** = (−5F/16, −5Fa/16, 5F/16, 0).

Puis, avec les formules de B.8 (F_A2 et M_A3 sont les deux premières composantes de **f**) :

$$
\text{①} :\quad T_2 = -\frac{11F}{16},\qquad M_{f3}(s) = -\frac{3Fa}{8} + \frac{11F}{16}\,s ;
\qquad\qquad
\text{②} :\quad T_2 = \frac{5F}{16},\qquad M_{f3}(s) = \frac{5Fa}{16} - \frac{5F}{16}\,s .
$$

Le moment vaut −3Fa/8 = −15 000 N·mm à l'encastrement (fibres supérieures tendues) et +5Fa/16 = 12 500 N·mm sous la charge (fibres inférieures tendues) ; il est nul en C, appui simple, comme attendu.

![Déformée, effort tranchant et moment fléchissant](docs/figures/fig_exemple_resultats.svg)

*Figure C.2 — Résultats pour F = 100 N, a = 400 mm. La déformée est exacte (cubiques d'Hermite). Le moment est reporté du côté des fibres tendues, comme dans le logiciel.*

### Étape 7 : comparaison avec le logiciel

| Grandeur | Calcul à la main | JEFBAR NG |
|---|---|---|
| vB | −7Fa³/96EJ = −0,2133 mm | −2,133E−01 mm |
| θB ; θC | −Fa²/32EJ ; Fa²/8EJ | −2,286E−04 ; 9,143E−04 rad |
| Y_A ; M_A | 11F/16 = 68,75 N ; 3Fa/8 = 15 000 N·mm | 6,875E+01 ; 1,500E+04 |
| Y_C | 5F/16 = 31,25 N | 3,125E+01 |
| T2 (①) ; T2 (②) | −68,75 N ; 31,25 N | −6,875E+01 ; 3,125E+01 |
| Mf3 en A ; en B | −15 000 ; 12 500 N·mm | −1,500E+04 ; 1,250E+04 |

<details>
<summary><b>▸ Approfondir : vérification par la méthode des forces (RdM)</b></summary>

On supprime l'appui C, ce qui rend la poutre isostatique (console de longueur 2a), et on écrit que la flèche en C est nulle sous F et sous la réaction inconnue Y_C.

- Sous F seule, en a : flèche en B −Fa³/3EJ, rotation −Fa²/2EJ, d'où en C : v_C = −Fa³/3EJ − a · Fa²/2EJ = −5Fa³/6EJ.
- Sous Y_C seule, en 2a : v_C = Y_C (2a)³/3EJ = 8 Y_C a³/3EJ.

v_C = 0 donne Y_C = 5F/16 : même résultat qu'à l'étape 5.

Les deux méthodes sont complémentaires. La méthode des forces prend pour inconnues les réactions surabondantes et écrit des conditions de compatibilité ; elle est efficace à la main pour un faible degré d'hyperstaticité. La méthode des déplacements prend pour inconnues les déplacements des nœuds et écrit l'équilibre de chaque nœud ; elle est systématique, donc programmable, quel que soit le degré d'hyperstaticité.

</details>

<details>
<summary><b>▸ Approfondir : que se passe-t-il si l'on discrétise davantage ?</b></summary>

Rien : avec 4 ou 40 éléments, les déplacements nodaux, les réactions et les efforts sont identiques, aux arrondis près (B.6). Les fonctions de forme d'Hermite sont les solutions exactes de EJ v'''' = 0 entre deux nœuds, et la charge est appliquée à un nœud. La subdivision n'est utile que pour placer une charge en travée ou lire des valeurs intermédiaires.

C'est une différence essentielle avec l'exemple C.2 : pour le flambement, les modes sont des sinusoïdes, et la subdivision améliore réellement le résultat.

</details>

## C.2 Instabilité : flambement du poteau articulé–articulé

On reprend le poteau de la figure B.4 : longueur L, rigidité EJ, articulé en pied et en tête, comprimé par P. La valeur exacte (B.9.2) est P_cr = π²EJ/L² ≈ 9,870 EJ/L². On la retrouve maintenant par la méthode du logiciel (B.9.4), avec 1 puis 2 éléments.

### Étape 1 : un élément, ou le quotient de Rayleigh avec une parabole

Avec un seul élément, les ddl libres sont θA et θB (vA = vB = 0). Les blocs correspondants de **k** et **k**_G (B.9.4, avec h = L et N = −P) donnent

$$
\left[\frac{EJ}{L}\begin{pmatrix}4&2\\2&4\end{pmatrix} - \frac{PL}{30}\begin{pmatrix}4&-1\\-1&4\end{pmatrix}\right]\begin{pmatrix}\theta_A\\\theta_B\end{pmatrix} = \mathbf{0}.
$$

Le mode symétrique, θB = −θA, conduit à 2EJ/L − PL/6 = 0, soit

$$
P = 12\,\frac{EJ}{L^2}\qquad(+21{,}6\ \%).
$$

Avec θB = −θA, la cubique d'Hermite se réduit à une parabole, v = 4δ ξ(1 − ξ). Le quotient de Rayleigh (B.9.3) le confirme directement : v'' = −8δ/L² et v' = 4δ(1 − 2ξ)/L donnent ∫EJ v''² dx = 64 EJ δ²/L³ et ∫v'² dx = 16 δ²/3L, d'où P = 12 EJ/L². La parabole est une déformée raisonnable mais imparfaite : elle surestime la charge critique.

### Étape 2 : deux éléments

Avec un nœud au milieu B (h = L/2), les ddl libres sont θA, vB, θB et θC. Le premier mode est symétrique : θC = −θA, θB = 0. Il reste deux inconnues, θ = θA et v = vB, et l'énergie Π₂ vaut deux fois celle de l'élément ①. Les termes utiles de **k** et **k**_G pour les ddl (θA, vB), multipliés par 2, donnent avec h = L/2 :

$$
\left[\frac{EJ}{L^3}\begin{pmatrix}16L^2&-48L\\-48L&192\end{pmatrix} - \frac{P}{15L}\begin{pmatrix}2L^2&-3L\\-3L&72\end{pmatrix}\right]\begin{pmatrix}\theta\\v\end{pmatrix} = \mathbf{0}.
$$

En posant p = PL²/EJ, le déterminant s'annule pour

$$
\left(16 - \tfrac{2p}{15}\right)\left(192 - \tfrac{24p}{5}\right) - \left(48 - \tfrac{p}{5}\right)^2 = 0
\quad\Longleftrightarrow\quad 3p^2 - 416\,p + 3840 = 0 ,
$$

$$
p_1 = \frac{16\left(13 - 2\sqrt{31}\right)}{3} = 9{,}944\qquad(+0{,}75\ \%).
$$

Le mode associé donne vB = 0,3189 L θA. Pour la sinusoïde exacte, v(L/2)/v'(0) = L/π = 0,3183 L : les deux formes sont presque confondues. La seconde racine, p2 = 128,7, est une estimation grossière du mode symétrique suivant (n = 3, 9π² = 88,8).

![Modes approchés et convergence](docs/figures/fig_flambement_ritz.svg)

*Figure C.3 — À gauche, mode exact et modes approchés à 1 et 2 éléments. À droite, l'erreur sur la charge critique décroît en 1/n⁴ ; elle est toujours positive (convergence par excès, B.9.4).*

| Éléments n | P_cr (× EJ/L²) | Erreur |
|---|---|---|
| 1 | 12,000 | +21,6 % |
| 2 | 9,944 | +0,75 % |
| 4 | 9,8747 | +0,051 % |
| 8 | 9,86993 | +0,0033 % |
| 32 (JEFBAR NG par défaut) | 9,869606 | +1,3 × 10⁻⁵ % |
| exact, π² | 9,869604 | — |

### Étape 3 : application au banc du TP

Pour le poteau articulé–articulé du TP (polycarbonate 9,70 × 19,65 mm, E = 2 300 MPa, L = 512 mm), l'inertie minimale vaut J = 19,65 × 9,70³/12 = 1 494,6 mm⁴, d'où

$$
P_{cr} = \frac{\pi^2 \times 2300 \times 1494{,}6}{512^2} = 129{,}4\ \text{N}.
$$

Avec une charge de 1 N en tête (exemple *Flambement articulée–articulée*), JEFBAR NG donne λ1 ≈ 129 N : le coefficient critique est directement la charge critique.

<details>
<summary><b>▸ Approfondir : refaire le calcul par la dynamique</b></summary>

Avec la masse, le même poteau discrétisé obéit à (**K** − P**G** − ω²**M**)**φ** = **0** (B.11). Pour le poteau articulé–articulé, le mode de vibration et le mode de flambement sont la même demi-sinusoïde, et ω1² = ω0² (1 − P/P_cr) (B.9.2).

Dans le panneau *Dynamique*, la courbe (f1/f0)² en fonction de P/P_cr est donc une droite qui coupe l'axe en P/P_cr = 1. Pour les poteaux encastré–encastré et encastré–articulé, les modes de vibration et de flambement diffèrent légèrement et la courbe s'écarte un peu de la droite. Pour le déversement, c'est une parabole (B.11).

</details>
