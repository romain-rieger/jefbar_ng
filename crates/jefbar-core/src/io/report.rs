//! Rapport texte (mise en page héritée de JEFBAR) et exports CSV.

use crate::analysis::{InternalForces, StaticResults};
use crate::buckling::BucklingResults;
use crate::dynamics::{Coupling, VibrationResults};
use crate::modal::Mode;
use crate::model::*;
use std::fmt::Write;

/// Format JEFBAR : 4 chiffres significatifs, `0.0000000` sous le seuil d'écrêtage.
pub fn fmt(v: f64, threshold: f64) -> String {
    if v == 0.0 {
        return "0.000E+00".into();
    }
    if v.is_nan() {
        return "NaN".into();
    }
    if v.is_infinite() {
        return if v > 0.0 { "+Inf".into() } else { "-Inf".into() };
    }
    if v.abs() < threshold {
        return "0.0000000".into();
    }
    let s = format!("{:.3E}", v); // ex. 1.756E3 / -3.251E-3
    let (mant, exp) = s.split_once('E').unwrap();
    let e: i32 = exp.parse().unwrap();
    format!("{mant}E{}{:02}", if e < 0 { '-' } else { '+' }, e.abs())
}

/// Donnée imposée : `0` si nulle (valeur exacte saisie), sinon format standard.
fn fmt_data(v: f64) -> String {
    if v == 0.0 { "0".into() } else { fmt(v, 0.0) }
}

const BAR: &str = "*****************************************************************************";
const HASH: &str = "#############################################################################";

fn title(out: &mut String, bar: &str, t: &str) {
    let pad = (bar.len().saturating_sub(t.chars().count())) / 2;
    let _ = writeln!(out, "\n{bar}\n{}{t}\n{bar}\n", " ".repeat(pad));
}

/// Résultats facultatifs des analyses aux valeurs propres.
#[derive(Default, Clone, Copy)]
pub struct Extras<'a> {
    pub instability: Option<&'a BucklingResults>,
    pub vibrations: Option<&'a VibrationResults>,
    pub coupling: Option<&'a Coupling>,
}

/// Rapport complet : données, résultats statiques, instabilité, vibrations et vibrations sous charge.
pub fn text(m: &Model, r: Option<&StaticResults>, ex: &Extras, thr: f64) -> String {
    let mut o = String::new();
    let _ = writeln!(o, "{BAR}\nJEFBAR NG — calcul de structures à poutres (méthode des déplacements)\n{BAR}\n");
    let _ = writeln!(o, " NOM DE LA STRUCTURE  : {}", m.name);
    let _ = writeln!(o, " NOMBRE DE NOEUDS     : {}", m.nodes.len());
    let _ = writeln!(o, " NOMBRE DE POUTRES    : {}", m.beams.len());
    let _ = writeln!(o, " UNITES DE BASE       : forces en {}, longueurs en {}", m.units.force, m.units.length);
    let _ = writeln!(o, "                        rotations des noeuds en radians");
    if !m.sections.is_empty() && !m.materials.is_empty() && m.validate().is_empty() {
        let _ = writeln!(o, " POIDS DE LA STRUCTURE: {} {}", fmt(m.weight(), 0.0), m.units.force);
    }

    title(&mut o, BAR, "PROPRIETES DES MATERIAUX");
    let _ = writeln!(o, "  n°  Nom              Pds.Vol       E             Nu");
    for (i, mt) in m.materials.iter().enumerate() {
        let _ = writeln!(o, "  {:<3} {:<16} {:<13} {:<13} {:.3}", i + 1, mt.name, fmt(mt.gamma, 0.0), fmt(mt.e, 0.0), mt.nu);
    }

    title(&mut o, BAR, "CARACTERISTIQUES DES SECTIONS DROITES");
    let _ = writeln!(o, "  n°  Nom              S           J2          J3          I (torsion) Matériau");
    for (i, s) in m.sections.iter().enumerate() {
        let mat = m.materials.get(s.material).map(|x| x.name.as_str()).unwrap_or("?");
        let _ = writeln!(
            o,
            "  {:<3} {:<16} {:<11} {:<11} {:<11} {:<11} {}",
            i + 1,
            s.name,
            fmt(s.area, 0.0),
            fmt(s.j2, 0.0),
            fmt(s.j3, 0.0),
            fmt(s.it, 0.0),
            mat
        );
    }
    let _ = writeln!(o, "\n  J2 = ∫x2² dS (flexion Mf3), J3 = ∫x3² dS (flexion Mf2)");

    title(&mut o, BAR, "COORDONNEES DES NOEUDS (Repère GLOBAL)");
    let _ = writeln!(o, "    Noeud n°     X            Y            Z            Liaison");
    for (i, n) in m.nodes.iter().enumerate() {
        let k = SupportKind::classify(&n.restraint);
        let lab = if k == SupportKind::Aucune { String::new() } else { k.label().to_uppercase() };
        let _ = writeln!(o, "    {:>8}     {:<12} {:<12} {:<12} {}", i + 1, fmt(n.x, 0.0), fmt(n.y, 0.0), fmt(n.z, 0.0), lab);
    }

    title(&mut o, BAR, "CONNEXIONS ENTRE LES NOEUDS");
    let _ = writeln!(o, "  poutre n°       amont     aval      longueur       section          psi");
    for (i, b) in m.beams.iter().enumerate() {
        let sn = m.sections.get(b.section).map(|x| x.name.as_str()).unwrap_or("?");
        let len = if b.a < m.nodes.len() && b.b < m.nodes.len() { fmt(m.beam_length(i), 0.0) } else { "?".into() };
        let _ = writeln!(o, "  {:>9}  {:>8}  {:>8}      {:<14} {:<16} {:.1} °", i + 1, b.a + 1, b.b + 1, len, sn, b.psi_deg);
    }

    title(&mut o, BAR, "DEGRES DE LIBERTE INTERNES (Repère LOCAL)");
    let _ = writeln!(o, "  Poutre   Extrémité   ddl libérés (u1 u2 u3 θ1 θ2 θ3, 1 = libéré)");
    for (i, b) in m.beams.iter().enumerate() {
        for (e, lab) in [(0, "amont"), (1, "aval ")] {
            if b.releases[e].iter().any(|&x| x) {
                let code: String = b.releases[e].iter().map(|&x| if x { '1' } else { '0' }).collect();
                let _ = writeln!(o, "  {:>6}   {}       {}", i + 1, lab, code);
            }
        }
    }

    title(&mut o, BAR, "ACTIONS EXTERIEURES APPLIQUEES AUX NOEUDS (Repère GLOBAL)");
    let _ = writeln!(o, "        __________Forces__________          _________Couples__________");
    let _ = writeln!(o, "Noeud   FX          FY          FZ          CX          CY          CZ");
    for l in &m.loads.nodal {
        let _ = write!(o, "{:>4}    ", l.node + 1);
        for v in l.values {
            let _ = write!(o, "{:<12}", fmt_data(v));
        }
        let _ = writeln!(o);
    }

    title(&mut o, BAR, "CHARGES EXTERIEURES REPARTIES (Repère LOCAL)");
    let _ = writeln!(o, "Poutre  p1 amont    p2 amont    p3 amont    p1 aval     p2 aval     p3 aval");
    for d in &m.loads.distributed {
        let _ = write!(o, "{:>4}    ", d.beam + 1);
        for v in d.start.iter().chain(d.end.iter()) {
            let _ = write!(o, "{:<12}", fmt_data(*v));
        }
        let _ = writeln!(o);
    }

    title(&mut o, BAR, "DEPLACEMENTS IMPOSES AUX NOEUDS (Repère GLOBAL)");
    let _ = writeln!(o, "        _______Translations_______          ________Rotations_________");
    let _ = writeln!(o, "Noeud   UX          UY          UZ          WX          WY          WZ");
    for (i, n) in m.nodes.iter().enumerate() {
        if !n.is_supported() {
            continue;
        }
        let _ = write!(o, "{:>4}    ", i + 1);
        for v in n.restraint {
            let _ = write!(o, "{:<12}", v.map(fmt_data).unwrap_or_else(|| "Libre".into()));
        }
        let _ = writeln!(o);
    }

    if let Some(r) = r {
        results(&mut o, m, r, thr);
    }
    if let Some(b) = ex.instability {
        buckling(&mut o, b);
    }
    if let Some(v) = ex.vibrations {
        vibrations(&mut o, m, v);
    }
    if let Some(c) = ex.coupling {
        coupling(&mut o, m, c);
    }
    let _ = writeln!(o, "\n{HASH}\n{:^77}\n{HASH}", " FIN ");
    o
}

fn results(o: &mut String, m: &Model, r: &StaticResults, thr: f64) {
    title(o, HASH, &format!("RESULTATS ({})", r.self_weight.label()));

    title(o, HASH, "DEPLACEMENTS DES NOEUDS    (Repère GLOBAL)");
    let _ = writeln!(o, "        _______Translations_______          _________Rotations________");
    let _ = writeln!(o, "Noeud   UX          UY          UZ          WX          WY          WZ");
    for (i, d) in r.displacements.iter().enumerate() {
        let _ = write!(o, "{:>4}    ", i + 1);
        for k in 0..6 {
            let s = if m.nodes[i].restraint[k].is_some() { fmt_data(d[k]) } else { fmt(d[k], thr) };
            let _ = write!(o, "{:<12}", s);
        }
        let _ = writeln!(o);
    }

    title(o, HASH, "REACTIONS DE LIAISON  (Repère GLOBAL)");
    let _ = writeln!(o, "        __________Forces__________          _________Couples__________");
    let _ = writeln!(o, "Noeud   RX          RY          RZ          CX          CY          CZ");
    for (i, n) in m.nodes.iter().enumerate() {
        if !n.is_supported() {
            continue;
        }
        let _ = write!(o, "{:>4}    ", i + 1);
        for k in 0..6 {
            let s = if n.restraint[k].is_some() { fmt(r.reactions[i][k], thr) } else { "0".into() };
            let _ = write!(o, "{:<12}", s);
        }
        let _ = writeln!(o);
    }

    title(o, HASH, "EFFORTS INTERIEURS AUX EXTREMITES DES POUTRES  (Repère LOCAL)");
    let _ = writeln!(o, "Convention : torseur des actions de la partie aval sur la partie amont, réduit en G.");
    let _ = writeln!(o, "            N > 0 en traction (convention du cours)\n");
    let _ = writeln!(o, "        __________Efforts_________          _________Moments__________");
    let _ = writeln!(o, "Po  Nd  N           T2          T3          Mt          Mf2         Mf3");
    for (i, b) in r.beams.iter().enumerate() {
        let bm = &m.beams[i];
        for (e, s, nd) in [(0, 0.0, bm.a), (1, b.length, bm.b)] {
            let f = b.internal(s);
            let head = if e == 0 { format!("{:>2}", i + 1) } else { "  ".into() };
            let _ = write!(o, "{head}  {:>2} ", nd + 1);
            for k in 0..6 {
                let _ = write!(o, "{:<12}", fmt(f.get(k), thr));
            }
            let _ = writeln!(o);
        }
        let _ = writeln!(o);
    }

    title(o, HASH, "MOMENTS EXTREMA EN TRAVEE (Repère LOCAL)");
    let _ = writeln!(o, "Poutre    longueur      abscisse      Mf2           abscisse      Mf3");
    let mut any = false;
    for (i, b) in r.beams.iter().enumerate() {
        let ex = b.span_extrema();
        if ex.is_empty() {
            continue;
        }
        any = true;
        let pick = |c: usize| ex.iter().filter(|e| e.component == c).max_by(|a, b| a.value.abs().partial_cmp(&b.value.abs()).unwrap());
        let cell = |e: Option<&crate::analysis::Extremum>| match e {
            Some(e) => format!("{:<14}{:<14}", fmt(e.s, 0.0), fmt(e.value, thr)),
            None => format!("{:<14}{:<14}", "", ""),
        };
        let _ = writeln!(o, "{:>4}      {:<14}{}{}", i + 1, fmt(b.length, 0.0), cell(pick(4)), cell(pick(5)));
    }
    if !any {
        let _ = writeln!(o, "Aucun extremum à l'intérieur des travées : extrema des moments aux extrémités des poutres.");
    }
}

fn energy_cols(md: &Mode) -> String {
    let e = md.energy;
    format!("{:>6.1} {:>6.1} {:>6.1} {:>6.1}", 100.0 * e.axial, 100.0 * e.flexion2, 100.0 * e.flexion3, 100.0 * e.torsion)
}

const ENERGY_HEAD: &str = "  Ax %  F12 %  F13 %  Tor %";
const ENERGY_NOTE: &str = "Répartition de l'énergie de déformation du mode : Ax traction-compression, \
F12 flexion dans le plan (x1,x2) (EJ2), F13 flexion dans le plan (x1,x3) (EJ3), Tor torsion (GI).";

fn buckling(o: &mut String, b: &BucklingResults) {
    title(o, HASH, "INSTABILITE ELASTIQUE (critère statique de bifurcation)");
    let _ = writeln!(o, "(K + λ·K_G)·φ = 0 : charge critique = λ × chargement appliqué.");
    let _ = writeln!(o, "K_G : effort normal (flambement) et moments fléchissants couplés à la torsion (déversement).");
    let _ = writeln!(o, "{} sous-éléments par poutre.\n", b.subdivisions());
    let _ = writeln!(o, "  Mode    λ            nature            {ENERGY_HEAD}");
    for (i, md) in b.modes.iter().enumerate() {
        let _ = writeln!(o, "  {:>4}    {:<12} {:<17} {}", i + 1, fmt(md.value, 0.0), md.kind().label(), energy_cols(md));
    }
    let _ = writeln!(o, "\n{ENERGY_NOTE}");
}

fn vibrations(o: &mut String, m: &Model, v: &VibrationResults) {
    title(o, HASH, "VIBRATIONS LIBRES (structure non chargée)");
    let g = m.units.gravity().unwrap_or(f64::NAN);
    let _ = writeln!(o, "(K − ω²·M)·φ = 0, masse cohérente, ρ = ρg / g avec g = {} {}/s².", fmt(g, 0.0), m.units.length);
    let _ = writeln!(o, "{} sous-éléments par poutre.\n", v.subdivisions());
    let _ = writeln!(o, "  Mode    f (Hz)       ω (rad/s)    nature            {ENERGY_HEAD}");
    for (i, md) in v.modes.iter().enumerate() {
        let w = 2.0 * std::f64::consts::PI * md.value;
        let _ = writeln!(o, "  {:>4}    {:<12} {:<12} {:<17} {}", i + 1, fmt(md.value, 0.0), fmt(w, 0.0), md.kind().label(), energy_cols(md));
    }
    let _ = writeln!(o, "\n{ENERGY_NOTE}");
}

fn coupling(o: &mut String, _m: &Model, c: &Coupling) {
    title(o, HASH, "VIBRATIONS SOUS CHARGE (critère dynamique de stabilité)");
    let _ = writeln!(o, "(K + Λ·K_G − ω²·M)·φ = 0 : la plus basse fréquence tend vers 0 quand Λ → λ1.");
    let _ = writeln!(o, "λ1 = {} (instabilité par {}).", fmt(c.lambda_cr, 0.0), c.buckling_kind.label());
    let _ = writeln!(o, "Comparaison avec la loi f1² = f0² (1 - P/Pcr), exacte pour le poteau bi-articulé.\n");
    let _ = writeln!(o, "  P/Pcr     f1 (Hz)      (f1/f0)²     1 - P/Pcr");
    let f0 = c.curve.first().map(|p| p.frequency).unwrap_or(f64::NAN);
    for p in &c.curve {
        let _ = writeln!(o, "  {:<9.3} {:<12} {:<12.4} {:<.4}", p.fraction, fmt(p.frequency, 0.0), (p.frequency / f0).powi(2), 1.0 - p.fraction);
    }
    let _ = writeln!(o, "\nModes de vibration sous P = {:.3} Pcr :", c.fraction);
    let _ = writeln!(o, "  Mode    f (Hz)       nature            {ENERGY_HEAD}");
    for (i, md) in c.loaded.modes.iter().enumerate() {
        let _ = writeln!(o, "  {:>4}    {:<12} {:<17} {}", i + 1, fmt(md.value, 0.0), md.kind().label(), energy_cols(md));
    }
}

/// Efforts intérieurs et déplacements échantillonnés le long des poutres.
pub fn csv_internal_forces(m: &Model, r: &StaticResults, n_per_beam: usize, decimal_comma: bool) -> String {
    let n = n_per_beam.max(1);
    let num = |v: f64| {
        let s = format!("{v:.6e}");
        if decimal_comma { s.replace('.', ",") } else { s }
    };
    let mut o = String::from("poutre;s;x;y;z;N;T2;T3;Mt;Mf2;Mf3;u_x;u_y;u_z\n");
    for (i, b) in r.beams.iter().enumerate() {
        for j in 0..=n {
            let s = b.length * j as f64 / n as f64;
            let p = b.point(s);
            let f: InternalForces = b.internal(s);
            let u = b.global_displacement(s);
            let vals = [s, p[0], p[1], p[2], f.n, f.t2, f.t3, f.mt, f.mf2, f.mf3, u[0], u[1], u[2]];
            let _ = write!(o, "{}", i + 1);
            for v in vals {
                let _ = write!(o, ";{}", num(v));
            }
            let _ = writeln!(o);
        }
    }
    let _ = m;
    o
}

/// Déplacements et réactions nodaux.
pub fn csv_nodes(m: &Model, r: &StaticResults, decimal_comma: bool) -> String {
    let num = |v: f64| {
        let s = format!("{v:.6e}");
        if decimal_comma { s.replace('.', ",") } else { s }
    };
    let mut o = String::from("noeud;X;Y;Z;UX;UY;UZ;WX;WY;WZ;RX;RY;RZ;CX;CY;CZ\n");
    for (i, nd) in m.nodes.iter().enumerate() {
        let _ = write!(o, "{}", i + 1);
        for v in nd.pos().iter().chain(r.displacements[i].iter()).chain(r.reactions[i].iter()) {
            let _ = write!(o, ";{}", num(*v));
        }
        let _ = writeln!(o);
    }
    o
}
