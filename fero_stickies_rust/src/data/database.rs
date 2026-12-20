use std::fs;
use std::path::PathBuf;

use directories::ProjectDirs;
use rusqlite::{Connection, Result};

use crate::constants::{APP_NAME, DATABASE_FILE_NAME};

/// SQLite database manager configured with WAL mode for safe concurrent access
/// and 100% schema compatibility with the Flutter `fero_stickies` app.
pub struct AppDatabase {
    pub data_dir: PathBuf,
    pub conn: Connection,
}

impl AppDatabase {
    pub fn open() -> Result<Self> {
        let data_dir = resolve_app_data_dir();
        let _ = fs::create_dir_all(&data_dir);
        let db_path = data_dir.join(DATABASE_FILE_NAME);

        let conn = Connection::open(&db_path)?;
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA busy_timeout = 5000;
             PRAGMA foreign_keys = ON;

             CREATE TABLE IF NOT EXISTS notes (
               id TEXT PRIMARY KEY,
               content_json TEXT NOT NULL,
               plain_text TEXT NOT NULL,
               color_hex TEXT NOT NULL,
               is_always_on_top INTEGER NOT NULL DEFAULT 0,
               is_open INTEGER NOT NULL DEFAULT 1,
               pos_x REAL,
               pos_y REAL,
               width REAL NOT NULL,
               height REAL NOT NULL,
               created_at INTEGER NOT NULL,
               updated_at INTEGER NOT NULL
             );

             CREATE INDEX IF NOT EXISTS idx_notes_updated_at ON notes (updated_at DESC);",
        )?;

        Ok(Self { data_dir, conn })
    }
}

/// Resolves the OS application support directory matching Flutter's `path_provider`.
pub fn resolve_app_data_dir() -> PathBuf {
    if let Some(proj) = ProjectDirs::from("com", "fero", "fero_stickies") {
        proj.data_dir().to_path_buf()
    } else {
        PathBuf::from(APP_NAME)
    }
}
