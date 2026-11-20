//! Exemple : importe un fichier JEFBAR 09, calcule et affiche le rapport.
//! cargo run -p jefbar-core --example rapport -- chemin/vers/STRUCTURE.STR
use jefbar_core::{analysis::solve, buckling, io::{legacy, report}, model::SelfWeight};
fn main() {
    let p = std::env::args().nth(1).unwrap_or("crates/jefbar-core/tests/data/CONFIGURATION_TP.STR".into());
    let m = legacy::import(std::path::Path::new(&p)).expect("import");
    let r = solve(&m, SelfWeight::Ignore).expect("calcul");
    let b = buckling::solve(&m, SelfWeight::Ignore, &Default::default()).ok();
    let ex = report::Extras { instability: b.as_ref(), ..Default::default() };
    print!("{}", report::text(&m, Some(&r), &ex, 1e-9));
}
