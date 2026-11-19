//! Exemple : importe un fichier JEFBAR 09, calcule et affiche le rapport.
//! cargo run -p jefbar-core --example rapport -- chemin/vers/STRUCTURE.STR
use jefbar_core::{analysis::solve, buckling, io::{legacy, report}, model::{Fibres, SelfWeight}};
fn main() {
    let p = std::env::args().nth(1).unwrap_or("crates/jefbar-core/tests/data/CONFIGURATION_TP.STR".into());
    let mut m = legacy::import(std::path::Path::new(&p)).expect("import");
    if m.name == "CONFIGURATION_TP" { m.sections[0].fibres = Some(Fibres::rectangle(8.0, 25.0)); }
    let r = solve(&m, SelfWeight::Ignore).expect("calcul");
    let b = buckling::solve(&m, SelfWeight::Ignore, &Default::default()).ok();
    print!("{}", report::text(&m, Some(&r), b.as_ref(), 1e-9));
}
