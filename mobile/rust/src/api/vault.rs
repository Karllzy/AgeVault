//! The API the Flutter app sees. A thin, UI-shaped layer over `agevault-core`.
//!
//! Plain functions are synchronous (`#[frb(sync)]`) when they are instant; `encrypt` and
//! `decrypt` run on flutter_rust_bridge's worker pool and are awaited from Dart, while the
//! UI polls [`Job::status`] for progress and may call [`Job::cancel`].

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::Ordering;

use agevault_core::archive::ArchiveFormat;
use agevault_core::crypto::{self, DecryptKey, EncryptKey, KeyPair};
use agevault_core::jobs::{self, DecryptHint, DecryptOptions, EncryptOptions, Progress, Stage};
use agevault_core::passphrase;
use age::secrecy::SecretString;
use flutter_rust_bridge::frb;

// ------------------------------------------------------------------ passphrases

/// A random passphrase such as `kq7mz-r4tpw-8hbnx-v2cfa` (about 99 bits).
#[frb(sync)]
pub fn suggest_passphrase() -> String {
    passphrase::suggest_passphrase()
}

/// 0 (weak) to 3 (strong), or `None` for an empty passphrase.
#[frb(sync)]
pub fn passphrase_strength(pass: String) -> Option<u8> {
    passphrase::strength(&pass).map(|s| s as u8)
}

// ------------------------------------------------------------------ keys

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyKind {
    PostQuantum,
    X25519,
    Ssh,
}

/// One recipient line, checked.
#[derive(Debug, Clone)]
pub struct RecipientInfo {
    pub key: String,
    pub kind: KeyKind,
}

/// Checks recipients, one per line (blank lines and `#` comments are skipped).
/// Fails with a message naming the first bad line.
#[frb(sync)]
pub fn check_recipients(text: String) -> anyhow::Result<Vec<RecipientInfo>> {
    crypto::parse_recipients(&text)?;
    Ok(text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| RecipientInfo {
            key: l.to_string(),
            kind: if l.starts_with("age1pq1") {
                KeyKind::PostQuantum
            } else if l.starts_with("ssh-") {
                KeyKind::Ssh
            } else {
                KeyKind::X25519
            },
        })
        .collect())
}

/// A new key pair. `identity_file` is what gets exported as the private key.
pub struct GeneratedKey {
    pub public_key: String,
    pub identity_file: String,
}

#[frb(sync)]
pub fn generate_key(post_quantum: bool, created: String) -> GeneratedKey {
    let pair = KeyPair::generate(post_quantum);
    GeneratedKey {
        identity_file: pair.identity_file_contents(&created),
        public_key: pair.public,
    }
}

/// Checks that `text` holds at least one age identity (`AGE-SECRET-KEY-…`).
#[frb(sync)]
pub fn check_identity(text: String) -> anyhow::Result<()> {
    crypto::load_identities_from_text(&text).map(|_| ())
}

// ------------------------------------------------------------------ jobs

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JobStage {
    Idle,
    Compressing,
    Encrypting,
    Decrypting,
    Extracting,
}

pub struct JobStatus {
    pub stage: JobStage,
    /// Index of the item being processed.
    pub item: u32,
    /// `0.0..=1.0` for the current item, or `None` when unknown.
    pub fraction: Option<f32>,
}

/// A running batch: progress to poll, and a way to cancel.
#[frb(opaque)]
pub struct Job {
    progress: Arc<Progress>,
    item: Arc<std::sync::atomic::AtomicU32>,
}

impl Job {
    #[frb(sync)]
    pub fn new() -> Job {
        Job {
            progress: Arc::default(),
            item: Arc::default(),
        }
    }

    #[frb(sync)]
    pub fn cancel(&self) {
        self.progress.cancelled.store(true, Ordering::Relaxed);
    }

    #[frb(sync)]
    pub fn status(&self) -> JobStatus {
        JobStatus {
            stage: match self.progress.stage() {
                Stage::Idle => JobStage::Idle,
                Stage::Compressing => JobStage::Compressing,
                Stage::Encrypting => JobStage::Encrypting,
                Stage::Decrypting => JobStage::Decrypting,
                Stage::Extracting => JobStage::Extracting,
            },
            item: self.item.load(Ordering::Relaxed),
            fraction: self.progress.fraction(),
        }
    }
}

pub enum EncryptWith {
    Passphrase(String),
    /// Recipients, one per line.
    Recipients(String),
}

pub enum DecryptWith {
    Passphrase(String),
    /// The text of an identity file.
    Identity(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FolderFormat {
    Zip,
    SevenZ,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemError {
    WrongKey,
    NeedsPassphrase,
    NeedsIdentity,
    Cancelled,
    Other,
}

/// The result for one input.
pub struct ItemResult {
    pub input: String,
    pub output: Option<String>,
    pub is_dir: bool,
    pub size: u64,
    pub error: Option<ItemError>,
    pub message: Option<String>,
}

/// Encrypts each input (file or folder) into `output_dir`.
pub fn encrypt(
    job: &Job,
    inputs: Vec<String>,
    with: EncryptWith,
    format: FolderFormat,
    output_dir: String,
) -> anyhow::Result<Vec<ItemResult>> {
    let key = match with {
        EncryptWith::Passphrase(p) => EncryptKey::Passphrase(SecretString::from(p)),
        EncryptWith::Recipients(text) => EncryptKey::Recipients(crypto::parse_recipients(&text)?),
    };
    let opts = EncryptOptions {
        key,
        armor: false,
        format: match format {
            FolderFormat::Zip => ArchiveFormat::Zip,
            FolderFormat::SevenZ => ArchiveFormat::SevenZ,
        },
        output_dir: Some(PathBuf::from(output_dir)),
    };
    Ok(run(job, inputs, |p, progress| jobs::encrypt_path(p, &opts, progress)))
}

/// Decrypts each `.age` input into `output_dir`, unpacking ZIP / 7z folders.
pub fn decrypt(
    job: &Job,
    inputs: Vec<String>,
    with: DecryptWith,
    output_dir: String,
) -> anyhow::Result<Vec<ItemResult>> {
    let key = match with {
        DecryptWith::Passphrase(p) => DecryptKey::Passphrase(SecretString::from(p)),
        DecryptWith::Identity(text) => {
            DecryptKey::Identities(crypto::load_identities_from_text(&text)?)
        }
    };
    let opts = DecryptOptions {
        key,
        auto_extract: true,
        output_dir: Some(PathBuf::from(output_dir)),
    };
    Ok(run(job, inputs, |p, progress| jobs::decrypt_path(p, &opts, progress)))
}

fn run(
    job: &Job,
    inputs: Vec<String>,
    work: impl Fn(&Path, &Progress) -> anyhow::Result<jobs::Outcome>,
) -> Vec<ItemResult> {
    let mut results = Vec::with_capacity(inputs.len());
    for (i, input) in inputs.into_iter().enumerate() {
        job.item.store(i as u32, Ordering::Relaxed);
        if job.progress.cancelled.load(Ordering::Relaxed) {
            results.push(failed(input, ItemError::Cancelled, None));
            continue;
        }
        match work(Path::new(&input), &job.progress) {
            Ok(out) => results.push(ItemResult {
                size: if out.is_dir { 0 } else { out.output.metadata().map(|m| m.len()).unwrap_or(0) },
                output: Some(out.output.to_string_lossy().into_owned()),
                is_dir: out.is_dir,
                input,
                error: None,
                message: None,
            }),
            Err(e) => {
                let kind = match e.downcast_ref::<DecryptHint>() {
                    Some(DecryptHint::WrongKey) => ItemError::WrongKey,
                    Some(DecryptHint::NeedsPassphrase) => ItemError::NeedsPassphrase,
                    Some(DecryptHint::NeedsIdentity) => ItemError::NeedsIdentity,
                    Some(DecryptHint::Cancelled) => ItemError::Cancelled,
                    None => ItemError::Other,
                };
                results.push(failed(input, kind, Some(format!("{e:#}"))));
            }
        }
    }
    results
}

fn failed(input: String, error: ItemError, message: Option<String>) -> ItemResult {
    ItemResult {
        input,
        output: None,
        is_dir: false,
        size: 0,
        error: Some(error),
        message,
    }
}

