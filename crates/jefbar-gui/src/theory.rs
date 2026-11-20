//! Page « Théorie » : rappels théoriques et formalisme du calcul (repris de NOTICE.md, partie B).
//!
//! Balisage minimal des textes : `## ` titre, `$ ` ligne de formule (lignes consécutives
//! regroupées), `- ` puce, ligne vide = fin de paragraphe.

use crate::app::App;
use crate::theme;
use crate::ui;
use eframe::egui::{self, CornerRadius, Margin, RichText, Stroke, Ui};
use egui_phosphor::regular as ic;

pub const CHAPTERS: [(&str, &str, &str); 4] = [
    (ic::CHART_BAR, "Statique", STATIQUE),
    (ic::WAVE_SINE, "Instabilité", INSTABILITE),
    (ic::WAVEFORM, "Dynamique", VIBRATIONS),
    (ic::CHART_LINE_DOWN, "Statique ↔ dynamique", LIEN),
];

const STATIQUE: &str = "\
## Hypothèses
- Poutres droites à section constante, reliées en des nœuds ; assemblage rigide sauf relâchement (ddl interne).
- Théorie de Navier-Bernoulli : sections planes et perpendiculaires à la fibre moyenne ; déformation d'effort tranchant négligée.
- Matériau élastique linéaire isotrope (E, ν, G = E / 2(1+ν)) ; petites perturbations.
- x2, x3 axes principaux d'inertie ; centre de torsion en G ; torsion de Saint-Venant (gauchissement libre).

Sous ces hypothèses, la méthode des déplacements donne la solution exacte de la théorie des poutres : discrétiser une poutre ne change pas les résultats.

## Repère local
$ x1 = AB / |AB|      x3⁰ = x1 ∧ x2⁰
$ x2⁰ = Z ∧ x1 / |Z ∧ x1|   (Y si x1 ∥ Z)
$ x2 = cos ψ x2⁰ + sin ψ x3⁰
$ x3 = −sin ψ x2⁰ + cos ψ x3⁰

## Cinématique et comportement
$ θ3 = u2'      θ2 = −u3'      ε11 = u1' − x2 u2'' − x3 u3''
$ N = ES u1'          Mt = GI θ1'
$ Mf2 = EJ3 θ2' = −EJ3 u3''      Mf3 = EJ2 θ3' = EJ2 u2''
avec J2 = ∫x2² dS (flexion dans le plan (x1,x2), moment Mf3) et J3 = ∫x3² dS (flexion dans le plan (x1,x3), moment Mf2).

Efforts intérieurs : torseur des actions de la partie aval sur la partie amont, réduit en G. N > 0 en traction.

## Équilibre local
$ dR/ds + p = 0          dM_G/ds + x1 ∧ R = 0
$ N' + p1 = 0     T2' + p2 = 0     T3' + p3 = 0
$ Mt' = 0          Mf2' − T3 = 0    Mf3' + T2 = 0
$ ES u1'' = −p1          GI θ1'' = 0
$ EJ2 u2'''' = p2        EJ3 u3'''' = p3

## Méthode des déplacements
Chaque poutre a 12 ddl locaux (u1, u2, u3, θ1, θ2, θ3 en A puis en B). Les fonctions de forme (linéaires pour u1 et θ1, cubiques d'Hermite pour u2 et u3) sont des solutions exactes des équations homogènes :
$ f = k q − f⁰
$ traction : ES/L [1 −1 ; −1 1]
$ torsion  : GI/L [1 −1 ; −1 1]
$ flexion (u2, θ3) : EJ2/L³ ×
$   [ 12    6L    −12    6L  ]
$   [ 6L    4L²   −6L    2L² ]
$   [ −12   −6L    12    −6L ]
$   [ 6L    2L²   −6L    4L² ]
f⁰ : forces nodales équivalentes (opposées aux réactions de la poutre bi-encastrée sous la charge répartie), exactes. Pour p uniforme : pL/2 et ±pL²/12.

Assemblage en repère global (Kₑ = T^T k T), puis partage ddl libres (L) / imposés (I) :
$ K_LL U_L = F_L − K_LI U_I
$ R_I = K_IL U_L + K_II U_I − F_I
K_LL est factorisée par Cholesky ; un pivot nul signale un mécanisme (nœud et ddl indiqués).

## Degrés de liberté internes
Condensation statique des ddl libérés (c) sur les ddl conservés (r) :
$ k* = k_rr − k_rc k_cc⁻¹ k_cr
$ q_c = k_cc⁻¹ (f⁰_c − k_cr q_r)

## Post-traitement
$ N = −F_A1 − Q1      T2 = −F_A2 − Q2
$ T3 = −F_A3 − Q3     Mt = −M_A1
$ Mf2 = −M_A2 − s F_A3 − I3
$ Mf3 = −M_A3 + s F_A2 + I2
avec Qk = ∫₀ˢ pk dt et Ik = ∫₀ˢ (s − t) pk dt. Moments extrêmes en travée là où T2 (pour Mf3) ou T3 (pour Mf2) s'annule.
";

const INSTABILITE: &str = "\
## Critère statique (bifurcation)
On cherche le plus petit multiplicateur λ du chargement pour lequel il existe, au voisinage de l'équilibre fondamental, un autre équilibre (fléchi, ou fléchi et tordu). L'équilibre est écrit sur la configuration déformée : l'énergie potentielle au second ordre fait apparaître la rigidité géométrique K_G, proportionnelle aux efforts intérieurs du calcul statique.
$ (K + λ K_G) φ = 0
$ charge critique = λ1 × chargement appliqué

## Énergie du second ordre
$ ½ φ^T K_G φ = ½ ∫ N (u2'² + u3'² + Ip/S θ1'²) ds
$             + ∫ (Mf2 u2'' + Mf3 u3'') θ1 ds
- Terme en N : flambement par flexion (et terme de Wagner N·Ip/S pour la torsion, Ip = J2 + J3).
- Termes en Mf2, Mf3 : couplage flexion latérale – torsion par le moment, responsable du déversement. Ils traduisent la projection du moment sur les axes tournés de la section : EJ3 u3'' + Mf3 θ1 = 0 et GI θ1'' = Mf3 u3''.

## Flambement d'Euler (poteau, J la plus faible)
$ articulé–articulé : F_c = π² EJ / L²
$ encastré–articulé : F_c = 20,19 EJ / L²
$ encastré–encastré : F_c = 4 π² EJ / L²
$ encastré–libre    : F_c = π² EJ / 4L²
encastré–articulé : 20,19 = 2,0458 π², assimilé à 2π² dans le sens de la sécurité.
Avec des appuis élastiques, F_c = m π² EJ / L² avec ¼ ≤ m ≤ 4 : les conditions aux limites réelles pèsent beaucoup.

## Déversement d'une lame rectangulaire (sans gauchissement)
- Moment uniforme, extrémités libres en rotation :
$ M_cr = (π / L) √(E Jz G Jt)
- Moment uniforme, extrémités bloquées (banc du TP) :
$ M_cr = (2π / L) √(E Jz G Jt)
- Charge centrée à mi-portée, appuis à fourche :
$ P_cr = 16,94 √(E Jz G Jt) / L²
- Console, charge en bout (Prandtl–Michell) :
$ P_cr = 4,013 √(E Jz G Jt) / L²
Jz : inertie de flexion latérale (J3 ici), Jt = h e³/3 pour une lame mince. Banc du TP : lame 3 × 30 mm, L = 800 mm, bras de levier 310 mm, d'où F_c = M_cr / 310 mm ≈ 449 N.

## Mise en œuvre
- Calcul statique sous le chargement de référence : N, Mf2, Mf3 dans chaque poutre.
- Chaque poutre est subdivisée (32 sous-éléments par défaut) ; K_G est intégrée par quadrature de Gauss.
- Avec K = L L^T (Cholesky) : A y = μ y, A = L⁻¹ (−K_G) L⁻^T, μ = 1/λ, φ = L⁻^T y.
- Erreur sur λ : en 1/n⁴ pour le flambement par flexion, en 1/n² dès que la torsion intervient (< 0,2 % avec n = 32).
- Nature du mode d'après la répartition de son énergie de déformation : flexion seule (flambement) ou flexion + torsion (déversement).

Limites : section bisymétrique, gauchissement libre (sections pleines), charges appliquées au centre de gravité (l'effet de la hauteur du point d'application n'est pas pris en compte), structure parfaite, matériau élastique.
";

const VIBRATIONS: &str = "\
## Vibrations libres
Petits mouvements autour de l'équilibre non chargé, sans amortissement : u(t) = φ cos ωt.
$ M ü + K u = 0  ⇒  (K − ω² M) φ = 0      f = ω / 2π

## Matrice de masse cohérente
Mêmes fonctions de forme que pour la rigidité :
$ m = ∫ ρ [ S (N1^T N1 + N2^T N2 + N3^T N3)
$           + Ip Nθ^T Nθ ] ds
$ flexion (u2, θ3) : ρSL/420 ×
$   [ 156    22L    54     −13L ]
$   [ 22L    4L²    13L    −3L² ]
$   [ 54     13L    156    −22L ]
$   [ −13L   −3L²   −22L   4L²  ]
$ traction : ρSL/6 [2 1 ; 1 2]
$ torsion  : ρ Ip L/6 [2 1 ; 1 2]
L'inertie de rotation des sections est négligée en flexion (cohérent avec Navier-Bernoulli).

La masse volumique se déduit du poids volumique saisi : ρ = ρg / g, avec g exprimé dans l'unité de longueur du modèle (9806,65 mm/s², 9,80665 m/s²). Les unités restent cohérentes : en N et mm, ρ est en t/mm³ ; en kN et m, en t/m³.

## Fréquences de référence (poutre de Navier-Bernoulli)
$ bi-articulée : fn = n² π / (2L²) · √(EJ / ρS)
$ console      : f1 = 1,8751² / (2π L²) · √(EJ / ρS)
$ bi-encastrée : f1 = 4,7300² / (2π L²) · √(EJ / ρS)

## Mise en œuvre
Même subdivision et même résolution que l'instabilité, avec M à la place de −K_G : A = L⁻¹ M L⁻^T, μ = 1/ω².
";

const LIEN: &str = "\
## Deux critères de stabilité
- Critère statique (bifurcation, Euler) : existe-t-il un équilibre voisin ? On résout (K + λ K_G) φ = 0. C'est l'approche du TP, où la charge est appliquée lentement.
- Critère dynamique (Lyapunov, Ziegler) : une petite perturbation autour de l'équilibre chargé reste-t-elle bornée ? On étudie les vibrations sous la charge Λ :
$ (K + Λ K_G − ω² M) φ = 0
Tant que K + Λ K_G est définie positive, toutes les fréquences sont réelles : l'équilibre est stable. Quand Λ atteint λ1, la plus basse fréquence s'annule (ω1 → 0) : perte de raideur selon le mode d'instabilité. Pour des charges conservatives (poids, forces de direction fixe), les deux critères donnent la même charge critique. Pour des forces suiveuses (non conservatives), seul le critère dynamique est valable (flottement) : ce cas n'est pas traité ici.

## Poteau bi-articulé : relation exacte
Les modes de vibration et le mode de flambement sont la même demi-sinusoïde ; en reportant dans l'équation du mouvement :
$ EJ v'''' + P v'' + ρS v̈ = 0
$ ⇒  ω² = ω0² (1 − P / P_cr)
La courbe (f1/f0)² en fonction de P/P_cr est une droite qui coupe l'axe en P = P_cr. Pour d'autres conditions aux limites, les deux familles de modes diffèrent un peu et la courbe s'écarte légèrement de la droite.

## Déversement : couplage de deux modes
À vide, le premier mode est la flexion latérale seule (ωb) ; la torsion seule a une fréquence ωt bien plus élevée. Le moment M couple les deux :
$ (ωb² − ω²)(ωt² − ω²) = (M / M_cr)² ωb² ωt²
$ ⇒  ω1² ≈ ωb² (1 − (M / M_cr)²)    si ωt ≫ ωb
La courbe est alors une parabole et non une droite, et le mode sous charge mêle flexion latérale et torsion : le panneau « Dynamique » le montre sur la lame du banc de déversement.

## Intérêt pratique
Mesurer la fréquence propre sous charges croissantes et extrapoler à f = 0 donne la charge critique sans atteindre l'instabilité. C'est la méthode de corrélation vibratoire (VCT), le pendant dynamique du tracé de Southwell utilisé avec les mesures statiques force–déplacement du TP.
";

pub fn show(app: &mut App, ui: &mut Ui) {
    let th = ui::t(ui);
    let options: Vec<(usize, String, &str)> = CHAPTERS.iter().enumerate().map(|(i, (ic, t, _))| (i, format!("{ic}  {t}"), "")).collect();
    let opts: Vec<(usize, &str, &str)> = options.iter().map(|(i, t, d)| (*i, t.as_str(), *d)).collect();
    let mut page = app.theory_page.min(CHAPTERS.len() - 1);
    ui::segmented(ui, &mut page, &opts, true);
    app.theory_page = page;
    ui.add_space(8.0);
    let (_, _, text) = CHAPTERS[page];
    render(ui, text, &th);
}

/// Rendu du balisage minimal.
pub fn render(ui: &mut Ui, text: &str, th: &theme::Theme) {
    let mut para = String::new();
    let mut formulas: Vec<&str> = Vec::new();
    let flush_para = |ui: &mut Ui, para: &mut String| {
        if !para.is_empty() {
            ui.add(egui::Label::new(RichText::new(para.trim()).size(13.5).color(th.text)).wrap());
            ui.add_space(4.0);
            para.clear();
        }
    };
    let flush_formulas = |ui: &mut Ui, f: &mut Vec<&str>| {
        if !f.is_empty() {
            egui::Frame::new()
                .fill(th.surface2)
                .stroke(Stroke::new(1.0_f32, th.border))
                .corner_radius(CornerRadius::same(8))
                .inner_margin(Margin::symmetric(12, 8))
                .outer_margin(Margin { left: 0, right: 0, top: 2, bottom: 8 })
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    egui::ScrollArea::horizontal().id_salt(ui.next_auto_id()).auto_shrink([false, true]).show(ui, |ui| {
                        for l in f.iter() {
                            ui.add(egui::Label::new(RichText::new(*l).monospace().size(12.5).color(th.text)).extend());
                        }
                    });
                });
            f.clear();
        }
    };
    for line in text.lines() {
        if let Some(t) = line.strip_prefix("## ") {
            flush_para(ui, &mut para);
            flush_formulas(ui, &mut formulas);
            ui.add_space(6.0);
            ui.label(RichText::new(t).font(theme::semibold(15.5)).color(th.accent));
            ui.add_space(2.0);
        } else if let Some(f) = line.strip_prefix("$ ") {
            flush_para(ui, &mut para);
            formulas.push(f);
        } else if let Some(b) = line.strip_prefix("- ") {
            flush_para(ui, &mut para);
            flush_formulas(ui, &mut formulas);
            ui.horizontal_top(|ui| {
                ui.label(RichText::new("•").color(th.accent));
                ui.add(egui::Label::new(RichText::new(b).size(13.5).color(th.text)).wrap());
            });
        } else if line.trim().is_empty() {
            flush_para(ui, &mut para);
            flush_formulas(ui, &mut formulas);
        } else {
            flush_formulas(ui, &mut formulas);
            if !para.is_empty() {
                para.push(' ');
            }
            para.push_str(line);
        }
    }
    flush_para(ui, &mut para);
    flush_formulas(ui, &mut formulas);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chapters_use_known_markup_and_mention_key_results() {
        let all: String = CHAPTERS.iter().map(|c| c.2).collect();
        for k in ["(K + λ K_G) φ = 0", "(K − ω² M) φ = 0", "ω² = ω0² (1 − P / P_cr)", "M_cr = (2π / L)", "f⁰"] {
            assert!(all.contains(k), "{k}");
        }
        for (_, _, t) in CHAPTERS {
            assert!(t.starts_with("## "), "chaque chapitre commence par un titre");
        }
    }
}
