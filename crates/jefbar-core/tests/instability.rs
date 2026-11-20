//! Instabilité : déversement (flambement par flexion-torsion) et classification des modes.
//!
//! Lame rectangulaire mince, sans gauchissement (section pleine) : solutions de Prandtl–Michell
//! et de Timoshenko, avec √(E·J3·G·I) (flexion latérale × torsion).

use jefbar_core::buckling::{self, BucklingError, BucklingOptions, ModeKind};
use jefbar_core::model::*;
use std::f64::consts::PI;

const E: f64 = 210_000.0;
const NU: f64 = 0.28;
const H: f64 = 30.0; // hauteur, selon x2 (plan de flexion principal)
const B: f64 = 3.0; // épaisseur, selon x3
const L: f64 = 800.0;

fn it() -> f64 {
    let (a, c) = (H, B);
    a * c.powi(3) * (1.0 / 3.0 - 0.21 * c / a * (1.0 - c.powi(4) / (12.0 * a.powi(4))))
}

/// √(E J3 · G I)
fn sqrt_ei_gj() -> f64 {
    let j3 = H * B.powi(3) / 12.0;
    let g = E / (2.0 * (1.0 + NU));
    (E * j3 * g * it()).sqrt()
}

/// Lame horizontale (axe X, hauteur selon Y) découpée en `n` poutres.
fn strip(n: usize) -> Model {
    let nodes = (0..=n).map(|i| Node::new(L * i as f64 / n as f64, 0.0, 0.0)).collect();
    Model {
        name: "lame".into(),
        units: Units::default(),
        materials: vec![Material { name: "acier".into(), e: E, nu: NU, gamma: 0.0 }],
        sections: vec![Section { name: "3x30".into(), area: H * B, j2: B * H.powi(3) / 12.0, j3: H * B.powi(3) / 12.0, it: it(), material: 0 }],
        nodes,
        beams: (0..n).map(|i| Beam::new(i, i + 1, 0)).collect(),
        loads: Loads::default(),
    }
}

const F: Option<f64> = Some(0.0);
const X: Option<f64> = None;

/// Appuis « à fourche » : translations et rotation de torsion bloquées, flexions libres.
fn fork(m: &mut Model) {
    let last = m.nodes.len() - 1;
    m.nodes[0].restraint = [F, F, F, F, X, X];
    m.nodes[last].restraint = [X, F, F, F, X, X];
}

fn first(m: &Model) -> buckling::BucklingResults {
    buckling::solve(m, SelfWeight::Ignore, &BucklingOptions::default()).unwrap()
}

fn assert_close(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() <= tol * b.abs(), "{a} ≠ {b} (tolérance relative {tol})");
}

#[test]
fn lateral_torsional_buckling_uniform_moment() {
    // M_cr = (π/L) √(E J3 G I)
    let mut m = strip(1);
    fork(&mut m);
    m.loads.nodal.push(NodalLoad { node: 0, values: [0.0, 0.0, 0.0, 0.0, 0.0, 1.0] });
    m.loads.nodal.push(NodalLoad { node: 1, values: [0.0, 0.0, 0.0, 0.0, 0.0, -1.0] });
    let r = first(&m);
    assert_close(r.modes[0].value, PI / L * sqrt_ei_gj(), 2e-3);
    assert_eq!(r.modes[0].kind(), ModeKind::FlexionTorsion);
}

#[test]
fn lateral_torsional_buckling_uniform_moment_ends_restrained() {
    // extrémités bloquées en flexion latérale et en torsion (banc du TP) : M_cr = (2π/L) √(E J3 G I)
    let mut m = strip(1);
    m.nodes[0].restraint = [F, F, F, F, F, X];
    m.nodes[1].restraint = [X, F, F, F, F, X];
    m.loads.nodal.push(NodalLoad { node: 0, values: [0.0, 0.0, 0.0, 0.0, 0.0, 1.0] });
    m.loads.nodal.push(NodalLoad { node: 1, values: [0.0, 0.0, 0.0, 0.0, 0.0, -1.0] });
    assert_close(first(&m).modes[0].value, 2.0 * PI / L * sqrt_ei_gj(), 2e-3);
}

#[test]
fn lateral_torsional_buckling_central_load_fork_supports() {
    // charge au centre de gravité, à mi-portée : P_cr = 16,94 √(E J3 G I) / L²  (Timoshenko)
    let mut m = strip(2);
    fork(&mut m);
    m.loads.nodal.push(NodalLoad { node: 1, values: [0.0, -1.0, 0.0, 0.0, 0.0, 0.0] });
    assert_close(first(&m).modes[0].value, 16.94 * sqrt_ei_gj() / (L * L), 5e-3);
}

#[test]
fn lateral_torsional_buckling_cantilever_tip_load() {
    // console, charge au centre de gravité de l'extrémité : P_cr = 4,013 √(E J3 G I) / L²  (Prandtl–Michell)
    let mut m = strip(1);
    m.nodes[0].restraint = [F; 6];
    m.loads.nodal.push(NodalLoad { node: 1, values: [0.0, -1.0, 0.0, 0.0, 0.0, 0.0] });
    let r = first(&m);
    assert_close(r.modes[0].value, 4.013 * sqrt_ei_gj() / (L * L), 5e-3);
    assert_eq!(r.modes[0].kind(), ModeKind::FlexionTorsion);
}

#[test]
fn lateral_torsional_buckling_sign_of_load_is_irrelevant() {
    let mut m = strip(2);
    fork(&mut m);
    m.loads.nodal.push(NodalLoad { node: 1, values: [0.0, -1.0, 0.0, 0.0, 0.0, 0.0] });
    let down = first(&m).modes[0].value;
    m.loads.nodal[0].values[1] = 1.0;
    assert_close(first(&m).modes[0].value, down, 1e-9);
}

#[test]
fn column_mode_is_flexural_and_energies_sum_to_one() {
    let mut m = strip(1);
    m.nodes[0].restraint = [F, F, F, F, X, X];
    m.nodes[1].restraint = [X, F, F, F, X, X];
    m.loads.nodal.push(NodalLoad { node: 1, values: [-1.0, 0.0, 0.0, 0.0, 0.0, 0.0] });
    let r = first(&m);
    let md = &r.modes[0];
    assert_close(md.value, PI * PI * E * (H * B.powi(3) / 12.0) / (L * L), 1e-4);
    assert_eq!(md.kind(), ModeKind::Flexion);
    let e = md.energy;
    assert!((e.axial + e.flexion2 + e.flexion3 + e.torsion - 1.0).abs() < 1e-9, "{e:?}");
    assert!(e.flexion3 > 0.99, "flexion latérale (plan x1,x3, EJ3) : {e:?}");
}

#[test]
fn pure_tension_has_no_instability() {
    let mut m = strip(1);
    m.nodes[0].restraint = [F; 6];
    m.loads.nodal.push(NodalLoad { node: 1, values: [10.0, 0.0, 0.0, 0.0, 0.0, 0.0] });
    assert!(matches!(
        buckling::solve(&m, SelfWeight::Ignore, &BucklingOptions::default()),
        Err(BucklingError::NoInstability)
    ));
}
