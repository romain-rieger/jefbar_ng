//! Cadre de l'application : en-tête, barre de navigation, panneau latéral, barre d'état, dialogues.

use crate::app::{App, Drawer, Pending};
use crate::editor;
use crate::examples;
use crate::help;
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
        Drawer::Resultats => (ic::CHART_BAR, "Résultats", "Calcul statique linéaire"),
        Drawer::Flambement => (ic::WAVE_SINE, "Flambement", "Charges critiques et modes"),
        Drawer::Rapport => (ic::FILE_TEXT, "Rapport", "Données et résultats au format texte"),
    }
}

// ------------------------------------------------------------------ en-tête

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
                ui.add_space(10.0);

                // fichier courant
                let name = match &app.path {
                    Some(p) => p.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default(),
                    None => app.project.model.name.clone(),
                };
                egui::Frame::new().fill(th.surface2).corner_radius(CornerRadius::same(8)).inner_margin(Margin::symmetric(10, 4)).show(ui, |ui| {
                    ui.label(RichText::new(ic::FILE).color(th.muted));
                    ui.label(RichText::new(name).font(theme::medium(13.0)).color(th.text));
                    if app.dirty() {
                        ui.label(RichText::new("●").size(9.0).color(th.warning)).on_hover_text("Modifications non enregistrées");
                    }
                });
                ui.add_space(6.0);

                // menus
                ui.menu_button(RichText::new(format!("{}  Fichier", ic::FOLDER_OPEN)).font(theme::medium(13.0)), |ui| file_menu(app, ui));
                ui.menu_button(RichText::new(format!("{}  Exemples", ic::BOOKS)).font(theme::medium(13.0)), |ui| {
                    for (i, (t, d)) in examples::LIST.iter().enumerate() {
                        if ui.button(*t).on_hover_text(*d).clicked() {
                            ui.close_menu();
                            app.request(Pending::Example(i));
                        }
                    }
                });
                ui.add_space(4.0);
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
                    // état du calcul
                    if app.buckling_running() {
                        ui::status_chip(ui, ic::SPINNER, "Flambement…", th.accent);
                    } else if app.results().is_some() {
                        ui::status_chip(ui, ic::CHECK_CIRCLE, "Résultats à jour", th.success);
                    } else if app.error.is_some() {
                        ui::status_chip(ui, ic::X_CIRCLE, "Calcul impossible", th.danger).on_hover_text(app.error.clone().unwrap_or_default());
                    } else {
                        ui::status_chip(ui, ic::WARNING_CIRCLE, "À recalculer", th.warning);
                    }
                    ui.add_space(6.0);
                    let running = app.buckling_running();
                    if ui.add_enabled_ui(!running, |ui| ui::secondary(ui, &format!("{}  Flambement", ic::WAVE_SINE))).inner.on_hover_text("Charges critiques et modes (F6)").clicked() {
                        app.start_buckling(ui.ctx());
                        app.drawer = Some(Drawer::Flambement);
                    }
                    egui::ComboBox::from_id_salt("sw")
                        .width(170.0)
                        .selected_text(RichText::new(format!("{}  {}", ic::SCALES, app.project.self_weight.label())).size(12.5))
                        .show_ui(ui, |ui| {
                            for sw in [SelfWeight::Ignore, SelfWeight::Include, SelfWeight::Only] {
                                ui.selectable_value(&mut app.project.self_weight, sw, sw.label());
                            }
                        });
                    if ui::primary(ui, &format!("{}  Calculer", ic::PLAY)).on_hover_text("Calcul statique (F5)").clicked() {
                        app.compute();
                        app.drawer = Some(Drawer::Resultats);
                        if app.error.is_none() {
                            app.status = "Calcul effectué.".into();
                        }
                    }
                });
            });
        });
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
    ui.checkbox(&mut app.auto_calc, "Calcul automatique");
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

fn rail_item(ui: &mut egui::Ui, icon: &str, label: &str, on: bool) -> egui::Response {
    let th = ui::t(ui);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(64.0, 54.0), Sense::click());
    let inner = rect.shrink2(Vec2::new(6.0, 2.0));
    if on {
        ui.painter().rect_filled(inner, CornerRadius::same(10), th.accent_soft);
        let bar = egui::Rect::from_min_size(egui::pos2(rect.left(), inner.top() + 12.0), Vec2::new(3.0, inner.height() - 24.0));
        ui.painter().rect_filled(bar, CornerRadius::same(2), th.accent);
    } else if resp.hovered() {
        ui.painter().rect_filled(inner, CornerRadius::same(10), th.hover);
    }
    let col = if on { th.accent } else if resp.hovered() { th.text } else { th.muted };
    ui.painter().text(inner.center() - Vec2::new(0.0, 8.0), egui::Align2::CENTER_CENTER, icon, egui::FontId::proportional(21.0), col);
    ui.painter().text(inner.center() + Vec2::new(0.0, 14.0), egui::Align2::CENTER_CENTER, label, theme::medium(10.5), col);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn rail(app: &mut App, ctx: &egui::Context) {
    let th = theme(app.dark);
    egui::SidePanel::left("rail")
        .exact_width(66.0)
        .resizable(false)
        .frame(egui::Frame::new().fill(th.surface).inner_margin(Margin::symmetric(1, 10)).stroke(Stroke::new(1.0_f32, th.border)))
        .show(ctx, |ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            let items = [
                Drawer::Modele,
                Drawer::Noeuds,
                Drawer::Poutres,
                Drawer::Charges,
                Drawer::Resultats,
                Drawer::Flambement,
                Drawer::Rapport,
            ];
            for (k, d) in items.iter().enumerate() {
                if k == 4 {
                    ui.add_space(4.0);
                    let r = ui.allocate_exact_size(Vec2::new(64.0, 9.0), Sense::hover()).0;
                    ui.painter().hline(r.x_range().shrink(14.0), r.center().y, Stroke::new(1.0_f32, th.border));
                }
                let (icon, label, _) = drawer_info(*d);
                let on = app.drawer == Some(*d);
                if rail_item(ui, icon, label, on).clicked() {
                    app.drawer = if on { None } else { Some(*d) };
                }
            }
            ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                let collapsed = app.drawer.is_none();
                let (icon, tip) = if collapsed { (ic::SIDEBAR_SIMPLE, "Afficher le panneau") } else { (ic::SIDEBAR_SIMPLE, "Masquer le panneau") };
                if ui::icon_button(ui, icon, tip).clicked() {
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
                    Drawer::Resultats => editor::resultats(app, ui),
                    Drawer::Flambement => editor::flambement(app, ui),
                    Drawer::Rapport => editor::rapport(app, ui),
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
            ui.label(RichText::new("Contraintes normales, flambement linéaire, vue 3D interactive, convention actuelle des efforts intérieurs.").color(th.muted));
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
