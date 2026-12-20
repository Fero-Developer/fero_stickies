/// Represents a single sticky note stored in SQLite (exact mirror of Flutter NoteModel).
#[derive(Debug, Clone)]
pub struct NoteModel {
    pub id: String,
    /// Quill Delta JSON representing rich text, lists, and relative image paths.
    pub content_json: String,
    /// Plain-text mirror of `content_json` for fast search and list card previews.
    pub plain_text: String,
    /// `#RRGGBB` hex color string.
    pub color_hex: String,
    /// Whether this note's floating window stays above other windows.
    pub is_always_on_top: bool,
    /// Whether this note is currently open in a floating desktop window.
    pub is_open: bool,
    /// Last saved window geometry (nullable until moved/resized).
    pub pos_x: Option<f64>,
    pub pos_y: Option<f64>,
    pub width: f64,
    pub height: f64,
    /// Unix timestamps in milliseconds.
    pub created_at: i64,
    pub updated_at: i64,
}
