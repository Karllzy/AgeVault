//! Packing a folder into a single archive (zip or 7z) and unpacking it again.

use std::fs::File;
use std::io::{self, BufReader, BufWriter, Read, Seek, Write};
use std::path::Path;
use std::sync::atomic::Ordering;

use anyhow::{Context as _, Result};
use serde::{Deserialize, Serialize};
use walkdir::WalkDir;
use zip::write::FullFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::jobs::Progress;

mod timestamps;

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
        ArchiveFormat::SevenZ => pack_7z(dir, out, progress, seven_z_options()),
    }
}

/// LZMA2 settings for 7z packing: preset 3 (7-Zip's "fast") spread over up to four
/// threads. Against preset 6 on one thread this packs about 10 times faster for about 12%
/// more output, and needs about 120 MB of memory instead of 400 MB, which matters on
/// phones.
///
/// Each thread compresses its own 4 MiB chunk, the smallest allowed (one dictionary). A
/// thread only stops between chunks, so the chunk size bounds how long Cancel takes:
/// about a second for data that does not compress.
fn seven_z_options() -> sevenz_rust2::encoder_options::Lzma2Options {
    let threads = std::thread::available_parallelism()
        .map(|n| n.get() as u32)
        .unwrap_or(1)
        .clamp(1, 4);
    sevenz_rust2::encoder_options::Lzma2Options::from_level_mt(3, threads, 4 << 20)
}

/// Packs a folder as 7z, one file at a time, so progress moves with every block read
/// and Cancel takes effect within one read instead of after the whole folder.
fn pack_7z(
    dir: &Path,
    out: File,
    progress: &Progress,
    options: sevenz_rust2::encoder_options::Lzma2Options,
) -> Result<()> {
    use sevenz_rust2::{ArchiveEntry, ArchiveWriter};

    // The multi-threaded encoder takes in input faster than it compresses it, so the reader
    // alone would only notice Cancel once the queued chunks are done. Failing the output
    // too stops it as soon as a worker hands back a chunk.
    let out = CancellableWriter {
        inner: BufWriter::new(out),
        progress,
    };
    let mut sz = ArchiveWriter::new(out).map_err(seven_z_error)?;
    sz.set_content_methods(vec![options.into()]);
    for entry in WalkDir::new(dir).min_depth(1).sort_by_file_name() {
        let entry = entry?;
        let name = entry
            .path()
            .strip_prefix(dir)?
            .to_string_lossy()
            .into_owned();
        if entry.file_type().is_dir() {
            sz.push_archive_entry::<&[u8]>(ArchiveEntry::from_path(entry.path(), name), None)
                .map_err(seven_z_error)?;
        } else if entry.file_type().is_file() {
            let file =
                File::open(entry.path()).with_context(|| entry.path().display().to_string())?;
            let reader = CountingReader {
                inner: BufReader::new(file),
                progress,
            };
            sz.push_archive_entry(ArchiveEntry::from_path(entry.path(), name), Some(reader))
                .map_err(seven_z_error)?;
        }
        // Symbolic links are skipped on purpose, as for zip.
        if progress.cancelled.load(Ordering::Relaxed) {
            anyhow::bail!(crate::jobs::DecryptHint::Cancelled);
        }
    }
    sz.finish()?.flush()?;
    Ok(())
}

fn seven_z_error(e: sevenz_rust2::Error) -> anyhow::Error {
    anyhow::anyhow!("7z: {e}")
}

/// A reader that advances `progress.done` and fails once the job is cancelled.
struct CountingReader<'a, R> {
    inner: R,
    progress: &'a Progress,
}

impl<R: Read> Read for CountingReader<'_, R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.progress.cancelled.load(Ordering::Relaxed) {
            return Err(io::Error::other("cancelled"));
        }
        let n = self.inner.read(buf)?;
        self.progress.done.fetch_add(n as u64, Ordering::Relaxed);
        Ok(n)
    }
}

fn pack_zip(dir: &Path, out: File, progress: &Progress) -> Result<()> {
    let mut zip = ZipWriter::new(BufWriter::new(out));
    let zone = jiff::tz::TimeZone::system();
    let base = FullFileOptions::default()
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

        let mut options = base.clone();
        if let Ok(meta) = entry.metadata()
            && let Ok(modified) = meta.modified()
        {
            options = timestamps::zip_options(options, modified, &zone)?;
        }

        if entry.file_type().is_dir() {
            zip.add_directory(format!("{name}/"), options)?;
        } else if entry.file_type().is_file() {
            zip.start_file(&name, options)?;
            let file =
                File::open(entry.path()).with_context(|| entry.path().display().to_string())?;
            let mut src = CountingReader {
                inner: BufReader::new(file),
                progress,
            };
            io::copy(&mut src, &mut zip)?;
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
            timestamps::restore_zip(zip, dest)?;
        }
        ArchiveFormat::SevenZ => {
            let mut times = timestamps::Pending::default();
            sevenz_rust2::decompress_file_with_extract_fn(archive, dest, |entry, reader, path| {
                // Keep the library's safe_join and file/permission handling.
                let keep_going = sevenz_rust2::default_entry_extract_fn(entry, reader, path)?;
                let modified = if entry.has_last_modified_date {
                    timestamps::filetime(entry.last_modified_date.into())
                } else {
                    None
                };
                // 0.27 also sets the FILETIME epoch on nonempty files with
                // no mtime. In that case leave them dated at extraction.
                let time = modified.or_else(|| {
                    (!entry.is_directory() && entry.size() > 0).then(std::time::SystemTime::now)
                });
                if let Some(time) = time {
                    let relative = path
                        .strip_prefix(dest)
                        .map_err(|_| io::Error::other("invalid extraction path"))?;
                    times.push(relative.to_owned(), time);
                }
                Ok(keep_going)
            })
            .map_err(seven_z_error)?;
            times.restore(dest)?;
        }
    }
    Ok(())
}

/// A writer that fails once the job is cancelled.
struct CancellableWriter<'a, W> {
    inner: W,
    progress: &'a Progress,
}

impl<W: Write> Write for CancellableWriter<'_, W> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if self.progress.cancelled.load(Ordering::Relaxed) {
            return Err(io::Error::other("cancelled"));
        }
        self.inner.write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}

impl<W: Seek> Seek for CancellableWriter<'_, W> {
    fn seek(&mut self, pos: io::SeekFrom) -> io::Result<u64> {
        self.inner.seek(pos)
    }
}
