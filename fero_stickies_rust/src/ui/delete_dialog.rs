use egui::{Align2, Button, Color32, RichText, Rounding, Window};

use crate::theme::AppColors;

/// Action returned by the reusable delete confirmation modal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeleteDialogResult {
    None,
    Cancel,
    Confirm,
}

/// Reusable confirmation dialog before permanently deleting a note
/// (exact copy of Flutter `showDeleteNoteDialog`).
pub fn show_delete_confirm_dialog(
    ctx: &egui::Context,
    id_salt: &str,
    colors: AppColors,
) -> DeleteDialogResult {
    let mut result = DeleteDialogResult::None;

    // Subtle modal scrim behind the dialog.
    let screen = ctx.screen_rect();
    let scrim_layer = egui::LayerId::new(egui::Order::Middle, egui::Id::new((id_salt, "scrim")));
    ctx.layer_painter(scrim_layer)
        .rect_filled(screen, 0.0, Color32::from_rgba_unmultiplied(0, 0, 0, 90));

    Window::new("Delete note?")
        .id(egui::Id::new((id_salt, "delete_dialog")))
        .order(egui::Order::Foreground)
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
        .fixed_size([260.0, 0.0])
        .frame(
            egui::Frame::window(&ctx.style())
                .fill(colors.dialog_bg)
                .rounding(Rounding::same(8.0))
                .inner_margin(egui::Margin::same(16.0)),
        )
        .show(ctx, |ui| {
            ui.label(
                RichText::new(
                    "This note and any imported images inside it will be permanently deleted.",
                )
                .size(13.0)
                .color(colors.text),
            );
            ui.add_space(16.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let delete_btn = Button::new(RichText::new("Delete").color(Color32::WHITE))
                    .fill(colors.danger)
                    .rounding(Rounding::same(4.0))
                    .min_size(egui::vec2(68.0, 30.0));
                if ui.add(delete_btn).clicked() {
                    result = DeleteDialogResult::Confirm;
                }
                ui.add_space(8.0);
                if ui.button("Cancel").clicked() {
                    result = DeleteDialogResult::Cancel;
                }
            });
        });

    result
}
