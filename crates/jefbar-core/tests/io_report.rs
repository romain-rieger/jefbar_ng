//! Format de projet (JSON), rapport texte et export CSV.

use jefbar_core::analysis::{solve, SolveError};
use jefbar_core::io::{legacy, project::Project, report};
use jefbar_core::model::*;
use std::path::PathBuf;

fn tp() -> Model {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data/CONFIGURATION_TP.STR");
    legacy::import(&p).unwrap()
}

#[test]
fn number_formatting_like_jefbar() {
    assert_eq!(report::fmt(1756.32, 1e-9), "1.756E+03");
    assert_eq!(report::fmt(-3.2511e-3, 1e-9), "-3.251E-03");
    assert_eq!(report::fmt(0.0, 1e-9), "0.000E+00");
    assert_eq!(report::fmt(1e-12, 1e-9), "0.0000000");
    assert_eq!(report::fmt(-1e-12, 1e-9), "0.0000000");
    assert_eq!(report::fmt(1.0e-12, 1e-15), "1.000E-12");
}

#[test]
fn project_json_roundtrip() {
    let mut m = tp();
    m.beams[1].releases[1][5] = true;
    m.loads.distributed.push(DistributedLoad { beam: 2, start: [0.0, -1.0, 0.0], end: [0.0, -2.0, 0.0] });
    let mut p = Project::new(m);
    p.self_weight = SelfWeight::Include;
    p.threshold = 1e-8;
    let s = p.to_json().unwrap();
    assert!(s.contains("\"format\": \"jefbar-ng\""));
    let q = Project::from_json(&s).unwrap();
    assert_eq!(p, q);
}

#[test]
fn project_json_rejects_garbage() {
    assert!(Project::from_json("{\"bonjour\": 1}").is_err());
    assert!(Project::from_json("pas du json").is_err());
}

#[test]
fn project_file_save_and_load() {
    let dir = std::env::temp_dir().join(format!("jefbar_test_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("essai.jfb");
    let p = Project::new(tp());
    p.save(&path).unwrap();
    let q = Project::load(&path).unwrap();
    assert_eq!(p, q);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn text_report_contains_data_and_results() {
    let m = tp();
    let r = solve(&m, SelfWeight::Ignore).unwrap();
    let t = report::text(&m, Some(&r), &Default::default(), 1e-9);
    for h in [
        "NOM DE LA STRUCTURE  : CONFIGURATION_TP",
        "PROPRIETES DES MATERIAUX",
        "CARACTERISTIQUES DES SECTIONS DROITES",
        "COORDONNEES DES NOEUDS",
        "ARTICULATION // OZ",
        "DEPLACEMENTS DES NOEUDS",
        "REACTIONS DE LIAISON",
        "EFFORTS INTERIEURS",
        "N > 0 en traction",
        "Poids propre ignoré",
    ] {
        assert!(t.contains(h), "rubrique absente : {h}\n{t}");
    }
    assert!(t.contains("1.186E+00"), "UX du nœud 2");
    assert!(t.contains("-3.889E+00"), "RX du nœud 1");
    assert!(t.contains("1.750E+03"), "Mf3 poutre 1 au nœud 2");
}

#[test]
fn csv_internal_forces() {
    let m = tp();
    let r = solve(&m, SelfWeight::Ignore).unwrap();
    let c = report::csv_internal_forces(&m, &r, 10, false);
    let lines: Vec<&str> = c.lines().collect();
    assert_eq!(lines[0], "poutre;s;x;y;z;N;T2;T3;Mt;Mf2;Mf3;u_x;u_y;u_z");
    assert_eq!(lines.len(), 1 + 4 * 11);
    let fr = report::csv_internal_forces(&m, &r, 2, true);
    assert!(fr.lines().nth(1).unwrap().contains(','), "virgule décimale");
}

#[test]
fn error_messages_are_user_numbered() {
    let mut m = tp();
    m.nodes[0].restraint = [None; 6];
    m.nodes[4].restraint = [None; 6];
    match solve(&m, SelfWeight::Ignore) {
        Err(e @ SolveError::Invalid(_)) => assert!(e.to_string().contains("aucune liaison")),
        other => panic!("{other:?}"),
    }
}

#[test]
fn report_summarises_instability_vibrations_and_coupling() {
    use jefbar_core::{buckling, dynamics};
    // lame du banc de déversement, moment uniforme
    let f = Some(0.0);
    let mut a = Node::new(0.0, 0.0, 0.0);
    a.restraint = [f, f, f, f, f, None];
    let mut b = Node::new(800.0, 0.0, 0.0);
    b.restraint = [None, f, f, f, f, None];
    let m = Model {
        name: "lame".into(),
        units: Units::default(),
        materials: vec![Material { name: "acier".into(), e: 2.1e5, nu: 0.28, gamma: 7.7e-5 }],
        sections: vec![Section { name: "3x30".into(), area: 90.0, j2: 6750.0, j3: 67.5, it: 270.0, material: 0 }],
        nodes: vec![a, b],
        beams: vec![Beam::new(0, 1, 0)],
        loads: Loads {
            nodal: vec![
                NodalLoad { node: 0, values: [0.0, 0.0, 0.0, 0.0, 0.0, 310.0] },
                NodalLoad { node: 1, values: [0.0, 0.0, 0.0, 0.0, 0.0, -310.0] },
            ],
            distributed: vec![],
        },
    };
    let r = solve(&m, SelfWeight::Ignore).unwrap();
    let bk = buckling::solve(&m, SelfWeight::Ignore, &Default::default()).unwrap();
    let vb = dynamics::solve(&m, SelfWeight::Ignore, &Default::default(), 0.0).unwrap();
    let cp = dynamics::coupling(&m, SelfWeight::Ignore, &Default::default(), 0.5).unwrap();
    let ex = report::Extras { instability: Some(&bk), vibrations: Some(&vb), coupling: Some(&cp) };
    let t = report::text(&m, Some(&r), &ex, 1e-9);
    for h in [
        "INSTABILITE ELASTIQUE",
        "flexion-torsion",
        "VIBRATIONS LIBRES",
        "Hz",
        "VIBRATIONS SOUS CHARGE",
        "P/Pcr",
        "1 - P/Pcr",
    ] {
        assert!(t.contains(h), "rubrique absente : {h}\n{t}");
    }
    // λ1 = 448,9 N (formule de l'énoncé) à la discrétisation près (32 sous-éléments : +0,16 %)
    assert!((bk.modes[0].value - 448.9).abs() < 0.003 * 448.9);
    assert!(t.contains(&report::fmt(bk.modes[0].value, 0.0)), "λ1 absent du rapport");
    // déversement : (f1/f0)² ≈ 1 − (M/Mcr)² (couplage flexion latérale – torsion)
    for p in &cp.curve {
        let r2 = (p.frequency / cp.curve[0].frequency).powi(2);
        assert!((r2 - (1.0 - p.fraction * p.fraction)).abs() < 0.02, "{p:?} : {r2}");
    }
}
