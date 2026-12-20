use std::fs;
use std::path::{Path, PathBuf};

use uuid::Uuid;

use crate::constants::IMAGES_FOLDER_NAME;

/// Manages imported images on disk under:
/// `<app_data>/images/<note_id>/<uuid>.<ext>`
///
/// Only relative paths (e.g. `images/<note_id>/<uuid>.png`) are stored
/// inside a note's Delta JSON so the database stays small and portable.
#[derive(Clone)]
pub struct MediaService {
    data_dir: PathBuf,
}

impl MediaService {
    pub fn new(data_dir: PathBuf) -> Self {
        Self { data_dir }
    }

    /// Copies `source_path` into the note's managed media folder and returns
    /// its POSIX-style relative path.
    pub fn import_image(&self, note_id: &str, source_path: &Path) -> std::io::Result<String> {
        let note_images_dir = self.data_dir.join(IMAGES_FOLDER_NAME).join(note_id);
        fs::create_dir_all(&note_images_dir)?;

        let ext = source_path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| format!(".{}", e.to_ascii_lowercase()))
            .filter(|e| e.len() > 1)
            .unwrap_or_else(|| ".png".to_string());

        let file_name = format!("{}{}", Uuid::new_v4(), ext);
        let dest_path = note_images_dir.join(&file_name);
        fs::copy(source_path, dest_path)?;

        Ok(format!("{}/{}/{}", IMAGES_FOLDER_NAME, note_id, file_name))
    }

    /// Resolves a stored relative path into an absolute `PathBuf` on disk.
    pub fn resolve_image_path(&self, relative_path: &str) -> PathBuf {
        let mut path = self.data_dir.clone();
        for segment in relative_path.split('/') {
            if !segment.is_empty() {
                path.push(segment);
            }
        }
        path
    }

    /// Deletes all images belonging to `note_id`. Safe to call even if none exist.
    pub fn delete_images_for_note(&self, note_id: &str) {
        let note_images_dir = self.data_dir.join(IMAGES_FOLDER_NAME).join(note_id);
        if note_images_dir.exists() {
            let _ = fs::remove_dir_all(note_images_dir);
        }
    }
}
