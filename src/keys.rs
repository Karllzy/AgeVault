//! Key pairs made in AgeVault, saved so they outlive the window.
//!
//! People encrypt to a new key and close the app without exporting the private key; if
//! the key went with the window, so would every file encrypted to it. So each private key
//! is kept in the system's credential store (Windows Credential Manager, the macOS
//! Keychain, the Secret Service on Linux), and only its public half and a few flags go to
//! `settings.json`. A key stays marked "not backed up" until its private key is exported
//! or copied, and the app reminds people to back it up.

use age::secrecy::{ExposeSecret, SecretString};
use agevault_core::crypto::KeyPair;
use serde::{Deserialize, Serialize};

/// The credential store's service name for AgeVault's keys.
const SERVICE: &str = "AgeVault";

/// What `settings.json` keeps about a saved key: everything but the private key.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct KeyInfo {
    pub public: String,
    /// When it was made, as `2026-12-11T09:41:00Z`.
    pub created: String,
    /// The private key was exported or copied since it was made.
    #[serde(default)]
    pub backed_up: bool,
    /// The "back up first" warning was shown when the public key went out.
    #[serde(default)]
    pub share_warned: bool,
}

impl KeyInfo {
    pub fn post_quantum(&self) -> bool {
        self.public.starts_with("age1pq1")
    }

    /// The end of the public key: tells keys apart in file names.
    pub fn tail(&self) -> &str {
        &self.public[self.public.len().saturating_sub(6)..]
    }

    /// The credential's user name. A post-quantum public key is too long for one, so
    /// it is the key's last 32 characters, which are random enough to be unique.
    fn account(&self) -> String {
        format!(
            "key-{}",
            &self.public[self.public.len().saturating_sub(32)..]
        )
    }
}

pub struct SavedKey {
    pub info: KeyInfo,
    pub secret: SecretString,
    /// In the credential store. False when saving it failed: it then lasts only while
    /// the app runs, and the user was told to export it.
    pub stored: bool,
}

impl SavedKey {
    /// The identity file, as `age-keygen` writes it.
    pub fn identity_file(&self) -> String {
        KeyPair {
            public: self.info.public.clone(),
            secret: self.secret.clone(),
        }
        .identity_file_contents(&self.info.created)
    }
}

/// The saved keys, newest or last used first: the first one is the current key.
#[derive(Default)]
pub struct Keys {
    pub list: Vec<SavedKey>,
    /// Keys listed in the settings whose private key could not be read, for example
    /// while the keychain is locked. They are kept in the settings, not dropped.
    pub unreadable: Vec<KeyInfo>,
}

impl Keys {
    pub fn load(infos: &[KeyInfo]) -> Keys {
        let mut keys = Keys::default();
        for info in infos {
            match read_secret(info) {
                Ok(secret) => keys.list.push(SavedKey {
                    info: info.clone(),
                    secret,
                    stored: true,
                }),
                Err(_) => keys.unreadable.push(info.clone()),
            }
        }
        keys
    }

    /// What goes back into the settings.
    pub fn infos(&self) -> Vec<KeyInfo> {
        self.list
            .iter()
            .filter(|k| k.stored)
            .map(|k| k.info.clone())
            .chain(self.unreadable.iter().cloned())
            .collect()
    }

    pub fn current(&self) -> Option<&SavedKey> {
        self.list.first()
    }

    pub fn get(&self, public: &str) -> Option<&SavedKey> {
        self.list.iter().find(|k| k.info.public == public)
    }

    pub fn get_mut(&mut self, public: &str) -> Option<&mut SavedKey> {
        self.list.iter_mut().find(|k| k.info.public == public)
    }

    /// Makes a key pair and saves it as the current key. On error the key is still
    /// there for this run, and the message says why it could not be saved.
    pub fn generate(&mut self, post_quantum: bool, created: String) -> Result<(), String> {
        let pair = KeyPair::generate(post_quantum);
        let info = KeyInfo {
            public: pair.public,
            created,
            backed_up: false,
            share_warned: false,
        };
        let result = write_secret(&info, &pair.secret);
        self.list.insert(
            0,
            SavedKey {
                info,
                secret: pair.secret,
                stored: result.is_ok(),
            },
        );
        result
    }

    /// Makes the key with this public key the current one.
    pub fn make_current(&mut self, public: &str) {
        if let Some(i) = self.list.iter().position(|k| k.info.public == public) {
            let k = self.list.remove(i);
            self.list.insert(0, k);
        }
    }

    pub fn delete(&mut self, public: &str) -> Result<(), String> {
        let Some(i) = self.list.iter().position(|k| k.info.public == public) else {
            return Ok(());
        };
        if self.list[i].stored {
            delete_secret(&self.list[i].info)?;
        }
        self.list.remove(i);
        Ok(())
    }

    /// The saved keys among these public keys whose private key has no backup yet.
    pub fn not_backed_up<'a>(
        &'a self,
        publics: &'a [String],
    ) -> impl Iterator<Item = &'a SavedKey> {
        publics
            .iter()
            .filter_map(|p| self.get(p))
            .filter(|k| !k.info.backed_up)
    }
}

fn entry(info: &KeyInfo) -> Result<keyring::Entry, String> {
    keyring::Entry::new(SERVICE, &info.account()).map_err(|e| e.to_string())
}

fn read_secret(info: &KeyInfo) -> Result<SecretString, String> {
    let secret = entry(info)?.get_password().map_err(|e| e.to_string())?;
    Ok(SecretString::from(secret))
}

fn write_secret(info: &KeyInfo, secret: &SecretString) -> Result<(), String> {
    entry(info)?
        .set_password(secret.expose_secret())
        .map_err(|e| e.to_string())
}

fn delete_secret(info: &KeyInfo) -> Result<(), String> {
    match entry(info)?.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(e) => Err(e.to_string()),
    }
}
