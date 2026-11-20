//! Vue 3D (projection orthographique), construction de la scène et export SVG.

use eframe::egui::{self, Align2, Color32, Pos2, Rect, Stroke, Vec2};
use jefbar_core::analysis::StaticResults;
use jefbar_core::buckling::BucklingResults;
use jefbar_core::dynamics::VibrationResults;
use jefbar_core::modal::{Discretisation, Mode};
use jefbar_core::frame::{self, V3};
use jefbar_core::io::report;
use jefbar_core::model::*;

// ------------------------------------------------------------------ caméra

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Camera {
    pub yaw: f64,
    pub pitch: f64,
    /// pixels par unité de longueur
    pub zoom: f64,
    pub pan: Vec2,
    pub center: V3,
}

impl Default for Camera {
    fn default() -> Self {
        Camera { yaw: 0.0, pitch: 0.0, zoom: 1.0, pan: Vec2::ZERO, center: [0.0; 3] }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ViewPreset {
    FaceXY,
    DessusXZ,
    CoteYZ,
    Iso,
}

impl Camera {
    /// (droite, haut, vers l'observateur)
    pub fn basis(&self) -> (V3, V3, V3) {
        let (sy, cy) = self.yaw.sin_cos();
        let (sp, cp) = self.pitch.sin_cos();
        let f = [cp * sy, sp, cp * cy];
        let r = [cy, 0.0, -sy];
        let u = frame::cross(f, r);
        (r, u, f)
    }

    pub fn project(&self, rect: Rect, p: V3) -> Pos2 {
        let (r, u, _) = self.basis();
        let d = frame::sub(p, self.center);
        let c = rect.center() + self.pan;
        Pos2::new(c.x + (self.zoom * frame::dot(d, r)) as f32, c.y - (self.zoom * frame::dot(d, u)) as f32)
    }

    /// Direction écran (unitaire ou nulle) d'un vecteur 3D.
    pub fn screen_dir(&self, v: V3) -> Vec2 {
        let (r, u, _) = self.basis();
        Vec2::new(frame::dot(v, r) as f32, -(frame::dot(v, u) as f32))
    }

    pub fn preset(&mut self, p: ViewPreset) {
        let (y, x) = match p {
            ViewPreset::FaceXY => (0.0, 0.0),
            ViewPreset::DessusXZ => (0.0, 90.0),
            ViewPreset::CoteYZ => (-90.0, 0.0),
            ViewPreset::Iso => (35.0, 25.0),
        };
        self.yaw = f64::to_radians(y);
        self.pitch = f64::to_radians(x);
    }

    /// Cadre la structure dans `rect`.
    pub fn fit(&mut self, m: &Model, rect: Rect) {
        if m.nodes.is_empty() {
            self.center = [0.0; 3];
            self.zoom = 1.0;
            self.pan = Vec2::ZERO;
            return;
        }
        let mut lo = [f64::INFINITY; 3];
        let mut hi = [f64::NEG_INFINITY; 3];
        for n in &m.nodes {
            for k in 0..3 {
                lo[k] = lo[k].min(n.pos()[k]);
                hi[k] = hi[k].max(n.pos()[k]);
            }
        }
        self.center = std::array::from_fn(|k| 0.5 * (lo[k] + hi[k]));
        let (r, u, _) = self.basis();
        let (mut w, mut h) = (0.0f64, 0.0f64);
        for n in &m.nodes {
            let d = frame::sub(n.pos(), self.center);
            w = w.max(frame::dot(d, r).abs());
            h = h.max(frame::dot(d, u).abs());
        }
        let s = m.scale().max(1e-12);
        let w = w.max(0.05 * s);
        let h = h.max(0.05 * s);
        self.zoom = (0.36 * rect.width() as f64 / w).min(0.31 * rect.height() as f64 / h);
        self.pan = Vec2::ZERO;
    }
}

// ------------------------------------------------------------------ primitives

#[derive(Debug, Clone)]
pub enum Prim {
    Line { a: Pos2, b: Pos2, w: f32, c: Color32 },
    Path { pts: Vec<Pos2>, w: f32, c: Color32, dashed: bool },
    Poly { pts: Vec<Pos2>, fill: Color32 },
    Circle { c: Pos2, r: f32, fill: Color32, stroke: Stroke },
    Text { pos: Pos2, text: String, size: f32, color: Color32, anchor: Align2, bg: Option<Color32> },
}

pub fn render(painter: &egui::Painter, prims: &[Prim]) {
    for p in prims {
        match p {
            Prim::Line { a, b, w, c } => {
                painter.line_segment([*a, *b], Stroke::new(*w, *c));
            }
            Prim::Path { pts, w, c, dashed } => {
                if *dashed {
                    painter.extend(egui::Shape::dashed_line(pts, Stroke::new(*w, *c), 6.0, 4.0));
                } else {
                    painter.add(egui::Shape::line(pts.clone(), Stroke::new(*w, *c)));
                }
            }
            Prim::Poly { pts, fill } => {
                painter.add(egui::Shape::convex_polygon(pts.clone(), *fill, Stroke::NONE));
            }
            Prim::Circle { c, r, fill, stroke } => {
                painter.circle(*c, *r, *fill, *stroke);
            }
            Prim::Text { pos, text, size, color, anchor, bg } => {
                let font = egui::FontId::proportional(*size);
                if let Some(bg) = bg {
                    let galley = painter.layout_no_wrap(text.clone(), font.clone(), *color);
                    let r = anchor.anchor_size(*pos, galley.size()).expand(2.0);
                    painter.rect_filled(r, 3.0, *bg);
                }
                painter.text(*pos, *anchor, text, font, *color);
            }
        }
    }
}

fn svg_color(c: Color32) -> (String, f32) {
    let [r, g, b, a] = c.to_srgba_unmultiplied();
    (format!("#{r:02x}{g:02x}{b:02x}"), a as f32 / 255.0)
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// Export vectoriel de la scène.
pub fn to_svg(prims: &[Prim], rect: Rect, background: Color32) -> String {
    let mut o = String::new();
    let (w, h) = (rect.width(), rect.height());
    let (bg, _) = svg_color(background);
    o.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w:.0}\" height=\"{h:.0}\" viewBox=\"{:.1} {:.1} {w:.1} {h:.1}\" font-family=\"Segoe UI, Arial, sans-serif\">\n",
        rect.min.x, rect.min.y
    ));
    o.push_str(&format!(
        "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{w:.1}\" height=\"{h:.1}\" fill=\"{bg}\"/>\n",
        rect.min.x, rect.min.y
    ));
    let pts = |v: &[Pos2]| v.iter().map(|p| format!("{:.2},{:.2}", p.x, p.y)).collect::<Vec<_>>().join(" ");
    for p in prims {
        match p {
            Prim::Line { a, b, w, c } => {
                let (col, op) = svg_color(*c);
                o.push_str(&format!(
                    "<line x1=\"{:.2}\" y1=\"{:.2}\" x2=\"{:.2}\" y2=\"{:.2}\" stroke=\"{col}\" stroke-opacity=\"{op:.3}\" stroke-width=\"{w}\" stroke-linecap=\"round\"/>\n",
                    a.x, a.y, b.x, b.y
                ));
            }
            Prim::Path { pts: v, w, c, dashed } => {
                let (col, op) = svg_color(*c);
                let dash = if *dashed { " stroke-dasharray=\"6 4\"" } else { "" };
                o.push_str(&format!(
                    "<polyline points=\"{}\" fill=\"none\" stroke=\"{col}\" stroke-opacity=\"{op:.3}\" stroke-width=\"{w}\" stroke-linejoin=\"round\"{dash}/>\n",
                    pts(v)
                ));
            }
            Prim::Poly { pts: v, fill } => {
                let (col, op) = svg_color(*fill);
                o.push_str(&format!("<polygon points=\"{}\" fill=\"{col}\" fill-opacity=\"{op:.3}\"/>\n", pts(v)));
            }
            Prim::Circle { c, r, fill, stroke } => {
                let (fc, fo) = svg_color(*fill);
                let (sc, so) = svg_color(stroke.color);
                o.push_str(&format!(
                    "<circle cx=\"{:.2}\" cy=\"{:.2}\" r=\"{r}\" fill=\"{fc}\" fill-opacity=\"{fo:.3}\" stroke=\"{sc}\" stroke-opacity=\"{so:.3}\" stroke-width=\"{}\"/>\n",
                    c.x, c.y, stroke.width
                ));
            }
            Prim::Text { pos, text, size, color, anchor, .. } => {
                let (col, op) = svg_color(*color);
                let ta = match anchor.x() {
                    egui::Align::Min => "start",
                    egui::Align::Center => "middle",
                    egui::Align::Max => "end",
                };
                let dy = match anchor.y() {
                    egui::Align::Min => 0.8 * size,
                    egui::Align::Center => 0.35 * size,
                    egui::Align::Max => 0.0,
                };
                o.push_str(&format!(
                    "<text x=\"{:.2}\" y=\"{:.2}\" font-size=\"{size}\" fill=\"{col}\" fill-opacity=\"{op:.3}\" text-anchor=\"{ta}\">{}</text>\n",
                    pos.x,
                    pos.y + dy,
                    esc(text)
                ));
            }
        }
    }
    o.push_str("</svg>\n");
    o
}

// ------------------------------------------------------------------ options d'affichage

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Diagram {
    None,
    N,
    T2,
    T3,
    Mt,
    Mf2,
    Mf3,
}

impl Diagram {
    pub fn component(&self) -> Option<usize> {
        match self {
            Diagram::None => None,
            Diagram::N => Some(0),
            Diagram::T2 => Some(1),
            Diagram::T3 => Some(2),
            Diagram::Mt => Some(3),
            Diagram::Mf2 => Some(4),
            Diagram::Mf3 => Some(5),
        }
    }
}

/// Couche de résultats affichée dans la vue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layer {
    Structure,
    Deformee,
    N,
    T2,
    T3,
    Mt,
    Mf2,
    Mf3,
    /// Mode d'instabilité (flambement, déversement).
    Instab,
    /// Mode de vibration à vide.
    Vibration,
    /// Mode de vibration sous charge.
    VibLoaded,
}

impl Layer {
    pub fn is_mode(&self) -> bool {
        matches!(self, Layer::Instab | Layer::Vibration | Layer::VibLoaded)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Display {
    pub node_ids: bool,
    pub beam_ids: bool,
    pub supports: bool,
    pub loads: bool,
    pub local_axes: bool,
    pub grid: bool,
    pub layer: Layer,
    /// Multiplicateur appliqué à l'amplification automatique de la déformée.
    pub deform_mult: f64,
    pub diagram_mult: f64,
    pub values: bool,
    pub mode_instab: usize,
    pub mode_vib: usize,
    pub mode_loaded: usize,
    pub mode_amp: f64,
    pub animate: bool,
    /// Nervures montrant la rotation de torsion des sections dans les modes.
    pub ribs: bool,
}

impl Display {
    pub fn deformed(&self) -> bool {
        self.layer == Layer::Deformee
    }
    /// Indice du mode affiché pour la couche modale courante.
    pub fn mode_index(&self) -> usize {
        match self.layer {
            Layer::Vibration => self.mode_vib,
            Layer::VibLoaded => self.mode_loaded,
            _ => self.mode_instab,
        }
    }
    pub fn mode_index_mut(&mut self) -> &mut usize {
        match self.layer {
            Layer::Vibration => &mut self.mode_vib,
            Layer::VibLoaded => &mut self.mode_loaded,
            _ => &mut self.mode_instab,
        }
    }
    pub fn diagram(&self) -> Diagram {
        match self.layer {
            Layer::N => Diagram::N,
            Layer::T2 => Diagram::T2,
            Layer::T3 => Diagram::T3,
            Layer::Mt => Diagram::Mt,
            Layer::Mf2 => Diagram::Mf2,
            Layer::Mf3 => Diagram::Mf3,
            _ => Diagram::None,
        }
    }
}

impl Default for Display {
    fn default() -> Self {
        Display {
            node_ids: true,
            beam_ids: true,
            supports: true,
            loads: true,
            local_axes: false,
            grid: true,
            layer: Layer::Deformee,
            deform_mult: 1.0,
            diagram_mult: 1.0,
            values: true,
            mode_instab: 0,
            mode_vib: 0,
            mode_loaded: 0,
            mode_amp: 1.0,
            animate: true,
            ribs: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pick {
    Node(usize),
    Beam(usize),
}

pub struct Palette {
    pub bg: Color32,
    pub beam: Color32,
    pub node: Color32,
    pub text: Color32,
    pub label_bg: Color32,
    pub support: Color32,
    pub load: Color32,
    pub deformed: Color32,
    pub mode: Color32,
    pub select: Color32,
    pub hover: Color32,
    pub pos: Color32,
    pub neg: Color32,
    pub pos_line: Color32,
    pub neg_line: Color32,
    pub grid: Color32,
}

impl Palette {
    pub fn new(dark: bool) -> Self {
        let t = crate::theme::theme(dark);
        if dark {
            Palette {
                bg: t.view_bottom,
                beam: Color32::from_rgb(214, 220, 232),
                node: Color32::from_rgb(214, 220, 232),
                text: t.text,
                label_bg: Color32::from_rgba_unmultiplied(30, 34, 42, 225),
                support: Color32::from_rgb(52, 211, 153),
                load: Color32::from_rgb(251, 113, 133),
                deformed: Color32::from_rgb(56, 189, 248),
                mode: Color32::from_rgb(192, 132, 252),
                select: t.accent,
                hover: t.accent.gamma_multiply(0.7),
                pos: Color32::from_rgba_unmultiplied(56, 189, 248, 60),
                neg: Color32::from_rgba_unmultiplied(251, 146, 60, 60),
                pos_line: Color32::from_rgb(56, 189, 248),
                neg_line: Color32::from_rgb(251, 146, 60),
                grid: t.grid,
            }
        } else {
            Palette {
                bg: t.view_bottom,
                beam: Color32::from_rgb(30, 41, 59),
                node: Color32::from_rgb(30, 41, 59),
                text: t.text,
                label_bg: Color32::from_rgba_unmultiplied(255, 255, 255, 230),
                support: Color32::from_rgb(5, 150, 105),
                load: Color32::from_rgb(225, 29, 72),
                deformed: Color32::from_rgb(2, 132, 199),
                mode: Color32::from_rgb(147, 51, 234),
                select: t.accent,
                hover: t.accent.gamma_multiply(0.7),
                pos: Color32::from_rgba_unmultiplied(2, 132, 199, 42),
                neg: Color32::from_rgba_unmultiplied(234, 88, 12, 42),
                pos_line: Color32::from_rgb(2, 132, 199),
                neg_line: Color32::from_rgb(234, 88, 12),
                grid: t.grid,
            }
        }
    }
}

/// Pas « rond » (1, 2, 5 × 10ⁿ) proche de `x`.
pub fn nice_step(x: f64) -> f64 {
    if !(x > 0.0) {
        return 1.0;
    }
    let e = 10f64.powf(x.log10().floor());
    let f = x / e;
    let m = if f < 1.5 { 1.0 } else if f < 3.5 { 2.0 } else if f < 7.5 { 5.0 } else { 10.0 };
    m * e
}

/// Données nécessaires au dessin.
pub struct SceneInput<'a> {
    pub model: &'a Model,
    pub results: Option<&'a StaticResults>,
    pub buckling: Option<&'a BucklingResults>,
    pub vibrations: Option<&'a VibrationResults>,
    pub loaded: Option<&'a VibrationResults>,
    pub disp: &'a Display,
    pub selection: Option<Pick>,
    pub hover: Option<Pick>,
    pub pending_beam_start: Option<usize>,
    pub threshold: f64,
    pub time: f64,
    pub dark: bool,
}

impl SceneInput<'_> {
    /// Discrétisation et mode à dessiner pour la couche courante.
    pub fn current_mode(&self) -> Option<(&Discretisation, &Mode)> {
        let k = self.disp.mode_index();
        match self.disp.layer {
            Layer::Instab => self.buckling.and_then(|b| b.modes.get(k).map(|md| (&b.disc, md))),
            Layer::Vibration => self.vibrations.and_then(|v| v.modes.get(k).map(|md| (&v.disc, md))),
            Layer::VibLoaded => self.loaded.and_then(|v| v.modes.get(k).map(|md| (&v.disc, md))),
            _ => None,
        }
    }
}

pub fn fmt4(v: f64) -> String {
    if v == 0.0 {
        return "0".into();
    }
    let a = v.abs();
    if (1e-3..1e5).contains(&a) {
        let digits = (3 - a.log10().floor() as i32).max(0) as usize;
        let s = format!("{:.*}", digits, v);
        if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s }
    } else {
        report::fmt(v, 0.0)
    }
}

fn arrow(prims: &mut Vec<Prim>, tail: Pos2, head: Pos2, c: Color32, w: f32) {
    prims.push(Prim::Line { a: tail, b: head, w, c });
    let d = head - tail;
    let len = d.length();
    if len < 1.0 {
        return;
    }
    let u = d / len;
    let n = Vec2::new(-u.y, u.x);
    let h = 9.0f32.min(0.5 * len);
    prims.push(Prim::Poly { pts: vec![head, head - u * h + n * h * 0.45, head - u * h - n * h * 0.45], fill: c });
}

/// Facteur d'amplification automatique de la déformée (déplacement max ➡ 8 % de la taille).
pub fn auto_deform_scale(m: &Model, r: &StaticResults) -> f64 {
    let mut umax = 0.0f64;
    for b in &r.beams {
        for j in 0..=10 {
            let u = b.global_displacement(b.length * j as f64 / 10.0);
            umax = umax.max(frame::norm(u));
        }
    }
    if umax <= 0.0 { 1.0 } else { 0.08 * m.scale() / umax }
}

/// Valeur maximale (en valeur absolue) d'un effort sur toute la structure.
pub fn max_internal(r: &StaticResults, k: usize) -> f64 {
    let mut m = 0.0f64;
    for b in &r.beams {
        for j in 0..=40 {
            m = m.max(b.internal(b.length * j as f64 / 40.0).get(k).abs());
        }
        for e in b.span_extrema() {
            m = m.max(e.value.abs());
        }
    }
    m
}

pub fn build_scene(inp: &SceneInput, cam: &Camera, rect: Rect) -> Vec<Prim> {
    let m = inp.model;
    let pal = Palette::new(inp.dark);
    let disp = inp.disp;
    let mut prims = Vec::new();
    let proj = |p: V3| cam.project(rect, p);
    let scale = m.scale();
    let valid_nodes = |b: &Beam| b.a < m.nodes.len() && b.b < m.nodes.len() && b.a != b.b;

    // --- grille de référence (plan OXY pour un problème plan, plan horizontal sinon)
    if disp.grid && !m.nodes.is_empty() {
        let mut lo = [f64::INFINITY; 3];
        let mut hi = [f64::NEG_INFINITY; 3];
        for n in &m.nodes {
            for k in 0..3 {
                lo[k] = lo[k].min(n.pos()[k]);
                hi[k] = hi[k].max(n.pos()[k]);
            }
        }
        let step = nice_step(scale / 10.0);
        let planar = m.is_planar_xy();
        // axes du plan de grille : (a, b) et coordonnée fixe
        let (ia, ib, ic, fixed) = if planar { (0, 1, 2, 0.0) } else { (0, 2, 1, lo[1]) };
        let pad = 0.25 * scale;
        let a0 = ((lo[ia] - pad) / step).floor() * step;
        let a1 = ((hi[ia] + pad) / step).ceil() * step;
        let b0 = ((lo[ib] - pad) / step).floor() * step;
        let b1 = ((hi[ib] + pad) / step).ceil() * step;
        let pt = |a: f64, b: f64| {
            let mut p = [0.0; 3];
            p[ia] = a;
            p[ib] = b;
            p[ic] = fixed;
            proj(p)
        };
        let na = ((a1 - a0) / step).round() as i64;
        let nb = ((b1 - b0) / step).round() as i64;
        if na <= 200 && nb <= 200 {
            for i in 0..=na {
                let a = a0 + i as f64 * step;
                let strong = (a / step).round() as i64 % 5 == 0;
                let c = if strong { pal.grid.gamma_multiply(1.8) } else { pal.grid };
                prims.push(Prim::Line { a: pt(a, b0), b: pt(a, b1), w: 1.0, c });
            }
            for j in 0..=nb {
                let b = b0 + j as f64 * step;
                let strong = (b / step).round() as i64 % 5 == 0;
                let c = if strong { pal.grid.gamma_multiply(1.8) } else { pal.grid };
                prims.push(Prim::Line { a: pt(a0, b), b: pt(a1, b), w: 1.0, c });
            }
        }
    }

    // --- diagrammes d'efforts
    if let (Some(r), Some(k)) = (inp.results, disp.diagram().component()) {
        let vmax = max_internal(r, k);
        if vmax > inp.threshold {
            let world = 0.08 * scale * disp.diagram_mult / vmax;
            for (bi, b) in r.beams.iter().enumerate() {
                if bi >= m.beams.len() {
                    break;
                }
                // direction de report : N, T2, Mt ➡ x2 ; T3, Mf2 ➡ x3 ; Mf3 ➡ −x2 (côté des fibres tendues)
                let dir = match k {
                    2 | 4 => b.axes[2],
                    5 => frame::scale(b.axes[1], -1.0),
                    _ => b.axes[1],
                };
                let n = 40;
                let pts: Vec<(f64, f64)> = (0..=n)
                    .map(|j| {
                        let s = b.length * j as f64 / n as f64;
                        (s, b.internal(s).get(k))
                    })
                    .collect();
                let base = |s: f64| proj(b.point(s));
                let tip = |s: f64, v: f64| proj(frame::add(b.point(s), frame::scale(dir, v * world)));
                let mut outline = Vec::new();
                for w in pts.windows(2) {
                    let ((s0, v0), (s1, v1)) = (w[0], w[1]);
                    let col = |v: f64| if v >= 0.0 { pal.pos } else { pal.neg };
                    if v0 * v1 < 0.0 {
                        let sz = s0 + (s1 - s0) * v0 / (v0 - v1);
                        prims.push(Prim::Poly { pts: vec![base(s0), tip(s0, v0), base(sz)], fill: col(v0) });
                        prims.push(Prim::Poly { pts: vec![base(sz), tip(s1, v1), base(s1)], fill: col(v1) });
                    } else {
                        let v = if v0.abs() > v1.abs() { v0 } else { v1 };
                        prims.push(Prim::Poly { pts: vec![base(s0), tip(s0, v0), tip(s1, v1), base(s1)], fill: col(v) });
                    }
                    outline.push((tip(s0, v0), v0));
                }
                let (sl, vl) = *pts.last().unwrap();
                outline.push((tip(sl, vl), vl));
                for w in outline.windows(2) {
                    let c = if w[0].1 + w[1].1 >= 0.0 { pal.pos_line } else { pal.neg_line };
                    prims.push(Prim::Line { a: w[0].0, b: w[1].0, w: 1.6, c });
                }
                // traits de rappel aux extrémités
                prims.push(Prim::Line { a: base(0.0), b: tip(0.0, pts[0].1), w: 1.0, c: if pts[0].1 >= 0.0 { pal.pos_line } else { pal.neg_line } });
                prims.push(Prim::Line { a: base(sl), b: tip(sl, vl), w: 1.0, c: if vl >= 0.0 { pal.pos_line } else { pal.neg_line } });
                if disp.values {
                    let mut marks = vec![(0.0, pts[0].1), (sl, vl)];
                    for e in b.span_extrema().iter().filter(|e| e.component == k) {
                        marks.push((e.s, e.value));
                    }
                    for (s, v) in marks {
                        if v.abs() > inp.threshold.max(1e-6 * vmax) {
                            let p = tip(s, v);
                            prims.push(Prim::Text {
                                pos: p,
                                text: fmt4(v),
                                size: 12.0,
                                color: pal.text,
                                anchor: Align2::CENTER_CENTER,
                                bg: Some(pal.label_bg),
                            });
                        }
                    }
                }
            }
        }
    }

    // --- poutres
    for (i, b) in m.beams.iter().enumerate() {
        if !valid_nodes(b) {
            continue;
        }
        let (pa, pb) = (proj(m.nodes[b.a].pos()), proj(m.nodes[b.b].pos()));
        let selected = inp.selection == Some(Pick::Beam(i));
        let hovered = inp.hover == Some(Pick::Beam(i));
        if selected || hovered {
            let c = if selected { pal.select } else { pal.hover };
            prims.push(Prim::Line { a: pa, b: pb, w: 9.0, c: c.gamma_multiply(0.35) });
        }
        prims.push(Prim::Line { a: pa, b: pb, w: 3.0, c: if selected { pal.select } else { pal.beam } });
    }

    // --- déformée
    if let (true, Some(r)) = (disp.deformed(), inp.results) {
        let k = auto_deform_scale(m, r) * disp.deform_mult;
        for b in r.beams.iter() {
            let n = 24;
            let pts: Vec<Pos2> = (0..=n)
                .map(|j| {
                    let s = b.length * j as f64 / n as f64;
                    proj(frame::add(b.point(s), frame::scale(b.global_displacement(s), k)))
                })
                .collect();
            prims.push(Prim::Path { pts, w: 2.2, c: pal.deformed, dashed: false });
        }
        for (i, n) in m.nodes.iter().enumerate() {
            if i < r.displacements.len() {
                let d = r.displacements[i];
                let p = proj(frame::add(n.pos(), frame::scale([d[0], d[1], d[2]], k)));
                prims.push(Prim::Circle { c: p, r: 2.5, fill: pal.deformed, stroke: Stroke::NONE });
            }
        }
    }

    // --- mode propre (instabilité ou vibration)
    if let Some((disc, md)) = inp.current_mode() {
        // instabilité : déformée fixe (équilibre voisin) ; vibration : oscillation animée
        let wave = if disp.animate && disp.layer != Layer::Instab { (inp.time * 2.5).sin() } else { 1.0 };
        let amp = 0.07 * scale * disp.mode_amp * wave;
        for (bi, subs) in disc.sub_beams.iter().enumerate() {
            if bi >= m.beams.len() || subs.is_empty() || !valid_nodes(&m.beams[bi]) {
                continue;
            }
            let per_sub = 4;
            let shape = disc.shape_along(&md.shape, bi, per_sub);
            let b = &m.beams[bi];
            let (pa, pb) = (m.nodes[b.a].pos(), m.nodes[b.b].pos());
            let n = shape.len() - 1;
            let at = |j: usize| {
                let t = j as f64 / n as f64;
                let p = frame::add(pa, frame::scale(frame::sub(pb, pa), t));
                frame::add(p, frame::scale(shape[j], amp))
            };
            let pts: Vec<Pos2> = (0..=n).map(|j| proj(at(j))).collect();
            // rotation de torsion : nervure selon x2 tournée de θ1 autour de x1
            if disp.ribs {
                let twist = disc.twist_along(&md.shape, bi, per_sub);
                let tmax = twist.iter().fold(0.0f64, |a, &v| a.max(v.abs()));
                if tmax * amp.abs() > 1e-3 {
                    let axes = frame::local_axes(pa, pb, b.psi_deg);
                    let half = 0.025 * scale;
                    let step = (n / 16).max(1);
                    for j in (0..=n).step_by(step) {
                        let th = (twist[j] * amp).clamp(-1.2, 1.2);
                        let dir = frame::add(frame::scale(axes[1], th.cos()), frame::scale(axes[2], th.sin()));
                        let c = at(j);
                        prims.push(Prim::Line {
                            a: proj(frame::add(c, frame::scale(dir, -half))),
                            b: proj(frame::add(c, frame::scale(dir, half))),
                            w: 1.6,
                            c: pal.mode.gamma_multiply(0.75),
                        });
                    }
                }
            }
            prims.push(Prim::Path { pts, w: 2.4, c: pal.mode, dashed: false });
        }
    }

    // --- repères locaux
    if disp.local_axes {
        for b in m.beams.iter().filter(|b| valid_nodes(b)) {
            let (pa, pb) = (m.nodes[b.a].pos(), m.nodes[b.b].pos());
            let axes = frame::local_axes(pa, pb, b.psi_deg);
            let mid = frame::scale(frame::add(pa, pb), 0.5);
            let len = 0.07 * scale;
            let cols = [Color32::from_rgb(230, 70, 60), Color32::from_rgb(40, 170, 80), Color32::from_rgb(50, 110, 240)];
            for k in 0..3 {
                let tip = proj(frame::add(mid, frame::scale(axes[k], len)));
                arrow(&mut prims, proj(mid), tip, cols[k], 1.8);
                prims.push(Prim::Text {
                    pos: tip + (tip - proj(mid)).normalized() * 9.0,
                    text: format!("x{}", k + 1),
                    size: 11.0,
                    color: cols[k],
                    anchor: Align2::CENTER_CENTER,
                    bg: None,
                });
            }
        }
    }

    // --- charges
    if disp.loads && inp.results.is_none_or(|r| r.self_weight != SelfWeight::Only) {
        // forces nodales
        let fmax = m
            .loads
            .nodal
            .iter()
            .map(|l| frame::norm([l.values[0], l.values[1], l.values[2]]))
            .fold(0.0, f64::max);
        for l in &m.loads.nodal {
            if l.node >= m.nodes.len() {
                continue;
            }
            let p = proj(m.nodes[l.node].pos());
            let f = [l.values[0], l.values[1], l.values[2]];
            let fn_ = frame::norm(f);
            if fn_ > 0.0 {
                let sd = cam.screen_dir(frame::scale(f, 1.0 / fn_));
                let len = 28.0 + 32.0 * (fn_ / fmax) as f32;
                if sd.length() > 0.05 {
                    let u = sd.normalized();
                    let tail = p - u * (len + 6.0);
                    arrow(&mut prims, tail, p - u * 6.0, pal.load, 2.2);
                    prims.push(Prim::Text {
                        pos: tail - u * 4.0,
                        text: format!("{} {}", fmt4(fn_), m.units.force),
                        size: 12.0,
                        color: pal.load,
                        anchor: Align2::CENTER_CENTER,
                        bg: Some(pal.label_bg),
                    });
                } else {
                    prims.push(Prim::Circle { c: p, r: 9.0, fill: Color32::TRANSPARENT, stroke: Stroke::new(2.0_f32, pal.load) });
                }
            }
            let c = [l.values[3], l.values[4], l.values[5]];
            let cn = frame::norm(c);
            if cn > 0.0 {
                // couple : double flèche (représentation vectorielle) + arc
                let sd = cam.screen_dir(frame::scale(c, 1.0 / cn));
                let col = pal.load.gamma_multiply(0.85);
                if sd.length() > 0.2 {
                    let u = sd.normalized();
                    arrow(&mut prims, p + u * 8.0, p + u * 44.0, col, 2.0);
                    arrow(&mut prims, p + u * 8.0, p + u * 36.0, col, 2.0);
                }
                // arc dans le plan de l'écran pour la composante normale à l'écran
                let (_, _, fwd) = cam.basis();
                let cz = frame::dot(c, fwd);
                let arc: Vec<Pos2> = (0..=20)
                    .map(|j| {
                        let a = std::f32::consts::PI * (0.15 + 1.4 * j as f32 / 20.0);
                        p + Vec2::new(a.cos(), -a.sin()) * 18.0
                    })
                    .collect();
                if cz.abs() > 1e-9 * cn {
                    let head = if cz > 0.0 { arc[arc.len() - 1] } else { arc[0] };
                    let prev = if cz > 0.0 { arc[arc.len() - 2] } else { arc[1] };
                    prims.push(Prim::Path { pts: arc.clone(), w: 2.0, c: col, dashed: false });
                    arrow(&mut prims, prev, head, col, 2.0);
                }
                prims.push(Prim::Text {
                    pos: p + Vec2::new(22.0, -22.0),
                    text: format!("{} {}·{}", fmt4(cn), m.units.force, m.units.length),
                    size: 12.0,
                    color: col,
                    anchor: Align2::LEFT_BOTTOM,
                    bg: Some(pal.label_bg),
                });
            }
        }
        // charges réparties
        let qmax = m
            .loads
            .distributed
            .iter()
            .flat_map(|d| [frame::norm(d.start), frame::norm(d.end)])
            .fold(0.0, f64::max);
        for d in &m.loads.distributed {
            if d.beam >= m.beams.len() || !valid_nodes(&m.beams[d.beam]) || qmax <= 0.0 {
                continue;
            }
            let b = &m.beams[d.beam];
            let (pa, pb) = (m.nodes[b.a].pos(), m.nodes[b.b].pos());
            let axes = frame::local_axes(pa, pb, b.psi_deg);
            let n = 8;
            let mut tails = Vec::new();
            let col = pal.load.gamma_multiply(0.8);
            for j in 0..=n {
                let t = j as f64 / n as f64;
                let q: V3 = std::array::from_fn(|k| d.start[k] + t * (d.end[k] - d.start[k]));
                let qg = frame::to_global(&axes, q);
                let p = proj(frame::add(pa, frame::scale(frame::sub(pb, pa), t)));
                let qn = frame::norm(qg);
                let sd = cam.screen_dir(qg);
                if qn > 0.0 && sd.length() as f64 > 1e-9 * qn {
                    let len = (42.0 * qn / qmax) as f32;
                    let u = sd / (qn as f32);
                    let tail = p - u * len;
                    if len > 4.0 {
                        arrow(&mut prims, tail, p, col, 1.4);
                    }
                    tails.push(tail);
                } else {
                    tails.push(p);
                }
            }
            prims.push(Prim::Path { pts: tails.clone(), w: 1.4, c: col, dashed: false });
            let mid = tails[n / 2];
            let lab = if d.start == d.end {
                format!("p = {}", fmt4(frame::norm(d.start)))
            } else {
                format!("p : {} ➡ {}", fmt4(frame::norm(d.start)), fmt4(frame::norm(d.end)))
            };
            prims.push(Prim::Text { pos: mid + Vec2::new(0.0, -8.0), text: lab, size: 11.0, color: col, anchor: Align2::CENTER_BOTTOM, bg: Some(pal.label_bg) });
        }
    }

    // --- liaisons
    if disp.supports {
        for n in &m.nodes {
            if !n.is_supported() {
                continue;
            }
            draw_support(&mut prims, cam, rect, n, &pal, m.units.length.as_str());
        }
    }

    // --- articulations internes : rond creux sur la poutre, au ras du nœud (rotation de flexion libérée)
    for b in m.beams.iter().filter(|b| valid_nodes(b)) {
        let (pa, pb) = (proj(m.nodes[b.a].pos()), proj(m.nodes[b.b].pos()));
        let len = (pb - pa).length();
        if len < 30.0 {
            continue;
        }
        let u = (pb - pa) / len;
        for (end, p0, dir) in [(0usize, pa, u), (1, pb, -u)] {
            let rel = b.releases[end];
            if rel[4] || rel[5] {
                prims.push(Prim::Circle { c: p0 + dir * 9.0, r: 4.2, fill: pal.bg, stroke: Stroke::new(1.8_f32, pal.beam) });
            }
        }
    }

    // --- nœuds : point plein = assemblage rigide ; le rond creux est réservé aux articulations
    let show_supports = disp.supports;
    for (i, n) in m.nodes.iter().enumerate() {
        let p = proj(n.pos());
        let selected = inp.selection == Some(Pick::Node(i)) || inp.pending_beam_start == Some(i);
        let hovered = inp.hover == Some(Pick::Node(i));
        if selected || hovered {
            let c = if selected { pal.select } else { pal.hover };
            prims.push(Prim::Circle { c: p, r: 10.0, fill: c.gamma_multiply(0.25), stroke: Stroke::new(1.5_f32, c) });
        }
        let pinned = show_supports && support_hinge(n);
        if !pinned {
            prims.push(Prim::Circle { c: p, r: 3.6, fill: if selected { pal.select } else { pal.node }, stroke: Stroke::NONE });
        }
    }

    // --- numéros
    if disp.beam_ids {
        for (i, b) in m.beams.iter().enumerate() {
            if !valid_nodes(b) {
                continue;
            }
            let (pa, pb) = (proj(m.nodes[b.a].pos()), proj(m.nodes[b.b].pos()));
            let mid = pa + (pb - pa) * 0.5;
            let d = pb - pa;
            let nrm = if d.length() > 1.0 { Vec2::new(d.y, -d.x).normalized() } else { Vec2::new(0.0, -1.0) };
            prims.push(Prim::Text {
                pos: mid + nrm * 12.0,
                text: format!("({})", i + 1),
                size: 11.5,
                color: pal.text.gamma_multiply(0.75),
                anchor: Align2::CENTER_CENTER,
                bg: None,
            });
        }
    }
    if disp.node_ids {
        for (i, n) in m.nodes.iter().enumerate() {
            let p = proj(n.pos());
            prims.push(Prim::Text {
                pos: p + Vec2::new(7.0, -7.0),
                text: format!("{}", i + 1),
                size: 13.0,
                color: pal.text,
                anchor: Align2::LEFT_BOTTOM,
                bg: Some(pal.label_bg),
            });
        }
    }

    // --- trièdre global
    let o = Pos2::new(rect.min.x + 46.0, rect.max.y - 46.0);
    let cols = [Color32::from_rgb(230, 70, 60), Color32::from_rgb(40, 170, 80), Color32::from_rgb(50, 110, 240)];
    for (k, name) in ["X", "Y", "Z"].iter().enumerate() {
        let mut v = [0.0; 3];
        v[k] = 1.0;
        let d = cam.screen_dir(v) * 32.0;
        if d.length() > 2.0 {
            arrow(&mut prims, o, o + d, cols[k], 2.0);
            prims.push(Prim::Text { pos: o + d * 1.3, text: name.to_string(), size: 12.0, color: cols[k], anchor: Align2::CENTER_CENTER, bg: None });
        } else {
            prims.push(Prim::Circle { c: o, r: 4.0, fill: cols[k], stroke: Stroke::NONE });
            prims.push(Prim::Text { pos: o + Vec2::new(8.0, 8.0), text: name.to_string(), size: 12.0, color: cols[k], anchor: Align2::LEFT_TOP, bg: None });
        }
    }

    prims
}

/// Appui libre en rotation (au moins une rotation non bloquée) : dessiné avec un rond creux.
pub fn support_hinge(n: &Node) -> bool {
    n.is_supported() && n.restraint[3..].iter().any(|r| r.is_none())
}

/// Libellé lisible d'une liaison non standard : ddl libres (ou bloqués s'ils sont moins nombreux).
pub fn restraint_label(r: &[Option<f64>; 6]) -> String {
    let free: Vec<&str> = (0..6).filter(|&k| r[k].is_none()).map(|k| DOF_NAMES[k]).collect();
    let fixed: Vec<String> = (0..6)
        .filter_map(|k| match r[k] {
            Some(v) if v != 0.0 => Some(format!("{}=δ", DOF_NAMES[k])),
            Some(_) => Some(DOF_NAMES[k].to_string()),
            None => None,
        })
        .collect();
    if free.len() <= fixed.len() {
        format!("libre : {}", free.join(" "))
    } else {
        format!("bloqué : {}", fixed.join(" "))
    }
}

fn draw_support(prims: &mut Vec<Prim>, cam: &Camera, rect: Rect, n: &Node, pal: &Palette, _unit: &str) {
    let p = cam.project(rect, n.pos());
    let kind = SupportKind::classify(&n.restraint);
    let c = pal.support;
    // direction « vers le support »
    let world_dir: V3 = match kind {
        SupportKind::AppuiPlanOYZ => [-1.0, 0.0, 0.0],
        SupportKind::AppuiPlanOXY => [0.0, 0.0, -1.0],
        _ => [0.0, -1.0, 0.0],
    };
    let mut down = cam.screen_dir(world_dir);
    if down.length() < 0.25 {
        down = Vec2::new(0.0, 1.0);
    }
    let down = down.normalized();
    let side = Vec2::new(-down.y, down.x);
    let hatch = |prims: &mut Vec<Prim>, base: Pos2, half: f32| {
        prims.push(Prim::Line { a: base - side * half, b: base + side * half, w: 2.0, c });
        for k in 0..5 {
            let t = -half + 2.0 * half * (k as f32 + 0.5) / 5.0;
            let a = base + side * t;
            prims.push(Prim::Line { a, b: a + down * 6.0 - side * 5.0, w: 1.2, c });
        }
    };
    match kind {
        SupportKind::Encastrement => {
            let base = p + down * 3.0;
            prims.push(Prim::Line { a: base - side * 14.0, b: base + side * 14.0, w: 3.5, c });
            hatch(prims, base + down * 1.5, 14.0);
        }
        SupportKind::ArticulationOX | SupportKind::ArticulationOY | SupportKind::ArticulationOZ | SupportKind::Rotule3D => {
            let h = 16.0;
            let tri = [p + down * 4.0, p + down * h + side * 10.0, p + down * h - side * 10.0];
            prims.push(Prim::Path { pts: vec![tri[0], tri[1], tri[2], tri[0]], w: 2.0, c, dashed: false });
            hatch(prims, p + down * h, 14.0);
            prims.push(Prim::Circle { c: p, r: 5.0, fill: pal.bg, stroke: Stroke::new(2.0_f32, c) });
            if kind == SupportKind::Rotule3D {
                prims.push(Prim::Circle { c: p, r: 8.0, fill: Color32::TRANSPARENT, stroke: Stroke::new(1.2_f32, c) });
            }
        }
        SupportKind::AppuiPlanOXY | SupportKind::AppuiPlanOYZ | SupportKind::AppuiPlanOXZ => {
            prims.push(Prim::Circle { c: p, r: 5.0, fill: pal.bg, stroke: Stroke::new(2.0_f32, c) });
            let h = 14.0;
            let tri = [p + down * 4.0, p + down * h + side * 9.0, p + down * h - side * 9.0];
            prims.push(Prim::Path { pts: vec![tri[0], tri[1], tri[2], tri[0]], w: 2.0, c, dashed: false });
            for s in [-6.0, 0.0, 6.0] {
                prims.push(Prim::Circle { c: p + down * (h + 3.5) + side * s, r: 2.6, fill: Color32::TRANSPARENT, stroke: Stroke::new(1.4_f32, c) });
            }
            hatch(prims, p + down * (h + 7.0), 14.0);
        }
        _ => {
            // liaison non standard : losange + ddl en clair ; rond creux si une rotation est libre
            if support_hinge(n) {
                prims.push(Prim::Circle { c: p, r: 5.0, fill: pal.bg, stroke: Stroke::new(2.0_f32, c) });
            }
            let q = p + down * 14.0;
            prims.push(Prim::Poly { pts: vec![q - side * 6.0, q - down * 6.0, q + side * 6.0, q + down * 6.0], fill: c });
            let label = restraint_label(&n.restraint);
            prims.push(Prim::Text { pos: q + down * 10.0, text: label, size: 11.0, color: c, anchor: Align2::CENTER_CENTER, bg: Some(pal.label_bg) });
        }
    }
    if n.restraint.iter().any(|r| matches!(r, Some(v) if *v != 0.0)) && kind != SupportKind::NonStandard {
        prims.push(Prim::Text { pos: p + down * 30.0, text: "δ imposé".into(), size: 11.0, color: c, anchor: Align2::CENTER_CENTER, bg: Some(pal.label_bg) });
    }
}

/// Objet le plus proche du pointeur.
pub fn pick(m: &Model, cam: &Camera, rect: Rect, pos: Pos2) -> Option<Pick> {
    let mut best: Option<(f32, Pick)> = None;
    for (i, n) in m.nodes.iter().enumerate() {
        let d = cam.project(rect, n.pos()).distance(pos);
        if d < 10.0 && best.is_none_or(|(bd, _)| d < bd) {
            best = Some((d, Pick::Node(i)));
        }
    }
    if best.is_some() {
        return best.map(|b| b.1);
    }
    for (i, b) in m.beams.iter().enumerate() {
        if b.a >= m.nodes.len() || b.b >= m.nodes.len() {
            continue;
        }
        let (pa, pb) = (cam.project(rect, m.nodes[b.a].pos()), cam.project(rect, m.nodes[b.b].pos()));
        let (d, _) = seg_dist(pa, pb, pos);
        if d < 7.0 && best.is_none_or(|(bd, _)| d < bd) {
            best = Some((d, Pick::Beam(i)));
        }
    }
    best.map(|b| b.1)
}

/// Distance d'un point à un segment et paramètre t ∈ [0, 1] du projeté.
pub fn seg_dist(a: Pos2, b: Pos2, p: Pos2) -> (f32, f32) {
    let ab = b - a;
    let l2 = ab.length_sq();
    let t = if l2 > 0.0 { ((p - a).dot(ab) / l2).clamp(0.0, 1.0) } else { 0.0 };
    ((a + ab * t).distance(p), t)
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{pos2, Rect};

    fn rect() -> Rect {
        Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(800.0, 600.0))
    }

    #[test]
    fn camera_basis_is_orthonormal_for_all_presets() {
        for p in [ViewPreset::FaceXY, ViewPreset::DessusXZ, ViewPreset::CoteYZ, ViewPreset::Iso] {
            let mut c = Camera::default();
            c.preset(p);
            let (r, u, f) = c.basis();
            for (a, b) in [(r, u), (u, f), (r, f)] {
                assert!(frame::dot(a, b).abs() < 1e-12);
            }
            for v in [r, u, f] {
                assert!((frame::norm(v) - 1.0).abs() < 1e-12);
            }
        }
    }

    #[test]
    fn face_view_maps_x_right_and_y_up() {
        let mut c = Camera::default();
        c.preset(ViewPreset::FaceXY);
        let o = c.project(rect(), [0.0; 3]);
        let px = c.project(rect(), [1.0, 0.0, 0.0]);
        let py = c.project(rect(), [0.0, 1.0, 0.0]);
        assert!(px.x > o.x && (px.y - o.y).abs() < 1e-4);
        assert!(py.y < o.y && (py.x - o.x).abs() < 1e-4);
    }

    #[test]
    fn restraint_labels_are_readable() {
        let f = Some(0.0);
        assert_eq!(restraint_label(&[None, f, f, f, f, None]), "libre : UX WZ");
        assert_eq!(restraint_label(&[f, None, None, None, None, None]), "bloqué : UX");
        assert_eq!(restraint_label(&[Some(2.0), None, None, None, None, None]), "bloqué : UX=δ");
        // rond creux (articulation) seulement si une rotation est libre
        let mut n = Node::new(0.0, 0.0, 0.0);
        n.restraint = [f; 6];
        assert!(!support_hinge(&n));
        n.restraint[5] = None;
        assert!(support_hinge(&n));
        assert!(!support_hinge(&Node::new(0.0, 0.0, 0.0)));
    }

    #[test]
    fn fit_keeps_structure_inside_view() {
        let m = crate::examples::build(8);
        let mut c = Camera::default();
        c.preset(ViewPreset::Iso);
        c.fit(&m, rect());
        for n in &m.nodes {
            let p = c.project(rect(), n.pos());
            assert!(rect().shrink(20.0).contains(p), "{p:?}");
        }
    }

    #[test]
    fn pick_finds_nodes_then_beams() {
        let m = crate::examples::build(5);
        let mut c = Camera::default();
        c.fit(&m, rect());
        let p0 = c.project(rect(), m.nodes[0].pos());
        let p1 = c.project(rect(), m.nodes[1].pos());
        assert_eq!(pick(&m, &c, rect(), p0 + egui::vec2(3.0, 2.0)), Some(Pick::Node(0)));
        let mid = p0 + (p1 - p0) * 0.5;
        assert_eq!(pick(&m, &c, rect(), mid + egui::vec2(0.0, 4.0)), Some(Pick::Beam(0)));
        assert_eq!(pick(&m, &c, rect(), mid + egui::vec2(0.0, 80.0)), None);
    }

    #[test]
    fn scene_and_svg_export() {
        let m = crate::examples::build(0);
        let r = jefbar_core::analysis::solve(&m, SelfWeight::Ignore).unwrap();
        let mut disp = Display::default();
        disp.layer = Layer::Mf3;
        let inp = SceneInput {
            model: &m,
            results: Some(&r),
            buckling: None,
            vibrations: None,
            loaded: None,
            disp: &disp,
            selection: Some(Pick::Beam(0)),
            hover: None,
            pending_beam_start: None,
            threshold: 1e-9,
            time: 0.0,
            dark: false,
        };
        let mut c = Camera::default();
        c.fit(&m, rect());
        let prims = build_scene(&inp, &c, rect());
        assert!(prims.len() > 50);
        let svg = to_svg(&prims, rect(), Color32::WHITE);
        assert!(svg.starts_with("<svg"));
        assert!(svg.contains("<polygon"));
        assert!(svg.contains(">2750<") || svg.contains(">-2750<"), "valeur du moment au nœud 4");
        assert!(svg.trim_end().ends_with("</svg>"));
    }

    #[test]
    fn number_display() {
        assert_eq!(fmt4(1750.0), "1750");
        assert_eq!(fmt4(-3.25114), "-3.251");
        assert_eq!(fmt4(0.000123456), "1.235E-04");
        assert_eq!(fmt4(0.0), "0");
    }
}
