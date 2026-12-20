use chrono::Utc;
use rusqlite::{params, Row};
use uuid::Uuid;

use crate::constants::{
    DEFAULT_NOTE_COLOR_HEX, EMPTY_DELTA_JSON, NOTE_DEFAULT_HEIGHT, NOTE_DEFAULT_WIDTH,
};
use crate::data::database::AppDatabase;
use crate::data::media_service::MediaService;
use crate::data::note_model::NoteModel;

/// Repository handling all CRUD, search, and window-state persistence for notes.
pub struct NoteRepository<'a> {
    db: &'a AppDatabase,
    media: &'a MediaService,
}

impl<'a> NoteRepository<'a> {
    pub fn new(db: &'a AppDatabase, media: &'a MediaService) -> Self {
        Self { db, media }
    }

    /// Creates a new note, optionally inheriting `color_hex` and offset bounds.
    pub fn create_note(
        &self,
        color_hex: Option<&str>,
        pos_x: Option<f64>,
        pos_y: Option<f64>,
        is_open: bool,
    ) -> rusqlite::Result<NoteModel> {
        let now = Utc::now().timestamp_millis();
        let note = NoteModel {
            id: Uuid::new_v4().to_string(),
            content_json: EMPTY_DELTA_JSON.to_string(),
            plain_text: String::new(),
            color_hex: color_hex.unwrap_or(DEFAULT_NOTE_COLOR_HEX).to_string(),
            is_always_on_top: false,
            is_open,
            pos_x,
            pos_y,
            width: NOTE_DEFAULT_WIDTH as f64,
            height: NOTE_DEFAULT_HEIGHT as f64,
            created_at: now,
            updated_at: now,
        };

        self.db.conn.execute(
            "INSERT INTO notes (
                id, content_json, plain_text, color_hex,
                is_always_on_top, is_open, pos_x, pos_y,
                width, height, created_at, updated_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
            params![
                note.id,
                note.content_json,
                note.plain_text,
                note.color_hex,
                if note.is_always_on_top { 1 } else { 0 },
                if note.is_open { 1 } else { 0 },
                note.pos_x,
                note.pos_y,
                note.width,
                note.height,
                note.created_at,
                note.updated_at,
            ],
        )?;

        Ok(note)
    }

    /// Returns all notes ordered by most recently updated first.
    pub fn get_all_notes(&self) -> rusqlite::Result<Vec<NoteModel>> {
        let mut stmt = self.db.conn.prepare(
            "SELECT id, content_json, plain_text, color_hex,
                    is_always_on_top, is_open, pos_x, pos_y,
                    width, height, created_at, updated_at
             FROM notes
             ORDER BY updated_at DESC",
        )?;
        let rows = stmt.query_map([], map_note_row)?;
        rows.collect()
    }

    /// Fetches a single note by `id`, or `None` if it does not exist.
    pub fn get_note_by_id(&self, id: &str) -> rusqlite::Result<Option<NoteModel>> {
        let mut stmt = self.db.conn.prepare(
            "SELECT id, content_json, plain_text, color_hex,
                    is_always_on_top, is_open, pos_x, pos_y,
                    width, height, created_at, updated_at
             FROM notes
             WHERE id = ?1
             LIMIT 1",
        )?;
        let mut rows = stmt.query_map(params![id], map_note_row)?;
        match rows.next() {
            Some(row) => Ok(Some(row?)),
            None => Ok(None),
        }
    }

    /// Case-insensitive substring search against `plain_text`.
    pub fn search_notes(&self, query: &str) -> rusqlite::Result<Vec<NoteModel>> {
        let trimmed = query.trim();
        if trimmed.is_empty() {
            return self.get_all_notes();
        }
        let pattern = format!("%{}%", trimmed);
        let mut stmt = self.db.conn.prepare(
            "SELECT id, content_json, plain_text, color_hex,
                    is_always_on_top, is_open, pos_x, pos_y,
                    width, height, created_at, updated_at
             FROM notes
             WHERE plain_text LIKE ?1 COLLATE NOCASE
             ORDER BY updated_at DESC",
        )?;
        let rows = stmt.query_map(params![pattern], map_note_row)?;
        rows.collect()
    }

    /// Saves updated rich text content and its plain-text mirror.
    pub fn update_content(
        &self,
        id: &str,
        content_json: &str,
        plain_text: &str,
    ) -> rusqlite::Result<i64> {
        let now = Utc::now().timestamp_millis();
        self.db.conn.execute(
            "UPDATE notes SET content_json = ?1, plain_text = ?2, updated_at = ?3 WHERE id = ?4",
            params![content_json, plain_text, now, id],
        )?;
        Ok(now)
    }

    /// Updates the note's background color hex.
    pub fn update_color(&self, id: &str, color_hex: &str) -> rusqlite::Result<i64> {
        let now = Utc::now().timestamp_millis();
        self.db.conn.execute(
            "UPDATE notes SET color_hex = ?1, updated_at = ?2 WHERE id = ?3",
            params![color_hex, now, id],
        )?;
        Ok(now)
    }

    /// Updates per-note always-on-top preference.
    pub fn update_always_on_top(&self, id: &str, is_always_on_top: bool) -> rusqlite::Result<()> {
        self.db.conn.execute(
            "UPDATE notes SET is_always_on_top = ?1 WHERE id = ?2",
            params![if is_always_on_top { 1 } else { 0 }, id],
        )?;
        Ok(())
    }

    /// Marks a note window as open or closed (without deleting the note).
    pub fn update_open_state(&self, id: &str, is_open: bool) -> rusqlite::Result<()> {
        self.db.conn.execute(
            "UPDATE notes SET is_open = ?1 WHERE id = ?2",
            params![if is_open { 1 } else { 0 }, id],
        )?;
        Ok(())
    }

    /// Permanently deletes a note and its managed images folder.
    pub fn delete_note(&self, id: &str) -> rusqlite::Result<()> {
        self.db
            .conn
            .execute("DELETE FROM notes WHERE id = ?1", params![id])?;
        self.media.delete_images_for_note(id);
        Ok(())
    }
}

fn map_note_row(row: &Row<'_>) -> rusqlite::Result<NoteModel> {
    Ok(NoteModel {
        id: row.get(0)?,
        content_json: row.get(1)?,
        plain_text: row.get(2)?,
        color_hex: row.get(3)?,
        is_always_on_top: row.get::<_, i64>(4)? == 1,
        is_open: row.get::<_, i64>(5)? == 1,
        pos_x: row.get(6)?,
        pos_y: row.get(7)?,
        width: row.get(8)?,
        height: row.get(9)?,
        created_at: row.get(10)?,
        updated_at: row.get(11)?,
    })
}
