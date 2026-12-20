use egui::{Color32, Painter, Pos2, Rect, Stroke, Vec2};

/// Draws crisp Material-style vector icons directly via `egui::Painter`
/// so no external icon font file is needed (lower RAM and zero missing glyphs).
pub fn draw_plus(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let r = size * 0.34;
    let stroke = Stroke::new(1.7_f32, color);
    painter.line_segment([center - Vec2::new(r, 0.0), center + Vec2::new(r, 0.0)], stroke);
    painter.line_segment([center - Vec2::new(0.0, r), center + Vec2::new(0.0, r)], stroke);
}

pub fn draw_close(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let r = size * 0.28;
    let stroke = Stroke::new(1.6_f32, color);
    painter.line_segment(
        [center + Vec2::new(-r, -r), center + Vec2::new(r, r)],
        stroke,
    );
    painter.line_segment(
        [center + Vec2::new(r, -r), center + Vec2::new(-r, r)],
        stroke,
    );
}

pub fn draw_settings_gear(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let r_outer = size * 0.36;
    let r_inner = size * 0.24;
    let r_hole = size * 0.12;
    let stroke = Stroke::new(1.4_f32, color);

    // 8 gear teeth around circumference.
    for i in 0..8 {
        let angle = i as f32 * std::f32::consts::FRAC_PI_4;
        let dir = Vec2::new(angle.cos(), angle.sin());
        painter.line_segment(
            [center + dir * r_inner, center + dir * r_outer],
            Stroke::new(2.2_f32, color),
        );
    }
    painter.circle_stroke(center, r_inner, stroke);
    painter.circle_stroke(center, r_hole, stroke);
}

pub fn draw_search(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let stroke = Stroke::new(1.5_f32, color);
    let c = center + Vec2::new(-size * 0.08, -size * 0.08);
    let r = size * 0.24;
    painter.circle_stroke(c, r, stroke);
    let dir = Vec2::new(0.707, 0.707);
    painter.line_segment([c + dir * r, c + dir * (r + size * 0.22)], stroke);
}

pub fn draw_pin(painter: &Painter, center: Pos2, size: f32, color: Color32, filled: bool) {
    let stroke = Stroke::new(1.4_f32, color);
    let s = size * 0.34;
    // Slight diagonal pin silhouette matching Material `push_pin`.
    let head = center + Vec2::new(s * 0.15, -s * 0.45);
    let bar_l = center + Vec2::new(-s * 0.5, s * 0.1);
    let bar_r = center + Vec2::new(s * 0.8, -s * 0.1);
    let mid_bar = Pos2::new((bar_l.x + bar_r.x) * 0.5, (bar_l.y + bar_r.y) * 0.5);
    let tip = center + Vec2::new(-s * 0.35, s * 0.95);

    if filled {
        painter.circle_filled(head, s * 0.32, color);
        painter.line_segment([bar_l, bar_r], Stroke::new(2.6_f32, color));
        painter.line_segment([head, mid_bar], Stroke::new(2.2_f32, color));
        painter.line_segment([mid_bar, tip], Stroke::new(1.8_f32, color));
    } else {
        painter.circle_stroke(head, s * 0.28, stroke);
        painter.line_segment([bar_l, bar_r], Stroke::new(1.8_f32, color));
        painter.line_segment([head + Vec2::new(0.0, s * 0.25), mid_bar], stroke);
        painter.line_segment([mid_bar, tip], stroke);
    }
}

pub fn draw_more_horiz(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let r = (size * 0.085).max(1.4);
    let dx = size * 0.26;
    painter.circle_filled(center + Vec2::new(-dx, 0.0), r, color);
    painter.circle_filled(center, r, color);
    painter.circle_filled(center + Vec2::new(dx, 0.0), r, color);
}

pub fn draw_check(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let stroke = Stroke::new(1.8_f32, color);
    let p1 = center + Vec2::new(-size * 0.26, size * 0.02);
    let p2 = center + Vec2::new(-size * 0.06, size * 0.22);
    let p3 = center + Vec2::new(size * 0.28, -size * 0.22);
    painter.line_segment([p1, p2], stroke);
    painter.line_segment([p2, p3], stroke);
}

pub fn draw_bullet_list(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let stroke = Stroke::new(1.5_f32, color);
    let x_dot = center.x - size * 0.30;
    let x_l = center.x - size * 0.12;
    let x_r = center.x + size * 0.34;
    for dy in [-size * 0.22, 0.0, size * 0.22] {
        let y = center.y + dy;
        painter.circle_filled(Pos2::new(x_dot, y), 1.4, color);
        painter.line_segment([Pos2::new(x_l, y), Pos2::new(x_r, y)], stroke);
    }
}

pub fn draw_image_icon(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let r = size * 0.34;
    let rect = Rect::from_center_size(center, Vec2::new(r * 2.0, r * 1.7));
    let stroke = Stroke::new(1.4_f32, color);
    painter.rect_stroke(rect, 2.0, stroke);
    // Mountain peaks.
    let b = rect.bottom() - 2.0;
    let p1 = Pos2::new(rect.left() + 2.5, b);
    let p2 = Pos2::new(rect.left() + rect.width() * 0.36, center.y + 0.5);
    let p3 = Pos2::new(rect.left() + rect.width() * 0.58, b - 1.5);
    let p4 = Pos2::new(rect.left() + rect.width() * 0.74, center.y + 2.0);
    let p5 = Pos2::new(rect.right() - 2.5, b);
    painter.line_segment([p1, p2], stroke);
    painter.line_segment([p2, p3], stroke);
    painter.line_segment([p3, p4], stroke);
    painter.line_segment([p4, p5], stroke);
    // Sun dot.
    painter.circle_filled(Pos2::new(rect.right() - 4.0, rect.top() + 4.0), 1.4, color);
}

pub fn draw_trash(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let stroke = Stroke::new(1.4_f32, color);
    let w = size * 0.48;
    let h = size * 0.52;
    let top = center.y - h * 0.42;
    let bot = center.y + h * 0.52;
    // Lid.
    painter.line_segment(
        [Pos2::new(center.x - w * 0.65, top), Pos2::new(center.x + w * 0.65, top)],
        stroke,
    );
    painter.line_segment(
        [
            Pos2::new(center.x - w * 0.25, top - 2.2),
            Pos2::new(center.x + w * 0.25, top - 2.2),
        ],
        stroke,
    );
    // Body.
    let body = Rect::from_min_max(
        Pos2::new(center.x - w * 0.45, top + 1.5),
        Pos2::new(center.x + w * 0.45, bot),
    );
    painter.rect_stroke(body, 1.0, stroke);
    // Vertical ribs.
    painter.line_segment(
        [
            Pos2::new(center.x - w * 0.16, top + 4.0),
            Pos2::new(center.x - w * 0.16, bot - 2.0),
        ],
        Stroke::new(1.0_f32, color),
    );
    painter.line_segment(
        [
            Pos2::new(center.x + w * 0.16, top + 4.0),
            Pos2::new(center.x + w * 0.16, bot - 2.0),
        ],
        Stroke::new(1.0_f32, color),
    );
}

pub fn draw_notes_icon(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let stroke = Stroke::new(1.5_f32, color);
    let l = center.x - size * 0.34;
    let r = center.x + size * 0.34;
    painter.line_segment(
        [Pos2::new(l, center.y - size * 0.2), Pos2::new(r, center.y - size * 0.2)],
        stroke,
    );
    painter.line_segment([Pos2::new(l, center.y), Pos2::new(r, center.y)], stroke);
    painter.line_segment(
        [Pos2::new(l, center.y + size * 0.2), Pos2::new(center.x + size * 0.08, center.y + size * 0.2)],
        stroke,
    );
}

pub fn draw_eyedropper(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let stroke = Stroke::new(1.5_f32, color);
    let p1 = center + Vec2::new(-size * 0.28, size * 0.28);
    let p2 = center + Vec2::new(size * 0.18, -size * 0.18);
    painter.line_segment([p1, p2], stroke);
    painter.circle_filled(center + Vec2::new(size * 0.22, -size * 0.22), 2.5, color);
}
