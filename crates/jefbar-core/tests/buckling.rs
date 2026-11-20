//! Flambement linéaire (Euler).

use jefbar_core::buckling::{self, BucklingError, BucklingOptions};
use jefbar_core::model::*;
use std::f64::consts::PI;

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
        sections: vec![Section { name: "s".into(), area: A, j2: J2, j3: J3, it: 300.0, material: 0 }],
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
    r.modes[0].value
}

fn assert_close(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() <= tol * b.abs(), "{a} ≠ {b} (tolérance relative {tol})");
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
    assert_close(r.modes[1].value, PI * PI * E * J2 / (L * L), 1e-4);
    assert!(r.modes[0].value <= r.modes[1].value);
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
        Err(BucklingError::NoInstability)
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
            Section { name: "poteau".into(), area: A, j2: J2, j3: 1e6, it: 1e6, material: 0 },
            Section { name: "traverse".into(), area: 1e4, j2: 1e7, j3: 1e7, it: 1e7, material: 0 },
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
