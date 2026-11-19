//! Tests du calcul statique linéaire : solutions analytiques de RdM et cas de référence JEFBAR 09.
//!
//! Convention des efforts intérieurs (cours actuel) : torseur des actions de la partie aval
//! (s' > s) sur la partie amont, réduit en G, projeté sur (x1, x2, x3).
//! σ11 = N/S − Mf3·x2/J2 + Mf2·x3/J3 ; N > 0 en traction.

use approx::assert_relative_eq;
use jefbar_core::analysis::{solve, SolveError};
use jefbar_core::frame::local_axes;
use jefbar_core::io::legacy;
use jefbar_core::model::*;
use std::path::PathBuf;

const E: f64 = 210_000.0;
const NU: f64 = 0.3;
const A: f64 = 100.0;
const J2: f64 = 800.0;
const J3: f64 = 500.0;
const IT: f64 = 300.0;
const L: f64 = 1000.0;

fn base(nodes: Vec<Node>, beams: Vec<(usize, usize)>) -> Model {
    Model {
        name: "test".into(),
        units: Units::default(),
        materials: vec![Material { name: "acier".into(), e: E, nu: NU, gamma: 7.85e-5 }],
        sections: vec![Section { name: "s".into(), area: A, j2: J2, j3: J3, it: IT, material: 0, fibres: None }],
        nodes,
        beams: beams.into_iter().map(|(a, b)| Beam::new(a, b, 0)).collect(),
        loads: Loads::default(),
    }
}

fn cantilever() -> Model {
    base(
        vec![Node::new(0.0, 0.0, 0.0).with_support(SupportKind::Encastrement), Node::new(L, 0.0, 0.0)],
        vec![(0, 1)],
    )
}

fn nodal(m: &mut Model, node: usize, v: [f64; 6]) {
    m.loads.nodal.push(NodalLoad { node, values: v });
}

fn g() -> f64 {
    E / (2.0 * (1.0 + NU))
}

// ---------------------------------------------------------------- repère local

#[test]
fn local_axes_default_orientation() {
    // poutre selon X : x2 = Y, x3 = Z
    let r = local_axes([0.0; 3], [2.0, 0.0, 0.0], 0.0);
    assert_relative_eq!(r[0][0], 1.0);
    assert_relative_eq!(r[1][1], 1.0);
    assert_relative_eq!(r[2][2], 1.0);
    // poutre selon Y : x2 = -X, x3 = Z (x2 reste dans le plan OXY)
    let r = local_axes([0.0; 3], [0.0, 3.0, 0.0], 0.0);
    assert_relative_eq!(r[1][0], -1.0);
    assert_relative_eq!(r[2][2], 1.0);
    // poutre selon Z : base directe quelconque mais orthonormée
    let r = local_axes([0.0; 3], [0.0, 0.0, 1.0], 0.0);
    assert_relative_eq!(r[0][2], 1.0);
    let d = |u: [f64; 3], v: [f64; 3]| u[0] * v[0] + u[1] * v[1] + u[2] * v[2];
    assert_relative_eq!(d(r[0], r[1]), 0.0, epsilon = 1e-12);
    assert_relative_eq!(d(r[1], r[2]), 0.0, epsilon = 1e-12);
    // ψ = 90° : x2 → Z
    let r = local_axes([0.0; 3], [2.0, 0.0, 0.0], 90.0);
    assert_relative_eq!(r[1][2], 1.0, epsilon = 1e-12);
    assert_relative_eq!(r[2][1], -1.0, epsilon = 1e-12);
}

// ---------------------------------------------------------------- console

#[test]
fn cantilever_tip_load_in_plane() {
    let p = 50.0;
    let mut m = cantilever();
    nodal(&mut m, 1, [0.0, -p, 0.0, 0.0, 0.0, 0.0]);
    let r = solve(&m, SelfWeight::Ignore).unwrap();
    assert_relative_eq!(r.displacements[1][1], -p * L.powi(3) / (3.0 * E * J2), max_relative = 1e-10);
    assert_relative_eq!(r.displacements[1][5], -p * L.powi(2) / (2.0 * E * J2), max_relative = 1e-10);
    // réactions à l'encastrement
    assert_relative_eq!(r.reactions[0][1], p, max_relative = 1e-10);
    assert_relative_eq!(r.reactions[0][5], p * L, max_relative = 1e-10);
    // efforts intérieurs : T2 = -P ; Mf3(0) = -P L (fibre supérieure tendue) ; Mf3(L) = 0
    let b = &r.beams[0];
    let f0 = b.internal(0.0);
    assert_relative_eq!(f0.t2, -p, max_relative = 1e-10);
    assert_relative_eq!(f0.mf3, -p * L, max_relative = 1e-10);
    assert_relative_eq!(b.internal(L).mf3, 0.0, epsilon = 1e-8);
    assert_relative_eq!(b.internal(L / 2.0).mf3, -p * L / 2.0, max_relative = 1e-10);
    // flèche le long de la poutre : v(s) = -P s²(3L - s) / 6EI
    let s = 0.3 * L;
    assert_relative_eq!(b.local_displacement(s)[1], -p * s * s * (3.0 * L - s) / (6.0 * E * J2), max_relative = 1e-9);
}

#[test]
fn cantilever_tip_load_out_of_plane_and_torsion_and_axial() {
    let (p, c, n) = (20.0, 3000.0, 1000.0);
    let mut m = cantilever();
    nodal(&mut m, 1, [n, 0.0, p, c, 0.0, 0.0]);
    let r = solve(&m, SelfWeight::Ignore).unwrap();
    let d = r.displacements[1];
    assert_relative_eq!(d[0], n * L / (E * A), max_relative = 1e-10);
    assert_relative_eq!(d[2], p * L.powi(3) / (3.0 * E * J3), max_relative = 1e-10);
    assert_relative_eq!(d[4], -p * L.powi(2) / (2.0 * E * J3), max_relative = 1e-10);
    assert_relative_eq!(d[3], c * L / (g() * IT), max_relative = 1e-10);
    let f = r.beams[0].internal(0.0);
    assert_relative_eq!(f.n, n, max_relative = 1e-10); // traction > 0
    assert_relative_eq!(f.t3, p, max_relative = 1e-10);
    assert_relative_eq!(f.mt, c, max_relative = 1e-10);
    // force +Z en bout : fibre x3 > 0 comprimée à l'encastrement → Mf2(0) < 0
    assert_relative_eq!(f.mf2, -p * L, max_relative = 1e-10);
}

// ---------------------------------------------------------------- poutre sur appuis simples

fn simply_supported(n_seg: usize) -> Model {
    let mut nodes: Vec<Node> = (0..=n_seg).map(|i| Node::new(L * i as f64 / n_seg as f64, 0.0, 0.0)).collect();
    nodes[0].restraint = [Some(0.0), Some(0.0), Some(0.0), Some(0.0), None, None];
    nodes[n_seg].restraint = [None, Some(0.0), Some(0.0), None, None, None];
    base(nodes, (0..n_seg).map(|i| (i, i + 1)).collect())
}

#[test]
fn simply_supported_uniform_load() {
    let q = 0.5;
    let mut m = simply_supported(1);
    m.loads.distributed.push(DistributedLoad { beam: 0, start: [0.0, -q, 0.0], end: [0.0, -q, 0.0] });
    let r = solve(&m, SelfWeight::Ignore).unwrap();
    let b = &r.beams[0];
    assert_relative_eq!(b.local_displacement(L / 2.0)[1], -5.0 * q * L.powi(4) / (384.0 * E * J2), max_relative = 1e-9);
    assert_relative_eq!(b.internal(L / 2.0).mf3, q * L * L / 8.0, max_relative = 1e-10);
    assert_relative_eq!(r.reactions[0][1], q * L / 2.0, max_relative = 1e-10);
    assert_relative_eq!(r.reactions[1][1], q * L / 2.0, max_relative = 1e-10);
    // moment extrême en travée
    let ex = b.span_extrema();
    let mz = ex.iter().find(|e| e.component == 5).expect("extremum Mf3");
    assert_relative_eq!(mz.s, L / 2.0, max_relative = 1e-9);
    assert_relative_eq!(mz.value, q * L * L / 8.0, max_relative = 1e-10);
}

#[test]
fn discretisation_does_not_change_results() {
    // JEFBAR : solution exacte, la discrétisation ne modifie pas la précision
    let p = 10.0;
    let mut m1 = simply_supported(1);
    let mut m4 = simply_supported(4);
    m1.loads.distributed.push(DistributedLoad { beam: 0, start: [0.0, -p, 0.0], end: [0.0, -p, 0.0] });
    for i in 0..4 {
        m4.loads.distributed.push(DistributedLoad { beam: i, start: [0.0, -p, 0.0], end: [0.0, -p, 0.0] });
    }
    let r1 = solve(&m1, SelfWeight::Ignore).unwrap();
    let r4 = solve(&m4, SelfWeight::Ignore).unwrap();
    assert_relative_eq!(r1.beams[0].local_displacement(L / 4.0)[1], r4.displacements[1][1], max_relative = 1e-9);
    assert_relative_eq!(r1.beams[0].internal(L / 2.0).mf3, r4.beams[1].internal(L / 4.0).mf3, max_relative = 1e-9);
}

#[test]
fn fixed_fixed_triangular_load_end_moments() {
    // q(s) = q0 s / L : moments d'encastrement q0 L²/30 (amont) et q0 L²/20 (aval)
    let q0 = 2.0;
    let mut m = base(
        vec![
            Node::new(0.0, 0.0, 0.0).with_support(SupportKind::Encastrement),
            Node::new(L, 0.0, 0.0).with_support(SupportKind::Encastrement),
        ],
        vec![(0, 1)],
    );
    m.loads.distributed.push(DistributedLoad { beam: 0, start: [0.0; 3], end: [0.0, -q0, 0.0] });
    let r = solve(&m, SelfWeight::Ignore).unwrap();
    let b = &r.beams[0];
    assert_relative_eq!(b.internal(0.0).mf3, -q0 * L * L / 30.0, max_relative = 1e-10);
    assert_relative_eq!(b.internal(L).mf3, -q0 * L * L / 20.0, max_relative = 1e-10);
    assert_relative_eq!(r.reactions[0][1], 3.0 * q0 * L / 20.0, max_relative = 1e-10);
    assert_relative_eq!(r.reactions[1][1], 7.0 * q0 * L / 20.0, max_relative = 1e-10);
    // flèche nulle aux extrémités et équilibre global
    assert_relative_eq!(b.local_displacement(L)[1], 0.0, epsilon = 1e-12);
}

#[test]
fn axial_distributed_load() {
    // console sous charge axiale uniforme p1 : N(s) = p1 (L - s), u(L) = p1 L² / 2EA
    let p1 = 0.3;
    let mut m = cantilever();
    m.loads.distributed.push(DistributedLoad { beam: 0, start: [p1, 0.0, 0.0], end: [p1, 0.0, 0.0] });
    let r = solve(&m, SelfWeight::Ignore).unwrap();
    assert_relative_eq!(r.displacements[1][0], p1 * L * L / (2.0 * E * A), max_relative = 1e-10);
    assert_relative_eq!(r.beams[0].internal(0.25 * L).n, p1 * 0.75 * L, max_relative = 1e-10);
}

// ---------------------------------------------------------------- déplacements imposés

#[test]
fn imposed_displacement_on_cantilever_tip() {
    let delta = -2.0;
    let mut m = cantilever();
    m.nodes[1].restraint[1] = Some(delta);
    let r = solve(&m, SelfWeight::Ignore).unwrap();
    assert_relative_eq!(r.displacements[1][1], delta);
    assert_relative_eq!(r.reactions[1][1], 3.0 * E * J2 * delta / L.powi(3), max_relative = 1e-10);
}

// ---------------------------------------------------------------- degrés de liberté internes

#[test]
fn internal_hinge_between_two_cantilevers() {
    // A —(1)— B —(2)— C, A et C encastrés, rotule dans la poutre 1 en B
    let p = 30.0;
    let mut m = base(
        vec![
            Node::new(0.0, 0.0, 0.0).with_support(SupportKind::Encastrement),
            Node::new(L, 0.0, 0.0),
            Node::new(2.0 * L, 0.0, 0.0).with_support(SupportKind::Encastrement),
        ],
        vec![(0, 1), (1, 2)],
    );
    m.beams[0].releases[1][5] = true; // θ3 libéré à l'extrémité aval de la poutre 1
    nodal(&mut m, 1, [0.0, -p, 0.0, 0.0, 0.0, 0.0]);
    let r = solve(&m, SelfWeight::Ignore).unwrap();
    assert_relative_eq!(r.displacements[1][1], -p * L.powi(3) / (6.0 * E * J2), max_relative = 1e-10);
    assert_relative_eq!(r.beams[0].internal(L).mf3, 0.0, epsilon = 1e-7);
    assert_relative_eq!(r.beams[0].internal(0.0).mf3, -p * L / 2.0, max_relative = 1e-10);
    // la rotation de l'extrémité libérée diffère de celle du nœud
    let theta_beam_end = r.beams[0].u_local[11];
    assert!((theta_beam_end - r.displacements[1][5]).abs() > 1e-6);
}

#[test]
fn hinge_making_node_unstable_is_reported() {
    // deux poutres articulées sur le même nœud, sans autre poutre : rotation du nœud indéterminée
    let mut m = base(
        vec![
            Node::new(0.0, 0.0, 0.0).with_support(SupportKind::Encastrement),
            Node::new(L, 0.0, 0.0),
            Node::new(2.0 * L, 0.0, 0.0).with_support(SupportKind::Encastrement),
        ],
        vec![(0, 1), (1, 2)],
    );
    m.beams[0].releases[1][5] = true;
    m.beams[1].releases[0][5] = true;
    match solve(&m, SelfWeight::Ignore) {
        Err(SolveError::Mechanism { node, dof }) => {
            assert_eq!(node, 1);
            assert_eq!(dof, 5);
        }
        other => panic!("mécanisme attendu, obtenu {other:?}"),
    }
}

#[test]
fn unsupported_structure_is_reported() {
    let mut m = cantilever();
    m.nodes[0].restraint = SupportKind::ArticulationOZ.pattern();
    nodal(&mut m, 1, [0.0, -1.0, 0.0, 0.0, 0.0, 0.0]);
    assert!(matches!(solve(&m, SelfWeight::Ignore), Err(SolveError::Mechanism { .. })));
}

// ---------------------------------------------------------------- poids propre

#[test]
fn self_weight_cases() {
    let mut m = cantilever();
    nodal(&mut m, 1, [0.0, -10.0, 0.0, 0.0, 0.0, 0.0]);
    let q = m.materials[0].gamma * A;
    let v_p = -10.0 * L.powi(3) / (3.0 * E * J2);
    let v_w = -q * L.powi(4) / (8.0 * E * J2);
    let r = solve(&m, SelfWeight::Ignore).unwrap();
    assert_relative_eq!(r.displacements[1][1], v_p, max_relative = 1e-10);
    let r = solve(&m, SelfWeight::Only).unwrap();
    assert_relative_eq!(r.displacements[1][1], v_w, max_relative = 1e-10);
    let r = solve(&m, SelfWeight::Include).unwrap();
    assert_relative_eq!(r.displacements[1][1], v_p + v_w, max_relative = 1e-10);
    assert_relative_eq!(r.reactions[0][1], 10.0 + q * L, max_relative = 1e-10);
}

// ---------------------------------------------------------------- équilibre global 3D

#[test]
fn global_equilibrium_3d_frame() {
    let h = 800.0;
    let mut m = base(
        vec![
            Node::new(0.0, 0.0, 0.0).with_support(SupportKind::Encastrement),
            Node::new(0.0, h, 0.0),
            Node::new(L, h, 0.0),
            Node::new(L, h, 600.0),
            Node::new(L, 0.0, 600.0).with_support(SupportKind::Rotule3D),
            Node::new(L, 0.0, 0.0).with_support(SupportKind::Encastrement),
        ],
        vec![(0, 1), (1, 2), (2, 3), (3, 4), (2, 5)],
    );
    m.beams[2].psi_deg = 30.0;
    nodal(&mut m, 2, [5.0, -7.0, 3.0, 100.0, -50.0, 20.0]);
    nodal(&mut m, 3, [0.0, -4.0, 0.0, 0.0, 0.0, 0.0]);
    m.loads.distributed.push(DistributedLoad { beam: 1, start: [0.1, -0.2, 0.05], end: [0.0, -0.4, 0.0] });
    let r = solve(&m, SelfWeight::Include).unwrap();
    let (f, mo) = r.resultant_check(&m);
    for k in 0..3 {
        assert!(f[k].abs() < 1e-8, "résultante non nulle : {f:?}");
        assert!(mo[k].abs() < 1e-5, "moment résultant non nul : {mo:?}");
    }
}

// ---------------------------------------------------------------- non-régression JEFBAR 09

fn data(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data").join(name)
}

#[test]
fn oracle_configuration_tp() {
    let m = legacy::import(&data("CONFIGURATION_TP.STR")).unwrap();
    let r = solve(&m, SelfWeight::Ignore).unwrap();
    // valeurs du rapport CONFIGURATION_TP.txt (4 chiffres significatifs)
    let close = |a: f64, b: f64| assert!((a - b).abs() <= 6e-4 * b.abs().max(1e-12) + 1e-12, "{a} ≠ {b}");
    close(r.displacements[1][0], 1.186);
    close(r.displacements[1][1], 2.812e-5);
    close(r.displacements[2][1], -1.055e-1);
    close(r.displacements[0][5], -3.251e-3);
    close(r.displacements[4][5], -3.603e-3);
    close(r.reactions[0][0], -3.889);
    close(r.reactions[0][1], -2.5);
    close(r.reactions[4][0], -6.111);
    close(r.reactions[4][1], 12.5);
    // efforts intérieurs : nouvelle convention = opposé de l'ancienne (JEFBAR : N>0 en compression)
    let b = &r.beams;
    close(b[0].internal(0.0).n, 2.5);
    close(b[0].internal(0.0).t2, -3.889);
    close(b[0].internal(450.0).mf3, 1750.0);
    close(b[2].internal(300.0).mf3, -2750.0);
    close(b[3].internal(0.0).n, -12.5);
}

#[test]
fn bureau_portique_symmetry() {
    // portique symétrique chargé en son milieu (le .RES livré est vide : non calculé)
    let m = legacy::import(&data("BUREAU_PORTIQUE_P1.STR")).unwrap();
    let r = solve(&m, SelfWeight::Ignore).unwrap();
    let (d2, d4) = (r.displacements[1], r.displacements[3]);
    assert_relative_eq!(d2[0], -d4[0], max_relative = 1e-9);
    assert_relative_eq!(d2[1], d4[1], max_relative = 1e-9);
    assert_relative_eq!(d2[5], -d4[5], max_relative = 1e-9);
    assert_relative_eq!(r.reactions[0][1], 0.5, max_relative = 1e-9);
    assert_relative_eq!(r.reactions[0][0], -r.reactions[4][0], max_relative = 1e-9);
}

#[test]
fn torsion_released_at_both_ends_is_reported() {
    let mut m = cantilever();
    m.beams[0].releases[0][3] = true;
    m.beams[0].releases[1][3] = true;
    assert_eq!(solve(&m, SelfWeight::Ignore).unwrap_err(), SolveError::ReleaseMechanism { beam: 0 });
}

#[test]
fn large_model_solves_quickly() {
    // grille 3D de 12 × 12 nœuds × 2 niveaux (288 nœuds, ~1700 ddl)
    let n = 12;
    let mut nodes = Vec::new();
    for lev in 0..2 {
        for i in 0..n {
            for j in 0..n {
                let mut nd = Node::new(i as f64 * 500.0, lev as f64 * 400.0, j as f64 * 500.0);
                if lev == 0 {
                    nd.restraint = SupportKind::Encastrement.pattern();
                }
                nodes.push(nd);
            }
        }
    }
    let id = |lev: usize, i: usize, j: usize| lev * n * n + i * n + j;
    let mut beams = Vec::new();
    for i in 0..n {
        for j in 0..n {
            beams.push((id(0, i, j), id(1, i, j)));
            if i + 1 < n {
                beams.push((id(1, i, j), id(1, i + 1, j)));
            }
            if j + 1 < n {
                beams.push((id(1, i, j), id(1, i, j + 1)));
            }
        }
    }
    let mut m = base(nodes, beams);
    nodal(&mut m, id(1, n - 1, n - 1), [1.0, -5.0, 2.0, 0.0, 0.0, 0.0]);
    let t = std::time::Instant::now();
    let r = solve(&m, SelfWeight::Include).unwrap();
    let dt = t.elapsed().as_secs_f64();
    let (f, _) = r.resultant_check(&m);
    assert!(f.iter().all(|v| v.abs() < 1e-6));
    assert!(dt < 20.0, "calcul trop long : {dt} s");
    eprintln!("grille {} nœuds / {} poutres : {:.2} s", m.nodes.len(), m.beams.len(), dt);
}
