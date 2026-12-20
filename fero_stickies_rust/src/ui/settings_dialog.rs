use egui::{Align2, Color32, RichText, Rounding, Window};

use crate::theme::{AppColors, ThemeMode};

/// Settings dialog for switching between Light, Dark, and System modes
/// (exact copy of Flutter `SettingsDialog`).
pub fn show_settings_dialog(
    ctx: &egui::Context,
    current_mode: &mut ThemeMode,
    colors: AppColors,
) -> (bool, bool) {
    let mut mode_changed = false;
    let mut close_clicked = false;

    let screen = ctx.screen_rect();
    let scrim_layer = egui::LayerId::new(egui::Order::Middle, egui::Id::new("settings_scrim"));
    ctx.layer_painter(scrim_layer)
        .rect_filled(screen, 0.0, Color32::from_rgba_unmultiplied(0, 0, 0, 90));

    Window::new("Settings")
        .id(egui::Id::new("settings_dialog"))
        .order(egui::Order::Foreground)
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
        .fixed_size([250.0, 0.0])
        .frame(
            egui::Frame::window(&ctx.style())
                .fill(colors.dialog_bg)
                .rounding(Rounding::same(8.0))
                .inner_margin(egui::Margin::same(16.0)),
        )
        .show(ctx, |ui| {
            ui.label(
                RichText::new("Color mode")
                    .size(13.0)
                    .strong()
                    .color(colors.text),
            );
            ui.add_space(8.0);

            if ui
                .radio_value(current_mode, ThemeMode::Light, "Light")
                .changed()
            {
                mode_changed = true;
            }
            ui.add_space(4.0);
            if ui
                .radio_value(current_mode, ThemeMode::Dark, "Dark")
                .changed()
            {
                mode_changed = true;
            }
            ui.add_space(4.0);
            if ui
                .radio_value(current_mode, ThemeMode::System, "Use system setting")
                .changed()
            {
                mode_changed = true;
            }

            ui.add_space(16.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("Close").clicked() {
                    close_clicked = true;
                }
            });
        });

    (mode_changed, close_clicked)
}
