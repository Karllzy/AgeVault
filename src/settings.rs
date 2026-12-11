//! User preferences, stored as JSON in the platform config folder
//! (e.g. `%APPDATA%\AgeVault\settings.json` on Windows).

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::i18n::Lang;
use crate::keys::KeyInfo;
use agevault_core::archive::ArchiveFormat;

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
    /// Show the full sidebar window instead of the compact drop window.
    pub advanced: bool,
    /// Last key method used to encrypt: 0 = passphrase, 1 = public keys.
    pub enc_mode: usize,
    /// Last key method used to decrypt: 0 = passphrase, 1 = private key.
    pub dec_mode: usize,
    /// Public keys of the last successful public-key encryption, filled in next time.
    /// Only public keys are kept here: never passphrases.
    pub recipients: String,
    /// Finished tasks, newest first.
    pub history: Vec<HistoryEntry>,
    /// Key pairs made in AgeVault, newest or last used first. Only their public half is
    /// here; the private keys are in the system credential store (see `keys.rs`).
    pub keys: Vec<KeyInfo>,
}

/// One processed item, listed under "Recent" in the sidebar.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HistoryEntry {
    /// Unix time, seconds.
    pub at: i64,
    pub encrypt: bool,
    pub ok: bool,
    pub name: String,
    pub output: Option<PathBuf>,
}

/// How many history entries are kept.
const HISTORY_LIMIT: usize = 50;

impl Default for Settings {
    fn default() -> Self {
        Settings {
            lang: None,
            dark: None,
            format: ArchiveFormat::Zip,
            armor: false,
            auto_extract: true,
            post_quantum: true,
            advanced: false,
            enc_mode: 0,
            dec_mode: 0,
            recipients: String::new(),
            history: Vec::new(),
            keys: Vec::new(),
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
            // Editors such as Notepad may add a byte-order mark, which serde_json rejects.
            .and_then(|s| serde_json::from_str(s.trim_start_matches('\u{feff}')).ok())
            .unwrap_or_default()
    }

    /// Puts finished tasks at the top of the history (given oldest first) and drops the
    /// oldest entries past the limit.
    pub fn record(&mut self, entries: impl IntoIterator<Item = HistoryEntry>) {
        for e in entries {
            self.history.insert(0, e);
        }
        self.history.truncate(HISTORY_LIMIT);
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
