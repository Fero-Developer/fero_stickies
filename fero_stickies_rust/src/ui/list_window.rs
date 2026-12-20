use egui::{
    Align2, Color32, FontId, Pos2, Rect, RichText, Rounding, ScrollArea, Sense, TextEdit, Vec2,
    ViewportCommand,
};

use crate::constants::APP_NAME;
use crate::data::note_model::NoteModel;
use crate::theme::AppColors;
use crate::ui::icons;
use crate::ui::note_card::{show_note_card, NoteCardAction};

/// Actions emitted by the main "Fero Stickies" list window.
#[derive(Debug, Clone)]
pub enum ListWindowAction {
    None,
    CreateNote,
    OpenSettings,
    CloseWindow,
    SearchChanged(String),
    OpenNote(String),
    RequestDeleteNote(String),
}

/// Renders the main frameless "Fero Stickies" list window:
/// - Top bar (`40px`): `[+]  <draggable>  [Settings gear] [×]`
/// - Title: `"Fero Stickies"`
/// - Search input (`#F2F2F2` / `#2D2D2D`, `2px` radius, search / clear icon)
/// - Scrollable list of `NoteCard` preview cards
pub fn show_list_window(
    ctx: &egui::Context,
    notes: &[NoteModel],
    search_query: &mut String,
    colors: AppColors,
) -> ListWindowAction {
    let mut action = ListWindowAction::None;

    egui::CentralPanel::default()
        .frame(egui::Frame::none().fill(colors.scaffold_bg))
        .show(ctx, |ui| {
            // Frameless draggable top bar (height 40px).
            let bar_w = ui.available_width();
            let (bar_rect, _) = ui.allocate_exact_size(Vec2::new(bar_w, 40.0), Sense::hover());

            let hover_bg = if colors.is_dark {
                Color32::from_rgba_unmultiplied(255, 255, 255, 20)
            } else {
                Color32::from_rgba_unmultiplied(0, 0, 0, 14)
            };

            // [+] New note button (left).
            let add_rect = Rect::from_min_size(bar_rect.left_top(), Vec2::splat(40.0));
            let add_resp = ui
                .interact(add_rect, ui.id().with("list_add"), Sense::click())
                .on_hover_text("New note");
            if add_resp.hovered() {
                ui.painter().rect_filled(add_rect, 0.0, hover_bg);
            }
            icons::draw_plus(ui.painter(), add_rect.center(), 20.0, colors.icon);
            if add_resp.clicked() {
                action = ListWindowAction::CreateNote;
            }

            // [×] Close button (right).
            let close_rect = Rect::from_min_size(
                Pos2::new(bar_rect.right() - 40.0, bar_rect.top()),
                Vec2::splat(40.0),
            );
            let close_resp = ui
                .interact(close_rect, ui.id().with("list_close"), Sense::click())
                .on_hover_text("Close notes list");
            if close_resp.hovered() {
                ui.painter().rect_filled(close_rect, 0.0, hover_bg);
            }
            icons::draw_close(ui.painter(), close_rect.center(), 20.0, colors.icon);
            if close_resp.clicked() {
                action = ListWindowAction::CloseWindow;
            }

            // [Settings gear] button (left of close).
            let gear_rect = Rect::from_min_size(
                Pos2::new(close_rect.left() - 40.0, bar_rect.top()),
                Vec2::splat(40.0),
            );
            let gear_resp = ui
                .interact(gear_rect, ui.id().with("list_settings"), Sense::click())
                .on_hover_text("Settings");
            if gear_resp.hovered() {
                ui.painter().rect_filled(gear_rect, 0.0, hover_bg);
            }
            icons::draw_settings_gear(ui.painter(), gear_rect.center(), 20.0, colors.icon);
            if gear_resp.clicked() {
                action = ListWindowAction::OpenSettings;
            }

            // Middle drag region moves the OS window.
            let drag_rect = Rect::from_min_max(
                Pos2::new(add_rect.right(), bar_rect.top()),
                Pos2::new(gear_rect.left(), bar_rect.bottom()),
            );
            if drag_rect.width() > 0.0 {
                let drag_resp = ui.interact(drag_rect, ui.id().with("list_drag"), Sense::drag());
                if drag_resp.drag_started() {
                    ctx.send_viewport_cmd(ViewportCommand::StartDrag);
                }
            }

            // Title: "Fero Stickies"
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.add_space(16.0);
                ui.label(
                    RichText::new(APP_NAME)
                        .font(FontId::proportional(23.0))
                        .strong()
                        .color(colors.text),
                );
            });
            ui.add_space(12.0);

            // Search bar (`16px` horizontal padding, `14px` bottom padding).
            ui.horizontal(|ui| {
                ui.add_space(16.0);
                let search_w = (ui.available_width() - 16.0).max(120.0);
                let (box_rect, _) =
                    ui.allocate_exact_size(Vec2::new(search_w, 36.0), Sense::hover());
                ui.painter()
                    .rect_filled(box_rect, Rounding::same(2.0), colors.search_bg);

                // Inner text edit.
                let edit_rect = Rect::from_min_max(
                    Pos2::new(box_rect.left() + 10.0, box_rect.top() + 5.0),
                    Pos2::new(box_rect.right() - 34.0, box_rect.bottom() - 5.0),
                );
                let edit_resp = ui.put(
                    edit_rect,
                    TextEdit::singleline(search_query)
                        .frame(false)
                        .hint_text(RichText::new("Search...").color(colors.icon))
                        .font(FontId::proportional(14.0))
                        .text_color(colors.text),
                );
                if edit_resp.changed() {
                    action = ListWindowAction::SearchChanged(search_query.clone());
                }

                // Right icon: magnifying glass when empty, clear (×) when non-empty.
                let icon_rect = Rect::from_min_max(
                    Pos2::new(box_rect.right() - 34.0, box_rect.top()),
                    box_rect.right_bottom(),
                );
                if search_query.is_empty() {
                    icons::draw_search(ui.painter(), icon_rect.center(), 18.0, colors.icon);
                } else {
                    let clr_resp = ui
                        .interact(icon_rect, ui.id().with("search_clear"), Sense::click())
                        .on_hover_text("Clear search");
                    icons::draw_close(ui.painter(), icon_rect.center(), 16.0, colors.icon);
                    if clr_resp.clicked() {
                        search_query.clear();
                        action = ListWindowAction::SearchChanged(String::new());
                    }
                }
            });
            ui.add_space(14.0);

            // Notes list or empty state.
            if notes.is_empty() {
                let remaining = ui.available_size();
                let (rect, _) = ui.allocate_exact_size(remaining, Sense::hover());
                let msg = if search_query.trim().is_empty() {
                    "No notes yet. Click + to create one."
                } else {
                    "No matching notes."
                };
                ui.painter().text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    msg,
                    FontId::proportional(13.5),
                    colors.icon,
                );
            } else {
                ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.add_space(16.0);
                            ui.vertical(|ui| {
                                ui.set_width((ui.available_width() - 16.0).max(100.0));
                                for note in notes {
                                    match show_note_card(ui, note, colors) {
                                        NoteCardAction::Open => {
                                            action = ListWindowAction::OpenNote(note.id.clone());
                                        }
                                        NoteCardAction::Delete => {
                                            action =
                                                ListWindowAction::RequestDeleteNote(note.id.clone());
                                        }
                                        NoteCardAction::None => {}
                                    }
                                }
                                ui.add_space(6.0);
                            });
                        });
                    });
            }
        });

    action
}
