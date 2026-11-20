//! Vibrations libres (matrice de masse cohérente) et vibrations sous charge :
//! lien entre fréquences propres et instabilité (critère dynamique).

use jefbar_core::buckling::{self, BucklingOptions};
use jefbar_core::dynamics::{self, VibrationError, VibrationOptions};
use jefbar_core::element;
use jefbar_core::model::*;
use std::f64::consts::PI;

const E: f64 = 210_000.0;
const A: f64 = 100.0;
const J2: f64 = 800.0;
const J3: f64 = 500.0;
const L: f64 = 1000.0;
const GAMMA: f64 = 7.7e-5; // N/mm³
const G0: f64 = 9806.65; // mm/s²

const F: Option<f64> = Some(0.0);
const X: Option<f64> = None;

/// Poteau bi-articulé d'axe X, chargé en compression par 1 N.
fn column() -> Model {
    let mut n0 = Node::new(0.0, 0.0, 0.0);
    n0.restraint = [F, F, F, F, X, X];
    let mut n1 = Node::new(L, 0.0, 0.0);
    n1.restraint = [X, F, F, F, X, X];
    Model {
        name: "poteau".into(),
        units: Units::default(),
        materials: vec![Material { name: "acier".into(), e: E, nu: 0.3, gamma: GAMMA }],
        sections: vec![Section { name: "s".into(), area: A, j2: J2, j3: J3, it: 300.0, material: 0 }],
        nodes: vec![n0, n1],
        beams: vec![Beam::new(0, 1, 0)],
        loads: Loads { nodal: vec![NodalLoad { node: 1, values: [-1.0, 0.0, 0.0, 0.0, 0.0, 0.0] }], distributed: vec![] },
    }
}

fn assert_close(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() <= tol * b.abs(), "{a} ≠ {b} (tolérance relative {tol})");
}

#[test]
fn gravity_follows_length_unit() {
    let mut u = Units::default();
    assert_eq!(u.gravity(), Some(9806.65));
    u.length = "m".into();
    assert_eq!(u.gravity(), Some(9.80665));
    u.length = "cm".into();
    assert_eq!(u.gravity(), Some(980.665));
    u.length = "pouce".into();
    assert_eq!(u.gravity(), None);
}

#[test]
fn consistent_mass_matrix_rigid_body_masses() {
    let (rho, l) = (2.0, 3.0);
    let m = element::mass(l, rho, 5.0, 7.0);
    // translations de corps rigide : masse ρ·S·L
    for dofs in [[0usize, 6], [1, 7], [2, 8]] {
        let q = element::V12::from_fn(|i, _| if dofs.contains(&i) { 1.0 } else { 0.0 });
        assert_close((q.transpose() * m * q)[(0, 0)], rho * 5.0 * l, 1e-12);
    }
    // rotation de torsion de corps rigide : ρ·Ip·L
    let q = element::V12::from_fn(|i, _| if i == 3 || i == 9 { 1.0 } else { 0.0 });
    assert_close((q.transpose() * m * q)[(0, 0)], rho * 7.0 * l, 1e-12);
    assert!((m - m.transpose()).abs().max() < 1e-12);
}

#[test]
fn first_bending_frequency_of_pinned_beam() {
    // f1 = (π / 2L²) √(E J / ρ S), plan de plus faible inertie (J3)
    let rho = GAMMA / G0;
    let f1 = PI / (2.0 * L * L) * (E * J3 / (rho * A)).sqrt();
    let r = dynamics::solve(&column(), SelfWeight::Ignore, &VibrationOptions::default(), 0.0).unwrap();
    assert_close(r.modes[0].value, f1, 1e-4);
    // deuxième mode de flexion du même plan : 4 f1 ; premier de l'autre plan : f1 √(J2/J3)
    let f = |k: usize| r.modes[k].value;
    assert_close(f(1), f1 * (J2 / J3).sqrt(), 1e-4);
    assert!(r.modes.windows(2).all(|w| w[0].value <= w[1].value));
}

#[test]
fn frequency_squared_decreases_linearly_with_axial_load() {
    // poteau bi-articulé : f² = f0² (1 − P/P_cr), même mode sinusoïdal (critère dynamique)
    let m = column();
    let pcr = buckling::solve(&m, SelfWeight::Ignore, &BucklingOptions::default()).unwrap().modes[0].value;
    let curve = dynamics::load_frequency_curve(&m, SelfWeight::Ignore, &VibrationOptions::default(), pcr, &[0.0, 0.5, 0.9]).unwrap();
    let f0 = curve[0].frequency;
    for p in &curve {
        assert_close((p.frequency / f0).powi(2), 1.0 - p.fraction, 2e-3);
    }
}

#[test]
fn errors_without_mass_unknown_unit_or_beyond_critical_load() {
    let mut m = column();
    m.materials[0].gamma = 0.0;
    assert!(matches!(dynamics::solve(&m, SelfWeight::Ignore, &VibrationOptions::default(), 0.0), Err(VibrationError::NoMass)));
    let mut m = column();
    m.units.length = "pouce".into();
    assert!(matches!(
        dynamics::solve(&m, SelfWeight::Ignore, &VibrationOptions::default(), 0.0),
        Err(VibrationError::UnknownLengthUnit(_))
    ));
    let m = column();
    let pcr = PI * PI * E * J3 / (L * L);
    assert!(matches!(
        dynamics::solve(&m, SelfWeight::Ignore, &VibrationOptions::default(), 1.2 * pcr),
        Err(VibrationError::BeyondCritical)
    ));
}

#[test]
fn coupling_gathers_critical_load_curve_and_loaded_modes() {
    let c = dynamics::coupling(&column(), SelfWeight::Ignore, &VibrationOptions::default(), 0.75).unwrap();
    assert_close(c.lambda_cr, PI * PI * E * J3 / (L * L), 1e-4);
    assert_eq!(c.curve.first().unwrap().fraction, 0.0);
    assert!(c.curve.windows(2).all(|w| w[1].frequency < w[0].frequency), "fréquence décroissante");
    assert_close(c.loaded.load_factor, 0.75 * c.lambda_cr, 1e-12);
    assert_close((c.loaded.modes[0].value / c.curve[0].frequency).powi(2), 0.25, 2e-3);
    // aucune instabilité possible (traction) : erreur explicite
    let mut m = column();
    m.loads.nodal[0].values[0] = 1.0;
    assert!(matches!(dynamics::coupling(&m, SelfWeight::Ignore, &VibrationOptions::default(), 0.5), Err(VibrationError::NoInstability)));
}

#[test]
fn dynamic_analysis_combines_free_vibrations_and_load_coupling() {
    let d = dynamics::analyse(&column(), SelfWeight::Ignore, &VibrationOptions::default(), 0.5).unwrap();
    let rho = GAMMA / G0;
    assert_close(d.free.modes[0].value, PI / (2.0 * L * L) * (E * J3 / (rho * A)).sqrt(), 1e-4);
    let c = d.coupling.as_ref().expect("charge critique : courbe f(P)");
    assert_close((c.loaded.modes[0].value / d.free.modes[0].value).powi(2), 0.5, 2e-3);
    assert!(d.note.is_none());
    // traction : vibrations à vide seulement, avec une explication
    let mut m = column();
    m.loads.nodal[0].values[0] = 1.0;
    let d = dynamics::analyse(&m, SelfWeight::Ignore, &VibrationOptions::default(), 0.5).unwrap();
    assert!(d.coupling.is_none());
    assert!(d.note.as_deref().unwrap_or("").contains("Aucune instabilité"));
}
