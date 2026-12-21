use super::super::Page;
use super::theme::*;
use eframe::egui;

pub(super) fn card(ui: &mut egui::Ui, contents: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new()
        .fill(SURFACE)
        .stroke(egui::Stroke::new(1.0_f32, BORDER))
        .corner_radius(10)
        .inner_margin(egui::Margin::same(18))
        .show(ui, contents);
}

pub(super) fn page_heading(ui: &mut egui::Ui, title: &str, description: &str) {
    ui.heading(title);
    ui.label(egui::RichText::new(description).color(MUTED));
    ui.add_space(14.0);
}

pub(super) fn show_notice(ui: &mut egui::Ui, notice: &str) {
    if !notice.is_empty() {
        ui.add_space(8.0);
        ui.label(egui::RichText::new(notice).color(MUTED));
    }
}

pub(super) fn health_row(ui: &mut egui::Ui, name: &str, result: Option<bool>) {
    let (label, color) = match result {
        Some(true) => ("Available", GOOD),
        Some(false) => ("Unavailable", BAD),
        None => ("Not checked", MUTED),
    };
    ui.horizontal(|ui| {
        ui.label(name);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.colored_label(color, label);
        });
    });
}

pub(super) fn navigation_button(ui: &mut egui::Ui, selected: bool, label: &str) -> egui::Response {
    let fill = if selected {
        TEAL_TINT
    } else {
        egui::Color32::TRANSPARENT
    };
    let color = if selected { TEAL } else { INK };
    let button = egui::Button::new(egui::RichText::new(label).color(color))
        .fill(fill)
        .stroke(egui::Stroke::NONE)
        .corner_radius(7);
    ui.add_sized([ui.available_width(), 38.0], button)
}

pub(super) fn section_label(ui: &mut egui::Ui, label: &str) {
    ui.add_space(16.0);
    ui.label(egui::RichText::new(label).size(11.0).strong().color(MUTED));
    ui.add_space(2.0);
}

pub(super) fn sidebar_planned(ui: &mut egui::Ui, label: &str) {
    ui.add_enabled(false, egui::Button::new(label).frame(false));
}

pub(super) fn dashboard_status_card(
    ui: &mut egui::Ui,
    icon: &str,
    title: &str,
    status: &str,
    description: &str,
    status_color: egui::Color32,
    action: &str,
) -> bool {
    let mut clicked = false;
    egui::Frame::new()
        .fill(SURFACE)
        .stroke(egui::Stroke::new(1.0_f32, BORDER))
        .corner_radius(12)
        .inner_margin(egui::Margin::same(16))
        .show(ui, |ui| {
            ui.set_min_height(106.0);
            ui.horizontal(|ui| {
                egui::Frame::new()
                    .fill(TEAL_TINT)
                    .corner_radius(9)
                    .inner_margin(egui::Margin::same(10))
                    .show(ui, |ui| {
                        ui.label(egui::RichText::new(icon).size(17.0).strong().color(TEAL));
                    });
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new(title).strong());
                    ui.colored_label(status_color, status);
                });
            });
            ui.add_space(8.0);
            ui.label(egui::RichText::new(description).size(12.0).color(MUTED));
            ui.add_space(6.0);
            if ui.small_button(action).clicked() {
                clicked = true;
            }
        });
    clicked
}

pub(super) fn dashboard_module_card(
    ui: &mut egui::Ui,
    icon: &str,
    title: &str,
    description: &str,
    page: Option<Page>,
) -> Option<Page> {
    let mut destination = None;
    egui::Frame::new()
        .fill(SURFACE)
        .stroke(egui::Stroke::new(1.0_f32, BORDER))
        .corner_radius(11)
        .inner_margin(egui::Margin::same(14))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                egui::Frame::new()
                    .fill(if page.is_some() { TEAL_TINT } else { SIDEBAR })
                    .corner_radius(8)
                    .inner_margin(egui::Margin::same(9))
                    .show(ui, |ui| {
                        let color = if page.is_some() { TEAL } else { MUTED };
                        ui.label(egui::RichText::new(icon).size(16.0).strong().color(color));
                    });
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new(title).strong());
                    ui.label(egui::RichText::new(description).size(12.0).color(MUTED));
                });
            });
            ui.add_space(8.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if let Some(target) = page {
                    if ui.small_button("Open  ›").clicked() {
                        destination = Some(target);
                    }
                } else {
                    ui.label(egui::RichText::new("Planned").size(11.0).color(MUTED));
                }
            });
        });
    destination
}
