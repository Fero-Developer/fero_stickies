use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::constants::SETTINGS_FILE_NAME;
use crate::theme::ThemeMode;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct SettingsFile {
    theme_mode: ThemeMode,
}

/// Persists app settings (Light / Dark / System theme mode).
pub struct SettingsService {
    path: PathBuf,
}

impl SettingsService {
    pub fn new(app_data_dir: PathBuf) -> Self {
        Self {
            path: app_data_dir.join(SETTINGS_FILE_NAME),
        }
    }

    pub fn load_theme_mode(&self) -> ThemeMode {
        fs::read_to_string(&self.path)
            .ok()
            .and_then(|raw| serde_json::from_str::<SettingsFile>(&raw).ok())
            .map(|s| s.theme_mode)
            .unwrap_or_default()
    }

    pub fn save_theme_mode(&self, mode: ThemeMode) {
        let data = SettingsFile { theme_mode: mode };
        if let Ok(json) = serde_json::to_string_pretty(&data) {
            let _ = fs::write(&self.path, json);
        }
    }
}
