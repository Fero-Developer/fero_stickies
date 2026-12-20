use egui::{Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, Vec2};

use crate::theme::NotePalette;
use crate::ui::icons;

/// Action emitted by the bottom formatting toolbar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolbarAction {
    None,
    Bold,
    Italic,
    Underline,
    Strike,
    BulletList,
    ImportImage,
}

#[derive(Debug, Clone, Copy)]
pub struct ToolbarState {
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strike: bool,
    pub bullet: bool,
}

/// Bottom formatting toolbar for a focused sticky note:
/// `[B] [I] [U] [ab] [Bullet list] [Import image]`
/// Exact height `38px`, buttons `38×38`, top border `0.7px` in `palette.border`.
pub fn show_format_toolbar(
    ui: &mut egui::Ui,
    palette: NotePalette,
    state: ToolbarState,
) -> ToolbarAction {
    let mut action = ToolbarAction::None;
    let total_width = ui.available_width();
    let (bar_rect, _) = ui.allocate_exact_size(Vec2::new(total_width, 38.0), Sense::hover());

    ui.painter().rect_filled(
        bar_rect,
        egui::Rounding {
            nw: 0.0,
            ne: 0.0,
            sw: 12.0,
            se: 12.0,
        },
        palette.header,
    );
    ui.painter().line_segment(
        [bar_rect.left_top(), bar_rect.right_top()],
        Stroke::new(0.7_f32, palette.border),
    );

    let btn_size = Vec2::splat(38.0);
    let hover_bg = if palette.is_dark {
        Color32::from_rgba_unmultiplied(255, 255, 255, 22)
    } else {
        Color32::from_rgba_unmultiplied(0, 0, 0, 14)
    };

    let mut x = bar_rect.left();

    // [B]
    if draw_text_btn(ui, &mut x, bar_rect.top(), btn_size, "B", "Bold (Ctrl+B)", state.bold, false, false, false, palette, hover_bg) {
        action = ToolbarAction::Bold;
    }
    // [I]
    if draw_text_btn(ui, &mut x, bar_rect.top(), btn_size, "I", "Italic (Ctrl+I)", state.italic, true, false, false, palette, hover_bg) {
        action = ToolbarAction::Italic;
    }
    // [U]
    if draw_text_btn(ui, &mut x, bar_rect.top(), btn_size, "U", "Underline (Ctrl+U)", state.underline, false, true, false, palette, hover_bg) {
        action = ToolbarAction::Underline;
    }
    // [ab]
    if draw_text_btn(ui, &mut x, bar_rect.top(), btn_size, "ab", "Strikethrough", state.strike, false, false, true, palette, hover_bg) {
        action = ToolbarAction::Strike;
    }

    // [Bullet list]
    let list_rect = Rect::from_min_size(Pos2::new(x, bar_rect.top()), btn_size);
    x += btn_size.x;
    let list_resp = ui
        .interact(list_rect, ui.id().with("tb_list"), Sense::click())
        .on_hover_text("Toggle list");
    if state.bullet {
        ui.painter().rect_filled(list_rect, 0.0, palette.header);
    } else if list_resp.hovered() {
        ui.painter().rect_filled(list_rect, 0.0, hover_bg);
    }
    icons::draw_bullet_list(ui.painter(), list_rect.center(), 18.0, palette.text);
    if list_resp.clicked() {
        action = ToolbarAction::BulletList;
    }

    // [Import image]
    let img_rect = Rect::from_min_size(Pos2::new(x, bar_rect.top()), btn_size);
    let img_resp = ui
        .interact(img_rect, ui.id().with("tb_img"), Sense::click())
        .on_hover_text("Add image");
    if img_resp.hovered() {
        ui.painter().rect_filled(img_rect, 0.0, hover_bg);
    }
    icons::draw_image_icon(ui.painter(), img_rect.center(), 18.0, palette.text);
    if img_resp.clicked() {
        action = ToolbarAction::ImportImage;
    }

    action
}

#[allow(clippy::too_many_arguments)]
fn draw_text_btn(
    ui: &mut egui::Ui,
    x: &mut f32,
    top: f32,
    size: Vec2,
    label: &str,
    tooltip: &str,
    is_active: bool,
    italic: bool,
    underline: bool,
    strike: bool,
    palette: NotePalette,
    hover_bg: Color32,
) -> bool {
    let rect = Rect::from_min_size(Pos2::new(*x, top), size);
    *x += size.x;

    let resp = ui
        .interact(rect, ui.id().with(("tb_txt", label)), Sense::click())
        .on_hover_text(tooltip);

    if is_active {
        ui.painter().rect_filled(rect, 0.0, palette.header);
    } else if resp.hovered() {
        ui.painter().rect_filled(rect, 0.0, hover_bg);
    }

    let c = rect.center();
    let font_size = 15.0;
    let family = if label == "B" {
        egui::FontFamily::Name(crate::theme::FONT_FAMILY_BOLD.into())
    } else if italic {
        egui::FontFamily::Name(crate::theme::FONT_FAMILY_ITALIC.into())
    } else {
        egui::FontFamily::Proportional
    };
    let font_id = FontId::new(font_size, family);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), font_id.clone(), palette.text);
    let text_size = galley.size();
    ui.painter().text(
        c,
        Align2::CENTER_CENTER,
        label,
        font_id,
        palette.text,
    );
    if underline {
        let y = c.y + text_size.y * 0.42;
        ui.painter().line_segment(
            [
                Pos2::new(c.x - text_size.x * 0.45, y),
                Pos2::new(c.x + text_size.x * 0.45, y),
            ],
            Stroke::new(1.2_f32, palette.text),
        );
    }
    if strike {
        let y = c.y + 0.5;
        ui.painter().line_segment(
            [
                Pos2::new(c.x - text_size.x * 0.55, y),
                Pos2::new(c.x + text_size.x * 0.55, y),
            ],
            Stroke::new(1.2_f32, palette.text),
        );
    }

    resp.clicked()
}
