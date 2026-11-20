//! Cadre de l'application : en-tête, barre de navigation, panneau latéral, barre d'état, dialogues.

use crate::app::{Analysis, App, Drawer, Pending, ResultState};
use crate::editor;
use crate::examples;
use crate::help;
use crate::theory;
use crate::theme::{self, theme};
use crate::ui;
use eframe::egui::{self, Color32, CornerRadius, Margin, RichText, Sense, Stroke, Vec2};
use egui_phosphor::regular as ic;
use jefbar_core::model::SelfWeight;
use std::path::PathBuf;

fn drawer_info(d: Drawer) -> (&'static str, &'static str, &'static str) {
    match d {
        Drawer::Modele => (ic::CUBE, "Modèle", "Unités, matériaux et sections"),
        Drawer::Noeuds => (ic::GRAPH, "Nœuds", "Géométrie et liaisons"),
        Drawer::Poutres => (ic::LINE_SEGMENT, "Poutres", "Connexions, sections, ddl internes"),
        Drawer::Charges => (ic::ARROW_FAT_DOWN, "Charges", "Poids propre, actions nodales et réparties"),
        Drawer::Statique => (ic::CHART_BAR, "Statique", "Déplacements, réactions, efforts intérieurs"),
        Drawer::Instabilite => (ic::WAVE_SINE, "Instabilité", "Flambement et déversement : charges critiques et modes"),
        Drawer::Dynamique => (ic::WAVEFORM, "Dynamique", "Vibrations à vide et sous charge, lien avec l'instabilité"),
        Drawer::Rapport => (ic::FILE_TEXT, "Rapport", "Données et résultats au format texte"),
        Drawer::Theorie => (ic::BOOK_OPEN_TEXT, "Théorie", "Rappels théoriques et formalisme du calcul"),
    }
}

// ------------------------------------------------------------------ en-tête

/// Icône et libellé d'une analyse (mêmes icônes dans le menu de calcul, la navigation et la vue).
pub fn analysis_info(a: Analysis) -> (&'static str, &'static str, &'static str) {
    match a {
        Analysis::Instabilite => (ic::WAVE_SINE, "Instabilité", "Flambement et déversement : charges critiques et modes"),
        Analysis::Dynamique => (ic::WAVEFORM, "Dynamique", "Vibrations à vide et sous charge (fréquence en fonction de P/P_cr)"),
    }
}

pub fn header(app: &mut App, ctx: &egui::Context) {
    let th = theme(app.dark);
    egui::TopBottomPanel::top("header")
        .exact_height(52.0)
        .frame(egui::Frame::new().fill(th.surface).inner_margin(Margin::symmetric(14, 0)).stroke(Stroke::new(1.0_f32, th.border)))
        .show(ctx, |ui| {
            ui.horizontal_centered(|ui| {
                // logo
                let (r, _) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::hover());
                ui.painter().rect_filled(r, CornerRadius::same(8), th.accent);
                ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, ic::BRIDGE, egui::FontId::proportional(18.0), Color32::WHITE);
                ui.add_space(2.0);
                ui.label(RichText::new("JEFBAR").font(theme::semibold(16.0)).color(th.text));
                ui.label(RichText::new("NG").font(theme::semibold(16.0)).color(th.accent));
                ui.add_space(8.0);

                // fichier courant
                let name = match &app.path {
                    Some(p) => p.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default(),
                    None => app.project.model.name.clone(),
                };
                egui::Frame::new().fill(th.surface2).corner_radius(CornerRadius::same(8)).inner_margin(Margin::symmetric(10, 5)).show(ui, |ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    ui.label(RichText::new(ic::FILE).size(14.0).color(th.muted));
                    ui.label(RichText::new(name).font(theme::medium(13.0)).color(th.text));
                    if app.dirty() {
                        ui.label(RichText::new("●").size(9.0).color(th.warning)).on_hover_text("Modifications non enregistrées");
                    }
                });
                ui.add_space(4.0);

                ui::toolbar_scope(ui, |ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    let b = egui::Button::new(ui::tool_text(ui, ic::FOLDER_OPEN, "Fichier")).min_size(Vec2::new(0.0, 30.0));
                    egui::menu::menu_custom_button(ui, b, |ui| file_menu(app, ui));
                    let b = egui::Button::new(ui::tool_text(ui, ic::BOOKS, "Exemples")).min_size(Vec2::new(0.0, 30.0));
                    egui::menu::menu_custom_button(ui, b, |ui| examples_menu(app, ui));
                    ui::vsep(ui);
                    ui.add_enabled_ui(app.can_undo(), |ui| {
                        if ui::icon_button(ui, ic::ARROW_U_UP_LEFT, &format!("Annuler ({})", ui::sc("Z"))).clicked() {
                            app.undo();
                        }
                    });
                    ui.add_enabled_ui(app.can_redo(), |ui| {
                        if ui::icon_button(ui, ic::ARROW_U_UP_RIGHT, &format!("Rétablir ({})", ui::sc_redo())).clicked() {
                            app.redo();
                        }
                    });
                });

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui::icon_button(ui, ic::QUESTION, "Aide").clicked() {
                        app.show_help = true;
                    }
                    let (icon, tip) = if app.dark { (ic::SUN, "Thème clair") } else { (ic::MOON, "Thème sombre") };
                    if ui::icon_button(ui, icon, tip).clicked() {
                        app.dark = !app.dark;
                        theme::apply(ui.ctx(), app.dark);
                    }
                    ui.add_space(6.0);
                    status(app, ui);
                    ui.add_space(8.0);
                    calc_group(app, ui);
                });
            });
        });
}

/// État global du calcul (analyses demandées).
fn status(app: &App, ui: &mut egui::Ui) {
    let th = ui::t(ui);
    if app.any_running() {
        ui::status_chip(ui, ic::SPINNER, "Calcul en cours…", th.accent);
    } else if app.error.is_some() && app.results().is_none() {
        ui::status_chip(ui, ic::X_CIRCLE, "Calcul impossible", th.danger).on_hover_text(app.error.clone().unwrap_or_default());
    } else if app.all_up_to_date() {
        ui::status_chip(ui, ic::CHECK_CIRCLE, "Résultats à jour", th.success);
    } else {
        ui::status_chip(ui, ic::WARNING_CIRCLE, "À recalculer (F5)", th.warning);
    }
}

/// Groupe de calcul : cas de poids propre, puis bouton « Calculer » et son menu d'analyses.
fn calc_group(app: &mut App, ui: &mut egui::Ui) {
    let th = ui::t(ui);
    egui::Frame::new()
        .fill(th.surface2)
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::symmetric(5, 3))
        .show(ui, |ui| {
            // disposition de droite à gauche (comme l'en-tête) : menu ▾, Calculer, puis poids propre
            ui.spacing_mut().item_spacing.x = 1.0;
            let arrow = egui::Button::new(RichText::new(ic::CARET_DOWN).font(theme::semibold(13.0)).color(th.on_accent))
                .fill(th.accent)
                .stroke(Stroke::NONE)
                .corner_radius(CornerRadius::same(8))
                .min_size(Vec2::new(26.0, 30.0));
            egui::menu::menu_custom_button(ui, arrow, |ui| calc_menu(app, ui)).response.on_hover_text("Analyses et réglages du calcul");
            let running = app.any_running();
            let label = if running { format!("{}  Calcul…", ic::SPINNER) } else { format!("{}  Calculer", ic::PLAY) };
            let tip = calc_tip(app);
            if ui.add_enabled_ui(!running, |ui| ui::primary(ui, &label)).inner.on_hover_text(tip).clicked() {
                let ctx = ui.ctx().clone();
                app.calculate(&ctx);
            }
            ui.add_space(4.0);
            ui::toolbar_scope(ui, |ui| {
                let sw_text = ui::tool_text(ui, ic::SCALES, app.project.self_weight.label());
                egui::ComboBox::from_id_salt("sw")
                    .selected_text(sw_text)
                    .width(200.0)
                    .show_ui(ui, |ui| {
                        for sw in [SelfWeight::Ignore, SelfWeight::Include, SelfWeight::Only] {
                            ui.selectable_value(&mut app.project.self_weight, sw, sw.label());
                        }
                    })
                    .response
                    .on_hover_text("Cas de charge calculé : avec ou sans le poids propre des poutres");
            });
        });
}

fn calc_tip(app: &App) -> String {
    let mut v = vec!["statique"];
    if app.project.run_instability {
        v.push("instabilité");
    }
    if app.project.run_dynamics {
        v.push("dynamique");
    }
    format!("Calculer (F5) : {}", v.join(" + "))
}

/// Menu du bouton « Calculer » : analyses lancées et leurs réglages.
fn calc_menu(app: &mut App, ui: &mut egui::Ui) {
    let th = ui::t(ui);
    ui.set_min_width(330.0);
    ui.label(RichText::new("Analyses lancées par Calculer (F5)").font(theme::semibold(12.5)).color(th.muted));
    ui.add_space(2.0);
    let p = &mut app.project;
    ui.add_enabled(false, egui::Checkbox::new(&mut true, format!("{}  Statique (toujours)", ic::CHART_BAR)));
    ui.checkbox(&mut p.run_instability, format!("{}  Instabilité : flambement, déversement", ic::WAVE_SINE));
    ui.add_enabled_ui(p.run_instability, |ui| {
        ui.horizontal(|ui| {
            ui.add_space(26.0);
            ui.label(RichText::new("modes").color(th.muted));
            ui.add(egui::DragValue::new(&mut p.buckling_modes).range(1..=20));
        });
    });
    ui.checkbox(&mut p.run_dynamics, format!("{}  Dynamique : vibrations à vide et sous charge", ic::WAVEFORM));
    ui.add_enabled_ui(p.run_dynamics, |ui| {
        ui.horizontal(|ui| {
            ui.add_space(26.0);
            ui.label(RichText::new("modes").color(th.muted));
            ui.add(egui::DragValue::new(&mut p.vibration_modes).range(1..=20));
            ui.label(RichText::new("charge P/P_cr").color(th.muted));
            ui.add(egui::DragValue::new(&mut p.load_fraction).range(0.0..=0.99).speed(0.01).fixed_decimals(2))
                .on_hover_text("Fraction de la charge critique sous laquelle les modes de vibration sont aussi calculés");
        });
    });
    ui.separator();
    ui.horizontal(|ui| {
        ui.label("Sous-éléments par poutre (modes)");
        ui.add(egui::DragValue::new(&mut p.buckling_subdivisions).range(2..=64))
            .on_hover_text("Discrétisation des déformées modales. 32 : erreur < 0,2 % sur le déversement.");
    });
    ui.checkbox(&mut app.auto_calc, "Calcul statique automatique après chaque modification");
    ui.add_space(4.0);
    if ui::primary(ui, &format!("{}  Calculer", ic::PLAY)).clicked() {
        ui.close_menu();
        let ctx = ui.ctx().clone();
        app.calculate(&ctx);
    }
}

fn examples_menu(app: &mut App, ui: &mut egui::Ui) {
    ui.set_min_width(300.0);
    let mut group = "";
    for (i, (g, t, d)) in examples::LIST.iter().enumerate() {
        if *g != group {
            if !group.is_empty() {
                ui.separator();
            }
            ui.label(RichText::new(*g).font(theme::semibold(11.5)).color(ui::t(ui).faint));
            group = g;
        }
        if ui.button(*t).on_hover_text(*d).clicked() {
            ui.close_menu();
            app.request(Pending::Example(i));
        }
    }
}

fn file_menu(app: &mut App, ui: &mut egui::Ui) {
    ui.set_min_width(260.0);
    let item = |ui: &mut egui::Ui, icon: &str, text: &str, sc: &str| ui.add(egui::Button::new(format!("{icon}   {text}")).shortcut_text(sc));
    if item(ui, ic::FILE_PLUS, "Nouvelle structure", &ui::sc("N")).clicked() {
        ui.close_menu();
        app.request(Pending::New);
    }
    if item(ui, ic::FOLDER_OPEN, "Ouvrir (.jfb, .STR)…", &ui::sc("O")).clicked() {
        ui.close_menu();
        app.request(Pending::Open(None));
    }
    ui.menu_button(format!("{}   Fichiers récents", ic::CLOCK_COUNTER_CLOCKWISE), |ui| {
        if app.recent.is_empty() {
            ui.label("(aucun)");
        }
        for r in app.recent.clone() {
            if ui.button(&r).clicked() {
                ui.close_menu();
                app.request(Pending::Open(Some(PathBuf::from(r))));
            }
        }
    });
    ui.separator();
    if item(ui, ic::FLOPPY_DISK, "Enregistrer", &ui::sc("S")).clicked() {
        ui.close_menu();
        app.save(false);
    }
    if item(ui, ic::FLOPPY_DISK_BACK, "Enregistrer sous…", "").clicked() {
        ui.close_menu();
        app.save(true);
    }
    ui.separator();
    if item(ui, ic::FILE_TEXT, "Exporter le rapport (.txt)…", "").clicked() {
        ui.close_menu();
        app.export_report();
    }
    if item(ui, ic::FILE_CSV, "Exporter les efforts (.csv)…", "").clicked() {
        ui.close_menu();
        app.export_csv(false);
    }
    if item(ui, ic::FILE_CSV, "Exporter déplacements et réactions (.csv)…", "").clicked() {
        ui.close_menu();
        app.export_csv(true);
    }
    if item(ui, ic::IMAGE, "Exporter la vue (.png)…", "").clicked() {
        ui.close_menu();
        let ctx = ui.ctx().clone();
        app.export_image(&ctx, false);
    }
    if item(ui, ic::FILE_SVG, "Exporter la vue (.svg)…", "").clicked() {
        ui.close_menu();
        let ctx = ui.ctx().clone();
        app.export_image(&ctx, true);
    }
    ui.separator();
    ui.horizontal(|ui| {
        ui.label("Seuil d'écrêtage");
        ui.add(egui::DragValue::new(&mut app.project.threshold).speed(0.0).custom_formatter(|v, _| format!("{v:.0e}")))
            .on_hover_text("Valeurs inférieures affichées 0.0000000 (bruit numérique)");
    });
    ui.separator();
    if item(ui, ic::INFO, "À propos de JEFBAR NG", "").clicked() {
        ui.close_menu();
        app.show_about = true;
    }
    if item(ui, ic::SIGN_OUT, "Quitter", "").clicked() {
        ui.close_menu();
        ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
    }
}

// ------------------------------------------------------------------ barre d'état

pub fn status_bar(app: &mut App, ctx: &egui::Context) {
    let th = theme(app.dark);
    egui::TopBottomPanel::bottom("status")
        .exact_height(26.0)
        .frame(egui::Frame::new().fill(th.surface).inner_margin(Margin::symmetric(14, 0)).stroke(Stroke::new(1.0_f32, th.border)))
        .show(ctx, |ui| {
            ui.horizontal_centered(|ui| {
                let small = |t: String, c: Color32| RichText::new(t).size(12.0).color(c);
                match &app.error {
                    Some(e) => {
                        ui.label(small(format!("{}  {}", ic::WARNING_CIRCLE, e.replace('\n', " ")), th.danger));
                    }
                    None => {
                        ui.label(small(format!("{}  {}", ic::INFO, app.status), th.muted));
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let m = &app.project.model;
                    ui.label(small(format!("{} · {}", m.units.force, m.units.length), th.muted));
                    ui.label(small("·".into(), th.faint));
                    ui.label(small(format!("{} nœuds · {} poutres", m.nodes.len(), m.beams.len()), th.muted));
                    if m.is_planar_xy() {
                        ui.label(small("·".into(), th.faint));
                        ui.label(small("problème plan OXY".into(), th.muted));
                    }
                });
            });
        });
}

// ------------------------------------------------------------------ navigation

const RAIL_W: f32 = 80.0;

fn rail_item(ui: &mut egui::Ui, icon: &str, label: &str, on: bool, state: Option<ResultState>) -> egui::Response {
    let busy = state == Some(ResultState::Running);
    let th = ui::t(ui);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(RAIL_W - 2.0, 50.0), Sense::click());
    let inner = rect.shrink2(Vec2::new(5.0, 2.0));
    if on {
        ui.painter().rect_filled(inner, CornerRadius::same(10), th.accent_soft);
        let bar = egui::Rect::from_min_size(egui::pos2(rect.left(), inner.top() + 12.0), Vec2::new(3.0, inner.height() - 24.0));
        ui.painter().rect_filled(bar, CornerRadius::same(2), th.accent);
    } else if resp.hovered() {
        ui.painter().rect_filled(inner, CornerRadius::same(10), th.hover);
    }
    let col = if on { th.accent } else if resp.hovered() { th.text } else { th.muted };
    let icon = if busy { ic::SPINNER } else { icon };
    ui.painter().text(inner.center() - Vec2::new(0.0, 8.0), egui::Align2::CENTER_CENTER, icon, egui::FontId::proportional(20.0), col);
    // libellé ajusté à la largeur du bouton
    let mut size = 10.5;
    let mut galley = ui.painter().layout_no_wrap(label.to_string(), theme::medium(size), col);
    while galley.size().x > inner.width() - 4.0 && size > 8.5 {
        size -= 0.5;
        galley = ui.painter().layout_no_wrap(label.to_string(), theme::medium(size), col);
    }
    ui.painter().galley(inner.center() + Vec2::new(-galley.size().x / 2.0, 13.0 - galley.size().y / 2.0), galley, col);
    // pastille d'état des résultats : vert à jour, orange périmé, rouge échec
    let dot = match state {
        Some(ResultState::UpToDate) => Some(th.success),
        Some(ResultState::Stale) => Some(th.warning),
        Some(ResultState::Failed) => Some(th.danger),
        _ => None,
    };
    if let Some(c) = dot {
        let center = inner.center() + Vec2::new(14.0, -17.0);
        ui.painter().circle(center, 4.0, c, Stroke::new(1.5_f32, th.surface));
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn rail(app: &mut App, ctx: &egui::Context) {
    let th = theme(app.dark);
    egui::SidePanel::left("rail")
        .exact_width(RAIL_W)
        .resizable(false)
        .frame(egui::Frame::new().fill(th.surface).inner_margin(Margin::symmetric(1, 8)).stroke(Stroke::new(1.0_f32, th.border)))
        .show(ctx, |ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            let groups: [&[Drawer]; 3] = [
                &[Drawer::Modele, Drawer::Noeuds, Drawer::Poutres, Drawer::Charges],
                &[Drawer::Statique, Drawer::Instabilite, Drawer::Dynamique],
                &[Drawer::Rapport, Drawer::Theorie],
            ];
            for (g, items) in groups.iter().enumerate() {
                if g > 0 {
                    let r = ui.allocate_exact_size(Vec2::new(RAIL_W - 2.0, 9.0), Sense::hover()).0;
                    ui.painter().hline(r.x_range().shrink(16.0), r.center().y, Stroke::new(1.0_f32, th.border));
                }
                for d in items.iter() {
                    let (icon, label, sub) = drawer_info(*d);
                    let on = app.drawer == Some(*d);
                    let state = match d {
                        Drawer::Statique => Some(app.state(None)),
                        Drawer::Instabilite => Some(app.state(Some(Analysis::Instabilite))),
                        Drawer::Dynamique => Some(app.state(Some(Analysis::Dynamique))),
                        _ => None,
                    };
                    let tip = match state {
                        Some(ResultState::UpToDate) => format!("{sub}\nRésultats à jour"),
                        Some(ResultState::Stale) => format!("{sub}\nRésultats périmés : relancer Calculer (F5)"),
                        Some(ResultState::Failed) => format!("{sub}\nLe dernier calcul a échoué"),
                        Some(ResultState::Running) => format!("{sub}\nCalcul en cours…"),
                        Some(ResultState::Missing) => format!("{sub}\nPas encore calculé"),
                        None => sub.to_string(),
                    };
                    if rail_item(ui, icon, label, on, state).on_hover_text(tip).clicked() {
                        app.drawer = if on { None } else { Some(*d) };
                    }
                }
            }
            ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                let collapsed = app.drawer.is_none();
                let tip = if collapsed { "Afficher le panneau" } else { "Masquer le panneau" };
                if ui::icon_button(ui, ic::SIDEBAR_SIMPLE, tip).clicked() {
                    app.drawer = if collapsed { Some(app.last_drawer) } else { None };
                }
            });
        });
    if let Some(d) = app.drawer {
        app.last_drawer = d;
    }
}

pub fn drawer(app: &mut App, ctx: &egui::Context) {
    let Some(d) = app.drawer else { return };
    let th = theme(app.dark);
    egui::SidePanel::left("drawer")
        .resizable(true)
        .default_width(490.0)
        .width_range(360.0..=820.0)
        .frame(egui::Frame::new().fill(th.bg).inner_margin(Margin { left: 14, right: 10, top: 14, bottom: 6 }).stroke(Stroke::new(1.0_f32, th.border)))
        .show(ctx, |ui| {
            let (icon, title, sub) = drawer_info(d);
            ui.horizontal(|ui| {
                ui.label(RichText::new(icon).size(22.0).color(th.accent));
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    ui.label(RichText::new(title).font(theme::semibold(18.0)).color(th.text));
                    ui.label(RichText::new(sub).size(12.0).color(th.muted));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui::icon_button(ui, ic::X, "Fermer le panneau").clicked() {
                        app.drawer = None;
                    }
                });
            });
            ui.add_space(10.0);
            egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
                ui.set_width(ui.available_width() - 4.0);
                match d {
                    Drawer::Modele => editor::modele(app, ui),
                    Drawer::Noeuds => editor::noeuds(app, ui),
                    Drawer::Poutres => editor::poutres(app, ui),
                    Drawer::Charges => editor::charges(app, ui),
                    Drawer::Statique => editor::statique(app, ui),
                    Drawer::Instabilite => editor::instabilite(app, ui),
                    Drawer::Dynamique => editor::dynamique(app, ui),
                    Drawer::Rapport => editor::rapport(app, ui),
                    Drawer::Theorie => theory::show(app, ui),
                }
            });
        });
}

// ------------------------------------------------------------------ dialogues

pub fn dialogs(app: &mut App, ctx: &egui::Context) {
    let th = theme(app.dark);
    if app.show_help {
        let mut open = true;
        egui::Window::new(RichText::new(format!("{}  Aide de JEFBAR NG", ic::QUESTION)).font(theme::semibold(15.0)))
            .open(&mut open)
            .default_size([720.0, 520.0])
            .resizable(true)
            .collapsible(false)
            .show(ctx, |ui| {
                ui.horizontal_top(|ui| {
                    ui.vertical(|ui| {
                        ui.set_width(200.0);
                        for (i, (t, _)) in help::SECTIONS.iter().enumerate() {
                            let on = app.help_page == i;
                            let resp = ui.add_sized([200.0, 28.0], egui::SelectableLabel::new(on, *t));
                            if resp.clicked() {
                                app.help_page = i;
                            }
                        }
                    });
                    ui.add_space(8.0);
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        let (t, body) = help::SECTIONS[app.help_page];
                        ui.label(RichText::new(t).font(theme::semibold(18.0)));
                        ui.add_space(8.0);
                        ui.label(RichText::new(body).size(13.5));
                    });
                });
            });
        app.show_help = open;
    }
    if app.show_about {
        let r = egui::Modal::new(egui::Id::new("about")).show(ctx, |ui| {
            ui.set_width(420.0);
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(Vec2::splat(40.0), Sense::hover());
                ui.painter().rect_filled(r, CornerRadius::same(10), th.accent);
                ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, ic::BRIDGE, egui::FontId::proportional(24.0), Color32::WHITE);
                ui.vertical(|ui| {
                    ui.label(RichText::new("JEFBAR NG").font(theme::semibold(20.0)));
                    ui.label(RichText::new(format!("Version {}", env!("CARGO_PKG_VERSION"))).color(th.muted));
                });
            });
            ui.add_space(10.0);
            ui.label("Calcul de structures à poutres droites en 3D par la méthode des déplacements.");
            ui.label("Réécriture moderne de JEFBAR 09 (Delphi, ENTPE / École Centrale de Lyon).");
            ui.add_space(6.0);
            ui.label(RichText::new("Efforts intérieurs (convention actuelle du cours), instabilités (flambement, déversement), vibrations, vue 3D interactive.").color(th.muted));
            ui.label(RichText::new("École Centrale de Lyon — GMtc2 « RdM et instabilités ».").color(th.muted));
            ui.add_space(6.0);
            ui.label(RichText::new("Polices Inter et JetBrains Mono (SIL OFL), icônes Phosphor (MIT).").size(11.5).color(th.faint));
            ui.add_space(10.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| ui::primary(ui, "Fermer").clicked()).inner
        });
        if r.inner || r.should_close() {
            app.show_about = false;
        }
    }
    if let Some(p) = app.confirm.clone() {
        let mut choice = None;
        let r = egui::Modal::new(egui::Id::new("confirm")).show(ctx, |ui| {
            ui.set_width(400.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(ic::WARNING_CIRCLE).size(24.0).color(th.warning));
                ui.label(RichText::new("Modifications non enregistrées").font(theme::semibold(16.0)));
            });
            ui.add_space(6.0);
            ui.label(format!("La structure « {} » a été modifiée. Voulez-vous enregistrer les modifications ?", app.project.model.name));
            ui.add_space(12.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui::primary(ui, "Enregistrer").clicked() {
                    choice = Some(0);
                }
                if ui::secondary(ui, "Ne pas enregistrer").clicked() {
                    choice = Some(1);
                }
                if ui::ghost(ui, "Annuler").clicked() {
                    choice = Some(2);
                }
            });
        });
        if r.should_close() && choice.is_none() {
            choice = Some(2);
        }
        match choice {
            Some(0) => {
                app.confirm = None;
                if app.save(false) {
                    app.after_confirm(ctx, p);
                }
            }
            Some(1) => {
                app.confirm = None;
                app.after_confirm(ctx, p);
            }
            Some(_) => app.confirm = None,
            None => {}
        }
    }
}
