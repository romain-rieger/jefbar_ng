//! Rapport texte (mise en page héritée de JEFBAR) et exports CSV.

use crate::analysis::{InternalForces, StaticResults};
use crate::buckling::BucklingResults;
use crate::model::*;
use crate::stress;
use std::fmt::Write;

/// Format JEFBAR : 4 chiffres significatifs, `0.0000000` sous le seuil d'écrêtage.
pub fn fmt(v: f64, threshold: f64) -> String {
    if v == 0.0 {
        return "0.000E+00".into();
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

/// Rapport complet : données, résultats statiques, contraintes et flambement éventuels.
pub fn text(m: &Model, r: Option<&StaticResults>, bk: Option<&BucklingResults>, thr: f64) -> String {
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
        if let Some(f) = s.fibres {
            let _ = writeln!(
                o,
                "      fibres extrêmes : x2 de {} à {}, x3 de {} à {}",
                fmt(f.x2_min, 0.0),
                fmt(f.x2_max, 0.0),
                fmt(f.x3_min, 0.0),
                fmt(f.x3_max, 0.0)
            );
        }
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
    if let Some(b) = bk {
        buckling(&mut o, b);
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
    let _ = writeln!(o, "            N > 0 en traction ; σ11 = N/S − Mf3·x2/J2 + Mf2·x3/J3\n");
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
    for (i, b) in r.beams.iter().enumerate() {
        let ex = b.span_extrema();
        if ex.is_empty() {
            continue;
        }
        let pick = |c: usize| ex.iter().filter(|e| e.component == c).max_by(|a, b| a.value.abs().partial_cmp(&b.value.abs()).unwrap());
        let cell = |e: Option<&crate::analysis::Extremum>| match e {
            Some(e) => format!("{:<14}{:<14}", fmt(e.s, 0.0), fmt(e.value, thr)),
            None => format!("{:<14}{:<14}", "", ""),
        };
        let _ = writeln!(o, "{:>4}      {:<14}{}{}", i + 1, fmt(b.length, 0.0), cell(pick(4)), cell(pick(5)));
    }

    if m.sections.iter().any(|s| s.fibres.is_some()) {
        title(o, HASH, "CONTRAINTES NORMALES EXTREMES σ11");
        let _ = writeln!(o, "Po   σ max       s           σ min       s           σ(N)=N/S en ce point / part de flexion");
        for i in 0..m.beams.len() {
            if let Some(bs) = stress::beam_extremes(m, r, i, 100) {
                let c = bs.critical();
                let _ = writeln!(
                    o,
                    "{:>2}   {:<12}{:<12}{:<12}{:<12}{} / {}",
                    i + 1,
                    fmt(bs.max.sigma, thr),
                    fmt(bs.max.s, 0.0),
                    fmt(bs.min.sigma, thr),
                    fmt(bs.min.s, 0.0),
                    fmt(c.sigma_n, thr),
                    fmt(c.sigma_m, thr)
                );
            }
        }
        if let Some(c) = stress::most_loaded(m, r, 100) {
            let _ = writeln!(
                o,
                "\nSection la plus sollicitée : poutre {}, s = {} (x2 = {}, x3 = {})\n  σ11 = {}  dont N/S = {} et flexion = {}",
                c.beam + 1,
                fmt(c.point.s, 0.0),
                fmt(c.point.x2, 0.0),
                fmt(c.point.x3, 0.0),
                fmt(c.point.sigma, thr),
                fmt(c.point.sigma_n, thr),
                fmt(c.point.sigma_m, thr)
            );
        }
    }
}

fn buckling(o: &mut String, b: &BucklingResults) {
    title(o, HASH, "FLAMBEMENT LINEAIRE (coefficients critiques)");
    let _ = writeln!(o, "Charge critique = λ × chargement appliqué ({} sous-éléments par poutre)\n", b.subdivisions);
    let _ = writeln!(o, "  Mode    λ");
    for (i, md) in b.modes.iter().enumerate() {
        let _ = writeln!(o, "  {:>4}    {}", i + 1, fmt(md.factor, 0.0));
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
