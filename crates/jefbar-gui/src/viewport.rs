//! Vue 3D centrale : fond, interactions, barres d'outils flottantes et inspecteur.

use crate::app::{App, Drawer, Tool};
use crate::editor::{dof_editor, releases_editor, section_combo, support_combo};
use crate::theme::{self, theme, Theme};
use crate::ui::{self, col, hint, num};
use crate::view3d::{self, fmt4, Layer, Pick, ViewPreset};
use eframe::egui::{self, Align2, Color32, CornerRadius, Order, Pos2, Rect, RichText, Sense, Vec2};
use egui_phosphor::regular as ic;
use jefbar_core::analysis::InternalForces;
use jefbar_core::edit;
use jefbar_core::io::report::fmt;
use jefbar_core::model::*;

fn gradient(painter: &egui::Painter, rect: Rect, top: Color32, bottom: Color32) {
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(rect.left_top(), top);
    mesh.colored_vertex(rect.right_top(), top);
    mesh.colored_vertex(rect.left_bottom(), bottom);
    mesh.colored_vertex(rect.right_bottom(), bottom);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(1, 3, 2);
    painter.add(egui::Shape::mesh(mesh));
}

fn overlay(ctx: &egui::Context, id: &str, pivot: Align2, pos: Pos2, th: &Theme, add: impl FnOnce(&mut egui::Ui)) -> Rect {
    egui::Area::new(egui::Id::new(id))
        .order(Order::Middle)
        .pivot(pivot)
        .fixed_pos(pos)
        .show(ctx, |ui| {
            ui::floating_frame(th).show(ui, |ui| {
                ui.spacing_mut().item_spacing = egui::vec2(3.0, 4.0);
                ui.horizontal(add);
            });
        })
        .response
        .rect
}

pub fn show(app: &mut App, ctx: &egui::Context) {
    let th = theme(app.dark);
    let mut view_rect = Rect::NOTHING;
    egui::CentralPanel::default().frame(egui::Frame::new()).show(ctx, |ui| {
        let rect = ui.max_rect();
        view_rect = rect;
        let resp = ui.allocate_rect(rect, Sense::click_and_drag());
        let painter = ui.painter_at(rect);
        app.view_rect = rect;
        let resized = (rect.size() - app.fit_size).length() > 2.0;
        if (app.need_fit || (app.auto_fit && resized)) && rect.width() > 10.0 {
            let m = app.project.model.clone();
            app.cam.fit(&m, rect);
            app.need_fit = false;
            app.auto_fit = true;
            app.fit_size = rect.size();
        }
        let cam_before = app.cam;
        interactions(app, ui, &resp, rect);
        if app.cam != cam_before {
            app.auto_fit = false;
        }

        gradient(&painter, rect, th.view_top, th.view_bottom);
        let time = ui.input(|i| i.time);
        let prims = app.scene(rect, time);
        view3d::render(&painter, &prims);
        info_text(app, &painter, rect, &th);
        let tip_painter = ui.ctx().layer_painter(egui::LayerId::new(Order::Tooltip, egui::Id::new("view_tooltip")));
        tooltip(app, &tip_painter, &resp, rect, &th);
    });
    overlays(app, ctx, view_rect, &th);
}

fn interactions(app: &mut App, ui: &mut egui::Ui, resp: &egui::Response, rect: Rect) {
    let shift = ui.input(|i| i.modifiers.shift);
    if resp.dragged_by(egui::PointerButton::Primary) && !shift {
        let d = resp.drag_delta();
        app.cam.yaw -= d.x as f64 * 0.008;
        app.cam.pitch = (app.cam.pitch + d.y as f64 * 0.008).clamp(-1.5706, 1.5706);
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
    } else if resp.dragged_by(egui::PointerButton::Secondary)
        || resp.dragged_by(egui::PointerButton::Middle)
        || (resp.dragged_by(egui::PointerButton::Primary) && shift)
    {
        app.cam.pan += resp.drag_delta();
        ui.ctx().set_cursor_icon(egui::CursorIcon::Move);
    }
    if resp.hovered() {
        let scroll = ui.input(|i| i.smooth_scroll_delta.y + i.zoom_delta().ln() * 300.0);
        if scroll.abs() > 0.0 {
            let k = (scroll as f64 * 0.0018).exp();
            if let Some(p) = resp.hover_pos() {
                let c = rect.center();
                let v = p - c - app.cam.pan;
                app.cam.pan = p - c - v * k as f32;
            }
            app.cam.zoom *= k;
        }
    }
    if resp.double_clicked() {
        app.need_fit = true;
    }
    let model = app.project.model.clone();
    app.hover = resp.hover_pos().and_then(|p| view3d::pick(&model, &app.cam, rect, p));
    if app.hover.is_some() && !resp.dragged() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if resp.clicked() {
        let pk = resp.interact_pointer_pos().and_then(|p| view3d::pick(&model, &app.cam, rect, p));
        match app.tool {
            Tool::Select => app.sel = pk,
            Tool::AddBeam => match pk {
                Some(Pick::Node(n)) => match app.beam_start {
                    None => {
                        app.beam_start = Some(n);
                        app.status = format!("Nœud amont {} choisi : cliquez sur le nœud aval.", n + 1);
                    }
                    Some(a) => {
                        app.beam_start = None;
                        app.add_beam(a, n);
                    }
                },
                _ => app.beam_start = None,
            },
        }
    }
    if resp.secondary_clicked() {
        let pk = resp.interact_pointer_pos().and_then(|p| view3d::pick(&model, &app.cam, rect, p));
        if pk.is_some() {
            app.sel = pk;
        }
    }
    let sel = app.sel;
    resp.context_menu(|ui| {
        let item = |ui: &mut egui::Ui, icon: &str, t: &str| ui.button(format!("{icon}   {t}")).clicked();
        match sel {
            Some(Pick::Node(i)) => {
                ui.label(RichText::new(format!("Nœud {}", i + 1)).font(theme::semibold(13.5)));
                if item(ui, ic::ARROW_FAT_DOWN, "Ajouter une force / un couple") {
                    app.project.model.loads.nodal.push(NodalLoad { node: i, values: [0.0; 6] });
                    ui.close_menu();
                }
                if item(ui, ic::LINE_SEGMENT, "Commencer une poutre ici") {
                    app.tool = Tool::AddBeam;
                    app.beam_start = Some(i);
                    ui.close_menu();
                }
                if item(ui, ic::TRASH, "Supprimer le nœud") {
                    app.delete_selection();
                    ui.close_menu();
                }
            }
            Some(Pick::Beam(i)) => {
                ui.label(RichText::new(format!("Poutre {}", i + 1)).font(theme::semibold(13.5)));
                if item(ui, ic::SCISSORS, "Discrétiser au milieu") {
                    let n = edit::split_beam(&mut app.project.model, i, 0.5);
                    app.status = format!("Nœud {} inséré au milieu de la poutre {}.", n + 1, i + 1);
                    ui.close_menu();
                }
                if item(ui, ic::ARROWS_DOWN_UP, "Ajouter une charge répartie") {
                    app.project.model.loads.distributed.push(DistributedLoad { beam: i, start: [0.0; 3], end: [0.0; 3] });
                    ui.close_menu();
                }
                if item(ui, ic::TRASH, "Supprimer la poutre") {
                    app.delete_selection();
                    ui.close_menu();
                }
            }
            None => {}
        }
        if item(ui, ic::CORNERS_OUT, "Cadrer la vue") {
            app.need_fit = true;
            ui.close_menu();
        }
    });
}

fn info_text(app: &App, painter: &egui::Painter, rect: Rect, th: &Theme) {
    let mut info = Vec::new();
    if app.tool == Tool::AddBeam {
        info.push(match app.beam_start {
            None => format!("{}  Nouvelle poutre : cliquez sur le nœud amont (Échap pour terminer)", ic::CURSOR_CLICK),
            Some(a) => format!("{}  Nouvelle poutre depuis le nœud {} : cliquez sur le nœud aval", ic::CURSOR_CLICK, a + 1),
        });
    }
    if app.results().is_none() && app.error.is_some() {
        info.push(format!("{}  Calcul impossible — voir la barre d'état", ic::WARNING_CIRCLE));
    }
    if let Some(r) = app.results() {
        match app.disp.layer {
            Layer::Deformee => {
                let k = view3d::auto_deform_scale(&app.project.model, r) * app.disp.deform_mult;
                info.push(format!("Déformée amplifiée × {}", fmt4(k)));
            }
            Layer::N | Layer::T2 | Layer::T3 | Layer::Mt | Layer::Mf2 | Layer::Mf3 => {
                info.push("Diagramme : bleu > 0, orange < 0 · moments du côté des fibres tendues".into());
            }
            _ => {}
        }
    }
    if let Some(t) = mode_caption(app) {
        info.push(t);
    }
    for (k, t) in info.iter().enumerate() {
        let pos = rect.left_top() + egui::vec2(16.0, 62.0 + 20.0 * k as f32);
        painter.text(pos, Align2::LEFT_TOP, t, egui::FontId::proportional(12.5), th.muted);
    }
}

/// Légende du mode affiché.
pub fn mode_caption(app: &App) -> Option<String> {
    let k = app.disp.mode_index();
    match app.disp.layer {
        Layer::Instab => app.buckling().and_then(|b| b.modes.get(k)).map(|md| {
            format!("{}  Instabilité, mode {} ({}) · λ = {}  — charge critique = λ × chargement", ic::WAVE_SINE, k + 1, md.kind().label(), fmt4(md.value))
        }),
        Layer::Vibration => app.vibrations().and_then(|v| v.modes.get(k)).map(|md| {
            format!("{}  Vibration à vide, mode {} ({}) · f = {} Hz", ic::WAVEFORM, k + 1, md.kind().label(), fmt4(md.value))
        }),
        Layer::VibLoaded => app.coupling().and_then(|c| c.loaded.modes.get(k).map(|md| (c, md))).map(|(c, md)| {
            format!(
                "{}  Vibration sous P = {:.2} P_cr, mode {} ({}) · f = {} Hz",
                ic::CHART_LINE_DOWN,
                c.fraction,
                k + 1,
                md.kind().label(),
                fmt4(md.value)
            )
        }),
        _ => None,
    }
}

fn tooltip(app: &App, painter: &egui::Painter, resp: &egui::Response, rect: Rect, th: &Theme) {
    let (Some(p), Some(h)) = (resp.hover_pos(), app.hover) else { return };
    if resp.dragged() {
        return;
    }
    let model = &app.project.model;
    let thr = app.project.threshold;
    let (title, body) = match h {
        Pick::Node(i) => {
            let n = &model.nodes[i];
            let mut t = format!("({}, {}, {})  ·  {}", fmt4(n.x), fmt4(n.y), fmt4(n.z), crate::editor::short_support(SupportKind::classify(&n.restraint)));
            if let Some(r) = app.results() {
                let d = r.displacements[i];
                t += &format!("\nU  {}  {}  {}", fmt(d[0], thr), fmt(d[1], thr), fmt(d[2], thr));
                t += &format!("\nW  {}  {}  {}", fmt(d[3], thr), fmt(d[4], thr), fmt(d[5], thr));
            }
            (format!("Nœud {}", i + 1), t)
        }
        Pick::Beam(i) => {
            let b = &model.beams[i];
            let mut t = format!("{} ➡ {}  ·  {}", b.a + 1, b.b + 1, model.sections.get(b.section).map(|s| s.name.as_str()).unwrap_or("?"));
            if let Some(r) = app.results() {
                let bs = &r.beams[i];
                let (pa, pb) = (app.cam.project(rect, model.nodes[b.a].pos()), app.cam.project(rect, model.nodes[b.b].pos()));
                let (_, tt) = view3d::seg_dist(pa, pb, p);
                let s = tt as f64 * bs.length;
                let f = bs.internal(s);
                t += &format!("\ns = {} {}", fmt4(s), model.units.length);
                t += &format!("\nN   {:>11}   T2  {:>11}   T3  {:>11}", fmt(f.n, thr), fmt(f.t2, thr), fmt(f.t3, thr));
                t += &format!("\nMt  {:>11}   Mf2 {:>11}   Mf3 {:>11}", fmt(f.mt, thr), fmt(f.mf2, thr), fmt(f.mf3, thr));
            } else if b.a < model.nodes.len() && b.b < model.nodes.len() {
                t += &format!("\nL = {}", fmt4(model.beam_length(i)));
            }
            (format!("Poutre {}", i + 1), t)
        }
    };
    let g_title = painter.layout_no_wrap(title, theme::semibold(13.0), th.text);
    let g_body = painter.layout(body, egui::FontId::monospace(11.5), th.muted, 460.0);
    let size = Vec2::new(g_title.size().x.max(g_body.size().x), g_title.size().y + 4.0 + g_body.size().y) + Vec2::splat(20.0);
    let mut r = Rect::from_min_size(p + egui::vec2(18.0, 18.0), size);
    r = r.translate(egui::vec2((rect.right() - 8.0 - r.right()).min(0.0), (rect.bottom() - 8.0 - r.bottom()).min(0.0)));
    painter.add(egui::Shape::rect_filled(r.translate(egui::vec2(0.0, 3.0)).expand(1.0), CornerRadius::same(10), Color32::from_black_alpha(if th.dark { 70 } else { 18 })));
    painter.rect(r, CornerRadius::same(10), th.overlay, egui::Stroke::new(1.0_f32, th.border), egui::StrokeKind::Inside);
    let tpos = r.min + egui::vec2(10.0, 10.0);
    let h_title = g_title.size().y;
    painter.galley(tpos, g_title, th.text);
    painter.galley(tpos + egui::vec2(0.0, h_title + 4.0), g_body, th.muted);
}

fn overlays(app: &mut App, ctx: &egui::Context, rect: Rect, th: &Theme) {
    if rect.width() < 50.0 {
        return;
    }
    let m = 12.0;
    // --- vues (haut gauche)
    overlay(ctx, "ov_views", Align2::LEFT_TOP, rect.left_top() + egui::vec2(m, m), th, |ui| {
        for (p, t, tip) in [
            (ViewPreset::FaceXY, "XY", "Vue de face (plan XY)"),
            (ViewPreset::DessusXZ, "XZ", "Vue de dessus (plan XZ)"),
            (ViewPreset::CoteYZ, "YZ", "Vue de côté (plan YZ)"),
            (ViewPreset::Iso, "3D", "Vue axonométrique"),
        ] {
            let r = ui.add(egui::Button::new(RichText::new(t).font(theme::medium(12.5))).frame(false).min_size(Vec2::new(32.0, 28.0)));
            if r.on_hover_text(tip).clicked() {
                app.cam.preset(p);
                app.need_fit = true;
            }
        }
        ui.separator();
        if ui::icon_button(ui, ic::CORNERS_OUT, "Cadrer (double-clic dans la vue)").clicked() {
            app.need_fit = true;
        }
    });

    // --- outils (haut centre)
    overlay(ctx, "ov_tools", Align2::CENTER_TOP, rect.center_top() + egui::vec2(0.0, m), th, |ui| {
        if ui::icon_toggle(ui, ic::CURSOR, app.tool == Tool::Select, "Sélection (Échap)").clicked() {
            app.tool = Tool::Select;
            app.beam_start = None;
        }
        if ui::icon_toggle(ui, ic::LINE_SEGMENT, app.tool == Tool::AddBeam, "Nouvelle poutre : cliquer sur deux nœuds").clicked() {
            app.tool = Tool::AddBeam;
            app.beam_start = None;
        }
        ui.separator();
        let has_sel = app.sel.is_some();
        ui.add_enabled_ui(has_sel, |ui| {
            if ui::icon_button(ui, ic::TRASH, "Supprimer la sélection (Suppr)").clicked() {
                app.delete_selection();
            }
        });
    });

    // --- calques d'affichage (haut droite)
    let layers_rect = overlay(ctx, "ov_layers", Align2::RIGHT_TOP, rect.right_top() + egui::vec2(-m, m), th, |ui| {
        let d = &mut app.disp;
        for (flag, icon, tip) in [
            (&mut d.node_ids, ic::HASH, "Numéros des nœuds"),
            (&mut d.beam_ids, ic::TAG, "Numéros des poutres"),
            (&mut d.supports, ic::ANCHOR, "Liaisons"),
            (&mut d.loads, ic::ARROW_FAT_DOWN, "Charges"),
            (&mut d.local_axes, ic::COMPASS, "Repères locaux (x1 rouge, x2 vert, x3 bleu)"),
            (&mut d.grid, ic::GRID_FOUR, "Grille"),
        ] {
            if ui::icon_toggle(ui, icon, *flag, tip).clicked() {
                *flag = !*flag;
            }
        }
    });

    // --- couches de résultats (bas centre)
    let has_res = app.results().is_some();
    let loaded_fraction = app.coupling().map(|c| c.fraction).unwrap_or(app.project.load_fraction);
    let n_vib = app.vibrations().map(|v| v.modes.len()).unwrap_or(0);
    let n_loaded = app.coupling().map(|c| c.loaded.modes.len()).unwrap_or(0);
    let values: Vec<String> = match app.disp.layer {
        Layer::Instab => app.buckling().map(|b| b.modes.iter().map(|m| format!("λ = {}", fmt4(m.value))).collect()),
        Layer::Vibration => app.vibrations().map(|v| v.modes.iter().map(|m| format!("{} Hz", fmt4(m.value))).collect()),
        Layer::VibLoaded => app.coupling().map(|c| c.loaded.modes.iter().map(|m| format!("{} Hz", fmt4(m.value))).collect()),
        _ => None,
    }
    .unwrap_or_default();
    // la barre du bas ne propose que ce qui correspond au panneau de résultats (couche courante)
    overlay(ctx, "ov_results", Align2::CENTER_BOTTOM, rect.center_bottom() + egui::vec2(0.0, -m), th, |ui| {
        let d = &mut app.disp;
        match d.layer {
            Layer::Instab => {
                ui.label(RichText::new(format!("{}  Instabilité", ic::WAVE_SINE)).font(theme::medium(12.5)).color(th.accent));
            }
            Layer::Vibration | Layer::VibLoaded => {
                let (lv, ll) = (format!("{}  Vibration à vide", ic::WAVEFORM), format!("{}  Sous P = {:.2} P_cr", ic::WAVEFORM, loaded_fraction));
                let mut opts: Vec<(Layer, &str, &str)> = vec![(Layer::Vibration, &lv, "Modes de vibration de la structure non chargée")];
                if n_loaded > 0 {
                    opts.push((Layer::VibLoaded, &ll, "Modes de vibration de la structure chargée"));
                }
                ui::segmented(ui, &mut d.layer, &opts, n_vib > 0);
            }
            _ => {
                ui::segmented(
                    ui,
                    &mut d.layer,
                    &[(Layer::Structure, "Structure", "Géométrie seule"), (Layer::Deformee, "Déformée", "Déformée statique amplifiée")],
                    has_res,
                );
                ui::segmented(
                    ui,
                    &mut d.layer,
                    &[
                        (Layer::N, "N", "Effort normal"),
                        (Layer::T2, "T2", "Effort tranchant selon x2"),
                        (Layer::T3, "T3", "Effort tranchant selon x3"),
                        (Layer::Mt, "Mt", "Moment de torsion"),
                        (Layer::Mf2, "Mf2", "Moment fléchissant (plan x1,x3)"),
                        (Layer::Mf3, "Mf3", "Moment fléchissant (plan x1,x2)"),
                    ],
                    has_res,
                );
            }
        }
        match d.layer {
            Layer::Deformee if has_res => {
                ui.add(egui::Slider::new(&mut d.deform_mult, 0.05..=20.0).logarithmic(true).show_value(false)).on_hover_text("Amplification");
            }
            Layer::N | Layer::T2 | Layer::T3 | Layer::Mt | Layer::Mf2 | Layer::Mf3 if has_res => {
                ui.add(egui::Slider::new(&mut d.diagram_mult, 0.1..=10.0).logarithmic(true).show_value(false)).on_hover_text("Échelle du diagramme");
                if ui::icon_toggle(ui, ic::TEXT_T, d.values, "Afficher les valeurs").clicked() {
                    d.values = !d.values;
                }
            }
            l if l.is_mode() => {
                if values.is_empty() {
                    ui.label(RichText::new("pas encore calculé : Calculer (F5)").size(12.0).color(th.muted));
                    return;
                }
                let k = d.mode_index_mut();
                if *k >= values.len() {
                    *k = 0;
                }
                egui::ComboBox::from_id_salt("mode")
                    .width(150.0)
                    .selected_text(format!("Mode {} · {}", *k + 1, values[*k]))
                    .show_ui(ui, |ui| {
                        for (j, v) in values.iter().enumerate() {
                            ui.selectable_value(k, j, format!("Mode {} · {v}", j + 1));
                        }
                    });
                ui.add(egui::Slider::new(&mut d.mode_amp, 0.1..=4.0).logarithmic(true).show_value(false)).on_hover_text("Amplitude");
                if ui::icon_toggle(ui, ic::ARROWS_CLOCKWISE, d.ribs, "Montrer la rotation de torsion des sections").clicked() {
                    d.ribs = !d.ribs;
                }
                if l != Layer::Instab {
                    let icon = if d.animate { ic::PAUSE } else { ic::PLAY };
                    if ui::icon_toggle(ui, icon, d.animate, "Animer la vibration").clicked() {
                        d.animate = !d.animate;
                    }
                }
            }
            _ => {}
        }
    });

    // --- inspecteur (droite)
    if app.sel.is_some() {
        let top = layers_rect.bottom() + 10.0;
        let max_h = (rect.bottom() - top - 70.0).max(160.0);
        egui::Area::new(egui::Id::new("ov_inspector"))
            .order(Order::Middle)
            .pivot(Align2::RIGHT_TOP)
            .fixed_pos(egui::pos2(rect.right() - m, top))
            .show(ctx, |ui| {
                ui::floating_frame(th).fill(th.surface).inner_margin(egui::Margin::same(14)).show(ui, |ui| {
                    ui.set_width(318.0);
                    ui.set_max_height(max_h);
                    inspector(app, ui);
                });
            });
    }
}

// ------------------------------------------------------------------ inspecteur

fn forces_grid(ui: &mut egui::Ui, f: &InternalForces, thr: f64) {
    egui::Grid::new(ui.next_auto_id()).num_columns(4).spacing([8.0, 4.0]).show(ui, |ui| {
        for row in 0..3 {
            for k in [row, row + 3] {
                col(ui, InternalForces::NAMES[k]);
                ui::value(ui, fmt(f.get(k), thr));
            }
            ui.end_row();
        }
    });
}

fn inspector(app: &mut App, ui: &mut egui::Ui) {
    let th = ui::t(ui);
    let thr = app.project.threshold;
    let Some(sel) = app.sel else { return };
    let (icon, title) = match sel {
        Pick::Node(i) => (ic::GRAPH, format!("Nœud {}", i + 1)),
        Pick::Beam(i) => (ic::LINE_SEGMENT, format!("Poutre {}", i + 1)),
    };
    ui.horizontal(|ui| {
        ui.label(RichText::new(icon).size(18.0).color(th.accent));
        ui.label(RichText::new(title).font(theme::semibold(16.0)));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui::icon_button(ui, ic::X, "Fermer (Échap)").clicked() {
                app.sel = None;
            }
            if ui::icon_button(ui, ic::TRASH, "Supprimer").clicked() {
                app.delete_selection();
            }
        });
    });
    if app.sel.is_none() {
        return;
    }
    ui.add_space(4.0);
    egui::ScrollArea::vertical().auto_shrink([false, true]).show(ui, |ui| match sel {
        Pick::Node(i) if i < app.project.model.nodes.len() => {
            let res = app.results().map(|r| (r.displacements[i], r.reactions[i]));
            let m = &mut app.project.model;
            let n = &mut m.nodes[i];
            egui::Grid::new("pn").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
                for (lab, v) in [("X", &mut n.x), ("Y", &mut n.y), ("Z", &mut n.z)] {
                    col(ui, lab);
                    num(ui, v);
                    ui.end_row();
                }
                col(ui, "Liaison");
                support_combo(ui, "psup", &mut n.restraint, 170.0);
                ui.end_row();
            });
            egui::CollapsingHeader::new(RichText::new("Déplacements imposés").size(12.5)).id_salt("pdof").show(ui, |ui| dof_editor(ui, &mut n.restraint));
            ui::divider(ui);
            ui::subtitle(ui, "Actions appliquées (repère global)");
            match m.loads.nodal.iter().position(|l| l.node == i) {
                Some(k) => {
                    let l = &mut m.loads.nodal[k];
                    egui::Grid::new("pf").num_columns(4).spacing([8.0, 4.0]).show(ui, |ui| {
                        for j in 0..3 {
                            col(ui, ["FX", "FY", "FZ"][j]);
                            ui::num_w(ui, &mut l.values[j], 80.0);
                            col(ui, ["CX", "CY", "CZ"][j]);
                            ui::num_w(ui, &mut l.values[3 + j], 80.0);
                            ui.end_row();
                        }
                    });
                    if ui.small_button(format!("{}  Retirer la charge", ic::TRASH)).clicked() {
                        m.loads.nodal.remove(k);
                    }
                }
                None => {
                    if ui::add_button(ui, "Force / couple").clicked() {
                        m.loads.nodal.push(NodalLoad { node: i, values: [0.0; 6] });
                    }
                }
            }
            if let Some((d, rr)) = res {
                ui::divider(ui);
                ui::subtitle(ui, "Déplacement (repère global)");
                egui::Grid::new("pd").num_columns(4).spacing([8.0, 3.0]).show(ui, |ui| {
                    for k in 0..3 {
                        col(ui, DOF_NAMES[k]);
                        ui::value(ui, fmt(d[k], thr));
                        col(ui, DOF_NAMES[k + 3]);
                        ui::value(ui, fmt(d[k + 3], thr));
                        ui.end_row();
                    }
                });
                if m.nodes[i].is_supported() {
                    ui::subtitle(ui, "Réaction de liaison");
                    egui::Grid::new("pr").num_columns(4).spacing([8.0, 3.0]).show(ui, |ui| {
                        let names = ["RX", "RY", "RZ", "CX", "CY", "CZ"];
                        for k in 0..3 {
                            col(ui, names[k]);
                            ui::value(ui, if m.nodes[i].restraint[k].is_some() { fmt(rr[k], thr) } else { "—".into() });
                            col(ui, names[k + 3]);
                            ui::value(ui, if m.nodes[i].restraint[k + 3].is_some() { fmt(rr[k + 3], thr) } else { "—".into() });
                            ui.end_row();
                        }
                    });
                }
            }
        }
        Pick::Beam(i) if i < app.project.model.beams.len() => {
            let res = app.results().map(|r| r.beams[i].clone());
            let m = &mut app.project.model;
            let nn = m.nodes.len();
            let sections = m.sections.clone();
            {
                let b = &mut m.beams[i];
                egui::Grid::new("pb").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
                    col(ui, "Amont ➡ aval");
                    ui.horizontal(|ui| {
                        ui::index(ui, &mut b.a, nn);
                        ui.label(RichText::new(ic::ARROW_RIGHT).color(th.muted));
                        ui::index(ui, &mut b.b, nn);
                    });
                    ui.end_row();
                    col(ui, "Section");
                    section_combo(ui, "pbsec", &mut b.section, &sections, 150.0);
                    ui.end_row();
                    col(ui, "ψ (°)");
                    num(ui, &mut b.psi_deg);
                    ui.end_row();
                });
                egui::CollapsingHeader::new(RichText::new("Degrés de liberté internes").size(12.5))
                    .id_salt("prel")
                    .default_open(b.has_releases())
                    .show(ui, |ui| releases_editor(ui, &mut b.releases));
            }
            if m.beams[i].a < nn && m.beams[i].b < nn {
                hint(ui, &format!("Longueur {} {}", fmt4(m.beam_length(i)), m.units.length));
            }
            ui::divider(ui);
            ui::subtitle(ui, "Charges réparties (repère local)");
            let mut del = None;
            for (k, d) in m.loads.distributed.iter_mut().enumerate().filter(|(_, d)| d.beam == i) {
                egui::Grid::new(("pdl", k)).num_columns(4).spacing([6.0, 4.0]).show(ui, |ui| {
                    ui.label("");
                    for h in ["p1", "p2", "p3"] {
                        col(ui, h);
                    }
                    ui.end_row();
                    col(ui, "amont");
                    for v in d.start.iter_mut() {
                        ui::num_w(ui, v, 66.0);
                    }
                    ui.end_row();
                    col(ui, "aval");
                    for v in d.end.iter_mut() {
                        ui::num_w(ui, v, 66.0);
                    }
                    ui.end_row();
                });
                if ui.small_button(format!("{}  Retirer", ic::TRASH)).clicked() {
                    del = Some(k);
                }
            }
            if let Some(k) = del {
                m.loads.distributed.remove(k);
            }
            if ui::add_button(ui, "Charge répartie").clicked() {
                m.loads.distributed.push(DistributedLoad { beam: i, start: [0.0; 3], end: [0.0; 3] });
            }
            ui.horizontal(|ui| {
                ui.spacing_mut().slider_width = 110.0;
                ui.add(egui::Slider::new(&mut app.split_t, 0.05..=0.95).fixed_decimals(2).suffix(" L"));
                if ui.button(format!("{}  Discrétiser", ic::SCISSORS)).on_hover_text("Insérer un nœud : la solution reste exacte").clicked() {
                    let n = edit::split_beam(m, i, app.split_t);
                    app.status = format!("Nœud {} inséré dans la poutre {}.", n + 1, i + 1);
                }
            });
            if let Some(b) = res {
                ui::divider(ui);
                ui::subtitle(ui, "Efforts intérieurs");
                app.probe_s = app.probe_s.clamp(0.0, b.length);
                ui.horizontal(|ui| {
                    ui.spacing_mut().slider_width = 200.0;
                    ui.add(egui::Slider::new(&mut app.probe_s, 0.0..=b.length).text("s").custom_formatter(|v, _| fmt4(v)));
                });
                forces_grid(ui, &b.internal(app.probe_s), thr);
                for e in b.span_extrema() {
                    hint(ui, &format!("extremum de {} : {} à s = {}", if e.component == 4 { "Mf2" } else { "Mf3" }, fmt(e.value, thr), fmt4(e.s)));
                }
            }
        }
        _ => {}
    });
    let _ = Drawer::Modele;
}
