//! Textes d'aide.

pub const SECTIONS: [(&str, &str); 9] = [
    (
        "Présentation",
        "JEFBAR NG étudie des structures constituées de poutres droites à section constante, \
dans l'espace à trois dimensions. Il reprend le principe de JEFBAR 09 (ENTPE / École Centrale de Lyon) :\n\n\
• chaque nœud possède 6 degrés de liberté (3 translations, 3 rotations) ;\n\
• le calcul résout le système K·U = F de la méthode des déplacements (matrices 12×12 en ES, EJ2, EJ3, G·I) ;\n\
• la solution est exacte dans le cadre de la théorie des poutres de Navier-Bernoulli : \
discrétiser une poutre ne change pas les résultats, mais donne des valeurs aux points intermédiaires ;\n\
• post-traitements : réactions, efforts intérieurs, déformées, moments extrêmes en travée, \
instabilités (flambement, déversement), vibrations à vide et sous charge. Les contraintes ne sont pas calculées : elles se déduisent des efforts \
intérieurs (travail demandé dans le TP).\n\n\
Lorsqu'un nœud appartient à plusieurs poutres, l'assemblage est rigide. Pour une articulation \
entre poutres, introduire des degrés de liberté internes dans la poutre concernée.",
    ),
    (
        "Repères",
        "Repère global OXYZ : coordonnées des nœuds, forces et couples nodaux, déplacements imposés, \
réactions, déplacements des nœuds. OY est la verticale ascendante (poids propre selon −Y).\n\n\
Repère local (G, x1, x2, x3) de chaque poutre : x1 orienté de l'amont vers l'aval ; x2 et x3 axes \
principaux d'inertie de la section. Par défaut x2 = Z × x1 (normé) et x3 = x1 × x2 : pour une structure \
dans le plan OXY, x2 est dans ce plan et x3 = Z. Si la poutre est parallèle à Z, x2 = Y. \
L'angle ψ fait tourner (x2, x3) autour de x1.\n\n\
Sont exprimés en repère local : charges réparties, efforts intérieurs, degrés de liberté internes.\n\
Affichage ➡ Repères locaux permet de les visualiser.",
    ),
    (
        "Efforts intérieurs (convention)",
        "Convention du cours : les efforts intérieurs en une section d'abscisse s sont les éléments de réduction \
en G du torseur des actions exercées par la partie aval (s' > s) sur la partie amont (s' < s), \
projetés sur (x1, x2, x3) :\n\n\
    N, T2, T3   (résultante)        Mt, Mf2, Mf3   (moment)\n\n\
N > 0 en traction. Avec J2 = ∫x2² dS et J3 = ∫x3² dS, Mf3 est associé à la flexion \
dans le plan (x1, x2) (rigidité E·J2) et Mf2 à la flexion dans le plan (x1, x3) (rigidité E·J3).\n\n\
Attention : JEFBAR 09 utilisait la convention inverse (action amont ➡ aval, N > 0 en compression). \
Tous les efforts intérieurs sont donc de signe opposé à ceux de l'ancien logiciel ; \
déplacements et réactions sont inchangés. Correspondance des inerties : Iz (JEFBAR 09) = J2, Iy = J3, Kt = I.\n\n\
Diagrammes : N, T2 et Mt sont reportés selon x2, T3 et Mf2 selon x3, Mf3 selon −x2 \
(c'est-à-dire du côté des fibres tendues).",
    ),
    (
        "Matériaux et sections",
        "Matériau élastique linéaire isotrope : E (module d'Young), ν (coefficient de Poisson), \
ρg (poids volumique, utilisé pour le poids propre). G = E / 2(1+ν).\n\n\
Section : S (aire), J2 = ∫x2² dS (flexion Mf3, dans le plan (x1,x2)), J3 = ∫x3² dS (flexion Mf2), \
I (inertie de torsion ; I = J2 + J3 seulement pour les sections circulaires).\n\n\
Rectangle h × b (h selon x2) : S = bh, J2 = bh³/12, J3 = hb³/12, I ≈ βhb³ (β = 1/3 − 0,21 b/h (1 − b⁴/12h⁴), h > b).",
    ),
    (
        "Liaisons et déplacements imposés",
        "Les liaisons standard imposent des déplacements nuls (repère global) :\n\n\
• Encastrement : 6 ddl bloqués ;\n\
• Rotule 3D : 3 translations bloquées ;\n\
• Articulation // OX (OY, OZ) : tout bloqué sauf la rotation autour de OX (OY, OZ) ;\n\
• Appui sur plan // OXY (OYZ, OXZ) : seule la translation normale au plan est bloquée.\n\n\
Liaison non standard : choisir, ddl par ddl, Libre ou Imposé avec une valeur (éventuellement non nulle, \
par exemple tassement d'appui). Exemple : manchon à billes d'axe OX ➡ Libre, 0, 0, Libre, 0, 0.\n\n\
Liaison élastique : ajouter une poutre fixée au milieu extérieur qui modélise cette élasticité.",
    ),
    (
        "Degrés de liberté internes",
        "Un degré de liberté interne désolidarise partiellement une extrémité de poutre du nœud auquel elle \
aboutit (repère local). Le cas le plus fréquent est l'articulation : θ3 (et/ou θ2) libéré.\n\n\
L'articulation n'a de sens que pour une poutre donnée : le moment est nul en A dans la poutre articulée, \
pas dans les autres.\n\n\
Accumuler les degrés de liberté autour d'un nœud peut le rendre instable (mécanisme) : \
JEFBAR NG l'indique alors en précisant le nœud et le ddl concernés.",
    ),
    (
        "Charges",
        "Forces et couples nodaux : repère global.\n\
Charges réparties : repère local, variation linéaire de l'amont (p1, p2, p3) à l'aval (p1, p2, p3), \
par unité de longueur.\n\
Poids propre : charge répartie ρg·S selon −Y ; trois cas de calcul (ignoré, pris en compte, seul).\n\n\
Charge concentrée en travée ou charge partiellement répartie : discrétiser la poutre \
(clic droit sur la poutre ➡ Discrétiser, ou panneau Propriétés).",
    ),
    (
        "Calcul et analyses",
        "Le calcul se lance par un seul bouton, Calculer (F5), dans l'en-tête. Juste avant, on choisit le cas de \
poids propre (ignoré, pris en compte, seul). Le menu ▾ du bouton indique les analyses lancées et leurs réglages :\n\n\
• Statique (toujours) : déplacements, réactions, efforts intérieurs. Elle est aussi recalculée automatiquement \
après chaque modification si l'option est cochée.\n\
• Instabilité : (K + λ·K_G)·φ = 0, critère statique de bifurcation. K_G contient l'effort normal (flambement) et \
les moments fléchissants couplés à la torsion (déversement). La charge critique vaut λ × le chargement appliqué : \
pour la lire directement, appliquer une charge unitaire.\n\
• Dynamique : vibrations à vide, (K − ω²·M)·φ = 0, masse issue du poids volumique ρg ; puis, s'il existe une charge \
critique, fréquence fondamentale en fonction de P/P_cr (elle s'annule à P_cr : critère dynamique de stabilité) et \
modes de vibration sous une fraction réglable de P_cr.\n\n\
Dans la barre de gauche, les panneaux Statique, Instabilité et Dynamique affichent les résultats ; leur pastille \
indique l'état : vert à jour, orange périmé (données modifiées), rouge échec. Les modes s'affichent et s'animent \
dans la vue (barre du bas) ; les nervures montrent la rotation de torsion des sections. Chaque mode est classé \
« flexion » (flambement) ou « flexion-torsion » (déversement) d'après la répartition de son énergie de déformation.\n\n\
Limites : section bisymétrique, gauchissement libre, charges au centre de gravité, structure parfaite, \
matériau élastique. Sous-éléments par poutre : 32 par défaut (erreur < 0,2 % sur le déversement).",
    ),
    (
        "Saisie, raccourcis, fichiers",
        "Nombres : le point est le séparateur décimal ; 1.75632e3, 1756.32 sont acceptés.\n\
Vue : glisser (bouton gauche) = rotation ; bouton droit ou Maj + glisser = déplacement ; molette = zoom ; \
double-clic = cadrer. Clic = sélection ; clic droit = menu contextuel.\n\n\
Raccourcis (⌘ au lieu de Ctrl sur Mac) : Ctrl+N nouveau, Ctrl+O ouvrir, Ctrl+S enregistrer, Ctrl+Z / Ctrl+Y annuler / rétablir, \
F5 calculer, Suppr supprimer la sélection, Échap désélectionner.\n\n\
Fichiers : projet JEFBAR NG (.jfb, texte JSON). Les fichiers de JEFBAR 09 (.STR + .FOR) s'importent \
via Fichier ➡ Ouvrir. Exports : rapport .txt, tableaux .csv, image .png ou .svg.",
    ),
];
