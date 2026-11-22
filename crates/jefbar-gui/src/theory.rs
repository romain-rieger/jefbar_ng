//! Page « Théorie » : affiche directement les parties B (théorie) et C (exemples résolus) de
//! NOTICE.md, intégrée à la compilation (voir `notice`). Les formules `$$ … $$` sont mises en
//! page par le module `math`. Seules les figures sont propres au logiciel : PNG générés par
//! tools/figures_notice à côté des SVG de la notice.

use crate::app::App;
use crate::math;
use crate::notice::{self, Block};
use crate::theme;
use crate::ui;
use eframe::egui::{self, Color32, CornerRadius, FontId, Margin, RichText, Stroke, TextFormat, Ui};
use egui_phosphor::regular as ic;

const ICONS: [&str; 5] = [ic::CHART_BAR, ic::WAVE_SINE, ic::WAVEFORM, ic::CALCULATOR, ic::LIST_BULLETS];

/// Figures de la notice, en PNG (générées par tools/figures_notice).
const FIGURES: [(&str, &[u8]); 9] = [
    ("fig_reperes", include_bytes!("../assets/figures/fig_reperes.png")),
    ("fig_efforts_interieurs", include_bytes!("../assets/figures/fig_efforts_interieurs.png")),
    ("fig_element_hermite", include_bytes!("../assets/figures/fig_element_hermite.png")),
    ("fig_poteau_deforme", include_bytes!("../assets/figures/fig_poteau_deforme.png")),
    ("fig_flambement_cl", include_bytes!("../assets/figures/fig_flambement_cl.png")),
    ("fig_deversement", include_bytes!("../assets/figures/fig_deversement.png")),
    ("fig_exemple_poutre", include_bytes!("../assets/figures/fig_exemple_poutre.png")),
    ("fig_exemple_resultats", include_bytes!("../assets/figures/fig_exemple_resultats.png")),
    ("fig_flambement_ritz", include_bytes!("../assets/figures/fig_flambement_ritz.png")),
];

#[cfg(test)]
pub fn has_figure(name: &str) -> bool {
    FIGURES.iter().any(|(n, _)| *n == name)
}

/// Chapitres analysés une seule fois.
fn chapters() -> &'static [Vec<Block>] {
    static CHAPTERS: std::sync::OnceLock<Vec<Vec<Block>>> = std::sync::OnceLock::new();
    CHAPTERS.get_or_init(|| (0..notice::CHAPTER_BOUNDS.len()).map(|i| notice::parse(notice::chapter(i).unwrap_or(""))).collect())
}

pub fn show(app: &mut App, ui: &mut Ui) {
    let th = ui::t(ui);
    let narrow = ui.available_width() < 520.0;
    let labels: Vec<(usize, String)> = notice::CHAPTER_BOUNDS
        .iter()
        .enumerate()
        .map(|(i, (t, _, _))| (i, if narrow { t.to_string() } else { format!("{}  {t}", ICONS[i]) }))
        .collect();
    let opts: Vec<(usize, &str, &str)> = labels.iter().map(|(i, t)| (*i, t.as_str(), "")).collect();
    let mut page = app.theory_page.min(notice::CHAPTER_BOUNDS.len() - 1);
    ui::segmented(ui, &mut page, &opts, true);
    app.theory_page = page;
    ui.add_space(8.0);
    match chapters().get(page) {
        Some(blocks) if !blocks.is_empty() => render_blocks(ui, blocks, &th, page),
        _ => {
            ui.label(RichText::new("Chapitre introuvable dans NOTICE.md.").color(th.danger));
        }
    }
    zoom_window(ui.ctx(), &th);
}

// ------------------------------------------------------------------ texte

const SIZE: f32 = 13.5;

/// Lettres en exposant absentes des polices : (caractère, lettre affichée en exposant).
const MODIFIERS: [(char, &str); 2] = [('ᵀ', "T"), ('ᴸ', "L")];

/// Texte avec `**gras**`, `*italique*`, `code` ; `\*` = astérisque.
fn rich(text: &str, size: f32, color: Color32, th: &theme::Theme) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::default();
    let (mut bold, mut italic) = (false, false);
    let mut buf = String::new();
    let fmt = |bold: bool, italic: bool, small: bool| {
        let s = if small { size * 0.72 } else { size };
        let font = if bold { theme::semibold(s) } else { FontId::proportional(s) };
        TextFormat {
            font_id: font,
            color: if bold { th.text } else { color },
            italics: italic,
            valign: if small { egui::Align::TOP } else { egui::Align::BOTTOM },
            ..Default::default()
        }
    };
    let flush = |job: &mut egui::text::LayoutJob, buf: &mut String, bold: bool, italic: bool| {
        if !buf.is_empty() {
            job.append(buf, 0.0, fmt(bold, italic, false));
            buf.clear();
        }
    };
    let chars: Vec<char> = text.chars().collect();
    let mut k = 0;
    while k < chars.len() {
        let c = chars[k];
        if c == '\\' && chars.get(k + 1) == Some(&'*') {
            buf.push('*');
            k += 2;
        } else if c == '*' && chars.get(k + 1) == Some(&'*') {
            flush(&mut job, &mut buf, bold, italic);
            bold = !bold;
            k += 2;
        } else if c == '*' {
            flush(&mut job, &mut buf, bold, italic);
            italic = !italic;
            k += 1;
        } else if c == '`' {
            k += 1;
        } else if let Some((_, sup)) = MODIFIERS.iter().find(|(m, _)| *m == c) {
            flush(&mut job, &mut buf, bold, italic);
            job.append(sup, 0.0, fmt(bold, italic, true));
            k += 1;
        } else {
            buf.push(c);
            k += 1;
        }
    }
    flush(&mut job, &mut buf, bold, italic);
    job
}

fn text(ui: &mut Ui, s: &str, size: f32, color: Color32, th: &theme::Theme) {
    let mut job = rich(s, size, color, th);
    job.wrap.max_width = ui.available_width();
    ui.add(egui::Label::new(job).wrap());
}

// ------------------------------------------------------------------ blocs

fn render_blocks(ui: &mut Ui, blocks: &[Block], th: &theme::Theme, salt: usize) {
    for (k, b) in blocks.iter().enumerate() {
        match b {
            Block::Title(t) => {
                ui.add_space(10.0);
                ui.label(RichText::new(t).font(theme::semibold(16.0)).color(th.accent));
                ui.add_space(2.0);
            }
            Block::Sub(t) => {
                ui.add_space(6.0);
                ui.label(RichText::new(t).font(theme::semibold(14.5)).color(th.text));
                ui.add_space(1.0);
            }
            Block::Para(p) => {
                text(ui, p, SIZE, th.text, th);
                ui.add_space(4.0);
            }
            Block::Item(n, p) => {
                ui.horizontal_top(|ui| {
                    ui.label(RichText::new(n.as_deref().unwrap_or("•")).color(th.accent).size(SIZE));
                    text(ui, p, SIZE, th.text, th);
                });
            }
            Block::Math(tex) => formula(ui, tex, th),
            Block::Note(title, paras) => note(ui, title, paras, th),
            Block::Fold(title, body) => {
                ui.add_space(2.0);
                egui::Frame::new()
                    .fill(th.surface2)
                    .stroke(Stroke::new(1.0_f32, th.border))
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(Margin::symmetric(10, 4))
                    .outer_margin(Margin { left: 0, right: 0, top: 2, bottom: 6 })
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        let head = RichText::new(format!("{}  {title}", ic::BOOK_OPEN)).font(theme::medium(13.5)).color(th.accent);
                        egui::CollapsingHeader::new(head)
                            .id_salt(("theorie", salt, k, title.as_str()))
                            .default_open(false)
                            .show(ui, |ui| render_blocks(ui, body, th, salt * 1000 + k + 1));
                    });
            }
            Block::Fig(name) => figure(ui, name, th),
            Block::Caption(c) => {
                text(ui, &format!("*{c}*"), 12.0, th.muted, th);
                ui.add_space(6.0);
            }
            Block::Table(rows) => table(ui, rows, th),
        }
    }
}

/// Formule centrée, mise en page par `math` ; défilement horizontal si elle dépasse.
fn formula(ui: &mut Ui, tex: &str, th: &theme::Theme) {
    egui::Frame::new()
        .fill(th.surface2)
        .stroke(Stroke::new(1.0_f32, th.border))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::symmetric(10, 8))
        .outer_margin(Margin { left: 0, right: 0, top: 2, bottom: 8 })
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            match math::parse(tex) {
                Ok(node) => {
                    let avail = ui.available_width();
                    let lines = math::layout_lines(&node, 15.0, avail - 4.0, &math::FontMeasure(ui.ctx()));
                    let w = lines.iter().map(|b| b.w).fold(avail, f32::max);
                    egui::ScrollArea::horizontal().id_salt(ui.next_auto_id()).auto_shrink([false, true]).show(ui, |ui| {
                        for (k, b) in lines.iter().enumerate() {
                            if k > 0 {
                                ui.add_space(6.0);
                            }
                            let (rect, _) = ui.allocate_exact_size(egui::vec2(w, b.asc + b.desc + 4.0), egui::Sense::hover());
                            let x0 = rect.left() + ((avail - b.w) / 2.0).max(0.0);
                            math::paint(ui.painter(), egui::pos2(x0, rect.top() + 2.0 + b.asc), b, th.text);
                        }
                    });
                }
                Err(e) => {
                    ui.label(RichText::new(format!("Formule non reconnue ({e:?})")).color(th.danger).size(12.0));
                    ui.label(RichText::new(tex).monospace().size(12.0).color(th.text));
                }
            }
        });
}

fn note(ui: &mut Ui, title: &str, paras: &[String], th: &theme::Theme) {
    egui::Frame::new()
        .fill(th.accent_soft)
        .stroke(Stroke::new(1.0_f32, th.accent))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::symmetric(12, 8))
        .outer_margin(Margin { left: 0, right: 0, top: 2, bottom: 8 })
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(format!("{}  Notion clé — {title}", ic::PUSH_PIN)).font(theme::semibold(13.5)).color(th.accent));
            ui.add_space(2.0);
            for p in paras {
                for l in p.lines() {
                    if let Some(b) = l.strip_prefix("- ") {
                        ui.horizontal_top(|ui| {
                            ui.label(RichText::new("•").color(th.accent).size(13.0));
                            text(ui, b, 13.0, th.text, th);
                        });
                    } else {
                        text(ui, l, 13.0, th.text, th);
                    }
                }
                ui.add_space(3.0);
            }
        });
}

fn table(ui: &mut Ui, rows: &[Vec<String>], th: &theme::Theme) {
    let n = rows.iter().map(|r| r.len()).max().unwrap_or(1).max(1);
    egui::Frame::new()
        .stroke(Stroke::new(1.0_f32, th.border))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::same(4))
        .outer_margin(Margin { left: 0, right: 0, top: 2, bottom: 8 })
        .show(ui, |ui| {
            let w = (ui.available_width() - 4.0) / n as f32;
            for (r, row) in rows.iter().enumerate() {
                if r > 0 {
                    ui.separator();
                }
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    for c in 0..n {
                        let cell = row.get(c).map(String::as_str).unwrap_or("");
                        ui.allocate_ui_with_layout(egui::vec2(w - 4.0, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                            ui.set_width(w - 8.0);
                            let s = if r == 0 { format!("**{cell}**") } else { cell.to_string() };
                            text(ui, &s, 12.5, th.text, th);
                        });
                        ui.add_space(4.0);
                    }
                });
            }
        });
}

// ------------------------------------------------------------------ figures

fn texture(ctx: &egui::Context, name: &str) -> Option<egui::TextureHandle> {
    let id = egui::Id::new(("theorie_figure", name));
    if let Some(t) = ctx.data(|d| d.get_temp::<egui::TextureHandle>(id)) {
        return Some(t);
    }
    let bytes = FIGURES.iter().find(|(n, _)| *n == name)?.1;
    let img = image::load_from_memory(bytes).ok()?.to_rgba8();
    let size = [img.width() as usize, img.height() as usize];
    let ci = egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw());
    let t = ctx.load_texture(name, ci, egui::TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, t.clone()));
    Some(t)
}

fn zoom_id() -> egui::Id {
    egui::Id::new("theorie_zoom")
}

fn figure(ui: &mut Ui, name: &str, th: &theme::Theme) {
    let Some(t) = texture(ui.ctx(), name) else {
        ui.label(RichText::new(format!("[figure {name} introuvable]")).color(th.danger));
        return;
    };
    let s = t.size_vec2();
    egui::Frame::new()
        .fill(Color32::WHITE)
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::same(4))
        .outer_margin(Margin { left: 0, right: 0, top: 4, bottom: 2 })
        .show(ui, |ui| {
            let w = ui.available_width().min(s.x);
            let resp = ui
                .add(egui::Image::new((t.id(), egui::vec2(w, w * s.y / s.x))).sense(egui::Sense::click()))
                .on_hover_cursor(egui::CursorIcon::ZoomIn)
                .on_hover_text("Cliquer pour agrandir");
            if resp.clicked() {
                ui.ctx().data_mut(|d| d.insert_temp(zoom_id(), name.to_string()));
            }
        });
}

fn zoom_window(ctx: &egui::Context, th: &theme::Theme) {
    let Some(name) = ctx.data(|d| d.get_temp::<String>(zoom_id())) else { return };
    let Some(t) = texture(ctx, &name) else { return };
    let screen = ctx.screen_rect();
    let s = t.size_vec2();
    let w = (screen.width() * 0.9).min(s.x).min(screen.height() * 0.8 * s.x / s.y);
    let mut open = true;
    egui::Window::new(RichText::new(format!("{}  Figure", ic::MAGNIFYING_GLASS_PLUS)).color(th.text))
        .id(egui::Id::new("theorie_zoom_fenetre"))
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
        .frame(egui::Frame::window(&ctx.style()).fill(Color32::WHITE))
        .show(ctx, |ui| {
            let r = ui.add(egui::Image::new((t.id(), egui::vec2(w, w * s.y / s.x))).sense(egui::Sense::click()));
            if r.clicked() {
                ctx.data_mut(|d| d.remove::<String>(zoom_id()));
            }
        });
    if !open {
        ctx.data_mut(|d| d.remove::<String>(zoom_id()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn figures_decode() {
        for (n, bytes) in FIGURES {
            let img = image::load_from_memory(bytes).unwrap_or_else(|_| panic!("{n}"));
            assert!(img.width() > 300, "{n}");
        }
    }

    #[test]
    fn every_chapter_parses_to_blocks() {
        assert_eq!(chapters().len(), notice::CHAPTER_BOUNDS.len());
        // l'Index ne compte que deux titres et deux tableaux : seuil bas volontaire
        assert!(chapters().iter().all(|c| c.len() >= 4));
    }

    #[test]
    fn inline_bold_italic_code_and_escaped_star() {
        let th = theme::theme(false);
        let job = rich("a **b** *c* `d` \\*e", 13.0, th.text, &th);
        assert_eq!(job.text, "a b c d *e");
        assert_eq!(job.sections.len(), 5);
    }

    #[test]
    fn modifier_letters_missing_from_fonts_become_small_raised_letters() {
        let th = theme::theme(false);
        let job = rich("Kᵀ k", 13.0, th.text, &th);
        assert_eq!(job.text, "KT k");
        let sup = &job.sections[1];
        assert!(sup.format.font_id.size < 13.0);
        assert_eq!(sup.format.valign, egui::Align::TOP);
    }
}
