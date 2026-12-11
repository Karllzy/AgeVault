//! Packing a folder into a single archive (zip or 7z) and unpacking it again.

use std::fs::File;
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::path::Path;
use std::sync::atomic::Ordering;

use anyhow::{Context as _, Result};
use serde::{Deserialize, Serialize};
use walkdir::WalkDir;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::jobs::Progress;

/// The archive format used to turn a folder into a single file before encryption.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ArchiveFormat {
    #[default]
    Zip,
    SevenZ,
}

impl ArchiveFormat {
    /// File extension without the leading dot.
    pub fn extension(self) -> &'static str {
        match self {
            ArchiveFormat::Zip => "zip",
            ArchiveFormat::SevenZ => "7z",
        }
    }

    /// Recognises an archive by the extension of a (decrypted) file name.
    pub fn from_file_name(name: &str) -> Option<Self> {
        let lower = name.to_ascii_lowercase();
        if lower.ends_with(".zip") {
            Some(ArchiveFormat::Zip)
        } else if lower.ends_with(".7z") {
            Some(ArchiveFormat::SevenZ)
        } else {
            None
        }
    }
}

/// Total size in bytes of all regular files below `dir` (used for progress).
pub fn folder_size(dir: &Path) -> u64 {
    WalkDir::new(dir)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file())
        .filter_map(|e| e.metadata().ok())
        .map(|m| m.len())
        .sum()
}

/// Packs the *contents* of `dir` into `out`. Entry names are relative to `dir`, so
/// extracting the archive into a new folder recreates the original folder.
pub fn pack_folder(
    dir: &Path,
    out: File,
    format: ArchiveFormat,
    progress: &Progress,
) -> Result<()> {
    match format {
        ArchiveFormat::Zip => pack_zip(dir, out, progress),
        ArchiveFormat::SevenZ => {
            // sevenz-rust2 walks the folder itself; progress is reported as indeterminate.
            sevenz_rust2::compress(dir, BufWriter::new(out))
                .map_err(|e| anyhow::anyhow!("7z: {e}"))?
                .flush()?;
            Ok(())
        }
    }
}

fn pack_zip(dir: &Path, out: File, progress: &Progress) -> Result<()> {
    let mut zip = ZipWriter::new(BufWriter::new(out));
    let base = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .large_file(true);

    for entry in WalkDir::new(dir).min_depth(1).sort_by_file_name() {
        let entry = entry?;
        let rel = entry.path().strip_prefix(dir)?;
        // Zip entry names always use forward slashes.
        let name = rel
            .components()
            .map(|c| c.as_os_str().to_string_lossy())
            .collect::<Vec<_>>()
            .join("/");

        let mut options = base;
        if let Ok(meta) = entry.metadata()
            && let Ok(modified) = meta.modified()
        {
            let t = time::OffsetDateTime::from(modified);
            if let Ok(dt) =
                zip::DateTime::try_from(time::PrimitiveDateTime::new(t.date(), t.time()))
            {
                options = options.last_modified_time(dt);
            }
        }

        if entry.file_type().is_dir() {
            zip.add_directory(format!("{name}/"), options)?;
        } else if entry.file_type().is_file() {
            zip.start_file(&name, options)?;
            let mut src = BufReader::new(
                File::open(entry.path()).with_context(|| entry.path().display().to_string())?,
            );
            copy_counting(&mut src, &mut zip, progress)?;
        }
        // Symbolic links are skipped on purpose.
    }
    zip.finish()?.flush()?;
    Ok(())
}

/// Extracts `archive` into `dest` (which must exist). Entry paths that would escape
/// `dest` are rejected by both libraries.
pub fn unpack(archive: &Path, dest: &Path, format: ArchiveFormat) -> Result<()> {
    match format {
        ArchiveFormat::Zip => {
            let mut zip = ZipArchive::new(BufReader::new(File::open(archive)?))?;
            zip.extract(dest)?;
        }
        ArchiveFormat::SevenZ => {
            sevenz_rust2::decompress_file(archive, dest).map_err(|e| anyhow::anyhow!("7z: {e}"))?;
        }
    }
    Ok(())
}

/// `io::copy` that also advances `progress.done`.
pub fn copy_counting(
    src: &mut impl Read,
    dst: &mut impl Write,
    progress: &Progress,
) -> io::Result<u64> {
    let mut buf = vec![0u8; 256 * 1024];
    let mut total = 0u64;
    loop {
        let n = match src.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        };
        dst.write_all(&buf[..n])?;
        total += n as u64;
        progress.done.fetch_add(n as u64, Ordering::Relaxed);
    }
    Ok(total)
}
