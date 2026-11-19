//! Composants d'interface réutilisables (cartes, boutons, champs, tableaux).

use crate::theme::{self, Theme};
use eframe::egui::{self, Color32, CornerRadius, Margin, Response, RichText, Sense, Stroke, Ui, Vec2};

pub fn t(ui: &Ui) -> Theme {
    theme::theme(ui.visuals().dark_mode)
}

/// Carte : surface claire, bordure fine, coins arrondis.
pub fn card<R>(ui: &mut Ui, icon: &str, title: &str, add: impl FnOnce(&mut Ui) -> R) -> R {
    card_with(ui, icon, title, |_| {}, add)
}

/// Carte avec actions à droite du titre.
pub fn card_with<R>(ui: &mut Ui, icon: &str, title: &str, actions: impl FnOnce(&mut Ui), add: impl FnOnce(&mut Ui) -> R) -> R {
    let th = t(ui);
    egui::Frame::new()
        .fill(th.surface)
        .stroke(Stroke::new(1.0_f32, th.border))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::same(14))
        .outer_margin(Margin { left: 0, right: 0, top: 0, bottom: 10 })
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                if !icon.is_empty() {
                    ui.label(RichText::new(icon).size(16.0).color(th.accent));
                }
                ui.label(RichText::new(title).font(theme::semibold(14.5)).color(th.text));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), actions);
            });
            ui.add_space(4.0);
            add(ui)
        })
        .inner
}

/// Texte secondaire, avec retour à la ligne.
pub fn hint(ui: &mut Ui, text: &str) {
    let c = t(ui).muted;
    ui.add(egui::Label::new(RichText::new(text).size(12.0).color(c)).wrap());
}

/// En-tête de colonne.
pub fn col(ui: &mut Ui, text: &str) {
    let c = t(ui).faint;
    ui.label(RichText::new(text).font(theme::medium(11.5)).color(c));
}

/// Pastille d'indice (n° de nœud, de poutre…).
pub fn index_chip(ui: &mut Ui, n: usize, selected: bool) -> Response {
    let th = t(ui);
    let text = format!("{n}");
    let galley = ui.painter().layout_no_wrap(text, theme::medium(12.0), if selected { th.on_accent } else { th.muted });
    let size = Vec2::new((galley.size().x + 14.0).max(26.0), 22.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let fill = if selected {
        th.accent
    } else if resp.hovered() {
        th.hover
    } else {
        th.surface2
    };
    ui.painter().rect_filled(rect, CornerRadius::same(11), fill);
    ui.painter().galley(rect.center() - galley.size() / 2.0, galley, th.text);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Bouton icône discret (carré arrondi).
pub fn icon_button(ui: &mut Ui, icon: &str, tip: &str) -> Response {
    icon_toggle(ui, icon, false, tip)
}

pub fn icon_toggle(ui: &mut Ui, icon: &str, on: bool, tip: &str) -> Response {
    let th = t(ui);
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::click());
    let fill = if on {
        th.accent_soft
    } else if resp.hovered() {
        th.hover
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect_filled(rect, CornerRadius::same(8), fill);
    let col = if on { th.accent } else if resp.hovered() { th.text } else { th.muted };
    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, icon, egui::FontId::proportional(17.0), col);
    resp.on_hover_text(tip)
}

/// Bouton principal (fond d'accent).
pub fn primary(ui: &mut Ui, text: &str) -> Response {
    let th = t(ui);
    ui.add(
        egui::Button::new(RichText::new(text).font(theme::semibold(13.5)).color(th.on_accent))
            .fill(th.accent)
            .stroke(Stroke::NONE)
            .corner_radius(CornerRadius::same(8))
            .min_size(Vec2::new(0.0, 30.0)),
    )
}

/// Bouton secondaire (contour).
pub fn secondary(ui: &mut Ui, text: &str) -> Response {
    let th = t(ui);
    ui.add(
        egui::Button::new(RichText::new(text).font(theme::medium(13.0)).color(th.text))
            .fill(th.surface)
            .stroke(Stroke::new(1.0_f32, th.border))
            .corner_radius(CornerRadius::same(8))
            .min_size(Vec2::new(0.0, 30.0)),
    )
}

/// Bouton « fantôme » (sans fond).
pub fn ghost(ui: &mut Ui, text: &str) -> Response {
    let th = t(ui);
    ui.add(egui::Button::new(RichText::new(text).color(th.text)).frame(false).min_size(Vec2::new(0.0, 28.0)))
}

/// Bouton d'ajout en pointillé, sur toute la largeur.
pub fn add_button(ui: &mut Ui, text: &str) -> Response {
    let th = t(ui);
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 30.0), Sense::click());
    let col = if resp.hovered() { th.accent } else { th.muted };
    let fill = if resp.hovered() { th.accent_soft } else { Color32::TRANSPARENT };
    ui.painter().rect(rect, CornerRadius::same(8), fill, Stroke::new(1.0_f32, if resp.hovered() { th.accent } else { th.border }), egui::StrokeKind::Inside);
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        format!("{}  {}", egui_phosphor::regular::PLUS, text),
        theme::medium(13.0),
        col,
    );
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Contrôle segmenté : renvoie vrai si la valeur a changé.
pub fn segmented<T: PartialEq + Copy>(ui: &mut Ui, value: &mut T, options: &[(T, &str, &str)], enabled: bool) -> bool {
    let th = t(ui);
    let mut changed = false;
    egui::Frame::new()
        .fill(th.surface2)
        .corner_radius(CornerRadius::same(9))
        .inner_margin(Margin::same(3))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            ui.horizontal(|ui| {
                for (v, label, tip) in options {
                    let on = *value == *v;
                    let font = theme::medium(12.5);
                    let galley = ui.painter().layout_no_wrap(label.to_string(), font, th.text);
                    let size = Vec2::new(galley.size().x + 18.0, 26.0);
                    let sense = if enabled { Sense::click() } else { Sense::hover() };
                    let (rect, resp) = ui.allocate_exact_size(size, sense);
                    let fill = if on && enabled {
                        th.surface
                    } else if resp.hovered() && enabled {
                        th.hover
                    } else {
                        Color32::TRANSPARENT
                    };
                    if on && enabled {
                        ui.painter().rect(rect, CornerRadius::same(7), fill, Stroke::new(1.0_f32, th.border), egui::StrokeKind::Inside);
                    } else {
                        ui.painter().rect_filled(rect, CornerRadius::same(7), fill);
                    }
                    let col = if !enabled {
                        th.faint
                    } else if on {
                        th.accent
                    } else {
                        th.muted
                    };
                    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, *label, theme::medium(12.5), col);
                    let resp = if tip.is_empty() { resp } else { resp.on_hover_text(*tip) };
                    if resp.clicked() && !on {
                        *value = *v;
                        changed = true;
                    }
                }
            });
        });
    changed
}

/// Pastille d'état colorée.
pub fn status_chip(ui: &mut Ui, icon: &str, text: &str, color: Color32) -> Response {
    let font = theme::medium(12.5);
    let galley = ui.painter().layout_no_wrap(format!("{icon}  {text}"), font, color);
    let size = galley.size() + Vec2::new(20.0, 10.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same(13), color.gamma_multiply(0.14));
    ui.painter().galley(rect.center() - galley.size() / 2.0, galley, color);
    resp
}

/// Tuile de synthèse (titre, valeur, détail).
pub fn stat(ui: &mut Ui, width: f32, title: &str, value: &str, detail: &str) {
    let th = t(ui);
    egui::Frame::new()
        .fill(th.surface2)
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.set_width(width - 24.0);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.label(RichText::new(title).font(theme::medium(11.5)).color(th.muted));
                ui.label(RichText::new(value).font(theme::semibold(17.0)).color(th.text));
                if !detail.is_empty() {
                    ui.add(egui::Label::new(RichText::new(detail).size(11.5).color(th.faint)).truncate());
                }
            });
        });
}

/// Affichage compact pour l'édition (jusqu'à 6 chiffres significatifs).
pub fn fmt_edit(v: f64) -> String {
    if v == 0.0 {
        return "0".into();
    }
    let a = v.abs();
    if (1e-4..1e7).contains(&a) {
        let digits = (5 - a.log10().floor() as i32).max(0) as usize;
        let s = format!("{:.*}", digits, v);
        if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s }
    } else {
        let s = format!("{:.5e}", v);
        let (m, e) = s.split_once('e').unwrap();
        let m = if m.contains('.') { m.trim_end_matches('0').trim_end_matches('.') } else { m };
        format!("{m}e{e}")
    }
}

/// Champ numérique : clic pour saisir (pas de glissement involontaire).
pub fn num(ui: &mut Ui, v: &mut f64) -> Response {
    num_w(ui, v, 72.0)
}

pub fn num_w(ui: &mut Ui, v: &mut f64, w: f32) -> Response {
    ui.add_sized(
        [w, 24.0],
        egui::DragValue::new(v).speed(0.0).update_while_editing(false).custom_formatter(|x, _| fmt_edit(x)),
    )
}

/// Champ d'indice (affiché à partir de 1).
pub fn index(ui: &mut Ui, v: &mut usize, n: usize) -> Response {
    let mut k = *v + 1;
    let r = ui.add_sized([48.0, 24.0], egui::DragValue::new(&mut k).range(1..=n.max(1)).speed(0.05));
    *v = k.saturating_sub(1);
    r
}

/// Valeur de résultat en police à chasse fixe.
pub fn value(ui: &mut Ui, s: String) {
    ui.label(RichText::new(s).monospace().size(12.0));
}

/// Séparateur fin.
pub fn divider(ui: &mut Ui) {
    let th = t(ui);
    let w = ui.available_width();
    let (r, _) = ui.allocate_exact_size(Vec2::new(w, 9.0), Sense::hover());
    ui.painter().hline(r.x_range(), r.center().y, Stroke::new(1.0_f32, th.border));
}

/// Libellé de section dans une carte.
pub fn subtitle(ui: &mut Ui, text: &str) {
    let th = t(ui);
    ui.add_space(2.0);
    ui.label(RichText::new(text).font(theme::semibold(12.5)).color(th.muted));
}

/// Bouton de suppression discret.
pub fn delete(ui: &mut Ui, tip: &str) -> bool {
    let th = t(ui);
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(24.0), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(rect, CornerRadius::same(6), th.danger.gamma_multiply(0.12));
    }
    let col = if resp.hovered() { th.danger } else { th.faint };
    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, egui_phosphor::regular::TRASH, egui::FontId::proportional(15.0), col);
    resp.on_hover_text(tip).clicked()
}

/// Panneau flottant (barres d'outils de la vue).
pub fn floating_frame(th: &Theme) -> egui::Frame {
    egui::Frame::new()
        .fill(th.overlay)
        .stroke(Stroke::new(1.0_f32, th.border))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::symmetric(6, 5))
        .shadow(egui::Shadow { offset: [0, 4], blur: 16, spread: 0, color: Color32::from_black_alpha(if th.dark { 90 } else { 22 }) })
}

/// Libellé d'un raccourci clavier (⌘ sur macOS, Ctrl ailleurs).
pub fn sc(key: &str) -> String {
    if cfg!(target_os = "macos") { format!("⌘{key}") } else { format!("Ctrl+{key}") }
}

pub fn sc_redo() -> String {
    if cfg!(target_os = "macos") { "⇧⌘Z".into() } else { "Ctrl+Y".into() }
}
