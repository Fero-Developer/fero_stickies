use std::collections::HashMap;
use std::time::Instant;

use egui::{
    ColorImage, Key, Modifiers, RichText, Rounding, ScrollArea, TextEdit, TextureHandle,
    TextureOptions, Vec2,
};

use crate::data::delta::{InlineStyle, NoteDocument};
use crate::data::media_service::MediaService;
use crate::data::note_model::NoteModel;
use crate::theme::{AppColors, NotePalette};
use crate::ui::delete_dialog::{show_delete_confirm_dialog, DeleteDialogResult};
use crate::ui::format_toolbar::{show_format_toolbar, ToolbarAction, ToolbarState};
use crate::ui::note_header::{show_note_header, NoteHeaderAction};
use crate::ui::note_menu::{
    show_custom_color_dialog, show_note_overflow_menu, CustomColorResult, NoteMenuAction,
};

/// In-memory UI state for one open floating sticky note viewport.
pub struct OpenNoteState {
    pub doc: NoteDocument,
    pub is_focused: bool,
    pub menu_open: bool,
    pub custom_color_open: bool,
    pub custom_color_input: String,
    pub delete_dialog_open: bool,
    pub dirty_since: Option<Instant>,
    pub last_saved_json: String,
    pub last_saved_plain: String,
    /// Cached GPU textures for embedded images; dropped automatically when note closes to save RAM.
    pub image_textures: HashMap<String, Option<TextureHandle>>,
}

impl OpenNoteState {
    pub fn from_note(note: &NoteModel) -> Self {
        Self {
            doc: NoteDocument::from_delta_json(&note.content_json),
            is_focused: true,
            menu_open: false,
            custom_color_open: false,
            custom_color_input: note.color_hex.clone(),
            delete_dialog_open: false,
            dirty_since: None,
            last_saved_json: note.content_json.clone(),
            last_saved_plain: note.plain_text.clone(),
            image_textures: HashMap::new(),
        }
    }

    pub fn load_or_get_texture(
        &mut self,
        ctx: &egui::Context,
        media: &MediaService,
        relative_path: &str,
    ) -> Option<TextureHandle> {
        if let Some(cached) = self.image_textures.get(relative_path) {
            return cached.clone();
        }
        let abs_path = media.resolve_image_path(relative_path);
        let handle = image::open(&abs_path).ok().map(|img| {
            let rgba = img.to_rgba8();
            let size = [rgba.width() as usize, rgba.height() as usize];
            let pixels = rgba.into_raw();
            let color_image = ColorImage::from_rgba_unmultiplied(size, &pixels);
            ctx.load_texture(relative_path.to_string(), color_image, TextureOptions::LINEAR)
        });
        self.image_textures
            .insert(relative_path.to_string(), handle.clone());
        handle
    }
}

/// Action returned from rendering a floating sticky note viewport.
#[derive(Debug, Clone)]
pub enum NoteWindowAction {
    None,
    TogglePin,
    NewNote,
    ChangeColor(String),
    OpenNotesList,
    CloseWindow,
    DeleteNote,
    FlushSaveNow,
    ImportImage,
}

/// Renders a single floating sticky note viewport.
/// - Auto-hides header (`36px`) and bottom formatting toolbar (`38px`) when unfocused
/// - Top padding switches `10px` (focused) vs `18px` (unfocused)
/// - Keyboard shortcuts: `Ctrl+B` (Bold), `Ctrl+I` (Italic), `Ctrl+U` (Underline)
/// - Debounced auto-save tracked via `dirty_since`
pub fn show_note_window(
    ctx: &egui::Context,
    note: &NoteModel,
    state: &mut OpenNoteState,
    media: &MediaService,
    colors: AppColors,
) -> NoteWindowAction {
    let mut action = NoteWindowAction::None;
    let palette = NotePalette::from_hex(&note.color_hex);

    // Track OS viewport focus to auto-hide chrome when blurred.
    let focused_now = ctx.input(|i| i.focused);
    if focused_now != state.is_focused {
        let was_focused = state.is_focused;
        state.is_focused = focused_now;
        if was_focused && !focused_now && state.dirty_since.is_some() {
            action = NoteWindowAction::FlushSaveNow;
        }
    }

    // Intercept OS window close button (Alt+F4 etc.).
    if ctx.input(|i| i.viewport().close_requested()) {
        return NoteWindowAction::CloseWindow;
    }

    // Keep editor active styles synced with keyboard shortcuts.
    let editor_id = egui::Id::new(("note_editor", &note.id));
    let sel_range = get_selection_range(ctx, editor_id);

    if ctx.input(|i| i.modifiers.matches_logically(Modifiers::COMMAND) && i.key_pressed(Key::B)) {
        state
            .doc
            .toggle_style(sel_range, |s| s.bold, |s, v| s.bold = v);
        state.dirty_since = Some(Instant::now());
    }
    if ctx.input(|i| i.modifiers.matches_logically(Modifiers::COMMAND) && i.key_pressed(Key::I)) {
        state
            .doc
            .toggle_style(sel_range, |s| s.italic, |s, v| s.italic = v);
        state.dirty_since = Some(Instant::now());
    }
    if ctx.input(|i| i.modifiers.matches_logically(Modifiers::COMMAND) && i.key_pressed(Key::U)) {
        state
            .doc
            .toggle_style(sel_range, |s| s.underline, |s, v| s.underline = v);
        state.dirty_since = Some(Instant::now());
    }

    let show_chrome = state.is_focused || state.menu_open || state.custom_color_open || state.delete_dialog_open;

    // Top header bar (auto-hidden when unfocused).
    if show_chrome {
        egui::TopBottomPanel::top(egui::Id::new(("note_header", &note.id)))
            .exact_height(36.0)
            .show_separator_line(false)
            .frame(egui::Frame::none().fill(egui::Color32::TRANSPARENT))
            .show(ctx, |ui| {
                match show_note_header(ui, ctx, palette, note.is_always_on_top) {
                    NoteHeaderAction::TogglePin => action = NoteWindowAction::TogglePin,
                    NoteHeaderAction::NewNote => action = NoteWindowAction::NewNote,
                    NoteHeaderAction::ToggleMenu => state.menu_open = !state.menu_open,
                    NoteHeaderAction::Close => action = NoteWindowAction::CloseWindow,
                    NoteHeaderAction::None => {}
                }
            });
    }

    // Bottom formatting toolbar (auto-hidden when unfocused).
    if show_chrome {
        let tb_state = ToolbarState {
            bold: state.doc.is_style_active(sel_range, |s: InlineStyle| s.bold),
            italic: state.doc.is_style_active(sel_range, |s: InlineStyle| s.italic),
            underline: state
                .doc
                .is_style_active(sel_range, |s: InlineStyle| s.underline),
            strike: state.doc.is_style_active(sel_range, |s: InlineStyle| s.strike),
            bullet: state.doc.is_bullet_active(sel_range),
        };
        egui::TopBottomPanel::bottom(egui::Id::new(("note_toolbar", &note.id)))
            .exact_height(38.0)
            .show_separator_line(false)
            .frame(egui::Frame::none().fill(egui::Color32::TRANSPARENT))
            .show(ctx, |ui| match show_format_toolbar(ui, palette, tb_state) {
                ToolbarAction::Bold => {
                    state.doc.toggle_style(sel_range, |s| s.bold, |s, v| s.bold = v);
                    state.dirty_since = Some(Instant::now());
                }
                ToolbarAction::Italic => {
                    state
                        .doc
                        .toggle_style(sel_range, |s| s.italic, |s, v| s.italic = v);
                    state.dirty_since = Some(Instant::now());
                }
                ToolbarAction::Underline => {
                    state
                        .doc
                        .toggle_style(sel_range, |s| s.underline, |s, v| s.underline = v);
                    state.dirty_since = Some(Instant::now());
                }
                ToolbarAction::Strike => {
                    state
                        .doc
                        .toggle_style(sel_range, |s| s.strike, |s, v| s.strike = v);
                    state.dirty_since = Some(Instant::now());
                }
                ToolbarAction::BulletList => {
                    state.doc.toggle_bullet(sel_range);
                    state.dirty_since = Some(Instant::now());
                }
                ToolbarAction::ImportImage => {
                    action = NoteWindowAction::ImportImage;
                }
                ToolbarAction::None => {}
            });
    }

    // Main rich-text + inline image body.
    egui::CentralPanel::default()
        .frame(
            egui::Frame::none()
                .fill(palette.body)
                .rounding(if show_chrome {
                    Rounding::ZERO
                } else {
                    Rounding::same(12.0)
                })
                .inner_margin(egui::Margin {
                    left: 14.0,
                    right: 14.0,
                    top: if show_chrome { 10.0 } else { 18.0 },
                    bottom: 10.0,
                }),
        )
        .show(ctx, |ui| {
            ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let prev_text = state.doc.text.clone();
                    let doc_snapshot = state.doc.clone();
                    let text_color = palette.text;

                    let mut layouter = |ui: &egui::Ui, _string: &str, wrap_width: f32| {
                        let job = doc_snapshot.build_layout_job(wrap_width, text_color, 15.0);
                        ui.fonts(|f| f.layout_job(job))
                    };

                    let min_edit_h = (ui.available_height()
                        - if state.doc.images.is_empty() {
                            0.0
                        } else {
                            120.0
                        })
                    .max(60.0);

                    let edit_resp = ui.add_sized(
                        Vec2::new(ui.available_width(), min_edit_h),
                        TextEdit::multiline(&mut state.doc.text)
                            .id(editor_id)
                            .frame(false)
                            .desired_width(f32::INFINITY)
                            .hint_text(
                                RichText::new("Take a note...")
                                    .size(15.0)
                                    .color(palette.muted_text),
                            )
                            .text_color(palette.text)
                            .layouter(&mut layouter),
                    );

                    if edit_resp.changed() {
                        state.doc.sync_after_edit(&prev_text);
                        state.dirty_since = Some(Instant::now());
                    }

                    // Render embedded local images below the text.
                    let images = state.doc.images.clone();
                    let mut remove_idx: Option<usize> = None;
                    for (idx, rel_path) in images.iter().enumerate() {
                        ui.add_space(6.0);
                        let tex_opt = state.load_or_get_texture(ctx, media, rel_path);
                        if let Some(tex) = tex_opt {
                            let max_w = ui.available_width().max(60.0);
                            let tex_size = tex.size_vec2();
                            let scale = (max_w / tex_size.x.max(1.0)).min(1.0);
                            let display_size = tex_size * scale;
                            let img_resp = ui.add(
                                egui::Image::new(&tex)
                                    .fit_to_exact_size(display_size)
                                    .rounding(Rounding::same(4.0)),
                            );
                            img_resp.context_menu(|ui| {
                                if ui
                                    .button(RichText::new("Remove image").color(colors.danger))
                                    .clicked()
                                {
                                    remove_idx = Some(idx);
                                    ui.close_menu();
                                }
                            });
                        } else {
                            ui.label(
                                RichText::new("[Image missing]")
                                    .size(13.0)
                                    .color(palette.muted_text),
                            );
                        }
                    }
                    if let Some(idx) = remove_idx {
                        state.doc.images.remove(idx);
                        state.dirty_since = Some(Instant::now());
                    }
                });
        });

    // Overflow `...` menu popup.
    if state.menu_open {
        match show_note_overflow_menu(ctx, &note.id, &note.color_hex, colors) {
            NoteMenuAction::SelectColor(hex) => {
                state.menu_open = false;
                action = NoteWindowAction::ChangeColor(hex);
            }
            NoteMenuAction::OpenCustomColor => {
                state.menu_open = false;
                state.custom_color_input = note.color_hex.clone();
                state.custom_color_open = true;
            }
            NoteMenuAction::OpenNotesList => {
                state.menu_open = false;
                action = NoteWindowAction::OpenNotesList;
            }
            NoteMenuAction::DeleteNote => {
                state.menu_open = false;
                state.delete_dialog_open = true;
            }
            NoteMenuAction::Dismiss => {
                state.menu_open = false;
            }
            NoteMenuAction::None => {}
        }
    }

    // Custom hex color dialog.
    if state.custom_color_open {
        match show_custom_color_dialog(ctx, &note.id, &mut state.custom_color_input, colors) {
            CustomColorResult::Apply(hex) => {
                state.custom_color_open = false;
                action = NoteWindowAction::ChangeColor(hex);
            }
            CustomColorResult::Cancel => {
                state.custom_color_open = false;
            }
            CustomColorResult::None => {}
        }
    }

    // Delete confirmation dialog inside the note window.
    if state.delete_dialog_open {
        match show_delete_confirm_dialog(ctx, &note.id, colors) {
            DeleteDialogResult::Confirm => {
                state.delete_dialog_open = false;
                action = NoteWindowAction::DeleteNote;
            }
            DeleteDialogResult::Cancel => {
                state.delete_dialog_open = false;
            }
            DeleteDialogResult::None => {}
        }
    }

    // Frameless edge & corner resizing (skipped while a menu/dialog is open).
    if !state.menu_open && !state.custom_color_open && !state.delete_dialog_open {
        handle_window_resize(ctx);
    }

    action
}

/// Detects pointer hover/press along the frameless note window's edges & corners
/// and delegates native OS resizing via `ViewportCommand::BeginResize`.
fn handle_window_resize(ctx: &egui::Context) {
    let rect = ctx.screen_rect();
    let Some(pos) = ctx.input(|i| i.pointer.hover_pos()) else {
        return;
    };

    let edge = 6.0;
    let corner = 12.0;

    let near_left = pos.x <= rect.left() + edge;
    let near_right = pos.x >= rect.right() - edge;
    let near_top = pos.y <= rect.top() + edge;
    let near_bottom = pos.y >= rect.bottom() - edge;

    let corner_left = pos.x <= rect.left() + corner;
    let corner_right = pos.x >= rect.right() - corner;
    let corner_top = pos.y <= rect.top() + corner;
    let corner_bottom = pos.y >= rect.bottom() - corner;

    let resize = if corner_left && corner_top {
        Some((egui::ResizeDirection::NorthWest, egui::CursorIcon::ResizeNwSe))
    } else if corner_right && corner_top {
        Some((egui::ResizeDirection::NorthEast, egui::CursorIcon::ResizeNeSw))
    } else if corner_left && corner_bottom {
        Some((egui::ResizeDirection::SouthWest, egui::CursorIcon::ResizeNeSw))
    } else if corner_right && corner_bottom {
        Some((egui::ResizeDirection::SouthEast, egui::CursorIcon::ResizeNwSe))
    } else if near_left {
        Some((egui::ResizeDirection::West, egui::CursorIcon::ResizeHorizontal))
    } else if near_right {
        Some((egui::ResizeDirection::East, egui::CursorIcon::ResizeHorizontal))
    } else if near_top {
        Some((egui::ResizeDirection::North, egui::CursorIcon::ResizeVertical))
    } else if near_bottom {
        Some((egui::ResizeDirection::South, egui::CursorIcon::ResizeVertical))
    } else {
        None
    };

    if let Some((dir, cursor)) = resize {
        ctx.set_cursor_icon(cursor);
        if ctx.input(|i| i.pointer.primary_pressed()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::BeginResize(dir));
        }
    }
}

fn get_selection_range(ctx: &egui::Context, editor_id: egui::Id) -> Option<(usize, usize)> {
    let state = TextEdit::load_state(ctx, editor_id)?;
    let range = state.cursor.char_range()?;
    let a = range.primary.index;
    let b = range.secondary.index;
    Some((a.min(b), a.max(b)))
}
