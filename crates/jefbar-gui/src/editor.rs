//! Contenu des panneaux latéraux : modèle, nœuds, poutres, charges, résultats, flambement, rapport.

use crate::app::{Analysis, App, ResultState};
use crate::ui::{self, col, hint, num_w};
use crate::view3d::{fmt4, Layer, Pick};
use eframe::egui::{self, RichText, Ui};
use egui_phosphor::regular as ic;
use jefbar_core::edit;
use jefbar_core::frame;
use jefbar_core::io::report::fmt;
use jefbar_core::model::*;

const NW: f32 = 64.0; // largeur des champs numériques dans les tableaux

pub fn short_support(k: SupportKind) -> &'static str {
    match k {
        SupportKind::Aucune => "Libre",
        SupportKind::Encastrement => "Encastrement",
        SupportKind::Rotule3D => "Rotule 3D",
        SupportKind::ArticulationOX => "Articulation // OX",
        SupportKind::ArticulationOY => "Articulation // OY",
        SupportKind::ArticulationOZ => "Articulation // OZ",
        SupportKind::AppuiPlanOXY => "Appui plan // OXY",
        SupportKind::AppuiPlanOYZ => "Appui plan // OYZ",
        SupportKind::AppuiPlanOXZ => "Appui plan // OXZ",
        SupportKind::NonStandard => "Non standard",
    }
}

pub fn support_combo(ui: &mut Ui, id: impl std::hash::Hash, r: &mut [Option<f64>; 6], width: f32) {
    let kind = SupportKind::classify(r);
    egui::ComboBox::from_id_salt(id).width(width).selected_text(short_support(kind)).show_ui(ui, |ui| {
        for k in SupportKind::ALL {
            if k == SupportKind::NonStandard {
                continue;
            }
            if ui.selectable_label(k == kind, short_support(k)).clicked() {
                *r = k.pattern();
            }
        }
    });
}

pub fn dof_editor(ui: &mut Ui, r: &mut [Option<f64>; 6]) {
    egui::Grid::new(ui.next_auto_id()).num_columns(6).spacing([6.0, 4.0]).show(ui, |ui| {
        for name in DOF_NAMES {
            col(ui, name);
        }
        ui.end_row();
        for v in r.iter_mut() {
            let mut imposed = v.is_some();
            if ui.checkbox(&mut imposed, "").on_hover_text("coché : imposé ; décoché : libre").changed() {
                *v = if imposed { Some(0.0) } else { None };
            }
        }
        ui.end_row();
        for v in r.iter_mut() {
            match v {
                Some(x) => {
                    num_w(ui, x, 54.0);
                }
                None => {
                    let c = ui::t(ui).faint;
                    ui.label(RichText::new("libre").size(12.0).color(c));
                }
            }
        }
        ui.end_row();
    });
}

pub fn section_combo(ui: &mut Ui, id: impl std::hash::Hash, v: &mut usize, sections: &[Section], width: f32) {
    let txt = sections.get(*v).map(|s| s.name.clone()).unwrap_or("?".into());
    egui::ComboBox::from_id_salt(id).width(width).selected_text(txt).show_ui(ui, |ui| {
        for (i, s) in sections.iter().enumerate() {
            ui.selectable_value(v, i, format!("{}  {}", i + 1, s.name));
        }
    });
}

pub fn releases_editor(ui: &mut Ui, rel: &mut [[bool; 6]; 2]) {
    egui::Grid::new(ui.next_auto_id()).num_columns(7).spacing([10.0, 4.0]).show(ui, |ui| {
        ui.label("");
        for n in ["u1", "u2", "u3", "θ1", "θ2", "θ3"] {
            col(ui, n);
        }
        ui.end_row();
        for (e, lab) in [(0, "amont"), (1, "aval")] {
            ui.label(RichText::new(lab).size(12.5));
            for k in 0..6 {
                ui.checkbox(&mut rel[e][k], "");
            }
            ui.end_row();
        }
    });
    ui.horizontal(|ui| {
        if ui.small_button("Rotule θ3 amont").clicked() {
            rel[0][5] = true;
        }
        if ui.small_button("Rotule θ3 aval").clicked() {
            rel[1][5] = true;
        }
        if ui.small_button("Aucun").clicked() {
            *rel = [[false; 6]; 2];
        }
    });
}

fn release_code(rel: &[[bool; 6]; 2]) -> String {
    if !rel.iter().flatten().any(|&x| x) {
        return "—".into();
    }
    let c = |r: &[bool; 6]| r.iter().map(|&x| if x { '1' } else { '0' }).collect::<String>();
    format!("{}/{}", c(&rel[0]), c(&rel[1]))
}

fn rect_props(h: f64, b: f64) -> (f64, f64, f64, f64) {
    let (a, c) = if h >= b { (h, b) } else { (b, h) };
    let it = a * c.powi(3) * (1.0 / 3.0 - 0.21 * c / a * (1.0 - c.powi(4) / (12.0 * a.powi(4))));
    (h * b, b * h.powi(3) / 12.0, h * b.powi(3) / 12.0, it)
}

// ------------------------------------------------------------------ modèle

pub fn modele(app: &mut App, ui: &mut Ui) {
    let mut message = None;
    let m = &mut app.project.model;
    ui::card(ui, ic::CUBE, "Structure", |ui| {
        egui::Grid::new("units").num_columns(2).spacing([12.0, 8.0]).show(ui, |ui| {
            ui.label("Nom");
            ui.add(egui::TextEdit::singleline(&mut m.name).desired_width(230.0));
            ui.end_row();
            ui.label("Unités");
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut m.units.force).desired_width(54.0)).on_hover_text("Unité de force");
                ui.label("·");
                ui.add(egui::TextEdit::singleline(&mut m.units.length).desired_width(54.0)).on_hover_text("Unité de longueur");
            });
            ui.end_row();
        });
        hint(ui, "Les unités sont des libellés : saisir des données cohérentes (N et mm ⇒ E en MPa, ρg en N/mm³).");
    });

    ui::card(ui, ic::FLASK, &format!("Matériaux · {}", m.materials.len()), |ui| {
        let mut del = None;
        egui::Grid::new("mats").num_columns(6).spacing([6.0, 6.0]).show(ui, |ui| {
            for h in ["", "Nom", "E", "ν", "ρg", ""] {
                col(ui, h);
            }
            ui.end_row();
            for (i, mt) in m.materials.iter_mut().enumerate() {
                ui::index_chip(ui, i + 1, false);
                ui.add_sized([96.0, 24.0], egui::TextEdit::singleline(&mut mt.name));
                num_w(ui, &mut mt.e, 76.0);
                num_w(ui, &mut mt.nu, 48.0);
                num_w(ui, &mut mt.gamma, 70.0);
                if ui::delete(ui, "Supprimer ce matériau") {
                    del = Some(i);
                }
                ui.end_row();
            }
        });
        if let Some(i) = del {
            if let Err(e) = edit::delete_material(m, i) {
                message = Some(e);
            }
        }
        if ui::add_button(ui, "Matériau").clicked() {
            m.materials.push(Material { name: format!("MAT{}", m.materials.len() + 1), e: 2.1e5, nu: 0.3, gamma: 7.85e-5 });
        }
    });

    ui::card(ui, ic::STACK, &format!("Sections · {}", m.sections.len()), |ui| {
        hint(ui, "J2 = ∫x2² dS (flexion Mf3), J3 = ∫x3² dS (flexion Mf2), I = inertie de torsion.");
        ui.add_space(4.0);
        let mut del = None;
        let mats: Vec<String> = m.materials.iter().map(|x| x.name.clone()).collect();
        let th = ui::t(ui);
        for (i, s) in m.sections.iter_mut().enumerate() {
            egui::Frame::new()
                .fill(th.surface2)
                .corner_radius(egui::CornerRadius::same(10))
                .inner_margin(egui::Margin::same(10))
                .outer_margin(egui::Margin { left: 0, right: 0, top: 0, bottom: 8 })
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui::index_chip(ui, i + 1, false);
                        ui.add_sized([130.0, 24.0], egui::TextEdit::singleline(&mut s.name));
                        let mt = mats.get(s.material).cloned().unwrap_or("?".into());
                        egui::ComboBox::from_id_salt(("secmat", i)).width(96.0).selected_text(mt).show_ui(ui, |ui| {
                            for (k, n) in mats.iter().enumerate() {
                                ui.selectable_value(&mut s.material, k, n);
                            }
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui::delete(ui, "Supprimer cette section") {
                                del = Some(i);
                            }
                            ui.menu_button(RichText::new(format!("{} Rectangle", ic::SQUARE)).size(12.5), |ui| {
                                let id = ui.make_persistent_id(("rect", i));
                                let mut hb: (f64, f64) = ui.data_mut(|d| *d.get_temp_mut_or(id, (20.0, 10.0)));
                                ui.label(RichText::new("Section rectangulaire h × b").strong());
                                egui::Grid::new(("rectg", i)).num_columns(2).show(ui, |ui| {
                                    ui.label("h (selon x2)");
                                    ui::num(ui, &mut hb.0);
                                    ui.end_row();
                                    ui.label("b (selon x3)");
                                    ui::num(ui, &mut hb.1);
                                    ui.end_row();
                                });
                                ui.data_mut(|d| d.insert_temp(id, hb));
                                if ui::primary(ui, "Calculer S, J2, J3 et I").clicked() {
                                    let (a, j2, j3, it) = rect_props(hb.0, hb.1);
                                    s.area = a;
                                    s.j2 = j2;
                                    s.j3 = j3;
                                    s.it = it;
                                    ui.close_menu();
                                }
                            })
                            .response
                            .on_hover_text("Calculer les caractéristiques d'un rectangle");
                        });
                    });
                    egui::Grid::new(("secg", i)).num_columns(4).spacing([6.0, 4.0]).show(ui, |ui| {
                        for h in ["S", "J2", "J3", "I torsion"] {
                            col(ui, h);
                        }
                        ui.end_row();
                        num_w(ui, &mut s.area, 78.0);
                        num_w(ui, &mut s.j2, 78.0);
                        num_w(ui, &mut s.j3, 78.0);
                        num_w(ui, &mut s.it, 78.0);
                        ui.end_row();
                    });
                });
        }
        if let Some(i) = del {
            if let Err(e) = edit::delete_section(m, i) {
                message = Some(e);
            }
        }
        if ui::add_button(ui, "Section").clicked() {
            let (a, j2, j3, it) = rect_props(20.0, 10.0);
            m.sections.push(Section {
                name: format!("SEC{}", m.sections.len() + 1),
                area: a,
                j2,
                j3,
                it,
                material: 0,
            });
        }
    });
    if let Some(msg) = message {
        app.error = Some(msg);
    }
}

// ------------------------------------------------------------------ nœuds

pub fn noeuds(app: &mut App, ui: &mut Ui) {
    let sel = app.sel;
    let mut select = None;
    let mut message = None;
    let m = &mut app.project.model;
    let n = m.nodes.len();
    ui::card(ui, ic::GRAPH, &format!("Nœuds · {n}"), |ui| {
        hint(ui, "Coordonnées et liaisons en repère global. ⚙ : liaison non standard ou déplacement imposé (tassement…).");
        ui.add_space(4.0);
        let mut del = None;
        let open_id = ui.make_persistent_id("node_open");
        let mut open: Option<usize> = ui.data_mut(|d| d.get_temp(open_id)).unwrap_or(None);
        egui::Grid::new("nodes").num_columns(7).spacing([5.0, 6.0]).show(ui, |ui| {
            for h in ["", "X", "Y", "Z", "Liaison", "", ""] {
                col(ui, h);
            }
            ui.end_row();
            for (i, nd) in m.nodes.iter_mut().enumerate() {
                if ui::index_chip(ui, i + 1, sel == Some(Pick::Node(i))).clicked() {
                    select = Some(Pick::Node(i));
                }
                num_w(ui, &mut nd.x, NW);
                num_w(ui, &mut nd.y, NW);
                num_w(ui, &mut nd.z, NW);
                support_combo(ui, ("sup", i), &mut nd.restraint, 128.0);
                if ui::icon_toggle(ui, ic::GEAR, open == Some(i), "Déplacements imposés / liaison non standard").clicked() {
                    open = if open == Some(i) { None } else { Some(i) };
                }
                if ui::delete(ui, "Supprimer le nœud (et les poutres qui y aboutissent)") {
                    del = Some(i);
                }
                ui.end_row();
                if open == Some(i) {
                    ui.label("");
                    ui.scope(|ui| dof_editor(ui, &mut nd.restraint));
                    ui.end_row();
                }
            }
        });
        ui.data_mut(|d| d.insert_temp(open_id, open));
        if let Some(i) = del {
            let k = edit::delete_node(m, i);
            message = Some(format!("Nœud {} supprimé ({} poutre(s) supprimée(s)).", i + 1, k));
        }
        if ui::add_button(ui, "Nœud").clicked() {
            let p = m.nodes.last().map(|n| n.pos()).unwrap_or([0.0; 3]);
            m.nodes.push(Node::new(p[0], p[1], p[2]));
            select = Some(Pick::Node(m.nodes.len() - 1));
        }
    });
    if select.is_some() {
        app.sel = select;
    }
    if let Some(msg) = message {
        app.status = msg;
    }
}

// ------------------------------------------------------------------ poutres

pub fn poutres(app: &mut App, ui: &mut Ui) {
    let sel = app.sel;
    let mut select = None;
    let mut message = None;
    let (mut na, mut nb, mut ns) = app.new_beam;
    {
        let m = &mut app.project.model;
        let nn = m.nodes.len();
        let sections = m.sections.clone();
        let lengths: Vec<Option<f64>> = (0..m.beams.len())
            .map(|i| {
                let b = &m.beams[i];
                (b.a < nn && b.b < nn).then(|| m.beam_length(i))
            })
            .collect();
        ui::card(ui, ic::LINE_SEGMENT, &format!("Poutres · {}", m.beams.len()), |ui| {
            hint(ui, "Amont ➡ aval définit x1 ; ψ (°) tourne le repère local autour de x1 ; ddl internes : 1 = libéré (u1 u2 u3 θ1 θ2 θ3, amont/aval).");
            ui.add_space(4.0);
            let mut del = None;
            let mut split = None;
            egui::Grid::new("beams").num_columns(9).spacing([5.0, 6.0]).show(ui, |ui| {
                for h in ["", "amont", "aval", "section", "ψ", "L", "ddl int.", "", ""] {
                    col(ui, h);
                }
                ui.end_row();
                for (i, b) in m.beams.iter_mut().enumerate() {
                    if ui::index_chip(ui, i + 1, sel == Some(Pick::Beam(i))).clicked() {
                        select = Some(Pick::Beam(i));
                    }
                    ui::index(ui, &mut b.a, nn);
                    ui::index(ui, &mut b.b, nn);
                    section_combo(ui, ("bsec", i), &mut b.section, &sections, 92.0);
                    num_w(ui, &mut b.psi_deg, 44.0);
                    ui.label(RichText::new(lengths[i].map(fmt4).unwrap_or("?".into())).size(12.5));
                    ui.menu_button(RichText::new(release_code(&b.releases)).monospace().size(11.5), |ui| releases_editor(ui, &mut b.releases))
                        .response
                        .on_hover_text("Degrés de liberté internes");
                    if ui::icon_button(ui, ic::SCISSORS, "Discrétiser : insérer un nœud au milieu").clicked() {
                        split = Some(i);
                    }
                    if ui::delete(ui, "Supprimer la poutre") {
                        del = Some(i);
                    }
                    ui.end_row();
                }
            });
            if let Some(i) = split {
                let n = edit::split_beam(m, i, 0.5);
                message = Some(format!("Poutre {} discrétisée : nœud {} créé, poutre {} ajoutée.", i + 1, n + 1, m.beams.len()));
            }
            if let Some(i) = del {
                edit::delete_beam(m, i);
            }
        });
        ui::card(ui, ic::PLUS_CIRCLE, "Nouvelle poutre", |ui| {
            ui.horizontal(|ui| {
                ui.label("de");
                ui::index(ui, &mut na, nn);
                ui.label("à");
                ui::index(ui, &mut nb, nn);
                section_combo(ui, "newsec", &mut ns, &sections, 110.0);
                if ui::primary(ui, &format!("{}  Ajouter", ic::PLUS)).clicked() {
                    if na != nb && na < nn && nb < nn && !sections.is_empty() {
                        m.beams.push(Beam::new(na, nb, ns.min(sections.len() - 1)));
                        select = Some(Pick::Beam(m.beams.len() - 1));
                    } else {
                        message = Some("Poutre impossible : deux nœuds distincts et une section sont nécessaires.".into());
                    }
                }
            });
            hint(ui, "Astuce : outil « Poutre » de la vue, puis clic sur le nœud amont et le nœud aval.");
        });
    }
    app.new_beam = (na, nb, ns);
    if select.is_some() {
        app.sel = select;
    }
    if let Some(msg) = message {
        app.status = msg;
    }
}

// ------------------------------------------------------------------ charges

pub fn charges(app: &mut App, ui: &mut Ui) {
    let sel = app.sel;
    let mut select = None;
    ui::card(ui, ic::SCALES, "Poids propre", |ui| {
        let m = &app.project.model;
        if m.validate().is_empty() {
            ui.label(format!("Poids de la structure : {} {} (ρg·S·L selon −Y).", fmt4(m.weight()), m.units.force));
        }
        hint(ui, &format!(
            "Cas calculé : {}. Il se choisit dans l'en-tête, juste avant le bouton Calculer.",
            app.project.self_weight.label().to_lowercase()
        ));
    });
    let m = &mut app.project.model;
    let nn = m.nodes.len();
    let nb = m.beams.len();
    ui::card(ui, ic::ARROW_FAT_DOWN, &format!("Forces et couples aux nœuds · {}", m.loads.nodal.len()), |ui| {
        hint(ui, "Repère global.");
        let mut del = None;
        egui::Grid::new("nodal").num_columns(8).spacing([4.0, 6.0]).show(ui, |ui| {
            for h in ["nœud", "FX", "FY", "FZ", "CX", "CY", "CZ", ""] {
                col(ui, h);
            }
            ui.end_row();
            for (i, l) in m.loads.nodal.iter_mut().enumerate() {
                ui::index(ui, &mut l.node, nn);
                for v in l.values.iter_mut() {
                    num_w(ui, v, 52.0);
                }
                if ui::delete(ui, "Supprimer") {
                    del = Some(i);
                }
                ui.end_row();
            }
        });
        if let Some(i) = del {
            m.loads.nodal.remove(i);
        }
        if ui::add_button(ui, "Force nodale").clicked() {
            let node = match sel {
                Some(Pick::Node(i)) => i,
                _ => 0,
            };
            m.loads.nodal.push(NodalLoad { node, values: [0.0; 6] });
            select = Some(Pick::Node(node));
        }
    });
    ui::card(ui, ic::ARROWS_DOWN_UP, &format!("Charges réparties · {}", m.loads.distributed.len()), |ui| {
        hint(ui, "Repère local, par unité de longueur, variation linéaire de l'amont à l'aval.");
        let mut del = None;
        egui::Grid::new("dist").num_columns(8).spacing([4.0, 6.0]).show(ui, |ui| {
            for h in ["poutre", "p1 a", "p2 a", "p3 a", "p1 b", "p2 b", "p3 b", ""] {
                col(ui, h);
            }
            ui.end_row();
            for (i, d) in m.loads.distributed.iter_mut().enumerate() {
                ui::index(ui, &mut d.beam, nb);
                for v in d.start.iter_mut().chain(d.end.iter_mut()) {
                    num_w(ui, v, 52.0);
                }
                if ui::delete(ui, "Supprimer") {
                    del = Some(i);
                }
                ui.end_row();
            }
        });
        if let Some(i) = del {
            m.loads.distributed.remove(i);
        }
        if ui::add_button(ui, "Charge répartie").clicked() && nb > 0 {
            let beam = match sel {
                Some(Pick::Beam(i)) => i,
                _ => 0,
            };
            m.loads.distributed.push(DistributedLoad { beam, start: [0.0; 3], end: [0.0; 3] });
            select = Some(Pick::Beam(beam));
        }
        hint(ui, "a = amont, b = aval. Charge concentrée en travée ou partiellement répartie : discrétiser la poutre.");
    });
    let imposed: Vec<String> = m
        .nodes
        .iter()
        .enumerate()
        .filter(|(_, n)| n.restraint.iter().any(|r| matches!(r, Some(v) if *v != 0.0)))
        .map(|(i, n)| {
            let s: Vec<String> = n
                .restraint
                .iter()
                .enumerate()
                .filter_map(|(k, r)| r.filter(|v| *v != 0.0).map(|v| format!("{} = {}", DOF_NAMES[k], fmt4(v))))
                .collect();
            format!("Nœud {} : {}", i + 1, s.join(", "))
        })
        .collect();
    ui::card(ui, ic::ARROW_LINE_DOWN, "Déplacements imposés", |ui| {
        hint(ui, "Les déplacements imposés non nuls se saisissent avec ⚙ dans la liste des nœuds ou dans l'inspecteur.");
        for s in imposed {
            ui.label(s);
        }
    });
    if select.is_some() {
        app.sel = select;
    }
}

// ------------------------------------------------------------------ résultats

fn row6(ui: &mut Ui, label: String, v: &[f64], thr: f64) {
    ui.label(RichText::new(label).size(12.5));
    for x in v {
        ui::value(ui, fmt(*x, thr));
    }
    ui.end_row();
}

fn not_computed(app: &mut App, ui: &mut Ui) {
    ui::card(ui, ic::WARNING_CIRCLE, "Pas de résultats", |ui| {
        if let Some(e) = app.error.clone() {
            let c = ui::t(ui).danger;
            ui.label(RichText::new(e).color(c));
        } else {
            hint(ui, "Les résultats ne correspondent pas aux données actuelles.");
        }
        ui.add_space(4.0);
        if ui::primary(ui, &format!("{}  Calculer (F5)", ic::PLAY)).clicked() {
            let ctx = ui.ctx().clone();
            app.calculate(&ctx);
        }
    });
}

pub fn statique(app: &mut App, ui: &mut Ui) {
    let thr = app.project.threshold;
    if app.results().is_none() {
        not_computed(app, ui);
        return;
    }
    let m = app.project.model.clone();
    let r = app.results().unwrap().clone();

    // tuiles de synthèse
    let mut umax = (0.0f64, 0usize);
    for (i, d) in r.displacements.iter().enumerate() {
        let u = frame::norm([d[0], d[1], d[2]]);
        if u > umax.0 {
            umax = (u, i);
        }
    }
    let mut nmax = (0.0f64, 0usize);
    let mut mmax = (0.0f64, 0usize);
    let mut tmax = (0.0f64, 0usize);
    for (i, b) in r.beams.iter().enumerate() {
        for j in 0..=20 {
            let f = b.internal(b.length * j as f64 / 20.0);
            if f.n.abs() > nmax.0.abs() {
                nmax = (f.n, i);
            }
            let mf = f.mf2.hypot(f.mf3);
            if mf > mmax.0 {
                mmax = (mf, i);
            }
            let t = f.t2.hypot(f.t3);
            if t > tmax.0 {
                tmax = (t, i);
            }
        }
    }
    let w = ((ui.available_width() - 8.0) / 2.0).max(150.0);
    egui::Grid::new("stats").num_columns(2).spacing([8.0, 8.0]).show(ui, |ui| {
        ui::stat(ui, w, "Déplacement max", &format!("{} {}", fmt4(umax.0), m.units.length), &format!("nœud {}", umax.1 + 1));
        ui::stat(ui, w, "Effort normal extrême", &format!("{} {}", fmt4(nmax.0), m.units.force), &format!("poutre {} · N > 0 traction", nmax.1 + 1));
        ui.end_row();
        ui::stat(ui, w, "Moment fléchissant max", &format!("{} {}·{}", fmt4(mmax.0), m.units.force, m.units.length), &format!("poutre {} · |(Mf2, Mf3)|", mmax.1 + 1));
        ui::stat(ui, w, "Effort tranchant max", &format!("{} {}", fmt4(tmax.0), m.units.force), &format!("poutre {} · |(T2, T3)|", tmax.1 + 1));
        ui.end_row();
    });
    ui.add_space(8.0);

    let (f, mo) = r.resultant_check(&m);
    let ok = r.is_balanced(&m);
    ui.horizontal(|ui| {
        let th = ui::t(ui);
        if ok {
            ui::status_chip(ui, ic::CHECK_CIRCLE, "Équilibre global vérifié", th.success);
        } else {
            ui::status_chip(ui, ic::WARNING_CIRCLE, "Équilibre global à vérifier", th.warning);
        }
        ui.label(RichText::new(format!("|ΣF| = {}  ·  |ΣM| = {}", fmt(frame::norm(f), 0.0), fmt(frame::norm(mo), 0.0))).size(11.5).color(th.faint));
    });
    ui.add_space(8.0);

    ui::card_with(
        ui,
        ic::TABLE,
        "Déplacements des nœuds",
        |ui| {
            if ui::icon_button(ui, ic::FILE_CSV, "Exporter déplacements et réactions (.csv)").clicked() {
                app.export_csv(true);
            }
        },
        |ui| {
            hint(ui, "Repère global.");
            egui::ScrollArea::horizontal().auto_shrink([false, true]).id_salt("dep").show(ui, |ui| {
                egui::Grid::new("dep").num_columns(7).spacing([10.0, 4.0]).striped(true).show(ui, |ui| {
                    for h in ["nœud", "UX", "UY", "UZ", "WX", "WY", "WZ"] {
                        col(ui, h);
                    }
                    ui.end_row();
                    for (i, d) in r.displacements.iter().enumerate() {
                        row6(ui, format!("{}", i + 1), d, thr);
                    }
                });
            });
        },
    );
    ui::card(ui, ic::ANCHOR_SIMPLE, "Réactions de liaison", |ui| {
        egui::ScrollArea::horizontal().auto_shrink([false, true]).id_salt("reac").show(ui, |ui| {
            egui::Grid::new("reac").num_columns(7).spacing([10.0, 4.0]).striped(true).show(ui, |ui| {
                for h in ["nœud", "RX", "RY", "RZ", "CX", "CY", "CZ"] {
                    col(ui, h);
                }
                ui.end_row();
                let mut sum = [0.0; 3];
                for (i, n) in m.nodes.iter().enumerate() {
                    if n.is_supported() {
                        for (k, s) in sum.iter_mut().enumerate() {
                            *s += r.reactions[i][k];
                        }
                        row6(ui, format!("{}", i + 1), &r.reactions[i], thr);
                    }
                }
                ui.label(RichText::new("Σ").strong());
                for s in sum {
                    ui.label(RichText::new(fmt(s, thr)).monospace().size(12.0).strong());
                }
                ui.end_row();
            });
        });
    });
    ui::card_with(
        ui,
        ic::CHART_BAR,
        "Efforts intérieurs aux extrémités",
        |ui| {
            if ui::icon_button(ui, ic::FILE_CSV, "Exporter les efforts le long des poutres (.csv)").clicked() {
                app.export_csv(false);
            }
        },
        |ui| {
            hint(ui, "Actions de l'aval sur l'amont, repère local ; N > 0 en traction.");
            egui::ScrollArea::horizontal().auto_shrink([false, true]).id_salt("eff").show(ui, |ui| {
                egui::Grid::new("eff").num_columns(8).spacing([10.0, 4.0]).striped(true).show(ui, |ui| {
                    for h in ["poutre", "nœud", "N", "T2", "T3", "Mt", "Mf2", "Mf3"] {
                        col(ui, h);
                    }
                    ui.end_row();
                    for (i, b) in r.beams.iter().enumerate() {
                        for (e, s) in [(0usize, 0.0), (1, b.length)] {
                            let f = b.internal(s);
                            ui.label(RichText::new(if e == 0 { format!("{}", i + 1) } else { String::new() }).strong());
                            let nd = if e == 0 { m.beams[i].a } else { m.beams[i].b };
                            row6(ui, format!("{}", nd + 1), &[f.n, f.t2, f.t3, f.mt, f.mf2, f.mf3], thr);
                        }
                    }
                });
            });
        },
    );
    ui::card(ui, ic::CHART_LINE, "Moments extrêmes en travée", |ui| {
        let mut any = false;
        egui::Grid::new("ext").num_columns(4).spacing([14.0, 4.0]).striped(true).show(ui, |ui| {
            for h in ["poutre", "moment", "s", "valeur"] {
                col(ui, h);
            }
            ui.end_row();
            for (i, b) in r.beams.iter().enumerate() {
                for e in b.span_extrema() {
                    any = true;
                    ui.label(format!("{}", i + 1));
                    ui.label(if e.component == 4 { "Mf2" } else { "Mf3" });
                    ui::value(ui, fmt(e.s, 0.0));
                    ui::value(ui, fmt(e.value, thr));
                    ui.end_row();
                }
            }
        });
        if !any {
            hint(ui, "Aucun extremum à l'intérieur des travées : les moments y sont linéaires, extrema aux extrémités.");
        }
    });
    ui.horizontal(|ui| {
        ui.checkbox(&mut app.csv_comma, "CSV avec virgule décimale (Excel FR)");
    });
}

// ------------------------------------------------------------------ flambement

/// En-tête d'un panneau d'analyse : réglages en lecture seule (ils se modifient dans le menu
/// du bouton « Calculer »), état du résultat et, s'il manque ou est périmé, bouton de calcul.
/// Renvoie vrai si le résultat est à jour.
fn analysis_header(app: &mut App, ui: &mut Ui, a: Analysis) -> bool {
    let th = ui::t(ui);
    let p = &app.project;
    let mut parts = vec![p.self_weight.label().to_string()];
    match a {
        Analysis::Instabilite => parts.push(format!("{} modes", p.buckling_modes)),
        Analysis::Dynamique => {
            parts.push(format!("{} modes", p.vibration_modes));
            parts.push(format!("sous charge : P = {:.2} P_cr", p.load_fraction));
        }
    }
    parts.push(format!("{} sous-éléments par poutre", p.buckling_subdivisions));
    ui.label(RichText::new(format!("{}  {}", ic::SLIDERS, parts.join(" · "))).size(12.0).color(th.muted))
        .on_hover_text("Réglages : menu ▾ du bouton Calculer, dans l'en-tête");
    ui.add_space(4.0);
    let state = app.state(Some(a));
    if state == ResultState::UpToDate {
        return true;
    }
    let (_, label, _) = crate::shell::analysis_info(a);
    let (icon, title, text, color) = match state {
        ResultState::Running => (ic::SPINNER, "Calcul en cours", "Le calcul tourne en arrière-plan ; vous pouvez continuer à travailler.".to_string(), th.accent),
        ResultState::Failed => (ic::X_CIRCLE, "Calcul impossible", app.analysis_error(a).unwrap_or_default(), th.danger),
        ResultState::Stale => (ic::WARNING_CIRCLE, "Résultats périmés", "Les données ou les réglages ont changé depuis le dernier calcul.".to_string(), th.warning),
        _ => (
            ic::INFO,
            "Pas encore calculé",
            if app.requested(a) {
                "Cette analyse est cochée : elle sera lancée par Calculer (F5).".to_string()
            } else {
                "Cette analyse n'est pas cochée dans le menu ▾ du bouton Calculer.".to_string()
            },
            th.muted,
        ),
    };
    ui::card(ui, icon, title, |ui| {
        ui.label(RichText::new(text).size(12.5).color(color));
        if state != ResultState::Running {
            ui.add_space(4.0);
            if ui::primary(ui, &format!("{}  Calculer : {}", ic::PLAY, label.to_lowercase())).clicked() {
                match a {
                    Analysis::Instabilite => app.project.run_instability = true,
                    Analysis::Dynamique => app.project.run_dynamics = true,
                }
                let ctx = ui.ctx().clone();
                app.compute();
                app.start(a, &ctx);
            }
        }
    });
    false
}

/// Liste cliquable de modes : un clic affiche le mode dans la vue (couche `layer`).
fn mode_list(app: &mut App, ui: &mut Ui, title: &str, icon: &str, layer: Layer, modes: &[jefbar_core::modal::Mode], value: impl Fn(f64) -> String) {
    ui::card(ui, icon, &format!("{title} · {}", modes.len()), |ui| {
        for (i, md) in modes.iter().enumerate() {
            let on = app.disp.layer == layer && {
                let mut d = app.disp;
                d.layer = layer;
                d.mode_index() == i
            };
            if ui::mode_row(ui, i, &value(md.value), md, on) {
                app.disp.layer = layer;
                *app.disp.mode_index_mut() = i;
            }
        }
        ui::energy_legend(ui);
        hint(ui, "Barre : répartition de l'énergie de déformation du mode. Cliquer sur un mode pour l'afficher (et l'animer) dans la vue.");
    });
}

fn big_value(ui: &mut Ui, w: f32, title: &str, value: &str, detail: &str) {
    ui::stat(ui, w, title, value, detail);
}

pub fn instabilite(app: &mut App, ui: &mut Ui) {
    if !analysis_header(app, ui, Analysis::Instabilite) {
        hint(ui, "Critère statique de bifurcation : on cherche le plus petit multiplicateur λ du chargement pour lequel un équilibre voisin, fléchi ou fléchi et tordu, existe.");
        return;
    }
    let Some(b) = app.buckling().cloned() else { return };
    let md = &b.modes[0];
    let w = ((ui.available_width() - 8.0) / 2.0).max(150.0);
    let kind = match md.kind() {
        jefbar_core::modal::ModeKind::FlexionTorsion => "déversement",
        jefbar_core::modal::ModeKind::Flexion => "flambement",
        k => k.label(),
    };
    egui::Grid::new("instab_stats").num_columns(2).spacing([8.0, 8.0]).show(ui, |ui| {
        big_value(ui, w, "Coefficient critique λ1", &fmt4(md.value), "charge critique = λ1 × chargement");
        big_value(ui, w, "Mode 1", kind, &format!("{} · {} sous-éléments", md.kind().label(), b.subdivisions()));
        ui.end_row();
    });
    ui.add_space(6.0);
    let m = app.project.model.clone();
    if m.loads.nodal.len() == 1 && m.loads.distributed.is_empty() {
        let v = m.loads.nodal[0].values;
        let f = v[..3].iter().map(|x| x * x).sum::<f64>().sqrt();
        if f > 0.0 && v[3..].iter().all(|&c| c == 0.0) {
            hint(ui, &format!("Force unique de {} {} : force critique F_c = λ1 × {} = {} {}.", fmt4(f), m.units.force, fmt4(f), fmt4(md.value * f), m.units.force));
        }
    }
    mode_list(app, ui, "Modes d'instabilité", ic::WAVE_SINE, Layer::Instab, &b.modes, |v| format!("λ = {}", fmt4(v)));
    ui::card(ui, ic::INFO, "Lecture", |ui| {
        hint(ui, "(K + λ·K_G)·φ = 0. K_G contient l'effort normal N (flambement) et les moments Mf2, Mf3 couplés à la torsion (déversement). \
Un mode « flexion » est un flambement ; « flexion-torsion » un déversement (flexion latérale et rotation des sections, visibles par les nervures dans la vue).");
        hint(ui, "Hypothèses : section bisymétrique, gauchissement libre, charges au centre de gravité, structure parfaite et élastique.");
    });
}

pub fn dynamique(app: &mut App, ui: &mut Ui) {
    if !analysis_header(app, ui, Analysis::Dynamique) {
        hint(ui, "Vibrations libres de la structure : à vide, (K − ω²·M)·φ = 0, puis sous une fraction de la charge critique, (K + Λ·K_G − ω²·M)·φ = 0. La fréquence fondamentale s'annule à la charge critique : c'est le critère dynamique de stabilité.");
        return;
    }
    let Some(d) = app.dynamics().cloned() else { return };
    let v = &d.free;
    let md = &v.modes[0];
    let w = ((ui.available_width() - 8.0) / 2.0).max(150.0);

    ui.label(RichText::new("Vibrations à vide").font(crate::theme::semibold(15.0)));
    egui::Grid::new("vib_stats").num_columns(2).spacing([8.0, 8.0]).show(ui, |ui| {
        big_value(ui, w, "Fréquence fondamentale f0", &format!("{} Hz", fmt4(md.value)), &format!("ω0 = {} rad/s", fmt4(2.0 * std::f64::consts::PI * md.value)));
        big_value(ui, w, "Mode 1", md.kind().label(), &format!("{} sous-éléments par poutre", v.subdivisions()));
        ui.end_row();
    });
    ui.add_space(6.0);
    mode_list(app, ui, "Modes de vibration à vide", ic::WAVEFORM, Layer::Vibration, &v.modes, |f| format!("{} Hz", fmt4(f)));

    ui.add_space(4.0);
    ui.label(RichText::new("Sous charge : lien avec l'instabilité").font(crate::theme::semibold(15.0)));
    let Some(c) = d.coupling.clone() else {
        hint(ui, d.note.as_deref().unwrap_or("Pas de charge critique sous ce chargement."));
        return;
    };
    let f0 = c.curve[0].frequency;
    egui::Grid::new("cp_stats").num_columns(2).spacing([8.0, 8.0]).show(ui, |ui| {
        big_value(ui, w, "Coefficient critique λ1", &fmt4(c.lambda_cr), &format!("instabilité par {}", c.buckling_kind.label()));
        big_value(ui, w, &format!("f1 sous P = {:.2} P_cr", c.fraction), &format!("{} Hz", fmt4(c.loaded.modes[0].value)), &format!("({:.3} f0)", c.loaded.modes[0].value / f0));
        ui.end_row();
    });
    ui.add_space(6.0);
    ui::card(ui, ic::CHART_LINE_DOWN, "Fréquence fondamentale en fonction de la charge", |ui| {
        let data: Vec<(f64, f64)> = c.curve.iter().map(|p| (p.fraction, (p.frequency / f0).powi(2))).collect();
        let lin: Vec<(f64, f64)> = vec![(0.0, 1.0), (1.0, 0.0)];
        let quad: Vec<(f64, f64)> = (0..=20).map(|k| { let x = k as f64 / 20.0; (x, 1.0 - x * x) }).collect();
        ui::unit_chart(ui, 220.0, "P / P_cr", "(f1 / f0)²", &data, &[("1 − P/P_cr (flambement)", lin), ("1 − (P/P_cr)² (déversement)", quad)]);
        hint(ui, "Quand la charge croît, la raideur vis-à-vis du mode d'instabilité diminue et la fréquence fondamentale baisse jusqu'à s'annuler à P_cr. \
Flambement d'un poteau bi-articulé : f1² = f0² (1 − P/P_cr), droite exacte. Déversement : la flexion latérale (mode à vide) se couple à la torsion par le moment, d'où f1² ≈ f0² (1 − (M/M_cr)²). \
Extrapoler la courbe mesurée à f1 = 0 donne la charge critique sans atteindre l'instabilité.");
        egui::Grid::new("cp_tab").num_columns(4).spacing([16.0, 3.0]).striped(true).show(ui, |ui| {
            for h in ["P / P_cr", "f1 (Hz)", "(f1/f0)²", "1 − P/P_cr"] {
                col(ui, h);
            }
            ui.end_row();
            for p in &c.curve {
                ui::value(ui, format!("{:.3}", p.fraction));
                ui::value(ui, fmt4(p.frequency));
                ui::value(ui, format!("{:.4}", (p.frequency / f0).powi(2)));
                ui::value(ui, format!("{:.4}", 1.0 - p.fraction));
                ui.end_row();
            }
        });
    });
    mode_list(app, ui, &format!("Modes de vibration sous P = {:.2} P_cr", c.fraction), ic::WAVEFORM, Layer::VibLoaded, &c.loaded.modes, |f| format!("{} Hz", fmt4(f)));
    let g = app.project.model.units.gravity().unwrap_or(f64::NAN);
    hint(ui, &format!(
        "Masse cohérente : ρ = ρg / g, g = {} {}/s². Inertie de rotation des sections négligée en flexion.",
        fmt4(g),
        app.project.model.units.length
    ));
}

// ------------------------------------------------------------------ rapport

pub fn rapport(app: &mut App, ui: &mut Ui) {
    ui.horizontal(|ui| {
        if ui::secondary(ui, &format!("{}  Enregistrer .txt", ic::FLOPPY_DISK)).clicked() {
            app.export_report();
        }
        if ui::secondary(ui, &format!("{}  Copier", ic::COPY)).clicked() {
            let t = app.report_text().to_string();
            ui.ctx().copy_text(t);
            app.status = "Rapport copié dans le presse-papiers.".into();
        }
    });
    ui.add_space(6.0);
    let t = app.report_text().to_string();
    let th = ui::t(ui);
    egui::Frame::new()
        .fill(th.surface)
        .stroke(egui::Stroke::new(1.0_f32, th.border))
        .corner_radius(egui::CornerRadius::same(10))
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| {
            egui::ScrollArea::horizontal().auto_shrink([false, true]).show(ui, |ui| {
                ui.add(egui::Label::new(RichText::new(t).monospace().size(11.5)).extend());
            });
        });
}
