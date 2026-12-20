use egui::{Align2, Area, Button, Color32, Order, Pos2, RichText, Rounding, Sense, Stroke, Vec2, Window};

use crate::constants::{color_from_hex, normalize_hex_color, PRESET_COLOR_HEXES};
use crate::theme::{relative_luminance, AppColors};
use crate::ui::icons;

/// Action emitted by the `...` overflow menu inside a floating note.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NoteMenuAction {
    None,
    SelectColor(String),
    OpenCustomColor,
    OpenNotesList,
    DeleteNote,
    Dismiss,
}

/// Renders the `...` overflow menu popup:
/// - Row of 7 preset color swatches (34×44 each) + custom color eyedropper button
/// - "Notes list"
/// - "Delete note" (red `#D32F2F`)
pub fn show_note_overflow_menu(
    ctx: &egui::Context,
    id_salt: &str,
    current_color_hex: &str,
    colors: AppColors,
) -> NoteMenuAction {
    let mut action = NoteMenuAction::None;
    let screen = ctx.screen_rect();

    // Transparent click-outside backdrop to dismiss menu cleanly.
    let backdrop_id = egui::Id::new((id_salt, "menu_backdrop"));
    Area::new(backdrop_id)
        .order(Order::Middle)
        .fixed_pos(screen.left_top())
        .show(ctx, |ui| {
            let (_, resp) = ui.allocate_exact_size(screen.size(), Sense::click());
            if resp.clicked() {
                action = NoteMenuAction::Dismiss;
            }
        });

    let menu_width = 34.0 * 8.0; // 7 preset swatches + custom color button.
    let pos = Pos2::new((screen.right() - menu_width - 4.0).max(4.0), 36.0);

    Area::new(egui::Id::new((id_salt, "overflow_menu")))
        .order(Order::Foreground)
        .fixed_pos(pos)
        .show(ctx, |ui| {
            egui::Frame::popup(&ctx.style())
                .fill(colors.dialog_bg)
                .rounding(Rounding::same(4.0))
                .inner_margin(egui::Margin::same(0.0))
                .stroke(Stroke::new(
                    0.8_f32,
                    if colors.is_dark {
                        Color32::from_gray(70)
                    } else {
                        Color32::from_gray(215)
                    },
                ))
                .show(ui, |ui| {
                    ui.set_width(menu_width);

                    // Top color swatch row (height 44px).
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::ZERO;
                        for hex in PRESET_COLOR_HEXES {
                            let swatch_color = color_from_hex(hex);
                            let is_selected = hex.eq_ignore_ascii_case(current_color_hex);
                            let (rect, resp) =
                                ui.allocate_exact_size(Vec2::new(34.0, 44.0), Sense::click());
                            ui.painter().rect_filled(rect, 0.0, swatch_color);

                            if resp.hovered() {
                                ui.painter().rect_filled(
                                    rect,
                                    0.0,
                                    Color32::from_rgba_unmultiplied(0, 0, 0, 20),
                                );
                            }
                            if is_selected {
                                let check_color = if relative_luminance(swatch_color) < 0.4 {
                                    Color32::WHITE
                                } else {
                                    Color32::from_rgba_unmultiplied(0, 0, 0, 222)
                                };
                                icons::draw_check(ui.painter(), rect.center(), 16.0, check_color);
                            }
                            if resp.clicked() {
                                action = NoteMenuAction::SelectColor(hex.to_string());
                            }
                        }

                        // Custom color button (eyedropper).
                        let (rect, resp) = ui
                            .allocate_exact_size(Vec2::new(34.0, 44.0), Sense::click());
                        let resp = resp.on_hover_text("Custom color");
                        if resp.hovered() {
                            ui.painter().rect_filled(rect, 0.0, colors.search_bg);
                        }
                        icons::draw_eyedropper(ui.painter(), rect.center(), 16.0, colors.text);
                        if resp.clicked() {
                            action = NoteMenuAction::OpenCustomColor;
                        }
                    });

                    // 1px divider.
                    let (div_rect, _) = ui.allocate_exact_size(Vec2::new(menu_width, 1.0), Sense::hover());
                    ui.painter().rect_filled(
                        div_rect,
                        0.0,
                        if colors.is_dark {
                            Color32::from_gray(65)
                        } else {
                            Color32::from_gray(220)
                        },
                    );

                    // "Notes list" row.
                    let (list_rect, list_resp) =
                        ui.allocate_exact_size(Vec2::new(menu_width, 38.0), Sense::click());
                    if list_resp.hovered() {
                        ui.painter().rect_filled(list_rect, 0.0, colors.search_bg);
                    }
                    icons::draw_notes_icon(
                        ui.painter(),
                        Pos2::new(list_rect.left() + 22.0, list_rect.center().y),
                        16.0,
                        colors.text,
                    );
                    ui.painter().text(
                        Pos2::new(list_rect.left() + 44.0, list_rect.center().y),
                        Align2::LEFT_CENTER,
                        "Notes list",
                        egui::FontId::proportional(13.5),
                        colors.text,
                    );
                    if list_resp.clicked() {
                        action = NoteMenuAction::OpenNotesList;
                    }

                    // "Delete note" row.
                    let (del_rect, del_resp) =
                        ui.allocate_exact_size(Vec2::new(menu_width, 38.0), Sense::click());
                    if del_resp.hovered() {
                        ui.painter().rect_filled(del_rect, 0.0, colors.search_bg);
                    }
                    icons::draw_trash(
                        ui.painter(),
                        Pos2::new(del_rect.left() + 22.0, del_rect.center().y),
                        16.0,
                        colors.danger,
                    );
                    ui.painter().text(
                        Pos2::new(del_rect.left() + 44.0, del_rect.center().y),
                        Align2::LEFT_CENTER,
                        "Delete note",
                        egui::FontId::proportional(13.5),
                        colors.danger,
                    );
                    if del_resp.clicked() {
                        action = NoteMenuAction::DeleteNote;
                    }
                });
        });

    action
}

/// Action returned by the custom hex color dialog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CustomColorResult {
    None,
    Cancel,
    Apply(String),
}

/// Lightweight custom `#RRGGBB` color picker dialog with live preview.
pub fn show_custom_color_dialog(
    ctx: &egui::Context,
    id_salt: &str,
    hex_input: &mut String,
    colors: AppColors,
) -> CustomColorResult {
    let mut result = CustomColorResult::None;

    let screen = ctx.screen_rect();
    let scrim_layer = egui::LayerId::new(Order::Middle, egui::Id::new((id_salt, "color_scrim")));
    ctx.layer_painter(scrim_layer)
        .rect_filled(screen, 0.0, Color32::from_rgba_unmultiplied(0, 0, 0, 90));

    Window::new("Custom note color")
        .id(egui::Id::new((id_salt, "custom_color_dialog")))
        .order(Order::Foreground)
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
        .fixed_size([240.0, 0.0])
        .frame(
            egui::Frame::window(&ctx.style())
                .fill(colors.dialog_bg)
                .rounding(Rounding::same(8.0))
                .inner_margin(egui::Margin::same(16.0)),
        )
        .show(ctx, |ui| {
            let preview = color_from_hex(hex_input);
            ui.horizontal(|ui| {
                let (box_rect, _) = ui.allocate_exact_size(Vec2::splat(36.0), Sense::hover());
                ui.painter().rect_filled(box_rect, Rounding::same(4.0), preview);
                ui.painter().rect_stroke(
                    box_rect,
                    Rounding::same(4.0),
                    Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(0, 0, 0, 66)),
                );
                ui.add_space(8.0);
                ui.vertical(|ui| {
                    ui.label(RichText::new("Hex color").size(11.0).color(colors.icon));
                    ui.add(
                        egui::TextEdit::singleline(hex_input)
                            .hint_text("#FFF7B1")
                            .desired_width(140.0),
                    );
                });
            });

            ui.add_space(14.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let apply_btn = Button::new(RichText::new("Apply").color(Color32::WHITE))
                    .fill(colors.accent)
                    .rounding(Rounding::same(4.0));
                if ui.add(apply_btn).clicked() {
                    if let Some(normalized) = normalize_hex_color(hex_input) {
                        result = CustomColorResult::Apply(normalized);
                    }
                }
                ui.add_space(8.0);
                if ui.button("Cancel").clicked() {
                    result = CustomColorResult::Cancel;
                }
            });
        });

    result
}
