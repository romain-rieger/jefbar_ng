//! Icône et métadonnées de l'exécutable Windows.
fn main() {
    println!("cargo:rerun-if-changed=assets/jefbar.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        if std::env::var("HOST").is_ok_and(|h| !h.contains("windows")) {
            // compilation croisée depuis Linux (chaîne MinGW)
            res.set_toolkit_path("/usr/bin");
            res.set_windres_path("x86_64-w64-mingw32-windres");
            res.set_ar_path("x86_64-w64-mingw32-ar");
        }
        res.set_icon("assets/jefbar.ico");
        res.set("FileDescription", "JEFBAR NG - calcul de structures a poutres");
        res.set("ProductName", "JEFBAR NG");
        res.set("LegalCopyright", "Ecole Centrale de Lyon");
        // windres (MinGW) lance le préprocesseur gcc par une ligne de commande
        // non protégée : il échoue si MinGW ou le projet sont dans un chemin
        // avec espace (d'où MinGW hors de « TP GM » et `cd` en chemin court
        // dans build_windows.bat).
        if let Err(e) = res.compile() {
            println!(
                "cargo:warning=icône Windows non intégrée : {e} \
                 (vérifier que windres.exe de MinGW est dans le PATH, chemin sans espace)"
            );
        }
    }
}
