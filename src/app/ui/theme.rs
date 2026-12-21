use eframe::egui;

pub(crate) const BG: egui::Color32 = egui::Color32::from_rgb(13, 18, 23);
pub(super) const SIDEBAR: egui::Color32 = egui::Color32::from_rgb(19, 27, 33);
pub(super) const SURFACE: egui::Color32 = egui::Color32::from_rgb(25, 34, 41);
pub(super) const INK: egui::Color32 = egui::Color32::from_rgb(227, 236, 239);
pub(super) const MUTED: egui::Color32 = egui::Color32::from_rgb(164, 178, 184);
pub(super) const TEAL: egui::Color32 = egui::Color32::from_rgb(74, 219, 191);
pub(super) const TEAL_TINT: egui::Color32 = egui::Color32::from_rgb(23, 65, 62);
pub(super) const BORDER: egui::Color32 = egui::Color32::from_rgb(43, 57, 65);
pub(super) const GOOD: egui::Color32 = egui::Color32::from_rgb(113, 210, 166);
pub(super) const WARN: egui::Color32 = egui::Color32::from_rgb(234, 187, 105);
pub(super) const BAD: egui::Color32 = egui::Color32::from_rgb(241, 132, 132);
pub(super) const ON_ACCENT: egui::Color32 = egui::Color32::from_rgb(16, 45, 46);

pub(crate) fn set_theme(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    style.visuals = egui::Visuals::dark();
    style.visuals.panel_fill = BG;
    style.visuals.window_fill = SURFACE;
    style.visuals.extreme_bg_color = BG;
    style.visuals.faint_bg_color = SIDEBAR;
    style.visuals.override_text_color = Some(INK);
    style.visuals.widgets.noninteractive.fg_stroke.color = INK;
    style.visuals.widgets.inactive.bg_fill = SURFACE;
    style.visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0_f32, BORDER);
    style.visuals.widgets.inactive.fg_stroke.color = INK;
    style.visuals.widgets.hovered.bg_fill = TEAL_TINT;
    style.visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0_f32, TEAL);
    style.visuals.widgets.active.bg_fill = TEAL;
    style.visuals.widgets.active.fg_stroke.color = ON_ACCENT;
    style.visuals.selection.bg_fill = TEAL;
    style.visuals.selection.stroke = egui::Stroke::new(1.0_f32, ON_ACCENT);
    style.spacing.item_spacing = egui::vec2(10.0, 10.0);
    style.spacing.button_padding = egui::vec2(12.0, 8.0);
    style.spacing.interact_size.y = 36.0;
    style
        .text_styles
        .insert(egui::TextStyle::Heading, egui::FontId::proportional(24.0));
    style
        .text_styles
        .insert(egui::TextStyle::Body, egui::FontId::proportional(14.0));
    style
        .text_styles
        .insert(egui::TextStyle::Button, egui::FontId::proportional(14.0));
    style
        .text_styles
        .insert(egui::TextStyle::Small, egui::FontId::proportional(12.0));
    ctx.set_style(style);
}
