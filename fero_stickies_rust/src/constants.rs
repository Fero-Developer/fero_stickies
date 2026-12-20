use egui::Color32;

/// App-wide constants and defaults for Fero Stickies (matching Flutter AppConstants).
pub const APP_NAME: &str = "Fero Stickies";
pub const DATABASE_FILE_NAME: &str = "fero_stickies.sqlite";
pub const SETTINGS_FILE_NAME: &str = "settings.json";
pub const IMAGES_FOLDER_NAME: &str = "images";

/// Auto-save debounce after the user stops typing (milliseconds).
pub const AUTO_SAVE_DEBOUNCE_MS: u64 = 400;

/// Default window dimensions (logical pixels).
pub const LIST_WINDOW_WIDTH: f32 = 340.0;
pub const LIST_WINDOW_HEIGHT: f32 = 620.0;
pub const LIST_WINDOW_MIN_WIDTH: f32 = 280.0;
pub const LIST_WINDOW_MIN_HEIGHT: f32 = 420.0;

pub const NOTE_DEFAULT_WIDTH: f32 = 320.0;
pub const NOTE_DEFAULT_HEIGHT: f32 = 320.0;
pub const NOTE_MIN_WIDTH: f32 = 220.0;
pub const NOTE_MIN_HEIGHT: f32 = 180.0;

/// Cascade offset when creating a new note from an existing note (+).
pub const NEW_NOTE_OFFSET: f32 = 28.0;

/// Empty Quill Delta JSON document.
pub const EMPTY_DELTA_JSON: &str = r#"[{"insert":"\n"}]"#;

/// 7 preset sticky note colors matching Microsoft Sticky Notes / Flutter app.
pub const PRESET_COLOR_HEXES: [&str; 7] = [
    "#FFF7D1", // Yellow (default)
    "#CFF5C7", // Green
    "#FFCFE3", // Pink
    "#E1CFFF", // Purple
    "#C4EAFF", // Blue
    "#E6E6E6", // Light Gray
    "#5C5C5C", // Charcoal / Dark Gray
];

pub const DEFAULT_NOTE_COLOR_HEX: &str = "#FFF7D1";

/// Parses a `#RRGGBB` or `#AARRGGBB` hex string into an `egui::Color32`.
/// Falls back to default yellow (`#FFF7D1`) on invalid input.
pub fn color_from_hex(hex: &str) -> Color32 {
    let cleaned = hex.trim().trim_start_matches('#');
    if cleaned.len() == 6 {
        if let (Ok(r), Ok(g), Ok(b)) = (
            u8::from_str_radix(&cleaned[0..2], 16),
            u8::from_str_radix(&cleaned[2..4], 16),
            u8::from_str_radix(&cleaned[4..6], 16),
        ) {
            return Color32::from_rgb(r, g, b);
        }
    } else if cleaned.len() == 8 {
        if let (Ok(a), Ok(r), Ok(g), Ok(b)) = (
            u8::from_str_radix(&cleaned[0..2], 16),
            u8::from_str_radix(&cleaned[2..4], 16),
            u8::from_str_radix(&cleaned[4..6], 16),
            u8::from_str_radix(&cleaned[6..8], 16),
        ) {
            return Color32::from_rgba_unmultiplied(r, g, b, a);
        }
    }
    Color32::from_rgb(0xFF, 0xF7, 0xD1)
}

/// Validates a 6-digit hex color string (with or without leading `#`).
pub fn normalize_hex_color(input: &str) -> Option<String> {
    let cleaned = input.trim().trim_start_matches('#');
    if cleaned.len() == 6 && cleaned.chars().all(|c| c.is_ascii_hexdigit()) {
        Some(format!("#{}", cleaned.to_ascii_uppercase()))
    } else {
        None
    }
}
