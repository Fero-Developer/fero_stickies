use std::fs;

use egui::{Color32, FontData, FontDefinitions, FontFamily, Visuals};
use serde::{Deserialize, Serialize};

use crate::constants::color_from_hex;

/// Custom font family names registered from Windows system fonts for real bold/italic text.
pub const FONT_FAMILY_BOLD: &str = "fero_bold";
pub const FONT_FAMILY_ITALIC: &str = "fero_italic";
pub const FONT_FAMILY_BOLD_ITALIC: &str = "fero_bold_italic";

/// Registers native system Regular / Bold / Italic / Bold-Italic / Emoji fonts
/// across Windows, macOS, and Linux so rich-text styling renders crisply without
/// bundling extra TTF assets.
pub fn install_system_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    let load_first_existing =
        |fonts: &mut FontDefinitions, key: &str, paths: &[&str], family: FontFamily| {
            for path in paths {
                if let Ok(bytes) = fs::read(path) {
                    fonts
                        .font_data
                        .insert(key.to_string(), FontData::from_owned(bytes));
                    let entry = fonts.families.entry(family).or_default();
                    entry.insert(0, key.to_string());
                    return;
                }
            }
            // Fall back cleanly to default Proportional font if no system font matched.
            let default_prop = fonts
                .families
                .get(&FontFamily::Proportional)
                .cloned()
                .unwrap_or_default();
            fonts.families.entry(family).or_insert(default_prop);
        };

    #[cfg(target_os = "windows")]
    let (reg, bold, italic, bold_italic, emoji): (&[&str], &[&str], &[&str], &[&str], &[&str]) = (
        &[r"C:\Windows\Fonts\segoeui.ttf"],
        &[r"C:\Windows\Fonts\segoeuib.ttf"],
        &[r"C:\Windows\Fonts\segoeuii.ttf"],
        &[r"C:\Windows\Fonts\segoeuiz.ttf"],
        &[r"C:\Windows\Fonts\seguiemj.ttf"],
    );

    #[cfg(target_os = "macos")]
    let (reg, bold, italic, bold_italic, emoji): (&[&str], &[&str], &[&str], &[&str], &[&str]) = (
        &[
            "/System/Library/Fonts/Supplemental/Arial.ttf",
            "/System/Library/Fonts/Helvetica.ttc",
        ],
        &[
            "/System/Library/Fonts/Supplemental/Arial Bold.ttf",
            "/System/Library/Fonts/Supplemental/Helvetica Bold.ttf",
        ],
        &[
            "/System/Library/Fonts/Supplemental/Arial Italic.ttf",
            "/System/Library/Fonts/Supplemental/Helvetica Oblique.ttf",
        ],
        &["/System/Library/Fonts/Supplemental/Arial Bold Italic.ttf"],
        &["/System/Library/Fonts/Apple Color Emoji.ttc"],
    );

    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    let (reg, bold, italic, bold_italic, emoji): (&[&str], &[&str], &[&str], &[&str], &[&str]) = (
        &[
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
            "/usr/share/fonts/noto/NotoSans-Regular.ttf",
        ],
        &[
            "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
            "/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf",
            "/usr/share/fonts/noto/NotoSans-Bold.ttf",
        ],
        &[
            "/usr/share/fonts/truetype/dejavu/DejaVuSans-Oblique.ttf",
            "/usr/share/fonts/truetype/liberation/LiberationSans-Italic.ttf",
            "/usr/share/fonts/noto/NotoSans-Italic.ttf",
        ],
        &[
            "/usr/share/fonts/truetype/dejavu/DejaVuSans-BoldOblique.ttf",
            "/usr/share/fonts/truetype/liberation/LiberationSans-BoldItalic.ttf",
            "/usr/share/fonts/noto/NotoSans-BoldItalic.ttf",
        ],
        &[
            "/usr/share/fonts/truetype/noto/NotoColorEmoji.ttf",
            "/usr/share/fonts/noto/NotoColorEmoji.ttf",
        ],
    );

    load_first_existing(&mut fonts, "sys_regular", reg, FontFamily::Proportional);
    load_first_existing(
        &mut fonts,
        "sys_bold",
        bold,
        FontFamily::Name(FONT_FAMILY_BOLD.into()),
    );
    load_first_existing(
        &mut fonts,
        "sys_italic",
        italic,
        FontFamily::Name(FONT_FAMILY_ITALIC.into()),
    );
    load_first_existing(
        &mut fonts,
        "sys_bold_italic",
        bold_italic,
        FontFamily::Name(FONT_FAMILY_BOLD_ITALIC.into()),
    );

    // Append platform emoji font fallback so 📌 renders crisply.
    for path in emoji {
        if let Ok(emoji_bytes) = fs::read(path) {
            fonts
                .font_data
                .insert("sys_emoji".to_string(), FontData::from_owned(emoji_bytes));
            fonts
                .families
                .entry(FontFamily::Proportional)
                .or_default()
                .push("sys_emoji".to_string());
            break;
        }
    }

    ctx.set_fonts(fonts);
}

/// App-level Light / Dark / System theme mode (matching Flutter ThemeMode).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    Light,
    Dark,
    #[default]
    System,
}

impl ThemeMode {
    pub fn is_dark(self) -> bool {
        match self {
            ThemeMode::Light => false,
            ThemeMode::Dark => true,
            ThemeMode::System => matches!(dark_light::detect(), dark_light::Mode::Dark),
        }
    }
}

/// Resolved app-level UI colors matching AppTheme.light() / AppTheme.dark().
#[derive(Debug, Clone, Copy)]
pub struct AppColors {
    pub is_dark: bool,
    pub scaffold_bg: Color32,
    pub search_bg: Color32,
    pub text: Color32,
    pub icon: Color32,
    pub dialog_bg: Color32,
    pub danger: Color32,
    pub accent: Color32,
}

impl AppColors {
    pub fn from_mode(mode: ThemeMode) -> Self {
        if mode.is_dark() {
            Self {
                is_dark: true,
                scaffold_bg: Color32::from_rgb(0x1E, 0x1E, 0x1E),
                search_bg: Color32::from_rgb(0x2D, 0x2D, 0x2D),
                text: Color32::WHITE,
                icon: Color32::from_rgba_unmultiplied(255, 255, 255, 179), // white70
                dialog_bg: Color32::from_rgb(0x28, 0x28, 0x28),
                danger: Color32::from_rgb(0xD3, 0x2F, 0x2F),
                accent: Color32::from_rgb(0x81, 0x8C, 0xF8),
            }
        } else {
            Self {
                is_dark: false,
                scaffold_bg: Color32::WHITE,
                search_bg: Color32::from_rgb(0xF2, 0xF2, 0xF2),
                text: Color32::from_rgba_unmultiplied(0, 0, 0, 222), // black87
                icon: Color32::from_rgba_unmultiplied(0, 0, 0, 138), // black54
                dialog_bg: Color32::WHITE,
                danger: Color32::from_rgb(0xD3, 0x2F, 0x2F),
                accent: Color32::from_rgb(0x4F, 0x46, 0xE5),
            }
        }
    }

    pub fn apply_visuals(self, ctx: &egui::Context) {
        let mut visuals = if self.is_dark {
            Visuals::dark()
        } else {
            Visuals::light()
        };
        visuals.panel_fill = self.scaffold_bg;
        visuals.window_fill = self.dialog_bg;
        visuals.extreme_bg_color = self.search_bg;
        visuals.override_text_color = Some(self.text);
        visuals.window_rounding = egui::Rounding::same(6.0);
        visuals.menu_rounding = egui::Rounding::same(4.0);
        ctx.set_visuals(visuals);
    }
}

/// Derives harmonious header, body, border, and foreground colors
/// from any preset or custom note hex color (exact port of Flutter NotePalette).
#[derive(Debug, Clone, Copy)]
pub struct NotePalette {
    pub body: Color32,
    pub header: Color32,
    pub border: Color32,
    pub text: Color32,
    pub muted_text: Color32,
    pub is_dark: bool,
}

impl NotePalette {
    pub fn from_hex(hex: &str) -> Self {
        let base = color_from_hex(hex);
        let (h, s, l) = rgb_to_hsl(base);
        let is_dark = relative_luminance(base) < 0.4;

        let header = if hex.trim().eq_ignore_ascii_case("#FFF7D1")
            || hex.trim().eq_ignore_ascii_case("#FFF7B1")
        {
            Color32::from_rgb(0xFF, 0xF2, 0xAB)
        } else {
            let header_l = if is_dark {
                (l + 0.08).clamp(0.0, 1.0)
            } else {
                (l - 0.07).clamp(0.0, 1.0)
            };
            hsl_to_rgb(h, s, header_l)
        };

        let border_l = if is_dark {
            (l + 0.14).clamp(0.0, 1.0)
        } else {
            (l - 0.14).clamp(0.0, 1.0)
        };

        Self {
            body: base,
            header,
            border: hsl_to_rgb(h, s, border_l),
            text: if is_dark {
                Color32::from_rgb(0xF5, 0xF5, 0xF5)
            } else {
                Color32::from_rgb(0x1F, 0x1F, 0x1F)
            },
            muted_text: if is_dark {
                Color32::from_rgb(0xBD, 0xBD, 0xBD)
            } else {
                Color32::from_rgb(0x5F, 0x5F, 0x5F)
            },
            is_dark,
        }
    }
}

/// Computes relative sRGB luminance matching Flutter's `Color.computeLuminance()`.
pub fn relative_luminance(color: Color32) -> f32 {
    fn linearize(channel: u8) -> f32 {
        let c = channel as f32 / 255.0;
        if c <= 0.03928 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    }
    0.2126 * linearize(color.r()) + 0.7152 * linearize(color.g()) + 0.0722 * linearize(color.b())
}

fn rgb_to_hsl(color: Color32) -> (f32, f32, f32) {
    let r = color.r() as f32 / 255.0;
    let g = color.g() as f32 / 255.0;
    let b = color.b() as f32 / 255.0;

    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    let l = (max + min) * 0.5;

    if delta == 0.0 {
        return (0.0, 0.0, l);
    }

    let s = delta / (1.0 - (2.0 * l - 1.0).abs());
    let h = if max == r {
        60.0 * (((g - b) / delta).rem_euclid(6.0))
    } else if max == g {
        60.0 * (((b - r) / delta) + 2.0)
    } else {
        60.0 * (((r - g) / delta) + 4.0)
    };
    (h, s.clamp(0.0, 1.0), l.clamp(0.0, 1.0))
}

fn hsl_to_rgb(h: f32, s: f32, l: f32) -> Color32 {
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - (((h / 60.0).rem_euclid(2.0)) - 1.0).abs());
    let m = l - c * 0.5;

    let (r1, g1, b1) = match h {
        h if h < 60.0 => (c, x, 0.0),
        h if h < 120.0 => (x, c, 0.0),
        h if h < 180.0 => (0.0, c, x),
        h if h < 240.0 => (0.0, x, c),
        h if h < 300.0 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };

    Color32::from_rgb(
        ((r1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((g1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((b1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
    )
}
