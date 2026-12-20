use egui::{Color32, Pos2, Rect, Sense, Vec2, ViewportCommand};

use crate::theme::NotePalette;
use crate::ui::icons;

/// Action emitted by the floating note's 36px draggable header bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoteHeaderAction {
    None,
    TogglePin,
    NewNote,
    ToggleMenu,
    Close,
}

/// Draggable top header bar for a floating sticky note:
/// `[Pin (Always on top)] [+]   <drag area>   [...] [×]`
/// Exact height `36px`, icon buttons `34×36`, matching Flutter `NoteHeader`.
pub fn show_note_header(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    palette: NotePalette,
    is_always_on_top: bool,
) -> NoteHeaderAction {
    let mut action = NoteHeaderAction::None;
    let total_width = ui.available_width();
    let (bar_rect, _) = ui.allocate_exact_size(Vec2::new(total_width, 36.0), Sense::hover());

    ui.painter().rect_filled(
        bar_rect,
        egui::Rounding {
            nw: 12.0,
            ne: 12.0,
            sw: 0.0,
            se: 0.0,
        },
        palette.header,
    );

    let btn_w = 34.0;
    let btn_h = 36.0;
    let hover_bg = if palette.is_dark {
        Color32::from_rgba_unmultiplied(255, 255, 255, 24)
    } else {
        Color32::from_rgba_unmultiplied(0, 0, 0, 18)
    };

    // Pin (always on top) BEFORE +.
    let pin_rect = Rect::from_min_size(bar_rect.left_top(), Vec2::new(btn_w, btn_h));
    let pin_resp = ui
        .interact(pin_rect, ui.id().with("btn_pin"), Sense::click())
        .on_hover_text(if is_always_on_top {
            "Unpin from top"
        } else {
            "Always on top"
        });
    if pin_resp.hovered() {
        ui.painter().rect_filled(pin_rect, 0.0, hover_bg);
    }
    let pin_color = if is_always_on_top {
        palette.text
    } else {
        Color32::from_rgba_unmultiplied(
            palette.muted_text.r(),
            palette.muted_text.g(),
            palette.muted_text.b(),
            130,
        )
    };
    ui.painter().text(
        pin_rect.center(),
        egui::Align2::CENTER_CENTER,
        "📌",
        egui::FontId::proportional(14.5),
        pin_color,
    );
    if pin_resp.clicked() {
        action = NoteHeaderAction::TogglePin;
    }

    // New floating note (+).
    let add_rect = Rect::from_min_size(Pos2::new(bar_rect.left() + btn_w, bar_rect.top()), Vec2::new(btn_w, btn_h));
    let add_resp = ui
        .interact(add_rect, ui.id().with("btn_new"), Sense::click())
        .on_hover_text("New note");
    if add_resp.hovered() {
        ui.painter().rect_filled(add_rect, 0.0, hover_bg);
    }
    icons::draw_plus(ui.painter(), add_rect.center(), 18.0, palette.text);
    if add_resp.clicked() {
        action = NoteHeaderAction::NewNote;
    }

    // Close (x) on far right.
    let close_rect = Rect::from_min_size(
        Pos2::new(bar_rect.right() - btn_w, bar_rect.top()),
        Vec2::new(btn_w, btn_h),
    );
    let close_resp = ui
        .interact(close_rect, ui.id().with("btn_close"), Sense::click())
        .on_hover_text("Close note");
    if close_resp.hovered() {
        ui.painter().rect_filled(close_rect, 0.0, hover_bg);
    }
    icons::draw_close(ui.painter(), close_rect.center(), 18.0, palette.text);
    if close_resp.clicked() {
        action = NoteHeaderAction::Close;
    }

    // Overflow menu (...) left of close.
    let menu_rect = Rect::from_min_size(
        Pos2::new(close_rect.left() - btn_w, bar_rect.top()),
        Vec2::new(btn_w, btn_h),
    );
    let menu_resp = ui
        .interact(menu_rect, ui.id().with("btn_menu"), Sense::click())
        .on_hover_text("Menu");
    if menu_resp.hovered() {
        ui.painter().rect_filled(menu_rect, 0.0, hover_bg);
    }
    icons::draw_more_horiz(ui.painter(), menu_rect.center(), 18.0, palette.text);
    if menu_resp.clicked() {
        action = NoteHeaderAction::ToggleMenu;
    }

    // Remaining middle space drags the floating OS window.
    let drag_rect = Rect::from_min_max(
        Pos2::new(add_rect.right(), bar_rect.top()),
        Pos2::new(menu_rect.left(), bar_rect.bottom()),
    );
    if drag_rect.width() > 0.0 {
        let drag_resp = ui.interact(drag_rect, ui.id().with("drag_area"), Sense::drag());
        if drag_resp.drag_started() {
            ctx.send_viewport_cmd(ViewportCommand::StartDrag);
        }
    }

    action
}
