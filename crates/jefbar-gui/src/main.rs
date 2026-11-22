//! JEFBAR NG — calcul de structures à poutres (interface graphique).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod editor;
mod examples;
mod help;
mod jobs;
mod shell;
mod theme;
mod math;
mod notice;
mod theory;
mod ui;
mod view3d;
mod viewport;

use eframe::egui;
use std::path::PathBuf;
use std::sync::Arc;

/// Icône de la fenêtre (même dessin que l'icône de l'exécutable, voir tools/make_icon.py).
fn icon() -> egui::IconData {
    let img = image::load_from_memory(include_bytes!("../assets/jefbar.png")).expect("icône").to_rgba8();
    let (width, height) = img.dimensions();
    egui::IconData { rgba: img.into_raw(), width, height }
}

fn main() -> eframe::Result {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(k) = args.iter().position(|a| a == "--exporter-exemples") {
        // écrit les structures d'exemple au format .jfb puis quitte
        let dir = PathBuf::from(args.get(k + 1).cloned().unwrap_or_else(|| ".".into()));
        let _ = std::fs::create_dir_all(&dir);
        for i in 0..examples::LIST.len() {
            let m = examples::build(i);
            let path = dir.join(format!("{}.jfb", m.name));
            let _ = jefbar_core::io::project::Project::new(m).save(&path);
        }
        return Ok(());
    }
    let opengl = args.iter().any(|a| a == "--opengl") || std::env::var("JEFBAR_RENDERER").is_ok_and(|v| v.eq_ignore_ascii_case("opengl"));
    let file = args.iter().find(|a| !a.starts_with("--")).map(PathBuf::from);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("JEFBAR NG")
            .with_inner_size([1480.0, 900.0])
            .with_min_inner_size([1000.0, 680.0])
            .with_icon(Arc::new(icon())),
        renderer: if opengl { eframe::Renderer::Glow } else { eframe::Renderer::Wgpu },
        ..Default::default()
    };
    eframe::run_native("JEFBAR NG", options, Box::new(move |cc| Ok(Box::new(app::App::new(cc, file)))))
}
