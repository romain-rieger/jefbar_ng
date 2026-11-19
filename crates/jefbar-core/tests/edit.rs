//! Opérations d'édition du modèle (suppression avec renumérotation, discrétisation d'une poutre).

use approx::assert_relative_eq;
use jefbar_core::analysis::solve;
use jefbar_core::edit;
use jefbar_core::io::legacy;
use jefbar_core::model::*;
use std::path::PathBuf;

fn tp() -> Model {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data/CONFIGURATION_TP.STR");
    legacy::import(&p).unwrap()
}

#[test]
fn delete_node_removes_connected_beams_and_loads_and_renumbers() {
    let mut m = tp();
    m.loads.distributed.push(DistributedLoad { beam: 3, start: [0.0, 1.0, 0.0], end: [0.0, 1.0, 0.0] });
    let removed = edit::delete_node(&mut m, 2); // nœud 3 (charge FY, poutres 2 et 3)
    assert_eq!(removed, 2);
    assert_eq!(m.nodes.len(), 4);
    assert_eq!(m.beams.len(), 2);
    assert_eq!((m.beams[1].a, m.beams[1].b), (2, 3)); // ancienne poutre 4 : 4→5 devient 3→4
    assert!(m.loads.nodal.iter().all(|l| l.node != 2 || l.values[0] == 10.0));
    assert_eq!(m.loads.nodal.len(), 1);
    assert_eq!(m.loads.nodal[0].node, 2); // ancien nœud 4
    assert_eq!(m.loads.distributed[0].beam, 1);
}

#[test]
fn delete_beam_renumbers_distributed_loads() {
    let mut m = tp();
    m.loads.distributed.push(DistributedLoad { beam: 0, start: [0.0; 3], end: [0.0, 1.0, 0.0] });
    m.loads.distributed.push(DistributedLoad { beam: 2, start: [0.0; 3], end: [0.0, 1.0, 0.0] });
    edit::delete_beam(&mut m, 0);
    assert_eq!(m.beams.len(), 3);
    assert_eq!(m.loads.distributed.len(), 1);
    assert_eq!(m.loads.distributed[0].beam, 1);
}

#[test]
fn cannot_delete_used_material_or_section() {
    let mut m = tp();
    assert!(edit::delete_material(&mut m, 0).is_err());
    assert!(edit::delete_section(&mut m, 0).is_err());
    m.sections.push(Section { name: "x".into(), area: 1.0, j2: 1.0, j3: 1.0, it: 1.0, material: 0, fibres: None });
    assert!(edit::delete_section(&mut m, 1).is_ok());
    assert_eq!(m.sections.len(), 1);
}

#[test]
fn split_beam_keeps_exact_solution() {
    let mut m = tp();
    m.loads.distributed.push(DistributedLoad { beam: 1, start: [0.0, -0.1, 0.0], end: [0.0, -0.3, 0.0] });
    m.beams[1].releases[0][5] = true;
    let r0 = solve(&m, SelfWeight::Include).unwrap();
    let n = edit::split_beam(&mut m, 1, 0.25);
    assert_eq!(n, 5);
    assert_eq!(m.beams.len(), 5);
    assert_relative_eq!(m.nodes[n].x, 75.0);
    assert!(m.beams[1].releases[0][5]);
    assert!(!m.beams[4].releases[0][5]);
    let r1 = solve(&m, SelfWeight::Include).unwrap();
    for i in 0..5 {
        for k in 0..6 {
            assert_relative_eq!(r0.displacements[i][k], r1.displacements[i][k], epsilon = 1e-12, max_relative = 1e-9);
        }
    }
    // la charge répartie est elle aussi découpée
    let d: Vec<_> = m.loads.distributed.iter().filter(|d| d.beam == 1 || d.beam == 4).collect();
    assert_eq!(d.len(), 2);
    assert_relative_eq!(r0.beams[1].internal(75.0).mf3, r1.beams[1].internal(75.0).mf3, max_relative = 1e-9);
}

#[test]
fn import_from_embedded_bytes() {
    let s = include_bytes!("data/CONFIGURATION_TP.STR");
    let f = include_bytes!("data/CONFIGURATION_TP.FOR");
    let m = legacy::import_bytes("CONFIGURATION_TP", s, Some(f)).unwrap();
    assert_eq!(m, tp());
}
