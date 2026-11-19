//! Contraintes normales dans les sections droites.
//!
//! σ11(P) = N/S − Mf3·x2/J2 + Mf2·x3/J3 (convention du cours, N > 0 en traction).
//! Les extrema sont recherchés aux coins (x2, x3) du rectangle des fibres extrêmes :
//! résultat exact pour les sections dont le contour est inscrit dans ce rectangle en
//! touchant ses coins (rectangle, I, H, caisson) ; majorant pour les autres (cercle…).

use crate::analysis::{InternalForces, StaticResults};
use crate::model::{Model, Section};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StressPoint {
    /// Abscisse le long de la poutre.
    pub s: f64,
    pub x2: f64,
    pub x3: f64,
    /// Contrainte normale totale σ11.
    pub sigma: f64,
    /// Contribution de l'effort normal N/S.
    pub sigma_n: f64,
    /// Contribution de la flexion (σ − N/S).
    pub sigma_m: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BeamStress {
    pub max: StressPoint,
    pub min: StressPoint,
}

impl BeamStress {
    /// Point de plus forte contrainte en valeur absolue.
    pub fn critical(&self) -> StressPoint {
        if self.max.sigma.abs() >= self.min.sigma.abs() { self.max } else { self.min }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Critical {
    pub beam: usize,
    pub point: StressPoint,
}

/// σ11 au point (x2, x3) d'une section soumise aux efforts `f`.
pub fn sigma(sec: &Section, f: &InternalForces, x2: f64, x3: f64) -> f64 {
    f.n / sec.area - f.mf3 * x2 / sec.j2 + f.mf2 * x3 / sec.j3
}

/// Contraintes extrêmes (max, min) dans la section d'abscisse s.
pub fn section_extremes(m: &Model, r: &StaticResults, beam: usize, s: f64) -> Option<BeamStress> {
    let sec = &m.sections[m.beams[beam].section];
    let fib = sec.fibres?;
    let f = r.beams[beam].internal(s);
    let sn = f.n / sec.area;
    let mut best: Option<BeamStress> = None;
    for x2 in [fib.x2_min, fib.x2_max] {
        for x3 in [fib.x3_min, fib.x3_max] {
            let sg = sigma(sec, &f, x2, x3);
            let p = StressPoint { s, x2, x3, sigma: sg, sigma_n: sn, sigma_m: sg - sn };
            best = Some(match best {
                None => BeamStress { max: p, min: p },
                Some(mut b) => {
                    if sg > b.max.sigma + 1e-15 * sg.abs() {
                        b.max = p;
                    }
                    if sg < b.min.sigma - 1e-15 * sg.abs() {
                        b.min = p;
                    }
                    b
                }
            });
        }
    }
    best
}

/// Contraintes extrêmes le long d'une poutre (`n` intervalles + extrema de moment).
pub fn beam_extremes(m: &Model, r: &StaticResults, beam: usize, n: usize) -> Option<BeamStress> {
    let bs = &r.beams[beam];
    let l = bs.length;
    let mut stations: Vec<f64> = (0..=n.max(1)).map(|i| l * i as f64 / n.max(1) as f64).collect();
    stations.extend(bs.span_extrema().iter().map(|e| e.s));
    let mut best: Option<BeamStress> = None;
    for s in stations {
        let se = section_extremes(m, r, beam, s)?;
        best = Some(match best {
            None => se,
            Some(mut b) => {
                if se.max.sigma > b.max.sigma * (1.0 + 1e-12) + 1e-300 {
                    b.max = se.max;
                }
                if se.min.sigma < b.min.sigma * (1.0 + 1e-12) - 1e-300 {
                    b.min = se.min;
                }
                b
            }
        });
    }
    best
}

/// Section la plus sollicitée de la structure (|σ| maximal), parmi les poutres dont les fibres sont définies.
pub fn most_loaded(m: &Model, r: &StaticResults, n: usize) -> Option<Critical> {
    let mut best: Option<Critical> = None;
    for i in 0..m.beams.len() {
        if let Some(bs) = beam_extremes(m, r, i, n) {
            let p = bs.critical();
            if best.is_none_or(|b| p.sigma.abs() > b.point.sigma.abs() * (1.0 + 1e-9)) {
                best = Some(Critical { beam: i, point: p });
            }
        }
    }
    best
}
