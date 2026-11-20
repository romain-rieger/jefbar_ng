//! Tests de non-régression des défauts corrigés après la version 1.0.0.
//! Chaque test a été écrit avant sa correction (phase « rouge » du TDD).

use approx::assert_relative_eq;
use jefbar_core::analysis::{solve, SolveError};
use jefbar_core::buckling::{self, BucklingOptions};
use jefbar_core::io::{legacy, report};
use jefbar_core::model::*;
use std::f64::consts::PI;
use std::path::PathBuf;

const E: f64 = 210_000.0;
const L: f64 = 1000.0;

fn model(nodes: Vec<Node>, beams: Vec<Beam>) -> Model {
    Model {
        name: "test".into(),
        units: Units::default(),
        materials: vec![Material { name: "acier".into(), e: E, nu: 0.3, gamma: 0.0 }],
        sections: vec![Section { name: "s".into(), area: 100.0, j2: 800.0, j3: 500.0, it: 300.0, material: 0 }],
        nodes,
        beams,
        loads: Loads::default(),
    }
}

fn data(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data").join(name)
}

/// Charge quasi uniforme (qb = qa·(1 + 1e-14)) : la formule « naïve » des racines du trinôme
/// T2(s) = 0 perd toute précision (annulation catastrophique) et l'extremum de Mf3 était
/// placé n'importe où, voire hors de la travée.
#[test]
fn span_extremum_of_nearly_uniform_load() {
    let q = 0.5;
    let mut a = Node::new(0.0, 0.0, 0.0);
    a.restraint = [Some(0.0), Some(0.0), Some(0.0), Some(0.0), None, None];
    let mut b = Node::new(L, 0.0, 0.0);
    b.restraint = [None, Some(0.0), Some(0.0), None, None, None];
    let mut m = model(vec![a, b], vec![Beam::new(0, 1, 0)]);
    m.loads.distributed.push(DistributedLoad { beam: 0, start: [0.0, -q, 0.0], end: [0.0, -q * (1.0 + 1e-14), 0.0] });
    let r = solve(&m, SelfWeight::Ignore).unwrap();
    let ex = r.beams[0].span_extrema();
    let mz: Vec<_> = ex.iter().filter(|e| e.component == 5).collect();
    assert_eq!(mz.len(), 1, "un seul extremum de Mf3 en travée : {ex:?}");
    assert_relative_eq!(mz[0].s, L / 2.0, max_relative = 1e-6);
    assert_relative_eq!(mz[0].value, q * L * L / 8.0, max_relative = 1e-6);
}

/// Mode de flambement d'une poutre dont les rotations sont libérées par des ddl internes,
/// entre deux nœuds encastrés : la déformée affichée doit être la demi-sinusoïde
/// (avant correction, l'interpolation utilisait la rotation nulle des nœuds et la déformée
/// partait avec une tangente horizontale aux appuis).
#[test]
fn buckling_mode_shape_uses_released_end_rotations() {
    let f = Some(0.0);
    let mut a = Node::new(0.0, 0.0, 0.0);
    a.restraint = [f; 6];
    let mut b = Node::new(L, 0.0, 0.0);
    b.restraint = [None, f, f, f, f, f];
    let mut beam = Beam::new(0, 1, 0);
    beam.releases = [[false, false, false, false, true, true]; 2];
    let mut m = model(vec![a, b], vec![beam]);
    m.loads.nodal.push(NodalLoad { node: 1, values: [-1.0, 0.0, 0.0, 0.0, 0.0, 0.0] });
    let r = buckling::solve(&m, SelfWeight::Ignore, &BucklingOptions::default()).unwrap();
    let pts = r.mode_shape(0, 0, 4);
    let n = pts.len() - 1; // 32 intervalles
    for (j, p) in pts.iter().enumerate() {
        let expected = (PI * j as f64 / n as f64).sin();
        assert!((p[2].abs() - expected).abs() < 2e-3, "point {j} : {} au lieu de {expected}", p[2].abs());
    }
}

/// `fmt` ne doit pas paniquer sur une valeur non finie (division par zéro dans une donnée).
#[test]
fn report_format_of_non_finite_values() {
    assert_eq!(report::fmt(f64::NAN, 0.0), "NaN");
    assert_eq!(report::fmt(f64::INFINITY, 0.0), "+Inf");
    assert_eq!(report::fmt(f64::NEG_INFINITY, 0.0), "-Inf");
}

/// Fichiers JEFBAR 09 copiés depuis Windows avec une casse mélangée (`x.str` + `x.FOR`) :
/// le `.FOR` doit être trouvé quelle que soit la casse de son extension.
#[test]
fn legacy_import_finds_for_file_whatever_its_case() {
    let dir = std::env::temp_dir().join(format!("jefbar_casse_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::copy(data("CONFIGURATION_TP.STR"), dir.join("tp.str")).unwrap();
    std::fs::copy(data("CONFIGURATION_TP.FOR"), dir.join("tp.FOR")).unwrap();
    let m = legacy::import(&dir.join("tp.str")).unwrap();
    std::fs::remove_dir_all(&dir).ok();
    assert!(!m.loads.nodal.is_empty() || !m.loads.distributed.is_empty(), "le .FOR n'a pas été lu");
}

/// Une donnée non finie (NaN, infini) doit être refusée par la validation au lieu de
/// produire des résultats NaN sans message.
#[test]
fn validation_rejects_non_finite_data() {
    let mut a = Node::new(0.0, 0.0, 0.0).with_support(SupportKind::Encastrement);
    a.x = 0.0;
    let b = Node::new(L, f64::NAN, 0.0);
    let mut m = model(vec![a, b], vec![Beam::new(0, 1, 0)]);
    assert!(matches!(solve(&m, SelfWeight::Ignore), Err(SolveError::Invalid(_))));
    m.nodes[1].y = 0.0;
    m.loads.nodal.push(NodalLoad { node: 1, values: [0.0, f64::INFINITY, 0.0, 0.0, 0.0, 0.0] });
    assert!(matches!(solve(&m, SelfWeight::Ignore), Err(SolveError::Invalid(_))));
    m.loads.nodal.clear();
    m.loads.distributed.push(DistributedLoad { beam: 0, start: [0.0, f64::NAN, 0.0], end: [0.0; 3] });
    assert!(matches!(solve(&m, SelfWeight::Ignore), Err(SolveError::Invalid(_))));
    m.loads.distributed.clear();
    m.nodes[0].restraint[1] = Some(f64::NAN);
    assert!(matches!(solve(&m, SelfWeight::Ignore), Err(SolveError::Invalid(_))));
}

// ---------------------------------------------------------------- suppression des contraintes

/// Les contraintes ne sont plus calculées : les anciens projets `.jfb`, qui contiennent des
/// « fibres » de section, doivent toujours s'ouvrir (champ ignoré) et le rapport ne doit
/// contenir que les efforts.
#[test]
fn old_projects_with_fibres_still_open_and_report_has_no_stress() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data/CONFIGURATION_TP_v1.0.jfb");
    let txt = std::fs::read_to_string(&p).unwrap();
    assert!(txt.contains("fibres"), "l'exemple de référence doit contenir l'ancien champ");
    let prj = jefbar_core::io::project::Project::from_json(&txt).unwrap();
    let r = solve(&prj.model, SelfWeight::Ignore).unwrap();
    let rep = report::text(&prj.model, Some(&r), &Default::default(), 1e-9);
    assert!(rep.contains("EFFORTS INTERIEURS"));
    assert!(!rep.contains("CONTRAINTE") && !rep.contains("σ") && !rep.to_lowercase().contains("fibre"), "{rep}");
    // l'enregistrement n'écrit plus le champ
    assert!(!prj.to_json().unwrap().contains("fibres"));
}

// ---------------------------------------------------------------- contrôle d'équilibre

/// Poutre sur appuis simples sous charge répartie seule, poids propre nul : l'interface
/// déclarait « Équilibre global à vérifier » car l'échelle de comparaison ne tenait compte
/// que des forces nodales et du poids (nuls ici).
#[test]
fn equilibrium_check_with_distributed_loads_only() {
    let mut a = Node::new(0.0, 0.0, 0.0);
    a.restraint = [Some(0.0), Some(0.0), Some(0.0), Some(0.0), None, None];
    let mut b = Node::new(L, 0.0, 0.0);
    b.restraint = [None, Some(0.0), Some(0.0), None, None, None];
    let mut m = model(vec![a, b], vec![Beam::new(0, 1, 0)]);
    m.loads.distributed.push(DistributedLoad { beam: 0, start: [0.0, -3.0, 0.0], end: [0.0, -1.0, 0.0] });
    let r = solve(&m, SelfWeight::Ignore).unwrap();
    assert!(r.is_balanced(&m), "{:?}", r.resultant_check(&m));
    // une réaction faussée doit être détectée
    let mut bad = r.clone();
    bad.reactions[0][1] *= 1.01;
    assert!(!bad.is_balanced(&m));
}

/// Portique du TP (charges nodales seules) : aucun extremum en travée ; le rapport doit le dire
/// au lieu d'afficher un tableau vide.
#[test]
fn report_says_when_there_is_no_span_extremum() {
    let m = legacy::import(&data("CONFIGURATION_TP.STR")).unwrap();
    let r = solve(&m, SelfWeight::Ignore).unwrap();
    let rep = report::text(&m, Some(&r), &Default::default(), 1e-9);
    assert!(rep.contains("Aucun extremum à l'intérieur des travées"), "{rep}");
}
