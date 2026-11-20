//! Structures d'exemple intégrées à l'exécutable.

use jefbar_core::io::legacy;
use jefbar_core::model::*;

/// Exemples : (groupe, titre, description). L'indice dans cette liste est celui de [`build`].
pub const LIST: [(&str, &str, &str); 9] = [
    ("TP – hyperstaticité", "Portique du TP (CONFIGURATION_TP)", "Portique articulé du TP GMtc2, F1 = F2 = 10 N, section 8 × 25 mm"),
    ("TP – instabilités", "Flambement encastrée–encastrée", "Poutre polycarbonate 9,70 × 19,65 mm, L = 480 mm, chargée par 1 N : λ1 = F_c = 4π²EJ/L² ≈ 589 N"),
    ("TP – instabilités", "Flambement encastrée–articulée", "Poutre polycarbonate 9,70 × 19,65 mm, L = 496 mm, chargée par 1 N : λ1 = F_c = 20,19 EJ/L² ≈ 282 N"),
    ("TP – instabilités", "Flambement articulée–articulée", "Poutre polycarbonate 9,70 × 19,65 mm, L = 512 mm, chargée par 1 N : λ1 = F_c = π²EJ/L² ≈ 129 N"),
    ("TP – instabilités", "Déversement encastrée–encastrée", "Lame acier 3 × 30 mm, L = 800 mm, moment uniforme par bras de levier de 310 mm, chargée par 1 N : λ1 = F_c ≈ 449 N"),
    ("Autres exemples", "Console sous charge en bout", "Poutre encastrée-libre, rectangle 20 × 40 mm"),
    ("Autres exemples", "Poteau d'Euler bi-articulé", "Barre acier comprimée par 1 N : λ1 = π²EJ/L²"),
    ("Autres exemples", "Poutre continue sur 3 appuis", "Deux travées sous charge répartie"),
    ("Autres exemples", "Portique spatial (table)", "Structure 3D à 4 poteaux encastrés"),
];

/// Indices des exemples utilisés ailleurs.
pub const TP_PORTIQUE: usize = 0;
#[cfg(test)]
pub const EULER: usize = 6;

fn steel() -> Material {
    Material { name: "ACIER".into(), e: 2.0e5, nu: 0.3, gamma: 7.8e-5 }
}

/// Polycarbonate des bancs de flambement (fiche de salle) ; ν et ρ : valeurs usuelles.
fn polycarbonate() -> Material {
    Material { name: "POLYCARBONATE".into(), e: 2300.0, nu: 0.37, gamma: 1.18e-5 }
}

const F0: Option<f64> = Some(0.0);
const LIBRE: Option<f64> = None;

/// Poteau vertical du banc de flambement (section 9,70 mm selon x2 = −X : flambement dans le plan OXY),
/// chargé en tête par 1 N vers le bas : le coefficient critique λ est la force critique en N.
fn tp_column(name: &str, l: f64, base: [Option<f64>; 6], top: [Option<f64>; 6]) -> Model {
    let mut n0 = Node::new(0.0, 0.0, 0.0);
    n0.restraint = base;
    let mut n1 = Node::new(0.0, l, 0.0);
    n1.restraint = top;
    Model {
        name: name.into(),
        units: Units::default(),
        materials: vec![polycarbonate()],
        sections: vec![rect("RECT_9.70x19.65", 9.70, 19.65)],
        nodes: vec![n0, n1],
        beams: vec![Beam::new(0, 1, 0)],
        loads: Loads { nodal: vec![NodalLoad { node: 1, values: [0.0, -1.0, 0.0, 0.0, 0.0, 0.0] }], distributed: vec![] },
    }
}

/// Banc de déversement : lame acier 3 × 30 mm (30 mm verticale, selon x2 = Y), L = 800 mm,
/// extrémités bloquées en flexion latérale (WY) et en torsion (WX), libres en rotation WZ.
/// La force F agit sur des bras de levier de 310 mm : couples ±310 N·mm pour F = 1 N.
/// Inertie de torsion des profils minces I = h e³/3, comme dans l'énoncé du TP.
fn tp_lateral_torsional() -> Model {
    let (h, e, l, arm) = (30.0f64, 3.0f64, 800.0, 310.0);
    let mut n0 = Node::new(0.0, 0.0, 0.0);
    n0.restraint = [F0, F0, F0, F0, F0, LIBRE];
    let mut n1 = Node::new(l, 0.0, 0.0);
    n1.restraint = [LIBRE, F0, F0, F0, F0, LIBRE];
    Model {
        name: "TP_deversement_EE".into(),
        units: Units::default(),
        materials: vec![Material { name: "ACIER".into(), e: 2.1e5, nu: 0.28, gamma: 7.7e-5 }],
        sections: vec![Section { name: "LAME_3x30".into(), area: h * e, j2: e * h.powi(3) / 12.0, j3: h * e.powi(3) / 12.0, it: h * e.powi(3) / 3.0, material: 0 }],
        nodes: vec![n0, n1],
        beams: vec![Beam::new(0, 1, 0)],
        loads: Loads {
            nodal: vec![
                NodalLoad { node: 0, values: [0.0, 0.0, 0.0, 0.0, 0.0, arm] },
                NodalLoad { node: 1, values: [0.0, 0.0, 0.0, 0.0, 0.0, -arm] },
            ],
            distributed: vec![],
        },
    }
}

fn rect(name: &str, h: f64, b: f64) -> Section {
    // h selon x2, b selon x3 ; inertie de torsion du rectangle (approximation de Saint-Venant)
    let (a, c) = if h >= b { (h, b) } else { (b, h) };
    let it = a * c.powi(3) * (1.0 / 3.0 - 0.21 * c / a * (1.0 - c.powi(4) / (12.0 * a.powi(4))));
    Section {
        name: name.into(),
        area: h * b,
        j2: b * h.powi(3) / 12.0,
        j3: h * b.powi(3) / 12.0,
        it,
        material: 0,
    }
}

pub fn build(i: usize) -> Model {
    match i {
        0 => {
            legacy::import_bytes(
                "CONFIGURATION_TP",
                include_bytes!("../../jefbar-core/tests/data/CONFIGURATION_TP.STR"),
                Some(include_bytes!("../../jefbar-core/tests/data/CONFIGURATION_TP.FOR")),
            )
            .expect("exemple intégré")
        }
        1 => tp_column("TP_flambement_EE", 480.0, [F0; 6], [F0, LIBRE, F0, F0, F0, F0]),
        2 => tp_column("TP_flambement_EA", 496.0, [F0; 6], [F0, LIBRE, F0, F0, F0, LIBRE]),
        3 => tp_column("TP_flambement_AA", 512.0, [F0, F0, F0, F0, F0, LIBRE], [F0, LIBRE, F0, F0, F0, LIBRE]),
        4 => tp_lateral_torsional(),
        5 => Model {
            name: "console".into(),
            units: Units::default(),
            materials: vec![steel()],
            sections: vec![rect("RECT_20x40", 40.0, 20.0)],
            nodes: vec![Node::new(0.0, 0.0, 0.0).with_support(SupportKind::Encastrement), Node::new(1000.0, 0.0, 0.0)],
            beams: vec![Beam::new(0, 1, 0)],
            loads: Loads { nodal: vec![NodalLoad { node: 1, values: [0.0, -100.0, 0.0, 0.0, 0.0, 0.0] }], distributed: vec![] },
        },
        6 => {
            let mut base = Node::new(0.0, 0.0, 0.0);
            base.restraint = [Some(0.0), Some(0.0), Some(0.0), None, Some(0.0), None];
            let mut top = Node::new(0.0, 1000.0, 0.0);
            top.restraint = [Some(0.0), None, Some(0.0), None, None, None];
            Model {
                name: "poteau_euler".into(),
                units: Units::default(),
                materials: vec![steel()],
                sections: vec![rect("RECT_10x30", 10.0, 30.0)],
                nodes: vec![base, top],
                beams: vec![Beam::new(0, 1, 0)],
                loads: Loads { nodal: vec![NodalLoad { node: 1, values: [0.0, -1.0, 0.0, 0.0, 0.0, 0.0] }], distributed: vec![] },
            }
        }
        7 => {
            let mut nodes = vec![Node::new(0.0, 0.0, 0.0), Node::new(4.0, 0.0, 0.0), Node::new(10.0, 0.0, 0.0)];
            nodes[0].restraint = [Some(0.0), Some(0.0), Some(0.0), Some(0.0), Some(0.0), None];
            nodes[1].restraint = [None, Some(0.0), Some(0.0), None, None, None];
            nodes[2].restraint = [None, Some(0.0), Some(0.0), None, None, None];
            Model {
                name: "poutre_continue".into(),
                units: Units { force: "kN".into(), length: "m".into() },
                materials: vec![Material { name: "ACIER".into(), e: 2.1e8, nu: 0.3, gamma: 78.5 }],
                sections: vec![Section {
                    name: "IPE300".into(),
                    area: 53.8e-4,
                    j2: 8356e-8,
                    j3: 604e-8,
                    it: 20.1e-8,
                    material: 0,
                }],
                nodes,
                beams: vec![Beam::new(0, 1, 0), Beam::new(1, 2, 0)],
                loads: Loads {
                    nodal: vec![],
                    distributed: vec![
                        DistributedLoad { beam: 0, start: [0.0, -15.0, 0.0], end: [0.0, -15.0, 0.0] },
                        DistributedLoad { beam: 1, start: [0.0, -15.0, 0.0], end: [0.0, -15.0, 0.0] },
                    ],
                },
            }
        }
        _ => {
            let (a, b, h) = (2000.0, 1200.0, 1500.0);
            let feet = [[0.0, 0.0], [a, 0.0], [a, b], [0.0, b]];
            let mut nodes = Vec::new();
            for f in feet {
                nodes.push(Node::new(f[0], 0.0, f[1]).with_support(SupportKind::Encastrement));
            }
            for f in feet {
                nodes.push(Node::new(f[0], h, f[1]));
            }
            let mut beams = Vec::new();
            for k in 0..4 {
                beams.push(Beam::new(k, k + 4, 0));
            }
            for k in 0..4 {
                beams.push(Beam::new(4 + k, 4 + (k + 1) % 4, 1));
            }
            Model {
                name: "table_spatiale".into(),
                units: Units::default(),
                materials: vec![steel()],
                sections: vec![rect("POTEAU_40x40", 40.0, 40.0), rect("TRAVERSE_60x30", 60.0, 30.0)],
                nodes,
                beams,
                loads: Loads {
                    nodal: vec![NodalLoad { node: 6, values: [500.0, -2000.0, 300.0, 0.0, 0.0, 0.0] }],
                    distributed: vec![DistributedLoad { beam: 4, start: [0.0, -1.0, 0.0], end: [0.0, -1.0, 0.0] }],
                },
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jefbar_core::analysis::solve;
    use jefbar_core::buckling;

    #[test]
    fn all_examples_solve() {
        for i in 0..LIST.len() {
            let m = build(i);
            assert!(m.validate().is_empty(), "exemple {i} : {:?}", m.validate());
            solve(&m, SelfWeight::Include).unwrap_or_else(|e| panic!("exemple {i} : {e}"));
        }
    }

    use jefbar_core::buckling::ModeKind;
    use std::f64::consts::PI;

    fn first(i: usize) -> buckling::Mode {
        let b = buckling::solve(&build(i), SelfWeight::Ignore, &Default::default()).unwrap();
        b.modes[0].clone()
    }

    fn close(a: f64, b: f64, tol: f64) {
        assert!((a - b).abs() < tol * b.abs(), "{a} ≠ {b}");
    }

    #[test]
    fn euler_example_gives_pi2_ei_over_l2() {
        let m = build(EULER);
        let s = &m.sections[0];
        let expected = PI.powi(2) * 2.0e5 * s.j2.min(s.j3) / 1000f64.powi(2);
        close(first(EULER).value, expected, 1e-4);
        assert!((expected - 4934.8).abs() < 0.1);
    }

    /// Les 4 essais du TP « instabilités » : forces critiques théoriques de l'énoncé.
    #[test]
    fn tp_instability_examples_match_theory() {
        let ej = 2300.0 * 19.65 * 9.70f64.powi(3) / 12.0;
        close(first(1).value, 4.0 * PI * PI * ej / 480f64.powi(2), 1e-4);
        close(first(2).value, 2.04576 * PI * PI * ej / 496f64.powi(2), 1e-4);
        close(first(3).value, PI * PI * ej / 512f64.powi(2), 1e-4);
        for i in 1..=3 {
            assert_eq!(first(i).kind(), ModeKind::Flexion, "exemple {i}");
        }
        // M_c = (2π/l) √(E Jz G Jt), F_c = M_c / 310 mm
        let (e, nu) = (2.1e5f64, 0.28f64);
        let mc = 2.0 * PI / 800.0 * (e * 30.0 * 27.0 / 12.0 * e / (2.0 * (1.0 + nu)) * 30.0 * 27.0 / 3.0).sqrt();
        let d = first(4);
        close(d.value, mc / 310.0, 2e-3);
        close(d.value, 448.9, 2e-3); // discrétisation : +0,16 % avec 32 sous-éléments
        assert_eq!(d.kind(), ModeKind::FlexionTorsion);
    }
}
