//! Structures d'exemple intégrées à l'exécutable.

use jefbar_core::io::legacy;
use jefbar_core::model::*;

pub const LIST: [(&str, &str); 5] = [
    ("Portique du TP (CONFIGURATION_TP)", "Portique articulé du TP GMtc2, F1 = F2 = 10 N, section 8 × 25 mm"),
    ("Console sous charge en bout", "Poutre encastrée-libre, rectangle 20 × 40 mm"),
    ("Poteau d'Euler bi-articulé", "Barre comprimée pour le calcul de flambement"),
    ("Poutre continue sur 3 appuis", "Deux travées sous charge répartie"),
    ("Portique spatial (table)", "Structure 3D à 4 poteaux encastrés"),
];

fn steel() -> Material {
    Material { name: "ACIER".into(), e: 2.0e5, nu: 0.3, gamma: 7.8e-5 }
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
        fibres: Some(Fibres::rectangle(h, b)),
    }
}

pub fn build(i: usize) -> Model {
    match i {
        0 => {
            let mut m = legacy::import_bytes(
                "CONFIGURATION_TP",
                include_bytes!("../../jefbar-core/tests/data/CONFIGURATION_TP.STR"),
                Some(include_bytes!("../../jefbar-core/tests/data/CONFIGURATION_TP.FOR")),
            )
            .expect("exemple intégré");
            m.sections[0].fibres = Some(Fibres::rectangle(8.0, 25.0));
            m
        }
        1 => Model {
            name: "console".into(),
            units: Units::default(),
            materials: vec![steel()],
            sections: vec![rect("RECT_20x40", 40.0, 20.0)],
            nodes: vec![Node::new(0.0, 0.0, 0.0).with_support(SupportKind::Encastrement), Node::new(1000.0, 0.0, 0.0)],
            beams: vec![Beam::new(0, 1, 0)],
            loads: Loads { nodal: vec![NodalLoad { node: 1, values: [0.0, -100.0, 0.0, 0.0, 0.0, 0.0] }], distributed: vec![] },
        },
        2 => {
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
        3 => {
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
                    fibres: Some(Fibres { x2_min: -0.15, x2_max: 0.15, x3_min: -0.075, x3_max: 0.075 }),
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

    #[test]
    fn euler_example_gives_pi2_ei_over_l2() {
        let m = build(2);
        let b = buckling::solve(&m, SelfWeight::Ignore, &Default::default()).unwrap();
        let s = &m.sections[0];
        let expected = std::f64::consts::PI.powi(2) * 2.0e5 * s.j2.min(s.j3) / 1000f64.powi(2);
        assert!((b.modes[0].factor - expected).abs() < 1e-4 * expected, "{} ≠ {expected}", b.modes[0].factor);
        assert!((expected - 4934.8).abs() < 0.1);
    }
}
