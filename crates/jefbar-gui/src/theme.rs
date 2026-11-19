//! Thèmes clair / sombre, polices (Inter, JetBrains Mono, icônes Phosphor) et styles egui.

use eframe::egui::{self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin, Shadow, Stroke};
use std::sync::Arc;

/// Couleurs sémantiques de l'interface.
#[derive(Debug, Clone, Copy)]
pub struct Theme {
    pub dark: bool,
    pub accent: Color32,
    pub accent_soft: Color32,
    pub on_accent: Color32,
    pub bg: Color32,
    pub surface: Color32,
    pub surface2: Color32,
    pub hover: Color32,
    pub border: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub faint: Color32,
    pub success: Color32,
    pub warning: Color32,
    pub danger: Color32,
    pub view_top: Color32,
    pub view_bottom: Color32,
    pub grid: Color32,
    pub overlay: Color32,
}

pub fn theme(dark: bool) -> Theme {
    if dark {
        Theme {
            dark,
            accent: Color32::from_rgb(96, 165, 250),
            accent_soft: Color32::from_rgba_unmultiplied(96, 165, 250, 38),
            on_accent: Color32::from_rgb(10, 20, 35),
            bg: Color32::from_rgb(19, 21, 26),
            surface: Color32::from_rgb(27, 30, 37),
            surface2: Color32::from_rgb(36, 40, 49),
            hover: Color32::from_rgb(44, 49, 60),
            border: Color32::from_rgb(48, 53, 64),
            text: Color32::from_rgb(230, 233, 238),
            muted: Color32::from_rgb(156, 164, 176),
            faint: Color32::from_rgb(104, 112, 125),
            success: Color32::from_rgb(74, 222, 128),
            warning: Color32::from_rgb(251, 191, 36),
            danger: Color32::from_rgb(248, 113, 113),
            view_top: Color32::from_rgb(33, 37, 46),
            view_bottom: Color32::from_rgb(17, 19, 24),
            grid: Color32::from_rgba_unmultiplied(160, 175, 200, 16),
            overlay: Color32::from_rgba_unmultiplied(30, 34, 42, 236),
        }
    } else {
        Theme {
            dark,
            accent: Color32::from_rgb(37, 99, 235),
            accent_soft: Color32::from_rgba_unmultiplied(37, 99, 235, 26),
            on_accent: Color32::WHITE,
            bg: Color32::from_rgb(243, 244, 247),
            surface: Color32::WHITE,
            surface2: Color32::from_rgb(244, 245, 248),
            hover: Color32::from_rgb(234, 236, 241),
            border: Color32::from_rgb(222, 225, 231),
            text: Color32::from_rgb(28, 31, 38),
            muted: Color32::from_rgb(95, 102, 114),
            faint: Color32::from_rgb(150, 156, 166),
            success: Color32::from_rgb(22, 163, 74),
            warning: Color32::from_rgb(217, 119, 6),
            danger: Color32::from_rgb(220, 38, 38),
            view_top: Color32::from_rgb(252, 252, 254),
            view_bottom: Color32::from_rgb(229, 233, 240),
            grid: Color32::from_rgba_unmultiplied(60, 80, 120, 28),
            overlay: Color32::from_rgba_unmultiplied(255, 255, 255, 240),
        }
    }
}

pub const SEMIBOLD: &str = "semibold";
pub const MEDIUM: &str = "medium";

pub fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(SEMIBOLD.into()))
}

pub fn medium(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(MEDIUM.into()))
}

pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let add = |fonts: &mut FontDefinitions, name: &str, bytes: &'static [u8]| {
        fonts.font_data.insert(name.to_owned(), Arc::new(FontData::from_static(bytes)));
    };
    add(&mut fonts, "inter", include_bytes!("../assets/fonts/Inter-Regular.ttf"));
    add(&mut fonts, "inter-medium", include_bytes!("../assets/fonts/Inter-Medium.ttf"));
    add(&mut fonts, "inter-semibold", include_bytes!("../assets/fonts/Inter-SemiBold.ttf"));
    add(&mut fonts, "jbmono", include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf"));
    fonts.font_data.insert("phosphor".into(), Arc::new(egui_phosphor::Variant::Regular.font_data()));

    // Les icônes Phosphor occupent la zone à usage privé (U+E000…) : les polices Inter et
    // JetBrains Mono fournies en ont été expurgées (tools/strip_pua.py). Repli : polices d'egui.
    let fallback: Vec<String> = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    let chain = |first: &str| {
        let mut v = vec![first.to_owned(), "phosphor".to_owned()];
        v.extend(fallback.iter().cloned());
        v
    };
    let prop = chain("inter");
    let semi = chain("inter-semibold");
    let med = chain("inter-medium");
    let mut mono = vec!["jbmono".to_owned(), "inter".to_owned(), "phosphor".to_owned()];
    mono.extend(fallback.iter().cloned());
    fonts.families.insert(FontFamily::Proportional, prop);
    fonts.families.insert(FontFamily::Monospace, mono);
    fonts.families.insert(FontFamily::Name(SEMIBOLD.into()), semi);
    fonts.families.insert(FontFamily::Name(MEDIUM.into()), med);
    ctx.set_fonts(fonts);
}

pub fn apply(ctx: &egui::Context, dark: bool) {
    let t = theme(dark);
    let mut v = if dark { egui::Visuals::dark() } else { egui::Visuals::light() };
    v.panel_fill = t.bg;
    v.window_fill = t.surface;
    v.extreme_bg_color = if dark { t.surface2 } else { Color32::from_rgb(238, 240, 244) };
    v.faint_bg_color = t.surface2;
    v.code_bg_color = t.surface2;
    v.hyperlink_color = t.accent;
    v.selection.bg_fill = if dark { t.accent.gamma_multiply(0.45) } else { t.accent.gamma_multiply(0.22) };
    v.selection.stroke = Stroke::new(1.0_f32, t.accent);
    v.window_stroke = Stroke::new(1.0_f32, t.border);
    v.window_corner_radius = CornerRadius::same(12);
    v.menu_corner_radius = CornerRadius::same(10);
    v.window_shadow = Shadow { offset: [0, 8], blur: 28, spread: 0, color: Color32::from_black_alpha(if dark { 110 } else { 38 }) };
    v.popup_shadow = Shadow { offset: [0, 6], blur: 18, spread: 0, color: Color32::from_black_alpha(if dark { 100 } else { 30 }) };
    v.striped = false;
    v.slider_trailing_fill = true;
    v.handle_shape = egui::style::HandleShape::Circle;
    v.indent_has_left_vline = false;

    let r = CornerRadius::same(7);
    let w = &mut v.widgets;
    w.noninteractive.bg_fill = t.surface;
    w.noninteractive.weak_bg_fill = t.surface;
    w.noninteractive.bg_stroke = Stroke::new(1.0_f32, t.border);
    w.noninteractive.fg_stroke = Stroke::new(1.0_f32, t.text);
    w.noninteractive.corner_radius = r;

    w.inactive.bg_fill = t.surface2;
    w.inactive.weak_bg_fill = t.surface2;
    w.inactive.bg_stroke = Stroke::new(1.0_f32, if dark { t.border } else { Color32::from_rgb(214, 218, 226) });
    w.inactive.fg_stroke = Stroke::new(1.0_f32, t.text);
    w.inactive.corner_radius = r;
    w.inactive.expansion = 0.0;

    w.hovered.bg_fill = t.hover;
    w.hovered.weak_bg_fill = t.hover;
    w.hovered.bg_stroke = Stroke::new(1.0_f32, t.accent.gamma_multiply(0.6));
    w.hovered.fg_stroke = Stroke::new(1.2_f32, t.text);
    w.hovered.corner_radius = r;
    w.hovered.expansion = 0.0;

    w.active.bg_fill = t.accent_soft;
    w.active.weak_bg_fill = t.accent_soft;
    w.active.bg_stroke = Stroke::new(1.0_f32, t.accent);
    w.active.fg_stroke = Stroke::new(1.5_f32, t.text);
    w.active.corner_radius = r;
    w.active.expansion = 0.0;

    w.open.bg_fill = t.hover;
    w.open.weak_bg_fill = t.hover;
    w.open.bg_stroke = Stroke::new(1.0_f32, t.border);
    w.open.corner_radius = r;
    ctx.set_visuals(v);

    ctx.style_mut(|s| {
        use egui::TextStyle::*;
        s.text_styles.insert(Body, FontId::proportional(13.5));
        s.text_styles.insert(Button, FontId::proportional(13.5));
        s.text_styles.insert(Small, FontId::proportional(11.5));
        s.text_styles.insert(Monospace, FontId::monospace(12.5));
        s.text_styles.insert(Heading, semibold(17.0));
        s.spacing.item_spacing = egui::vec2(8.0, 7.0);
        s.spacing.button_padding = egui::vec2(10.0, 5.0);
        s.spacing.interact_size = egui::vec2(36.0, 26.0);
        s.spacing.menu_margin = Margin::same(8);
        s.spacing.window_margin = Margin::same(16);
        s.spacing.combo_width = 120.0;
        s.spacing.slider_width = 110.0;
        s.spacing.icon_width = 16.0;
        s.spacing.icon_width_inner = 9.0;
        s.spacing.scroll = egui::style::ScrollStyle::floating();
        s.interaction.tooltip_delay = 0.35;
    });
}
