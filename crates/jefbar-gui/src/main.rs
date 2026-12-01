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

/// Journal d'erreur : JEFBAR_NG_erreur.txt à côté de l'exe (à défaut dans
/// %TEMP%), car l'exe n'a pas de console.
fn journal(msg: &str) -> PathBuf {
    use std::io::Write;
    let mut candidats = Vec::new();
    if let Some(dir) = std::env::current_exe().ok().and_then(|e| e.parent().map(PathBuf::from)) {
        candidats.push(dir.join("JEFBAR_NG_erreur.txt"));
    }
    candidats.push(std::env::temp_dir().join("JEFBAR_NG_erreur.txt"));
    for path in candidats {
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
            let t = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);
            let _ = writeln!(f, "[t={t}] {msg}");
            return path;
        }
    }
    std::env::temp_dir().join("JEFBAR_NG_erreur.txt")
}

/// Fenêtre d'erreur native (sinon l'échec serait muet).
fn alerte(msg: &str) {
    let _ = rfd::MessageDialog::new()
        .set_level(rfd::MessageLevel::Error)
        .set_title("JEFBAR NG")
        .set_description(msg)
        .set_buttons(rfd::MessageButtons::Ok)
        .show();
}

use eframe::{egui_wgpu, wgpu};

const BACKENDS: wgpu::Backends = wgpu::Backends::DX12.union(wgpu::Backends::METAL).union(wgpu::Backends::VULKAN).union(wgpu::Backends::GL);

fn decrire(i: &wgpu::AdapterInfo) -> String {
    format!("{} [{:?}, {:?}, pilote {} {}]", i.name, i.backend, i.device_type, i.driver, i.driver_info)
}

/// Liste des cartes graphiques vues par wgpu (diagnostic du journal).
fn adaptateurs_disponibles() -> String {
    let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor { backends: BACKENDS, ..Default::default() });
    let l: Vec<String> = instance.enumerate_adapters(BACKENDS).iter().map(|a| format!("  - {}", decrire(&a.get_info()))).collect();
    if l.is_empty() { "  (aucune)".into() } else { l.join("\n") }
}

/// wgpu permissif : accepte toute carte compatible avec la fenêtre, y compris
/// le rendu logiciel DirectX 12 (WARP) des PC sans pilote graphique, et ne
/// réclame que les limites que la carte annonce (l'interface est en 2D egui).
fn config_wgpu() -> egui_wgpu::WgpuConfiguration {
    let mut setup = egui_wgpu::WgpuSetupCreateNew::default();
    setup.instance_descriptor.backends = BACKENDS;
    setup.native_adapter_selector = Some(Arc::new(|adapters: &[wgpu::Adapter], surface: Option<&wgpu::Surface<'_>>| {
        let rang = |a: &wgpu::Adapter| {
            let i = a.get_info();
            let t = match i.device_type {
                wgpu::DeviceType::DiscreteGpu => 0,
                wgpu::DeviceType::IntegratedGpu => 1,
                wgpu::DeviceType::VirtualGpu => 2,
                wgpu::DeviceType::Other => 3,
                wgpu::DeviceType::Cpu => 4,
            };
            let b = match i.backend {
                wgpu::Backend::Dx12 | wgpu::Backend::Metal => 0,
                wgpu::Backend::Vulkan => 1,
                _ => 2,
            };
            (t, b)
        };
        adapters
            .iter()
            .filter(|a| surface.is_none_or(|s| a.is_surface_supported(s)))
            .min_by_key(|a| rang(a))
            .cloned()
            .ok_or_else(|| {
                let l: Vec<String> = adapters.iter().map(|a| decrire(&a.get_info())).collect();
                format!("aucune carte compatible avec la fenêtre parmi : {}", l.join(" ; "))
            })
    }));
    setup.device_descriptor = Arc::new(|adapter: &wgpu::Adapter| wgpu::DeviceDescriptor {
        label: Some("JEFBAR NG"),
        required_features: wgpu::Features::empty(),
        required_limits: adapter.limits(),
        memory_hints: wgpu::MemoryHints::default(),
    });
    egui_wgpu::WgpuConfiguration {
        wgpu_setup: egui_wgpu::WgpuSetup::CreateNew(setup),
        ..Default::default()
    }
}

fn lancer(opengl: bool, file: Option<PathBuf>) -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("JEFBAR NG")
            .with_inner_size([1480.0, 900.0])
            .with_min_inner_size([1000.0, 680.0])
            .with_icon(Arc::new(icon())),
        renderer: if opengl { eframe::Renderer::Glow } else { eframe::Renderer::Wgpu },
        wgpu_options: config_wgpu(),
        ..Default::default()
    };
    eframe::run_native("JEFBAR NG", options, Box::new(move |cc| Ok(Box::new(app::App::new(cc, file)))))
}

fn main() -> eframe::Result {
    // Toute panique est journalisée et affichée (panic = "abort" en release).
    std::panic::set_hook(Box::new(|info| {
        let msg = format!("Erreur interne : {info}");
        let path = journal(&msg);
        alerte(&format!("{msg}\n\nJournal : {}", path.display()));
    }));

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

    let res = lancer(opengl, file);
    if let Err(e) = &res {
        let rendu = if opengl { "OpenGL" } else { "wgpu (DirectX 12 / Metal / Vulkan)" };
        let path = journal(&format!(
            "Échec du démarrage avec le rendu {rendu} : {e}\nCartes graphiques vues par wgpu :\n{}",
            adaptateurs_disponibles()
        ));
        if !opengl {
            // Carte graphique ou pilote sans DirectX 12 / Vulkan utilisable (PC de
            // salle, bureau à distance, machine virtuelle) : relance en OpenGL.
            if let Ok(exe) = std::env::current_exe() {
                let mut cmd = std::process::Command::new(exe);
                cmd.args(&args).arg("--opengl");
                if cmd.spawn().is_ok() {
                    return Ok(());
                }
            }
        }
        alerte(&format!(
            "JEFBAR NG n'a pas pu démarrer (rendu {rendu}).\n\n{e}\n\nJournal : {}",
            path.display()
        ));
    }
    res
}
