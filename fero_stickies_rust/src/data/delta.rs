use egui::text::{LayoutJob, TextFormat};
use egui::{Color32, FontFamily, FontId, Stroke};
use serde_json::{json, Value};

use crate::theme::{FONT_FAMILY_BOLD, FONT_FAMILY_BOLD_ITALIC, FONT_FAMILY_ITALIC};

/// Visible bullet prefix inserted on bulleted lines inside the editor buffer.
const BULLET_PREFIX: &str = "• ";
const BULLET_PREFIX_CHARS: usize = 2;

/// Inline text style attributes supported by Fero Stickies (matching Quill toolbar).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct InlineStyle {
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strike: bool,
}

impl InlineStyle {
    pub fn is_empty(self) -> bool {
        !self.bold && !self.italic && !self.underline && !self.strike
    }

    pub fn to_json_map(self) -> serde_json::Map<String, Value> {
        let mut map = serde_json::Map::new();
        if self.bold {
            map.insert("bold".to_string(), Value::Bool(true));
        }
        if self.italic {
            map.insert("italic".to_string(), Value::Bool(true));
        }
        if self.underline {
            map.insert("underline".to_string(), Value::Bool(true));
        }
        if self.strike {
            map.insert("strike".to_string(), Value::Bool(true));
        }
        map
    }

    pub fn from_json_value(attrs: Option<&Value>) -> Self {
        let Some(obj) = attrs.and_then(|v| v.as_object()) else {
            return Self::default();
        };
        Self {
            bold: obj.get("bold").and_then(|v| v.as_bool()).unwrap_or(false),
            italic: obj.get("italic").and_then(|v| v.as_bool()).unwrap_or(false),
            underline: obj
                .get("underline")
                .and_then(|v| v.as_bool())
                .unwrap_or(false),
            strike: obj.get("strike").and_then(|v| v.as_bool()).unwrap_or(false),
        }
    }
}

/// A rich-text document compatible with Quill Delta JSON.
/// Stores editable text (with visual `• ` prefixes on bullet lines so bullets
/// render natively and cursor positions stay 100% accurate), per-character
/// inline styles, per-line bullet flags, and embedded relative image paths.
#[derive(Debug, Clone)]
pub struct NoteDocument {
    pub text: String,
    pub char_styles: Vec<InlineStyle>,
    pub images: Vec<String>,
    pub bullet_lines: Vec<bool>,
    pub active_style: InlineStyle,
}

impl NoteDocument {
    pub fn empty() -> Self {
        Self {
            text: String::new(),
            char_styles: Vec::new(),
            images: Vec::new(),
            bullet_lines: vec![false],
            active_style: InlineStyle::default(),
        }
    }

    /// Parses a Quill Delta JSON array into a `NoteDocument` and injects visual `• `
    /// prefixes on any line tagged with `"list": "bullet"`.
    pub fn from_delta_json(delta_json: &str) -> Self {
        let Ok(Value::Array(ops)) = serde_json::from_str::<Value>(delta_json) else {
            return Self::empty();
        };

        let mut text = String::new();
        let mut char_styles = Vec::new();
        let mut images = Vec::new();
        let mut bullet_lines = Vec::new();

        for op in ops {
            let attrs = op.get("attributes");
            let style = InlineStyle::from_json_value(attrs);
            let is_bullet = attrs
                .and_then(|a| a.get("list"))
                .and_then(|v| v.as_str())
                == Some("bullet");

            match op.get("insert") {
                Some(Value::String(s)) => {
                    for ch in s.chars() {
                        if ch == '\n' {
                            bullet_lines.push(is_bullet);
                        }
                        text.push(ch);
                        char_styles.push(style);
                    }
                }
                Some(Value::Object(embed)) => {
                    if let Some(Value::String(img_path)) = embed.get("image") {
                        images.push(img_path.clone());
                    }
                }
                _ => {}
            }
        }

        // Remove the single trailing Quill sentinel newline so editing feels natural.
        if text.ends_with('\n') {
            text.pop();
            char_styles.pop();
        } else if bullet_lines.is_empty() {
            bullet_lines.push(false);
        }

        let line_count = text.split('\n').count().max(1);
        while bullet_lines.len() < line_count {
            bullet_lines.push(false);
        }
        bullet_lines.truncate(line_count);

        let mut doc = Self {
            text,
            char_styles,
            images,
            bullet_lines,
            active_style: InlineStyle::default(),
        };

        // Ensure every bulleted line visibly starts with "• ".
        for line_idx in (0..doc.bullet_lines.len()).rev() {
            if doc.bullet_lines[line_idx] {
                doc.ensure_line_bullet_prefix(line_idx);
            }
        }

        doc
    }

    /// Serializes back to Quill Delta JSON compatible with Flutter's `flutter_quill`.
    /// Strips the visual `"• "` prefix from bulleted lines while emitting `"list": "bullet"`.
    pub fn to_delta_json(&self) -> String {
        let mut ops: Vec<Value> = Vec::new();
        let chars: Vec<char> = self.text.chars().collect();
        let mut line_idx = 0usize;
        let mut at_line_start = true;
        let mut skip_chars = 0usize;

        let mut run_text = String::new();
        let mut run_style = InlineStyle::default();

        let flush_run = |ops: &mut Vec<Value>, buf: &mut String, style: InlineStyle| {
            if buf.is_empty() {
                return;
            }
            if style.is_empty() {
                ops.push(json!({ "insert": buf.clone() }));
            } else {
                ops.push(json!({
                    "insert": buf.clone(),
                    "attributes": Value::Object(style.to_json_map()),
                }));
            }
            buf.clear();
        };

        for (i, ch) in chars.iter().enumerate() {
            if at_line_start {
                at_line_start = false;
                let is_bullet = self.bullet_lines.get(line_idx).copied().unwrap_or(false);
                if is_bullet && i + 1 < chars.len() && chars[i] == '•' && chars[i + 1] == ' ' {
                    skip_chars = BULLET_PREFIX_CHARS;
                }
            }

            if skip_chars > 0 {
                skip_chars -= 1;
                if *ch == '\n' {
                    skip_chars = 0;
                } else {
                    continue;
                }
            }

            let style = self.char_styles.get(i).copied().unwrap_or_default();
            if *ch == '\n' {
                flush_run(&mut ops, &mut run_text, run_style);
                let is_bullet = self.bullet_lines.get(line_idx).copied().unwrap_or(false);
                if is_bullet {
                    ops.push(json!({
                        "insert": "\n",
                        "attributes": { "list": "bullet" }
                    }));
                } else {
                    ops.push(json!({ "insert": "\n" }));
                }
                line_idx += 1;
                at_line_start = true;
                run_style = InlineStyle::default();
            } else {
                if !run_text.is_empty() && style != run_style {
                    flush_run(&mut ops, &mut run_text, run_style);
                }
                if run_text.is_empty() {
                    run_style = style;
                }
                run_text.push(*ch);
            }
        }
        flush_run(&mut ops, &mut run_text, run_style);

        for img_path in &self.images {
            ops.push(json!({
                "insert": { "image": img_path }
            }));
        }

        let last_bullet = self.bullet_lines.get(line_idx).copied().unwrap_or(false);
        if last_bullet {
            ops.push(json!({
                "insert": "\n",
                "attributes": { "list": "bullet" }
            }));
        } else {
            ops.push(json!({ "insert": "\n" }));
        }

        serde_json::to_string(&ops)
            .unwrap_or_else(|_| crate::constants::EMPTY_DELTA_JSON.to_string())
    }

    /// Plain-text mirror used for search and NoteCard previews.
    pub fn plain_text(&self) -> String {
        self.text.trim_end().to_string()
    }

    /// True if there is no real text (ignoring bare bullet markers) and no embedded images.
    pub fn is_empty(&self) -> bool {
        if !self.images.is_empty() {
            return false;
        }
        self.text.lines().all(|line| {
            let trimmed = line.trim();
            trimmed.is_empty() || trimmed == "•"
        })
    }

    /// Reconciles `char_styles` and `bullet_lines` after `egui::TextEdit` mutates `self.text`.
    /// Also auto-inserts `"• "` on the new line when pressing Enter inside a bulleted line.
    pub fn sync_after_edit(&mut self, previous_text: &str) {
        if self.text == previous_text {
            return;
        }

        let old_chars: Vec<char> = previous_text.chars().collect();
        let new_chars: Vec<char> = self.text.chars().collect();

        let mut prefix = 0usize;
        while prefix < old_chars.len()
            && prefix < new_chars.len()
            && old_chars[prefix] == new_chars[prefix]
        {
            prefix += 1;
        }

        let mut old_end = old_chars.len();
        let mut new_end = new_chars.len();
        while old_end > prefix
            && new_end > prefix
            && old_chars[old_end - 1] == new_chars[new_end - 1]
        {
            old_end -= 1;
            new_end -= 1;
        }

        let inserted_len = new_end - prefix;
        // Single-character typing uses active_style; multi-character paste strips
        // bold/italic/underline/strike so pasted text is always plain.
        let insert_style = if inserted_len > 1 {
            InlineStyle::default()
        } else {
            self.active_style
        };
        let mut next_styles = Vec::with_capacity(new_chars.len());
        next_styles.extend_from_slice(&self.char_styles[..prefix.min(self.char_styles.len())]);
        next_styles.resize(prefix + inserted_len, insert_style);
        if old_end < self.char_styles.len() {
            next_styles.extend_from_slice(&self.char_styles[old_end..]);
        }
        next_styles.resize(new_chars.len(), InlineStyle::default());
        self.char_styles = next_styles;

        let old_line_count = old_chars.iter().filter(|c| **c == '\n').count() + 1;
        let new_line_count = new_chars.iter().filter(|c| **c == '\n').count() + 1;
        let mut new_bullet_line_to_prefix: Option<usize> = None;

        if new_line_count > old_line_count {
            let line_at_cursor = new_chars[..prefix].iter().filter(|c| **c == '\n').count();
            let inherit = self
                .bullet_lines
                .get(line_at_cursor)
                .copied()
                .unwrap_or(false);
            let added = new_line_count - old_line_count;
            let insert_pos = (line_at_cursor + 1).min(self.bullet_lines.len());
            for _ in 0..added {
                self.bullet_lines.insert(insert_pos, inherit);
            }
            if inherit && added == 1 {
                new_bullet_line_to_prefix = Some(insert_pos);
            }
        } else if new_line_count < old_line_count {
            let line_at_cursor = new_chars[..prefix].iter().filter(|c| **c == '\n').count();
            let removed = old_line_count - new_line_count;
            let start = (line_at_cursor + 1).min(self.bullet_lines.len());
            let end = (start + removed).min(self.bullet_lines.len());
            self.bullet_lines.drain(start..end);
        }

        if self.bullet_lines.is_empty() {
            self.bullet_lines.push(false);
        }
        self.bullet_lines.resize(new_line_count, false);

        if let Some(line_idx) = new_bullet_line_to_prefix {
            self.ensure_line_bullet_prefix(line_idx);
        }
    }

    /// Toggles an inline style flag over the given char range (or active typing style if collapsed).
    pub fn toggle_style(
        &mut self,
        sel_range: Option<(usize, usize)>,
        getter: fn(InlineStyle) -> bool,
        setter: fn(&mut InlineStyle, bool),
    ) {
        if let Some((start, end)) = sel_range {
            if start < end && end <= self.char_styles.len() {
                let all_active = self.char_styles[start..end].iter().all(|s| getter(*s));
                let target = !all_active;
                for s in &mut self.char_styles[start..end] {
                    setter(s, target);
                }
                setter(&mut self.active_style, target);
                return;
            }
        }
        let next = !getter(self.active_style);
        setter(&mut self.active_style, next);
    }

    /// Returns whether an inline style is currently active for a selection or typing cursor.
    pub fn is_style_active(
        &self,
        sel_range: Option<(usize, usize)>,
        getter: fn(InlineStyle) -> bool,
    ) -> bool {
        if let Some((start, end)) = sel_range {
            if start < end && end <= self.char_styles.len() {
                return self.char_styles[start..end].iter().all(|s| getter(*s));
            }
        }
        getter(self.active_style)
    }

    /// Toggles bullet list formatting on the line(s) intersecting `sel_range`,
    /// visibly inserting or removing `"• "` prefixes right away.
    pub fn toggle_bullet(&mut self, sel_range: Option<(usize, usize)>) {
        let chars: Vec<char> = self.text.chars().collect();
        let (start, end) = sel_range.unwrap_or((chars.len(), chars.len()));
        let start_line = chars[..start.min(chars.len())]
            .iter()
            .filter(|c| **c == '\n')
            .count();
        let end_line = chars[..end.min(chars.len())]
            .iter()
            .filter(|c| **c == '\n')
            .count();

        let last = end_line.min(self.bullet_lines.len().saturating_sub(1));
        let first = start_line.min(last);
        let all_on = self.bullet_lines[first..=last].iter().all(|b| *b);
        let target = !all_on;

        for line_idx in (first..=last).rev() {
            self.bullet_lines[line_idx] = target;
            if target {
                self.ensure_line_bullet_prefix(line_idx);
            } else {
                self.remove_line_bullet_prefix(line_idx);
            }
        }
    }

    /// Returns true if the cursor's current line is a bullet item.
    pub fn is_bullet_active(&self, sel_range: Option<(usize, usize)>) -> bool {
        let chars: Vec<char> = self.text.chars().collect();
        let pos = sel_range.map(|(s, _)| s).unwrap_or(chars.len());
        let line = chars[..pos.min(chars.len())]
            .iter()
            .filter(|c| **c == '\n')
            .count();
        self.bullet_lines.get(line).copied().unwrap_or(false)
    }

    fn line_start_char_index(&self, target_line: usize) -> Option<usize> {
        if target_line == 0 {
            return Some(0);
        }
        let mut line = 0usize;
        for (i, ch) in self.text.chars().enumerate() {
            if ch == '\n' {
                line += 1;
                if line == target_line {
                    return Some(i + 1);
                }
            }
        }
        None
    }

    fn ensure_line_bullet_prefix(&mut self, line_idx: usize) {
        let Some(char_pos) = self.line_start_char_index(line_idx) else {
            return;
        };
        let chars: Vec<char> = self.text.chars().collect();
        if char_pos + 1 < chars.len() && chars[char_pos] == '•' && chars[char_pos + 1] == ' ' {
            return;
        }
        let byte_pos = self
            .text
            .char_indices()
            .nth(char_pos)
            .map(|(b, _)| b)
            .unwrap_or(self.text.len());
        self.text.insert_str(byte_pos, BULLET_PREFIX);
        self.char_styles.insert(char_pos, InlineStyle::default());
        self.char_styles.insert(char_pos, InlineStyle::default());
    }

    fn remove_line_bullet_prefix(&mut self, line_idx: usize) {
        let Some(char_pos) = self.line_start_char_index(line_idx) else {
            return;
        };
        let chars: Vec<char> = self.text.chars().collect();
        if char_pos + 1 < chars.len() && chars[char_pos] == '•' && chars[char_pos + 1] == ' ' {
            let start_byte = self
                .text
                .char_indices()
                .nth(char_pos)
                .map(|(b, _)| b)
                .unwrap_or(self.text.len());
            let end_byte = self
                .text
                .char_indices()
                .nth(char_pos + BULLET_PREFIX_CHARS)
                .map(|(b, _)| b)
                .unwrap_or(self.text.len());
            self.text.replace_range(start_byte..end_byte, "");
            self.char_styles.drain(char_pos..char_pos + BULLET_PREFIX_CHARS);
        }
    }

    /// Builds a styled `LayoutJob` for `egui::TextEdit` rendering genuine Bold, Italic,
    /// Bold-Italic, Underline, and Strikethrough spans using native system fonts.
    pub fn build_layout_job(
        &self,
        wrap_width: f32,
        text_color: Color32,
        font_size: f32,
    ) -> LayoutJob {
        let mut job = LayoutJob::default();
        job.wrap.max_width = wrap_width;

        let chars: Vec<char> = self.text.chars().collect();
        if chars.is_empty() {
            return job;
        }

        let mut start = 0usize;
        while start < chars.len() {
            let style = self.char_styles.get(start).copied().unwrap_or_default();
            let mut end = start + 1;
            while end < chars.len()
                && self.char_styles.get(end).copied().unwrap_or_default() == style
            {
                end += 1;
            }
            let slice: String = chars[start..end].iter().collect();

            let family = match (style.bold, style.italic) {
                (true, true) => FontFamily::Name(FONT_FAMILY_BOLD_ITALIC.into()),
                (true, false) => FontFamily::Name(FONT_FAMILY_BOLD.into()),
                (false, true) => FontFamily::Name(FONT_FAMILY_ITALIC.into()),
                (false, false) => FontFamily::Proportional,
            };

            let fmt = TextFormat {
                font_id: FontId::new(font_size, family),
                color: text_color,
                italics: false,
                underline: if style.underline {
                    Stroke::new(1.1_f32, text_color)
                } else {
                    Stroke::NONE
                },
                strikethrough: if style.strike {
                    Stroke::new(1.1_f32, text_color)
                } else {
                    Stroke::NONE
                },
                ..Default::default()
            };
            job.append(&slice, 0.0, fmt);
            start = end;
        }

        job
    }
}
