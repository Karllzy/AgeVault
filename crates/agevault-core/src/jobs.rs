//! High-level encrypt / decrypt operations on files and folders.
//!
//! Everything here is blocking and runs on a background thread. Output is always
//! written to a temporary file next to the destination first and only renamed into
//! place once it is complete, so a failure (wrong key, tampered file, disk full …)
//! never leaves a half-written result behind.

use std::fs::File;
use std::io::{self, BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU64, Ordering};

use age::Decryptor;
use age::armor::{ArmoredReader, ArmoredWriter, Format};
use anyhow::{Context as _, Result, anyhow, bail};
use tempfile::NamedTempFile;

use crate::archive::{self, ArchiveFormat};
use crate::crypto::{DecryptKey, EncryptKey};

/// What a running job is currently doing; shown in the UI.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Stage {
    Idle = 0,
    Compressing = 1,
    Encrypting = 2,
    Decrypting = 3,
    Extracting = 4,
}

/// Progress shared between the worker thread and the UI.
#[derive(Default)]
pub struct Progress {
    pub done: AtomicU64,
    pub total: AtomicU64,
    stage: AtomicU8,
    pub cancelled: AtomicBool,
}

impl Progress {
    pub fn start(&self, stage: Stage, total: u64) {
        self.stage.store(stage as u8, Ordering::Relaxed);
        self.done.store(0, Ordering::Relaxed);
        self.total.store(total, Ordering::Relaxed);
    }

    pub fn stage(&self) -> Stage {
        match self.stage.load(Ordering::Relaxed) {
            1 => Stage::Compressing,
            2 => Stage::Encrypting,
            3 => Stage::Decrypting,
            4 => Stage::Extracting,
            _ => Stage::Idle,
        }
    }

    /// Fraction in `0.0..=1.0`, or `None` when the total is unknown.
    pub fn fraction(&self) -> Option<f32> {
        let total = self.total.load(Ordering::Relaxed);
        (total > 0).then(|| (self.done.load(Ordering::Relaxed) as f32 / total as f32).min(1.0))
    }
}

pub struct EncryptOptions {
    pub key: EncryptKey,
    pub armor: bool,
    pub format: ArchiveFormat,
    /// `None` means "next to the source".
    pub output_dir: Option<PathBuf>,
}

pub struct DecryptOptions {
    pub key: DecryptKey,
    /// Extract `.zip` / `.7z` payloads into a folder after decryption.
    pub auto_extract: bool,
    pub output_dir: Option<PathBuf>,
}

/// The result of one successful job.
#[derive(Debug)]
pub struct Outcome {
    pub output: PathBuf,
    pub is_dir: bool,
}

fn output_dir_for(input: &Path, chosen: &Option<PathBuf>) -> Result<PathBuf> {
    match chosen {
        Some(dir) => Ok(dir.clone()),
        None => input
            .parent()
            .map(Path::to_path_buf)
            .ok_or_else(|| anyhow!("{} has no parent folder", input.display())),
    }
}

fn file_name(path: &Path) -> Result<String> {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .ok_or_else(|| anyhow!("invalid path: {}", path.display()))
}

/// Returns `dir/name`, or `dir/stem (n).ext…` if that already exists.
/// The counter is inserted before the *first* extension so `photos.zip.age`
/// becomes `photos (1).zip.age`.
pub fn unique_path(dir: &Path, name: &str) -> PathBuf {
    let candidate = dir.join(name);
    if !candidate.exists() {
        return candidate;
    }
    // Ignore a leading dot so ".config" is treated as a stem, not an extension.
    let split = name
        .char_indices()
        .skip(1)
        .find(|&(_, c)| c == '.')
        .map(|(i, _)| i)
        .unwrap_or(name.len());
    let (stem, ext) = name.split_at(split);
    (1..)
        .map(|n| dir.join(format!("{stem} ({n}){ext}")))
        .find(|p| !p.exists())
        .expect("unbounded counter")
}

/// Encrypts a file or a folder. Folders are first packed into a single archive.
pub fn encrypt_path(input: &Path, opts: &EncryptOptions, progress: &Progress) -> Result<Outcome> {
    let out_dir = output_dir_for(input, &opts.output_dir)?;
    std::fs::create_dir_all(&out_dir)?;
    let name = file_name(input)?;

    if input.is_dir() {
        // 1. Pack the folder into a temporary archive in the output folder.
        progress.start(Stage::Compressing, archive::folder_size(input));
        let packed = NamedTempFile::new_in(&out_dir)?;
        let result = archive::pack_folder(input, packed.reopen()?, opts.format, progress);
        // A cancelled pack fails with whatever error the archive library wraps it in.
        check_cancel(progress)?;
        result.with_context(|| format!("packing {}", input.display()))?;

        // 2. Encrypt the archive.
        let target = unique_path(&out_dir, &format!("{name}.{}.age", opts.format.extension()));
        let len = packed.as_file().metadata()?.len();
        progress.start(Stage::Encrypting, len);
        encrypt_file(packed.path(), &target, opts, progress)?;
        // `packed` is deleted when it goes out of scope.
        Ok(Outcome {
            output: target,
            is_dir: false,
        })
    } else {
        let target = unique_path(&out_dir, &format!("{name}.age"));
        progress.start(Stage::Encrypting, input.metadata()?.len());
        encrypt_file(input, &target, opts, progress)?;
        Ok(Outcome {
            output: target,
            is_dir: false,
        })
    }
}

fn encrypt_file(
    input: &Path,
    target: &Path,
    opts: &EncryptOptions,
    progress: &Progress,
) -> Result<()> {
    let dir = target.parent().unwrap_or(Path::new("."));
    let tmp = NamedTempFile::new_in(dir)?;
    {
        let format = if opts.armor {
            Format::AsciiArmor
        } else {
            Format::Binary
        };
        let armored = ArmoredWriter::wrap_output(BufWriter::new(tmp.as_file()), format)?;
        let mut writer = opts.key.encryptor()?.wrap_output(armored)?;
        let mut reader = BufReader::new(File::open(input)?);
        copy_with_cancel(&mut reader, &mut writer, progress)?;
        writer.finish()?.finish()?.flush()?;
    }
    tmp.persist_noclobber(target).map_err(|e| e.error)?;
    Ok(())
}

/// Decrypts a file. If the payload is a `.zip` / `.7z` archive and auto-extract is on,
/// it is unpacked into a folder instead.
pub fn decrypt_path(input: &Path, opts: &DecryptOptions, progress: &Progress) -> Result<Outcome> {
    if input.is_dir() {
        bail!("{} is a folder; select an encrypted file", input.display());
    }
    let out_dir = output_dir_for(input, &opts.output_dir)?;
    std::fs::create_dir_all(&out_dir)?;
    let name = file_name(input)?;
    let plain_name = match name.strip_suffix(".age") {
        Some(stem) if !stem.is_empty() => stem.to_string(),
        _ => format!("{name}.decrypted"),
    };

    progress.start(Stage::Decrypting, input.metadata()?.len());
    let tmp = NamedTempFile::new_in(&out_dir)?;
    decrypt_file(input, tmp.as_file(), &opts.key, progress)?;
    check_cancel(progress)?;

    if opts.auto_extract
        && let Some(format) = ArchiveFormat::from_file_name(&plain_name)
    {
        let folder_name = &plain_name[..plain_name.len() - format.extension().len() - 1];
        progress.start(Stage::Extracting, 0);
        // Extract into a hidden temporary folder, then rename it into place.
        let staging = tempfile::Builder::new()
            .prefix(".agevault-")
            .tempdir_in(&out_dir)?;
        archive::unpack(tmp.path(), staging.path(), format)
            .with_context(|| format!("extracting {plain_name}"))?;
        let target = unique_path(&out_dir, folder_name);
        std::fs::rename(staging.keep(), &target)?;
        return Ok(Outcome {
            output: target,
            is_dir: true,
        });
    }

    let target = unique_path(&out_dir, &plain_name);
    tmp.persist_noclobber(&target).map_err(|e| e.error)?;
    Ok(Outcome {
        output: target,
        is_dir: false,
    })
}

fn decrypt_file(input: &Path, out: &File, key: &DecryptKey, progress: &Progress) -> Result<()> {
    // ArmoredReader transparently handles both binary and ASCII-armored files.
    let reader = ArmoredReader::new(BufReader::new(File::open(input)?));
    let decryptor = Decryptor::new(reader).map_err(|e| anyhow!("{e}"))?;

    let mut plain = match key {
        DecryptKey::Passphrase(p) => {
            if !decryptor.is_scrypt() {
                bail!(DecryptHint::NeedsIdentity);
            }
            let id = age::scrypt::Identity::new(p.clone());
            decryptor
                .decrypt(std::iter::once(&id as &dyn age::Identity))
                .map_err(map_decrypt_error)?
        }
        DecryptKey::Identities(ids) => {
            if decryptor.is_scrypt() {
                bail!(DecryptHint::NeedsPassphrase);
            }
            decryptor
                .decrypt(ids.iter().map(|i| i.as_ref() as &dyn age::Identity))
                .map_err(map_decrypt_error)?
        }
    };
    let mut writer = BufWriter::new(out);
    copy_with_cancel(&mut plain, &mut writer, progress)?;
    writer.flush()?;
    Ok(())
}

/// Errors the UI translates into a friendly, localized message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecryptHint {
    WrongKey,
    NeedsPassphrase,
    NeedsIdentity,
    Cancelled,
}

impl std::fmt::Display for DecryptHint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for DecryptHint {}

fn map_decrypt_error(e: age::DecryptError) -> anyhow::Error {
    match e {
        age::DecryptError::NoMatchingKeys | age::DecryptError::DecryptionFailed => {
            anyhow::Error::new(DecryptHint::WrongKey)
        }
        other => anyhow!("{other}"),
    }
}

fn check_cancel(progress: &Progress) -> Result<()> {
    if progress.cancelled.load(Ordering::Relaxed) {
        bail!(DecryptHint::Cancelled);
    }
    Ok(())
}

fn copy_with_cancel(
    src: &mut impl io::Read,
    dst: &mut impl Write,
    progress: &Progress,
) -> Result<()> {
    let mut buf = vec![0u8; 256 * 1024];
    loop {
        check_cancel(progress)?;
        let n = match src.read(&mut buf) {
            Ok(0) => return Ok(()),
            Ok(n) => n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e.into()),
        };
        dst.write_all(&buf[..n])?;
        progress.done.fetch_add(n as u64, Ordering::Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crypto::{KeyPair, load_identities_from_text, parse_recipients};
    use age::secrecy::SecretString;

    fn pass(s: &str) -> SecretString {
        SecretString::from(s.to_string())
    }

    fn make_tree(root: &Path) {
        std::fs::create_dir_all(root.join("sub/deeper")).unwrap();
        std::fs::create_dir_all(root.join("empty")).unwrap();
        std::fs::write(root.join("a.txt"), "hello").unwrap();
        std::fs::write(root.join("sub/b.bin"), vec![7u8; 300_000]).unwrap();
        std::fs::write(root.join("sub/deeper/中文.txt"), "你好").unwrap();
        File::create(root.join("empty.txt")).unwrap();
        for (i, f) in ["a.txt", "sub/b.bin", "sub/deeper/中文.txt", "empty.txt"]
            .iter()
            .enumerate()
        {
            let time = std::time::UNIX_EPOCH
                + std::time::Duration::new(1_700_000_001 + i as u64, 123_456_700);
            File::options()
                .write(true)
                .open(root.join(f))
                .unwrap()
                .set_modified(time)
                .unwrap();
        }
    }

    fn assert_same_tree(a: &Path, b: &Path) {
        for f in ["a.txt", "sub/b.bin", "sub/deeper/中文.txt", "empty.txt"] {
            assert_eq!(
                std::fs::read(a.join(f)).unwrap(),
                std::fs::read(b.join(f)).unwrap(),
                "{f}"
            );
        }
        assert!(b.join("empty").is_dir());
        // Both NTFS and 7z store ticks of 100 ns. Include parents and empty directories.
        for path in [
            "a.txt",
            "sub/b.bin",
            "sub/deeper/中文.txt",
            "empty.txt",
            "sub",
            "sub/deeper",
            "empty",
        ] {
            let ticks = |dir: &Path| {
                dir.join(path)
                    .metadata()
                    .unwrap()
                    .modified()
                    .unwrap()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()
                    / 100
            };
            assert_eq!(ticks(a), ticks(b), "mtime of {path}");
        }
    }

    #[test]
    fn file_round_trip_passphrase_and_armor() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("note.txt");
        std::fs::write(&src, "secret data").unwrap();
        for armor in [false, true] {
            let p = Progress::default();
            let enc = encrypt_path(
                &src,
                &EncryptOptions {
                    key: EncryptKey::Passphrase(pass("pw")),
                    armor,
                    format: ArchiveFormat::Zip,
                    output_dir: None,
                },
                &p,
            )
            .unwrap();
            let out = dir.path().join(format!("out-{armor}"));
            let dec = decrypt_path(
                &enc.output,
                &DecryptOptions {
                    key: DecryptKey::Passphrase(pass("pw")),
                    auto_extract: true,
                    output_dir: Some(out.clone()),
                },
                &p,
            )
            .unwrap();
            assert_eq!(dec.output, out.join("note.txt"));
            assert_eq!(std::fs::read_to_string(&dec.output).unwrap(), "secret data");
            std::fs::remove_file(&enc.output).unwrap();
        }
    }

    #[test]
    fn wrong_passphrase_leaves_nothing_behind() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("x.txt");
        std::fs::write(&src, "data").unwrap();
        let p = Progress::default();
        let enc = encrypt_path(
            &src,
            &EncryptOptions {
                key: EncryptKey::Passphrase(pass("right")),
                armor: false,
                format: ArchiveFormat::Zip,
                output_dir: None,
            },
            &p,
        )
        .unwrap();
        let out = dir.path().join("out");
        let err = decrypt_path(
            &enc.output,
            &DecryptOptions {
                key: DecryptKey::Passphrase(pass("wrong")),
                auto_extract: true,
                output_dir: Some(out.clone()),
            },
            &p,
        )
        .unwrap_err();
        assert_eq!(
            err.downcast_ref::<DecryptHint>(),
            Some(&DecryptHint::WrongKey)
        );
        assert_eq!(std::fs::read_dir(&out).unwrap().count(), 0);
    }

    #[test]
    fn folder_round_trip_zip_and_7z_with_keys() {
        for pq in [true, false] {
            for format in [ArchiveFormat::Zip, ArchiveFormat::SevenZ] {
                let dir = tempfile::tempdir().unwrap();
                let src = dir.path().join("photos");
                make_tree(&src);
                let kp = KeyPair::generate(pq);
                let p = Progress::default();
                let enc = encrypt_path(
                    &src,
                    &EncryptOptions {
                        key: EncryptKey::Recipients(parse_recipients(&kp.public).unwrap()),
                        armor: false,
                        format,
                        output_dir: None,
                    },
                    &p,
                )
                .unwrap();
                assert_eq!(
                    enc.output.file_name().unwrap().to_string_lossy(),
                    format!("photos.{}.age", format.extension())
                );
                // The source folder still exists, so the result must get a new name.
                let ids = load_identities_from_text(&kp.identity_file_contents("now")).unwrap();
                let dec = decrypt_path(
                    &enc.output,
                    &DecryptOptions {
                        key: DecryptKey::Identities(ids),
                        auto_extract: true,
                        output_dir: None,
                    },
                    &p,
                )
                .unwrap();
                assert!(dec.is_dir);
                assert_eq!(dec.output, dir.path().join("photos (1)"));
                assert_same_tree(&src, &dec.output);
                // Only the source, the .age file and the extracted folder remain.
                assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 3);
            }
        }
    }

    #[test]
    fn cancel_stops_packing_a_folder() {
        for format in [ArchiveFormat::Zip, ArchiveFormat::SevenZ] {
            let dir = tempfile::tempdir().unwrap();
            let src = dir.path().join("big");
            std::fs::create_dir(&src).unwrap();
            // Incompressible data, so packing takes a while even in a release build.
            let mut seed = 0x9E37_79B9_7F4A_7C15u64;
            for i in 0..3 {
                let data: Vec<u8> = (0..(20 << 20) / 8)
                    .flat_map(|_| {
                        seed ^= seed << 13;
                        seed ^= seed >> 7;
                        seed ^= seed << 17;
                        seed.to_le_bytes()
                    })
                    .collect();
                std::fs::write(src.join(format!("{i}.bin")), data).unwrap();
            }

            let p = Progress::default();
            let started = std::time::Instant::now();
            let result = std::thread::scope(|s| {
                let job = s.spawn(|| {
                    encrypt_path(
                        &src,
                        &EncryptOptions {
                            key: EncryptKey::Passphrase(pass("pw")),
                            armor: false,
                            format,
                            output_dir: None,
                        },
                        &p,
                    )
                });
                std::thread::sleep(std::time::Duration::from_millis(200));
                p.cancelled.store(true, Ordering::Relaxed);
                job.join().unwrap()
            });

            let err = result.expect_err("a cancelled job fails");
            assert_eq!(
                err.downcast_ref::<DecryptHint>(),
                Some(&DecryptHint::Cancelled)
            );
            assert!(
                started.elapsed() < std::time::Duration::from_secs(5),
                "{format:?}"
            );
            // Nothing is left next to the source: no archive, no temporary file.
            assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
        }
    }

    #[test]
    fn passphrase_file_needs_passphrase() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("x.txt");
        std::fs::write(&src, "data").unwrap();
        let p = Progress::default();
        let enc = encrypt_path(
            &src,
            &EncryptOptions {
                key: EncryptKey::Passphrase(pass("pw")),
                armor: false,
                format: ArchiveFormat::Zip,
                output_dir: None,
            },
            &p,
        )
        .unwrap();
        let kp = KeyPair::generate(true);
        let ids = load_identities_from_text(&kp.identity_file_contents("now")).unwrap();
        let err = decrypt_path(
            &enc.output,
            &DecryptOptions {
                key: DecryptKey::Identities(ids),
                auto_extract: true,
                output_dir: None,
            },
            &p,
        )
        .unwrap_err();
        assert_eq!(
            err.downcast_ref::<DecryptHint>(),
            Some(&DecryptHint::NeedsPassphrase)
        );
    }

    #[test]
    fn unique_names() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("a.zip.age"), "").unwrap();
        assert_eq!(
            unique_path(dir.path(), "a.zip.age"),
            dir.path().join("a (1).zip.age")
        );
        std::fs::write(dir.path().join(".env"), "").unwrap();
        assert_eq!(unique_path(dir.path(), ".env"), dir.path().join(".env (1)"));
    }
}
