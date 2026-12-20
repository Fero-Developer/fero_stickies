use chrono::{DateTime, Local, TimeZone};
use egui::{Align2, Color32, FontId, Pos2, Rect, Rounding, Sense, Shape, Stroke, Vec2};

use crate::data::note_model::NoteModel;
use crate::theme::{AppColors, NotePalette};

/// Action emitted by a `NoteCard`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoteCardAction {
    None,
    Open,
    Delete,
}

/// Renders a note preview card in the main Notes List window.
/// Matches the Flutter `NoteCard`:
/// - `3px` rounded corners, `3px` top accent stripe in `palette.header`
/// - Timestamp top-right (`11px`, `palette.muted_text`)
/// - Preview text (up to 4 lines, `13.5px`)
/// - Folded bottom-right **dog-ear** corner (`13px`) when `note.is_open` is true
/// - Left-click to open/focus, right-click context menu (`Open note` / `Delete note`)
pub fn show_note_card(
    ui: &mut egui::Ui,
    note: &NoteModel,
    colors: AppColors,
) -> NoteCardAction {
    let mut action = NoteCardAction::None;
    let palette = NotePalette::from_hex(&note.color_hex);
    let preview_trimmed = note.plain_text.trim();
    let is_empty = preview_trimmed.is_empty();
    let display_text = if is_empty {
        "Take a note...".to_string()
    } else {
        truncate_lines(preview_trimmed, 4)
    };

    let width = ui.available_width();
    let font_id = FontId::proportional(13.5);
    let text_color = if is_empty {
        palette.muted_text
    } else {
        palette.text
    };

    let galley = ui.painter().layout(
        display_text,
        font_id,
        text_color,
        (width - 28.0).max(40.0),
    );
    let desired_height = (10.0 + 16.0 + 2.0 + galley.size().y + 14.0).max(74.0);

    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, desired_height), Sense::click());
    let painter = ui.painter();

    // Base card body.
    painter.rect_filled(rect, Rounding::same(3.0), palette.body);

    // 3px top accent border (`palette.header`).
    let top_bar = Rect::from_min_max(rect.left_top(), Pos2::new(rect.right(), rect.top() + 3.0));
    painter.rect_filled(
        top_bar,
        Rounding {
            nw: 3.0,
            ne: 3.0,
            sw: 0.0,
            se: 0.0,
        },
        palette.header,
    );

    // Subtle hover highlight.
    if response.hovered() {
        let tint = if palette.is_dark {
            Color32::from_rgba_unmultiplied(255, 255, 255, 18)
        } else {
            Color32::from_rgba_unmultiplied(0, 0, 0, 12)
        };
        painter.rect_filled(rect, Rounding::same(3.0), tint);
    }

    // Timestamp top-right.
    let ts_text = format_timestamp(note.updated_at);
    painter.text(
        Pos2::new(rect.right() - 14.0, rect.top() + 10.0),
        Align2::RIGHT_TOP,
        ts_text,
        FontId::proportional(11.0),
        palette.muted_text,
    );

    // Preview text.
    painter.galley(
        Pos2::new(rect.left() + 14.0, rect.top() + 26.0),
        galley,
        text_color,
    );

    // Folded bottom-right dog-ear corner when the note is currently open.
    if note.is_open {
        let fold = 13.0;
        let br = rect.right_bottom();
        let cutout = Shape::convex_polygon(
            vec![
                Pos2::new(br.x - fold, br.y),
                br,
                Pos2::new(br.x, br.y - fold),
            ],
            colors.scaffold_bg,
            Stroke::NONE,
        );
        let flap = Shape::convex_polygon(
            vec![
                Pos2::new(br.x - fold, br.y),
                Pos2::new(br.x - fold, br.y - fold),
                Pos2::new(br.x, br.y - fold),
            ],
            palette.border,
            Stroke::NONE,
        );
        painter.add(cutout);
        painter.add(flap);
    }

    if response.clicked() {
        action = NoteCardAction::Open;
    }

    response.context_menu(|ui| {
        ui.set_min_width(130.0);
        if ui.button("Open note").clicked() {
            action = NoteCardAction::Open;
            ui.close_menu();
        }
        if ui
            .button(egui::RichText::new("Delete note").color(colors.danger))
            .clicked()
        {
            action = NoteCardAction::Delete;
            ui.close_menu();
        }
    });

    ui.add_space(10.0);
    action
}

fn truncate_lines(text: &str, max_lines: usize) -> String {
    let lines: Vec<&str> = text.lines().collect();
    if lines.len() <= max_lines {
        text.to_string()
    } else {
        let mut s = lines[..max_lines].join("\n");
        s.push('…');
        s
    }
}

fn format_timestamp(epoch_ms: i64) -> String {
    let Some(utc_dt): Option<DateTime<chrono::Utc>> = Utc_from_ms(epoch_ms) else {
        return String::new();
    };
    let local_dt: DateTime<Local> = utc_dt.with_timezone(&Local);
    let now = Local::now();

    if local_dt.date_naive() == now.date_naive() {
        local_dt.format("%-I:%M %p").to_string()
    } else {
        local_dt.format("%-m/%-d/%Y").to_string()
    }
}

#[allow(non_snake_case)]
fn Utc_from_ms(epoch_ms: i64) -> Option<DateTime<chrono::Utc>> {
    chrono::Utc.timestamp_millis_opt(epoch_ms).single()
}
