# JEFBAR NG — notice d'utilisation et théorie

JEFBAR NG calcule les structures à poutres droites en 3D (portiques, treillis rigides, grillages) par la méthode des déplacements. Il propose trois analyses :

- **Statique** : déplacements, réactions, efforts intérieurs (N, T2, T3, Mt, Mf2, Mf3) ;
- **Instabilité** : charges critiques et modes de flambement et de déversement (critère statique) ;
- **Dynamique** : fréquences et modes propres de la structure à vide, puis sous charge. La fréquence fondamentale, suivie en fonction de la charge, fait le lien avec l'instabilité (critère dynamique).

Il ne calcule pas les contraintes : on les déduit des efforts intérieurs.

- **Partie A, utilisation** : démarrage, saisie, lecture des résultats, exemples du TP, fichiers.
- **Partie B, théorie** : hypothèses, équations et formalisme du calcul. Elle est aussi consultable dans le logiciel (page *Théorie*).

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

### Efforts intérieurs (convention actuelle du cours)

Les efforts intérieurs sont le torseur des actions de la partie **aval** sur la partie **amont**, réduit au centre de gravité G de la section :

- résultante (N, T2, T3), avec **N > 0 en traction** ;
- moment (Mt, Mf2, Mf3).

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

L'analyse *Instabilité* résout (K + λ·K_G)·φ = 0 (critère statique de bifurcation, voir B.9). K_G dépend des efforts intérieurs du calcul statique sous le chargement courant, cas de poids propre compris :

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

On peut aussi ouvrir un fichier en le glissant sur la fenêtre ou sur l'icône de l'exécutable. Le dossier `exemples/` contient les structures de démonstration au format `.jfb`. Les fichiers `.jfb` de la version 1.0, qui contenaient des « fibres extrêmes » de section, s'ouvrent sans modification.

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

## B.1 Hypothèses

1. **Poutres droites** à section constante, reliées en des **nœuds** ; un nœud commun à plusieurs poutres est un assemblage **rigide**, sauf relâchement explicite (ddl interne, B.7).
2. **Théorie de Navier-Bernoulli** : les sections droites restent planes et perpendiculaires à la fibre moyenne déformée. La déformation d'effort tranchant est négligée (élancement suffisant).
3. **Matériau élastique linéaire isotrope** (E, ν, G = E/2(1+ν)).
4. **Petites perturbations** : équilibre écrit sur la configuration initiale, sauf pour le flambement (B.9).
5. **Axes principaux** : x2 et x3 sont les axes principaux d'inertie de la section, issus de G ; le centre de torsion est confondu avec G. Flexion, torsion et traction sont donc **découplées**.
6. **Torsion de Saint-Venant** uniforme : le gauchissement est libre ; I est l'inertie (constante) de torsion.

Sous ces hypothèses, la méthode des déplacements donne la **solution exacte** de la théorie des poutres (B.6) : les résultats ne dépendent pas d'un maillage.

## B.2 Repères et changement de base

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

## B.4 Efforts intérieurs et lois de comportement

En la section d'abscisse s, le torseur des actions de la partie aval (s' > s) sur la partie amont (s' < s), réduit en G et projeté sur (x1, x2, x3), a pour éléments de réduction :

$$
\mathbf{R} = N\,\mathbf{x}_1 + T_2\,\mathbf{x}_2 + T_3\,\mathbf{x}_3,\qquad
\mathbf{M}_G = M_t\,\mathbf{x}_1 + M_{f2}\,\mathbf{x}_2 + M_{f3}\,\mathbf{x}_3 .
$$

Avec σ11 = E ε11, N = ∫σ11 dS, Mf2 = ∫x3 σ11 dS, Mf3 = −∫x2 σ11 dS, et les inerties principales J2 = ∫x2² dS, J3 = ∫x3² dS (∫x2 dS = ∫x3 dS = ∫x2x3 dS = 0), on obtient les **lois de comportement** :

$$
N = ES\,u_1',\qquad M_t = GI\,\theta_1',\qquad M_{f2} = EJ_3\,\theta_2' = -EJ_3\,u_3'',\qquad M_{f3} = EJ_2\,\theta_3' = EJ_2\,u_2'' .
$$

Mf3 est donc associé à la flexion dans le plan (x1, x2), de rigidité EJ2, et Mf2 à la flexion dans le plan (x1, x3), de rigidité EJ3.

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

## B.6 Méthode des déplacements

### Matrice de rigidité élémentaire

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

### Assemblage et résolution

Les matrices et vecteurs élémentaires sont exprimés en repère global, **K**ₑ = **T**ᵀ **k** **T** et **F**ₑ = **T**ᵀ **f⁰**, puis assemblés (6 ddl par nœud) en **K U = F**. **F** contient les forces et couples nodaux et les forces équivalentes des charges réparties.

Les ddl sont partagés en ddl **libres** (L) et **imposés** (I : liaisons, valeur nulle, ou déplacement imposé non nul) :

$$
\mathbf{K}_{LL}\,\mathbf{U}_L = \mathbf{F}_L - \mathbf{K}_{LI}\,\mathbf{U}_I,\qquad
\mathbf{R}_I = \mathbf{K}_{IL}\,\mathbf{U}_L + \mathbf{K}_{II}\,\mathbf{U}_I - \mathbf{F}_I ,
$$

où **R**_I sont les **réactions de liaison**. **K**_LL, symétrique, est factorisée par **Cholesky** (**K**_LL = **L Lᵀ**). Un pivot nul ou négatif, inférieur à 10⁻¹⁰ fois le terme diagonal initial, signale un **mécanisme** : le ddl correspondant (nœud et composante) est indiqué à l'utilisateur.

### Pourquoi la solution est exacte

Aux nœuds, la méthode donne la solution exacte, car les fonctions de forme sont des solutions exactes des équations homogènes et les forces équivalentes sont exactes. Le long de chaque poutre, le déplacement est reconstitué par superposition :

- de l'interpolation (linéaire ou cubique d'Hermite) des déplacements des extrémités ;
- de la solution particulière de la poutre bi-encastrée sous la charge répartie, par exemple pour u2 :

$$
EJ_2\,u_2^{p}(s) = \frac{p_{2a}\,s^4}{24} + \frac{(p_{2b}-p_{2a})\,s^5}{120\,L} + c_3 s^3 + c_2 s^2 ,
$$

avec c2 et c3 tels que u2ᵖ et sa dérivée soient nuls en s = 0 et s = L.

Discrétiser une poutre en plusieurs éléments ne change donc pas les résultats : cela crée seulement des nœuds où appliquer une charge concentrée ou lire des valeurs.

## B.7 Degrés de liberté internes (relâchements)

Un ddl interne libère une composante de l'extrémité de la poutre par rapport au nœud (repère local) : par exemple θ3 libéré en A pour une articulation d'axe x3. L'effort correspondant est alors nul à cette extrémité.

Les ddl libérés (indice c) sont éliminés au niveau de l'élément par **condensation statique** ; les autres (indice r) restent liés aux nœuds :

$$
\mathbf{k}^* = \mathbf{k}_{rr} - \mathbf{k}_{rc}\,\mathbf{k}_{cc}^{-1}\,\mathbf{k}_{cr},\qquad
\mathbf{f}^{0*} = \mathbf{f}^0_r - \mathbf{k}_{rc}\,\mathbf{k}_{cc}^{-1}\,\mathbf{f}^0_c,\qquad
\mathbf{q}_c = \mathbf{k}_{cc}^{-1}\left(\mathbf{f}^0_c - \mathbf{k}_{cr}\,\mathbf{q}_r\right).
$$

Si **k**_cc n'est pas définie positive, la poutre seule est un mécanisme (par exemple θ1 libéré aux deux bouts) : le calcul est refusé avec un message.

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

## B.9 Instabilité : critère statique de bifurcation

Au voisinage de l'équilibre fondamental, on cherche un équilibre voisin (fléchi, ou fléchi et tordu). L'équilibre est écrit sur la configuration déformée. L'énergie potentielle au second ordre fait alors apparaître la **rigidité géométrique** **K**_G, linéaire en les efforts intérieurs du calcul statique. Pour une section bisymétrique, centre de torsion en G et gauchissement libre :

$$
\tfrac12\,\boldsymbol{\varphi}^T\mathbf{K}_G\,\boldsymbol{\varphi} = \tfrac12\int N\left(u_2'^2 + u_3'^2 + \frac{I_p}{S}\,\theta_1'^2\right)ds + \int \left(M_{f2}\,u_2'' + M_{f3}\,u_3''\right)\theta_1\,ds ,\qquad I_p = J_2 + J_3 .
$$

- Le terme en N donne le **flambement par flexion** (et le terme de Wagner pour la torsion).
- Les termes en Mf2, Mf3 couplent la flexion latérale et la torsion : c'est le **déversement**. Ils traduisent la projection du moment sur les axes de la section tournée de θ1 : la composante de Mf3 sur l'axe x2 tourné vaut Mf3·θ1. D'où les équations du déversement (Timoshenko) :

$$
EJ_3\,u_3'' + M_{f3}\,\theta_1 = 0,\qquad GI\,\theta_1'' = M_{f3}\,u_3'' .
$$

Pour la flexion dans le plan (x1, x2), ddl (u2A, θ3A, u2B, θ3B), le terme en N redonne la matrice classique

$$
\frac{N}{L}\begin{pmatrix}\tfrac65&\tfrac{L}{10}&-\tfrac65&\tfrac{L}{10}\\[2pt]\tfrac{L}{10}&\tfrac{2L^2}{15}&-\tfrac{L}{10}&-\tfrac{L^2}{30}\\[2pt]-\tfrac65&-\tfrac{L}{10}&\tfrac65&-\tfrac{L}{10}\\[2pt]\tfrac{L}{10}&-\tfrac{L^2}{30}&-\tfrac{L}{10}&\tfrac{2L^2}{15}\end{pmatrix}.
$$

JEFBAR NG intègre l'ensemble par quadrature de Gauss (4 points) sur chaque sous-élément, avec les efforts N, Mf2, Mf3 évalués aux points de Gauss.

Si toutes les charges sont multipliées par λ, les efforts intérieurs le sont aussi. La bifurcation correspond au problème aux valeurs propres

$$
\left(\mathbf{K} + \lambda\,\mathbf{K}_G\right)\boldsymbol{\varphi} = \mathbf{0} .
$$

Le plus petit λ > 0 est le **coefficient critique** : la charge critique vaut λ fois le chargement appliqué.

Mise en œuvre :

1. calcul statique sous le chargement de référence, qui donne N, Mf2 et Mf3 dans chaque poutre ;
2. chaque poutre est subdivisée en n sous-éléments (32 par défaut). L'erreur sur λ décroît en 1/n⁴ pour le flambement par flexion (cubiques d'Hermite) et en 1/n² dès que la torsion intervient (interpolation linéaire de θ1) : moins de 0,2 % pour le déversement avec n = 32 ;
3. avec **K** = **L Lᵀ** (Cholesky), le problème devient le problème symétrique standard **A y** = μ **y**, avec **A** = **L**⁻¹(−**K**_G)**L**⁻ᵀ, μ = 1/λ et **φ** = **L**⁻ᵀ **y** ; seules les valeurs propres μ > 0 (au-delà du bruit d'arrondi) sont retenues ;
4. chaque mode est normé à une translation maximale égale à 1 et classé d'après la répartition de son énergie de déformation **φ**ᵀ**K φ** : traction, flexion (x1, x2), flexion (x1, x3), torsion. Il est classé *flexion-torsion* si la torsion et la flexion en portent chacune au moins 5 %.

Les ddl internes sont pris en compte par la même condensation que **k** (B.7), qui sert aussi à tracer la déformée des extrémités libérées.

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
| N, T2, T3 ; Mt, Mf2, Mf3 | efforts intérieurs (action aval → amont), N > 0 en traction |
| p1, p2, p3 | charge répartie par unité de longueur, repère local |
| **k**, **k**_G, **f⁰** | rigidité élastique, rigidité géométrique, forces nodales équivalentes (élément) |
| **K**, **U**, **F**, **R** | rigidité, déplacements, forces et réactions (structure, repère global) |
| **M**, **m** | matrice de masse (structure, élément) |
| ρ, ρg, g | masse volumique, poids volumique, pesanteur |
| λ, Λ | coefficient critique d'instabilité, multiplicateur courant du chargement |
| ω, f | pulsation et fréquence propres (f = ω/2π) |
| J_z, J_t | notations de l'énoncé du TP : inertie de flexion latérale (J3) et de torsion (I) |
