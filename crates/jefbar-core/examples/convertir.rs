//! Convertit des fichiers JEFBAR 09 (.STR + .FOR) en projets JEFBAR NG (.jfb).
//!
//! cargo run --release -p jefbar-core --example convertir -- FICHIER1.STR [FICHIER2.STR ...]
use jefbar_core::io::{legacy, project::Project};
use std::path::Path;

fn main() {
    let files: Vec<String> = std::env::args().skip(1).collect();
    if files.is_empty() {
        eprintln!("usage : convertir FICHIER.STR [...]");
        std::process::exit(1);
    }
    for f in files {
        let p = Path::new(&f);
        match legacy::import(p) {
            Ok(m) => {
                let out = p.with_extension("jfb");
                match Project::new(m).save(&out) {
                    Ok(()) => println!("{} → {}", p.display(), out.display()),
                    Err(e) => eprintln!("{e}"),
                }
            }
            Err(e) => eprintln!("{} : {e}", p.display()),
        }
    }
}
