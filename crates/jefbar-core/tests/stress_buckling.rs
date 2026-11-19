//! Contraintes normales (σ11 = N/S − Mf3·x2/J2 + Mf2·x3/J3) et flambement linéaire (Euler).

use approx::assert_relative_eq;
use jefbar_core::analysis::{solve, InternalForces};
use jefbar_core::buckling::{self, BucklingError, BucklingOptions};
use jefbar_core::io::legacy;
use jefbar_core::model::*;
use jefbar_core::stress;
use std::f64::consts::PI;
use std::path::PathBuf;

const E: f64 = 210_000.0;
const A: f64 = 100.0;
const J2: f64 = 800.0;
const J3: f64 = 500.0;
const L: f64 = 1000.0;

fn column(base: [Option<f64>; 6], top: [Option<f64>; 6]) -> Model {
    let mut n0 = Node::new(0.0, 0.0, 0.0);
    n0.restraint = base;
    let mut n1 = Node::new(L, 0.0, 0.0);
    n1.restraint = top;
    let mut m = Model {
        name: "poteau".into(),
        units: Units::default(),
        materials: vec![Material { name: "acier".into(), e: E, nu: 0.3, gamma: 0.0 }],
        sections: vec![Section { name: "s".into(), area: A, j2: J2, j3: J3, it: 300.0, material: 0, fibres: None }],
        nodes: vec![n0, n1],
        beams: vec![Beam::new(0, 1, 0)],
        loads: Loads::default(),
    };
    m.loads.nodal.push(NodalLoad { node: 1, values: [-1.0, 0.0, 0.0, 0.0, 0.0, 0.0] });
    m
}

const F: Option<f64> = Some(0.0);
const X: Option<f64> = None;

fn first_factor(m: &Model) -> f64 {
    let r = buckling::solve(m, SelfWeight::Ignore, &BucklingOptions::default()).unwrap();
    r.modes[0].factor
}

fn assert_close(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() <= tol * b.abs(), "{a} ≠ {b} (tolérance relative {tol})");
}

// ---------------------------------------------------------------- contraintes

#[test]
fn sigma_formula_follows_course_convention() {
    let sec = Section { name: "s".into(), area: 10.0, j2: 500.0, j3: 100.0, it: 1.0, material: 0, fibres: None };
    let f = InternalForces { n: 100.0, mf3: 1000.0, mf2: 300.0, ..Default::default() };
    // 100/10 − 1000·2/500 + 300·1/100 = 10 − 4 + 3
    assert_relative_eq!(stress::sigma(&sec, &f, 2.0, 1.0), 9.0);
}

#[test]
fn cantilever_root_stress_rectangle() {
    let (h, b, p) = (40.0, 20.0, 100.0);
    let mut m = column([F; 6], [X; 6]);
    m.loads.nodal[0].values = [0.0, -p, 0.0, 0.0, 0.0, 0.0];
    let sec = &mut m.sections[0];
    sec.area = b * h;
    sec.j2 = b * h.powi(3) / 12.0;
    sec.j3 = h * b.powi(3) / 12.0;
    sec.fibres = Some(Fibres::rectangle(h, b));
    let r = solve(&m, SelfWeight::Ignore).unwrap();
    let bs = stress::beam_extremes(&m, &r, 0, 50).expect("fibres définies");
    let expected = 6.0 * p * L / (b * h * h);
    assert_relative_eq!(bs.max.sigma, expected, max_relative = 1e-10);
    assert_relative_eq!(bs.min.sigma, -expected, max_relative = 1e-10);
    assert_relative_eq!(bs.max.s, 0.0);
    assert_relative_eq!(bs.max.x2, h / 2.0); // fibre supérieure tendue
    assert_relative_eq!(bs.max.sigma_n, 0.0);
    assert_relative_eq!(bs.max.sigma_m, expected, max_relative = 1e-10);
}

#[test]
fn stresses_unavailable_without_fibres() {
    let m = column([F; 6], [X; 6]);
    let r = solve(&m, SelfWeight::Ignore).unwrap();
    assert!(stress::beam_extremes(&m, &r, 0, 10).is_none());
}

#[test]
fn tp_question_d_most_loaded_section() {
    // portique du TP, section rectangulaire 8 × 25 mm (h = 8 dans le plan)
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data/CONFIGURATION_TP.STR");
    let mut m = legacy::import(&p).unwrap();
    m.sections[0].fibres = Some(Fibres::rectangle(8.0, 25.0));
    let r = solve(&m, SelfWeight::Ignore).unwrap();
    let c = stress::most_loaded(&m, &r, 100).unwrap();
    assert_eq!(c.beam, 3); // poutre 4, au nœud 4
    assert_relative_eq!(c.point.s, 0.0, epsilon = 1e-9);
    let j2 = m.sections[0].j2;
    let sm = 2750.0 * 4.0 / j2;
    assert_close(c.point.sigma_n, -12.5 / 200.0, 1e-3);
    assert_close(c.point.sigma_m.abs(), sm, 1e-3);
    assert_close(c.point.sigma, -(12.5 / 200.0 + sm), 1e-3);
}

// ---------------------------------------------------------------- flambement d'Euler

#[test]
fn euler_pinned_pinned() {
    let m = column([F, F, F, F, X, X], [X, F, F, X, X, X]);
    assert_close(first_factor(&m), PI * PI * E * J3 / (L * L), 1e-4);
}

#[test]
fn euler_second_mode_is_other_plane() {
    let m = column([F, F, F, F, X, X], [X, F, F, X, X, X]);
    let r = buckling::solve(&m, SelfWeight::Ignore, &BucklingOptions::default()).unwrap();
    assert_close(r.modes[1].factor, PI * PI * E * J2 / (L * L), 1e-4);
    assert!(r.modes[0].factor <= r.modes[1].factor);
}

#[test]
fn euler_fixed_free() {
    let m = column([F; 6], [X; 6]);
    assert_close(first_factor(&m), PI * PI * E * J3 / (4.0 * L * L), 1e-4);
}

#[test]
fn euler_fixed_pinned() {
    let m = column([F; 6], [X, F, F, X, X, X]);
    // charge critique 20.19 EI/L² (longueur de flambement 0.699 L)
    assert_close(first_factor(&m), 20.1907 * E * J3 / (L * L), 3e-4);
}

#[test]
fn euler_fixed_fixed() {
    let m = column([F; 6], [X, F, F, F, F, F]);
    assert_close(first_factor(&m), 4.0 * PI * PI * E * J3 / (L * L), 1e-3);
}

#[test]
fn pinned_pinned_by_internal_releases() {
    // nœuds encastrés, mais rotations de flexion libérées aux deux extrémités de la poutre
    let mut m = column([F; 6], [X, F, F, F, F, F]);
    m.beams[0].releases = [[false, false, false, false, true, true], [false, false, false, false, true, true]];
    assert_close(first_factor(&m), PI * PI * E * J3 / (L * L), 1e-4);
}

#[test]
fn mode_shape_is_half_sine() {
    let m = column([F, F, F, F, X, X], [X, F, F, X, X, X]);
    let r = buckling::solve(&m, SelfWeight::Ignore, &BucklingOptions::default()).unwrap();
    let pts = r.mode_shape(0, 0, 4);
    // flambement dans le plan (x1,x3) : déplacement selon Z, maximal à mi-hauteur
    let mid = pts[pts.len() / 2];
    let quarter = pts[pts.len() / 4];
    assert_close(mid[2].abs(), 1.0, 1e-6);
    assert_close(quarter[2].abs(), (PI / 4.0).sin(), 2e-3);
    assert!(mid[1].abs() < 1e-9);
}

#[test]
fn tension_has_no_instability() {
    let mut m = column([F, F, F, F, X, X], [X, F, F, X, X, X]);
    m.loads.nodal[0].values[0] = 1.0;
    assert!(matches!(
        buckling::solve(&m, SelfWeight::Ignore, &BucklingOptions::default()),
        Err(BucklingError::NoCompression)
    ));
}

#[test]
fn portal_sway_mode_bounds() {
    // portique encastré en pied, traverse rigide : 4π²EI/(h²) > Pcr(par poteau) > π²EI/h² (mode à nœuds déplaçables : π²EI/h² pour traverse infiniment rigide)
    let h = 1000.0;
    let mut m = Model {
        name: "portique".into(),
        units: Units::default(),
        materials: vec![Material { name: "acier".into(), e: E, nu: 0.3, gamma: 0.0 }],
        sections: vec![
            Section { name: "poteau".into(), area: A, j2: J2, j3: 1e6, it: 1e6, material: 0, fibres: None },
            Section { name: "traverse".into(), area: 1e4, j2: 1e7, j3: 1e7, it: 1e7, material: 0, fibres: None },
        ],
        nodes: vec![
            Node::new(0.0, 0.0, 0.0).with_support(SupportKind::Encastrement),
            Node::new(0.0, h, 0.0),
            Node::new(800.0, h, 0.0),
            Node::new(800.0, 0.0, 0.0).with_support(SupportKind::Encastrement),
        ],
        beams: vec![Beam::new(0, 1, 0), Beam::new(1, 2, 1), Beam::new(3, 2, 0)],
        loads: Loads::default(),
    };
    m.loads.nodal.push(NodalLoad { node: 1, values: [0.0, -1.0, 0.0, 0.0, 0.0, 0.0] });
    m.loads.nodal.push(NodalLoad { node: 2, values: [0.0, -1.0, 0.0, 0.0, 0.0, 0.0] });
    let f = first_factor(&m);
    // traverse quasi rigide : mode à nœuds déplaçables, poteau encastré–encastré glissant : π²EI/h²
    assert_close(f, PI * PI * E * J2 / (h * h), 2e-3);
}
