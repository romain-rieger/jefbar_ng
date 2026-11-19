//! Import des fichiers binaires JEFBAR 09 (.STR / .FOR / .RES).

use approx::assert_relative_eq;
use jefbar_core::io::legacy;
use jefbar_core::model::SupportKind;
use std::path::PathBuf;

fn data(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data").join(name)
}

#[test]
fn import_configuration_tp_structure() {
    let m = legacy::import(&data("CONFIGURATION_TP.STR")).expect("import");
    assert_eq!(m.name, "CONFIGURATION_TP");
    assert_eq!(m.units.force, "N");
    assert_eq!(m.units.length, "mm");
    assert_eq!(m.nodes.len(), 5);
    assert_eq!(m.beams.len(), 4);
    assert_eq!(m.materials.len(), 1);
    assert_eq!(m.materials[0].name, "ACIER");
    assert_relative_eq!(m.materials[0].e, 2.0e5);
    assert_relative_eq!(m.materials[0].nu, 0.3);
    assert_relative_eq!(m.materials[0].gamma, 7.8e-5, max_relative = 1e-12);
    assert_eq!(m.sections.len(), 1);
    let s = &m.sections[0];
    assert_eq!(s.name, "REST");
    assert_relative_eq!(s.area, 200.0);
    // Iz de JEFBAR (flexion dans le plan, associée à Mz) -> J2 ; Iy -> J3
    assert_relative_eq!(s.j2, 1066.75, max_relative = 1e-3);
    assert_relative_eq!(s.j3, 10416.67, max_relative = 1e-3);
    assert_eq!(s.material, 0);
    // géométrie
    assert_relative_eq!(m.nodes[1].y, 450.0);
    assert_relative_eq!(m.nodes[2].x, 300.0);
    assert_relative_eq!(m.nodes[3].x, 600.0);
    assert_eq!((m.beams[3].a, m.beams[3].b), (3, 4));
    // liaisons : articulations // OZ aux nœuds 1 et 5
    assert_eq!(SupportKind::classify(&m.nodes[0].restraint), SupportKind::ArticulationOZ);
    assert_eq!(SupportKind::classify(&m.nodes[4].restraint), SupportKind::ArticulationOZ);
    assert_eq!(SupportKind::classify(&m.nodes[2].restraint), SupportKind::Aucune);
    // chargement
    assert_eq!(m.loads.nodal.len(), 2);
    let f3 = m.loads.nodal.iter().find(|l| l.node == 2).unwrap();
    assert_eq!(f3.values, [0.0, -10.0, 0.0, 0.0, 0.0, 0.0]);
    let f4 = m.loads.nodal.iter().find(|l| l.node == 3).unwrap();
    assert_eq!(f4.values, [10.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
    assert!(m.loads.distributed.is_empty());
    assert!(m.beams.iter().all(|b| !b.has_releases()));
    // poids : 23.40 N dans le rapport JEFBAR
    assert_relative_eq!(m.weight(), 23.40, max_relative = 1e-3);
}

#[test]
fn import_bureau_portique() {
    let m = legacy::import(&data("BUREAU_PORTIQUE_P1.STR")).expect("import");
    assert_eq!(m.nodes.len(), 5);
    assert_eq!(m.sections[0].name, "SECTION");
    let f = m.loads.nodal.iter().find(|l| l.node == 2).unwrap();
    assert_eq!(f.values[1], -1.0);
}

#[test]
fn read_legacy_results() {
    let r = legacy::read_results(&data("CONFIGURATION_TP.RES"), 5, 4).expect("res");
    // déplacement UX du nœud 2 : 1.186
    assert_relative_eq!(r.displacements[1][0], 1.186, max_relative = 1e-3);
    // réaction RX au nœud 1 : -3.889
    assert_relative_eq!(r.reactions[0][0], -3.889, max_relative = 1e-3);
    // actions des nœuds sur la poutre 1 (repère local) : amont (N=-2.5, Ty=3.889), aval Mz = +1750
    assert_relative_eq!(r.end_forces[0][0][0], -2.5, max_relative = 1e-6);
    assert_relative_eq!(r.end_forces[0][0][1], 3.889, max_relative = 1e-3);
    assert_relative_eq!(r.end_forces[0][1][5], 1750.0, max_relative = 1e-3);
}

#[test]
fn missing_file_is_an_error() {
    assert!(legacy::import(&data("INEXISTANT.STR")).is_err());
}
