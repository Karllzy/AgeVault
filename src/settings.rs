//! User preferences, stored as JSON in the platform config folder
//! (e.g. `%APPDATA%\AgeVault\settings.json` on Windows).

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::archive::ArchiveFormat;
use crate::i18n::Lang;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub lang: Option<Lang>,
    /// `None` follows the system appearance.
    pub dark: Option<bool>,
    pub format: ArchiveFormat,
    pub armor: bool,
    pub auto_extract: bool,
    pub post_quantum: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            lang: None,
            dark: None,
            format: ArchiveFormat::Zip,
            armor: false,
            auto_extract: true,
            post_quantum: true,
        }
    }
}

fn path() -> Option<PathBuf> {
    dirs::config_dir().map(|d| d.join("AgeVault").join("settings.json"))
}

impl Settings {
    pub fn load() -> Self {
        path()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        let Some(p) = path() else { return };
        if let Some(dir) = p.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(p, json);
        }
    }
}
