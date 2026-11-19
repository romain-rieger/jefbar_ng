//! Application : état, menus, barre d'outils, fichiers, annulation, calculs.

use crate::examples;
use crate::shell;
use crate::theme;
use crate::view3d::{self, Camera, Display, Layer, Pick, ViewPreset};
use crate::viewport;
use eframe::egui::{self, Key, KeyboardShortcut, Modifiers};
use jefbar_core::analysis::{solve, StaticResults};
use jefbar_core::buckling::{self, BucklingError, BucklingOptions, BucklingResults};
use jefbar_core::edit;
use jefbar_core::io::{legacy, project::Project, report};
use jefbar_core::model::*;
use std::path::{Path, PathBuf};
use std::sync::mpsc;

/// Panneau latéral ouvert depuis la barre de navigation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Drawer {
    Modele,
    Noeuds,
    Poutres,
    Charges,
    Resultats,
    Flambement,
    Rapport,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    Select,
    AddBeam,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Pending {
    New,
    Open(Option<PathBuf>),
    Example(usize),
    Quit,
}

type BucklingJob = mpsc::Receiver<Result<BucklingResults, BucklingError>>;

pub struct App {
    pub project: Project,
    pub path: Option<PathBuf>,
    saved: Project,
    committed: Model,
    undo: Vec<Model>,
    redo: Vec<Model>,
    results: Option<StaticResults>,
    results_key: Option<(Model, SelfWeight)>,
    buckling: Option<BucklingResults>,
    buckling_key: Option<(Model, SelfWeight)>,
    buckling_job: Option<BucklingJob>,
    pub error: Option<String>,
    pub status: String,
    pub auto_calc: bool,
    pub cam: Camera,
    pub need_fit: bool,
    /// Vrai tant que l'utilisateur n'a pas déplacé la vue depuis le dernier cadrage.
    pub auto_fit: bool,
    pub fit_size: egui::Vec2,
    pub disp: Display,
    pub sel: Option<Pick>,
    pub hover: Option<Pick>,
    pub tool: Tool,
    pub beam_start: Option<usize>,
    pub drawer: Option<Drawer>,
    pub last_drawer: Drawer,
    pub show_help: bool,
    pub help_page: usize,
    pub show_about: bool,
    pub confirm: Option<Pending>,
    allow_close: bool,
    pub dark: bool,
    pub recent: Vec<String>,
    screenshot: Option<(PathBuf, egui::Rect)>,
    pub view_rect: egui::Rect,
    pub csv_comma: bool,
    report_cache: Option<(u64, String)>,
    rev: u64,
    last_title: String,
    pub split_t: f64,
    pub new_beam: (usize, usize, usize),
    pub probe_s: f64,
}

const RECENT_MAX: usize = 8;

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, file: Option<PathBuf>) -> Self {
        let mut dark = false;
        let mut recent = Vec::new();
        let mut auto_calc = true;
        if let Some(st) = cc.storage {
            dark = eframe::get_value(st, "dark").unwrap_or(false);
            recent = eframe::get_value(st, "recent").unwrap_or_default();
            auto_calc = eframe::get_value(st, "auto_calc").unwrap_or(true);
        }
        theme::install_fonts(&cc.egui_ctx);
        theme::apply(&cc.egui_ctx, dark);
        let project = Project::new(examples::build(0));
        let mut app = App {
            saved: project.clone(),
            committed: project.model.clone(),
            project,
            path: None,
            undo: vec![],
            redo: vec![],
            results: None,
            results_key: None,
            buckling: None,
            buckling_key: None,
            buckling_job: None,
            error: None,
            status: "Exemple chargé : portique du TP (CONFIGURATION_TP).".into(),
            auto_calc,
            cam: Camera::default(),
            need_fit: true,
            auto_fit: true,
            fit_size: egui::Vec2::ZERO,
            disp: Display::default(),
            sel: None,
            hover: None,
            tool: Tool::Select,
            beam_start: None,
            drawer: Some(Drawer::Modele),
            last_drawer: Drawer::Modele,
            show_help: false,
            help_page: 0,
            show_about: false,
            confirm: None,
            allow_close: false,
            dark,
            recent,
            screenshot: None,
            view_rect: egui::Rect::NOTHING,
            csv_comma: false,
            report_cache: None,
            rev: 0,
            last_title: String::new(),
            split_t: 0.5,
            new_beam: (0, 1, 0),
            probe_s: 0.0,
        };
        app.cam.preset(ViewPreset::FaceXY);
        if let Ok(s) = std::env::var("JEFBAR_STATUS") {
            app.status = s;
        }
        if let Some(f) = file {
            app.open_path(&f);
        }
        if app.auto_calc {
            app.compute();
        }
        app
    }

    // ------------------------------------------------------------ état

    pub fn results(&self) -> Option<&StaticResults> {
        match &self.results_key {
            Some((m, sw)) if *m == self.project.model && *sw == self.project.self_weight => self.results.as_ref(),
            _ => None,
        }
    }

    pub fn buckling(&self) -> Option<&BucklingResults> {
        match &self.buckling_key {
            Some((m, sw)) if *m == self.project.model && *sw == self.project.self_weight => self.buckling.as_ref(),
            _ => None,
        }
    }

    pub fn buckling_running(&self) -> bool {
        self.buckling_job.is_some()
    }

    pub fn dirty(&self) -> bool {
        self.project != self.saved
    }

    pub fn compute(&mut self) {
        match solve(&self.project.model, self.project.self_weight) {
            Ok(r) => {
                self.results = Some(r);
                self.results_key = Some((self.project.model.clone(), self.project.self_weight));
                self.error = None;
            }
            Err(e) => {
                self.results = None;
                self.results_key = None;
                self.error = Some(e.to_string());
            }
        }
        self.rev += 1;
    }

    pub fn start_buckling(&mut self, ctx: &egui::Context) {
        if self.buckling_job.is_some() {
            return;
        }
        let m = self.project.model.clone();
        let sw = self.project.self_weight;
        let opts = BucklingOptions { n_modes: self.project.buckling_modes, subdivisions: self.project.buckling_subdivisions };
        let (tx, rx) = mpsc::channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let r = buckling::solve(&m, sw, &opts);
            let _ = tx.send(r);
            ctx.request_repaint();
        });
        self.buckling_job = Some(rx);
        self.status = "Calcul de flambement en cours…".into();
    }

    fn poll_buckling(&mut self) {
        let Some(rx) = &self.buckling_job else { return };
        if let Ok(r) = rx.try_recv() {
            self.buckling_job = None;
            match r {
                Ok(b) => {
                    self.status = format!(
                        "Flambement : λ1 = {} ({} modes, {} sous-éléments par poutre).",
                        view3d::fmt4(b.modes[0].factor),
                        b.modes.len(),
                        b.subdivisions
                    );
                    self.buckling = Some(b);
                    self.buckling_key = Some((self.project.model.clone(), self.project.self_weight));
                    self.disp.layer = Layer::Mode;
                    self.disp.mode = 0;
                    self.error = None;
                }
                Err(e) => {
                    self.buckling = None;
                    self.buckling_key = None;
                    self.error = Some(e.to_string());
                }
            }
            self.rev += 1;
        }
    }

    /// À appeler après chaque modification « validée » du modèle.
    fn on_model_committed(&mut self) {
        self.rev += 1;
        self.validate_selection();
        if self.auto_calc {
            self.compute();
        }
    }

    fn validate_selection(&mut self) {
        let m = &self.project.model;
        self.sel = match self.sel {
            Some(Pick::Node(i)) if i < m.nodes.len() => Some(Pick::Node(i)),
            Some(Pick::Beam(i)) if i < m.beams.len() => Some(Pick::Beam(i)),
            _ => None,
        };
        if self.beam_start.is_some_and(|i| i >= m.nodes.len()) {
            self.beam_start = None;
        }
    }

    fn commit_if_changed(&mut self, ctx: &egui::Context) {
        if self.project.model == self.committed {
            if self.results_key.as_ref().is_some_and(|(_, sw)| *sw != self.project.self_weight) && self.auto_calc {
                self.compute();
            }
            return;
        }
        let busy = ctx.wants_keyboard_input() || ctx.input(|i| i.pointer.any_down());
        if busy {
            return;
        }
        let prev = std::mem::replace(&mut self.committed, self.project.model.clone());
        self.undo.push(prev);
        if self.undo.len() > 300 {
            self.undo.remove(0);
        }
        self.redo.clear();
        self.on_model_committed();
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub fn undo(&mut self) {
        if let Some(prev) = self.undo.pop() {
            self.redo.push(self.project.model.clone());
            self.project.model = prev.clone();
            self.committed = prev;
            self.on_model_committed();
            self.status = "Modification annulée.".into();
        }
    }

    pub fn redo(&mut self) {
        if let Some(next) = self.redo.pop() {
            self.undo.push(self.project.model.clone());
            self.project.model = next.clone();
            self.committed = next;
            self.on_model_committed();
            self.status = "Modification rétablie.".into();
        }
    }

    fn reset_with(&mut self, p: Project, path: Option<PathBuf>, saved_equal: bool) {
        self.committed = p.model.clone();
        self.saved = if saved_equal { p.clone() } else { Project::new(Model::default()) };
        self.project = p;
        self.path = path;
        self.undo.clear();
        self.redo.clear();
        self.results = None;
        self.results_key = None;
        self.buckling = None;
        self.buckling_key = None;
        self.sel = None;
        self.beam_start = None;
        self.need_fit = true;
        if self.disp.layer == Layer::Mode {
            self.disp.layer = Layer::Deformee;
        }
        self.rev += 1;
        if self.auto_calc {
            self.compute();
        } else {
            self.error = None;
        }
        if self.project.model.is_planar_xy() {
            self.cam.preset(ViewPreset::FaceXY);
        } else {
            self.cam.preset(ViewPreset::Iso);
        }
    }

    // ------------------------------------------------------------ actions protégées

    pub fn request(&mut self, p: Pending) {
        if self.dirty() {
            self.confirm = Some(p);
        } else {
            self.perform(p);
        }
    }

    fn perform(&mut self, p: Pending) {
        match p {
            Pending::New => {
                let mut m = Model::default();
                m.materials.push(Material { name: "ACIER".into(), e: 2.1e5, nu: 0.3, gamma: 7.85e-5 });
                // rectangle h = 20 (selon x2) × b = 10 (selon x3)
                let (h, b) = (20.0f64, 10.0f64);
                m.sections.push(Section {
                    name: "RECT_20x10".into(),
                    area: h * b,
                    j2: b * h.powi(3) / 12.0,
                    j3: h * b.powi(3) / 12.0,
                    it: h * b.powi(3) * (1.0 / 3.0 - 0.21 * b / h * (1.0 - b.powi(4) / (12.0 * h.powi(4)))),
                    material: 0,
                    fibres: Some(Fibres::rectangle(h, b)),
                });
                self.reset_with(Project::new(m), None, true);
                self.drawer = Some(Drawer::Modele);
                self.status = "Nouvelle structure : choisissez d'abord les unités, puis saisissez nœuds et poutres.".into();
            }
            Pending::Open(None) => {
                let f = rfd::FileDialog::new()
                    .add_filter("Structures (JEFBAR NG, JEFBAR 09)", &["jfb", "JFB", "str", "STR"])
                    .add_filter("Projet JEFBAR NG", &["jfb", "JFB"])
                    .add_filter("JEFBAR 09 (.STR)", &["str", "STR"])
                    .set_directory(self.last_dir())
                    .pick_file();
                if let Some(f) = f {
                    self.open_path(&f);
                }
            }
            Pending::Open(Some(f)) => self.open_path(&f),
            Pending::Example(i) => {
                let m = examples::build(i);
                self.reset_with(Project::new(m), None, true);
                self.status = format!("Exemple chargé : {}.", examples::LIST[i].0);
            }
            Pending::Quit => {
                self.allow_close = true;
            }
        }
    }

    fn last_dir(&self) -> PathBuf {
        self.path
            .as_ref()
            .and_then(|p| p.parent().map(|p| p.to_path_buf()))
            .or_else(|| self.recent.first().and_then(|p| Path::new(p).parent().map(|p| p.to_path_buf())))
            .unwrap_or_else(|| std::env::current_dir().unwrap_or_default())
    }

    pub fn open_path(&mut self, f: &Path) {
        let ext = f.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
        let res = if ext == "str" {
            legacy::import(f).map(|m| (Project::new(m), None)).map_err(|e| e.to_string())
        } else {
            Project::load(f).map(|p| (p, Some(f.to_path_buf())))
        };
        match res {
            Ok((p, path)) => {
                let legacy = path.is_none();
                self.reset_with(p, path, true);
                self.add_recent(f);
                self.status = if legacy {
                    format!(
                        "Fichier JEFBAR 09 importé : {}. Attention : convention des efforts intérieurs du cours actuel (signes opposés à JEFBAR 09). Enregistrez au format .jfb.",
                        f.display()
                    )
                } else {
                    format!("Ouvert : {}", f.display())
                };
            }
            Err(e) => self.error = Some(e),
        }
    }

    fn add_recent(&mut self, f: &Path) {
        let s = f.display().to_string();
        self.recent.retain(|r| r != &s);
        self.recent.insert(0, s);
        self.recent.truncate(RECENT_MAX);
    }

    pub fn save(&mut self, save_as: bool) -> bool {
        let path = match (&self.path, save_as) {
            (Some(p), false) => Some(p.clone()),
            _ => rfd::FileDialog::new()
                .add_filter("Projet JEFBAR NG", &["jfb"])
                .set_directory(self.last_dir())
                .set_file_name(format!("{}.jfb", self.project.model.name))
                .save_file(),
        };
        let Some(mut p) = path else { return false };
        if p.extension().is_none() {
            p.set_extension("jfb");
        }
        match self.project.save(&p) {
            Ok(()) => {
                self.saved = self.project.clone();
                self.add_recent(&p);
                self.status = format!("Enregistré : {}", p.display());
                self.path = Some(p);
                true
            }
            Err(e) => {
                self.error = Some(e);
                false
            }
        }
    }

    pub fn report_text(&mut self) -> &str {
        if self.report_cache.as_ref().is_none_or(|(r, _)| *r != self.rev) {
            let thr = self.project.threshold;
            let t = report::text(&self.project.model, self.results(), self.buckling(), thr);
            self.report_cache = Some((self.rev, t));
        }
        &self.report_cache.as_ref().unwrap().1
    }

    pub fn export_report(&mut self) {
        let txt = self.report_text().to_string();
        if let Some(p) = rfd::FileDialog::new()
            .add_filter("Texte", &["txt"])
            .set_directory(self.last_dir())
            .set_file_name(format!("{}.txt", self.project.model.name))
            .save_file()
        {
            match std::fs::write(&p, txt) {
                Ok(()) => self.status = format!("Rapport enregistré : {}", p.display()),
                Err(e) => self.error = Some(format!("Écriture impossible : {e}")),
            }
        }
    }

    pub fn export_csv(&mut self, nodes: bool) {
        let Some(r) = self.results() else {
            self.error = Some("Aucun résultat à exporter : lancez le calcul (F5).".into());
            return;
        };
        let txt = if nodes {
            report::csv_nodes(&self.project.model, r, self.csv_comma)
        } else {
            report::csv_internal_forces(&self.project.model, r, 20, self.csv_comma)
        };
        let suffix = if nodes { "noeuds" } else { "efforts" };
        if let Some(p) = rfd::FileDialog::new()
            .add_filter("CSV", &["csv"])
            .set_directory(self.last_dir())
            .set_file_name(format!("{}_{suffix}.csv", self.project.model.name))
            .save_file()
        {
            match std::fs::write(&p, txt) {
                Ok(()) => self.status = format!("Export CSV : {}", p.display()),
                Err(e) => self.error = Some(format!("Écriture impossible : {e}")),
            }
        }
    }

    pub fn export_image(&mut self, ctx: &egui::Context, svg: bool) {
        let ext = if svg { "svg" } else { "png" };
        let Some(mut p) = rfd::FileDialog::new()
            .add_filter(if svg { "Image vectorielle SVG" } else { "Image PNG" }, &[ext])
            .set_directory(self.last_dir())
            .set_file_name(format!("{}.{ext}", self.project.model.name))
            .save_file()
        else {
            return;
        };
        if p.extension().is_none() {
            p.set_extension(ext);
        }
        if svg {
            let rect = self.view_rect;
            let prims = self.scene(rect, ctx.input(|i| i.time));
            let bg = view3d::Palette::new(self.dark).bg;
            match std::fs::write(&p, view3d::to_svg(&prims, rect, bg)) {
                Ok(()) => self.status = format!("Image SVG enregistrée : {}", p.display()),
                Err(e) => self.error = Some(format!("Écriture impossible : {e}")),
            }
        } else {
            self.screenshot = Some((p, self.view_rect));
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
        }
    }

    fn handle_screenshot(&mut self, ctx: &egui::Context) {
        if self.screenshot.is_none() {
            return;
        }
        let img = ctx.input(|i| {
            i.raw.events.iter().find_map(|e| match e {
                egui::Event::Screenshot { image, .. } => Some(image.clone()),
                _ => None,
            })
        });
        if let Some(img) = img {
            let (path, rect) = self.screenshot.take().unwrap();
            let ppp = ctx.pixels_per_point();
            let r = egui::Rect::from_min_max(
                (rect.min.to_vec2() * ppp).to_pos2(),
                (rect.max.to_vec2() * ppp).to_pos2(),
            );
            let region = img.region(&r, None);
            let w = region.size[0] as u32;
            let h = region.size[1] as u32;
            let bytes: Vec<u8> = region.pixels.iter().flat_map(|c| c.to_srgba_unmultiplied()).collect();
            match image::save_buffer(&path, &bytes, w, h, image::ColorType::Rgba8) {
                Ok(()) => self.status = format!("Image PNG enregistrée : {}", path.display()),
                Err(e) => self.error = Some(format!("Écriture de l'image impossible : {e}")),
            }
        }
    }

    pub fn scene(&self, rect: egui::Rect, time: f64) -> Vec<view3d::Prim> {
        let inp = view3d::SceneInput {
            model: &self.project.model,
            results: self.results(),
            buckling: self.buckling(),
            disp: &self.disp,
            selection: self.sel,
            hover: self.hover,
            pending_beam_start: self.beam_start,
            threshold: self.project.threshold,
            time,
            dark: self.dark,
        };
        view3d::build_scene(&inp, &self.cam, rect)
    }

    pub fn delete_selection(&mut self) {
        match self.sel {
            Some(Pick::Node(i)) => {
                let nb = edit::delete_node(&mut self.project.model, i);
                self.status = format!("Nœud {} supprimé ({} poutre(s) supprimée(s)).", i + 1, nb);
            }
            Some(Pick::Beam(i)) => {
                edit::delete_beam(&mut self.project.model, i);
                self.status = format!("Poutre {} supprimée.", i + 1);
            }
            None => {}
        }
        self.sel = None;
    }

    pub fn add_beam(&mut self, a: usize, b: usize) {
        let m = &mut self.project.model;
        if a == b || a >= m.nodes.len() || b >= m.nodes.len() {
            self.error = Some("Poutre impossible : choisissez deux nœuds distincts.".into());
            return;
        }
        if m.beams.iter().any(|x| (x.a == a && x.b == b) || (x.a == b && x.b == a)) {
            self.error = Some(format!("Une poutre relie déjà les nœuds {} et {}.", a + 1, b + 1));
            return;
        }
        if m.sections.is_empty() {
            self.error = Some("Définissez d'abord un type de section.".into());
            return;
        }
        let sec = self.new_beam.2.min(m.sections.len() - 1);
        m.beams.push(Beam::new(a, b, sec));
        self.sel = Some(Pick::Beam(m.beams.len() - 1));
        self.status = format!("Poutre {} ajoutée ({} ➡ {}).", m.beams.len(), a + 1, b + 1);
    }

    // ------------------------------------------------------------ interface

    fn shortcuts(&mut self, ctx: &egui::Context) {
        let sc = |k: Key| KeyboardShortcut::new(Modifiers::COMMAND, k);
        let (n, o, s, z, y) = ctx.input_mut(|i| {
            (
                i.consume_shortcut(&sc(Key::N)),
                i.consume_shortcut(&sc(Key::O)),
                i.consume_shortcut(&sc(Key::S)),
                i.consume_shortcut(&KeyboardShortcut::new(Modifiers::COMMAND | Modifiers::SHIFT, Key::Z)),
                i.consume_shortcut(&sc(Key::Y)),
            )
        });
        let z2 = ctx.input_mut(|i| i.consume_shortcut(&sc(Key::Z)));
        if n {
            self.request(Pending::New);
        }
        if o {
            self.request(Pending::Open(None));
        }
        if s {
            self.save(false);
        }
        if z2 {
            self.undo();
        }
        if y || z {
            self.redo();
        }
        let typing = ctx.wants_keyboard_input();
        let (f5, f6, del, esc) = ctx.input(|i| {
            (i.key_pressed(Key::F5), i.key_pressed(Key::F6), i.key_pressed(Key::Delete), i.key_pressed(Key::Escape))
        });
        if f5 {
            self.compute();
            if let Some(e) = &self.error {
                self.status = format!("Calcul impossible : {}", e.lines().next().unwrap_or(""));
            } else {
                self.status = "Calcul effectué.".into();
            }
        }
        if f6 {
            self.start_buckling(ctx);
        }
        if del && !typing {
            self.delete_selection();
        }
        if esc && !typing {
            self.sel = None;
            self.beam_start = None;
            self.tool = Tool::Select;
        }
    }

    pub fn after_confirm(&mut self, ctx: &egui::Context, p: Pending) {
        let quit = p == Pending::Quit;
        self.perform(p);
        if quit {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    fn update_title(&mut self, ctx: &egui::Context) {
        let name = match &self.path {
            Some(p) => p.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default(),
            None => self.project.model.name.clone(),
        };
        let t = format!("JEFBAR NG — {}{}", name, if self.dirty() { " •" } else { "" });
        if t != self.last_title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(t.clone()));
            self.last_title = t;
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_buckling();
        self.handle_screenshot(ctx);
        let dropped: Option<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().find_map(|f| f.path.clone()));
        if let Some(p) = dropped {
            self.request(Pending::Open(Some(p)));
        }
        self.shortcuts(ctx);

        if ctx.input(|i| i.viewport().close_requested()) && self.dirty() && !self.allow_close {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.confirm = Some(Pending::Quit);
        }

        shell::header(self, ctx);
        shell::status_bar(self, ctx);
        shell::rail(self, ctx);
        shell::drawer(self, ctx);
        viewport::show(self, ctx);
        shell::dialogs(self, ctx);

        self.commit_if_changed(ctx);
        self.update_title(ctx);
        if self.disp.show_mode() && self.disp.animate && self.buckling().is_some() {
            ctx.request_repaint();
        }
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, "dark", &self.dark);
        eframe::set_value(storage, "recent", &self.recent);
        eframe::set_value(storage, "auto_calc", &self.auto_calc);
    }
}
