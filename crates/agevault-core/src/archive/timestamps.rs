//! DOS stores a wall clock. NTFS and UT store instants, independent of the reader's zone.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use anyhow::{Context as _, Result};
use cap_primitives::fs;
use jiff::{
    Timestamp,
    civil::DateTime,
    tz::{AmbiguousOffset, TimeZone},
};
use sevenz_rust2::NtTime;
use zip::{ExtraField, ZipArchive, write::FullFileOptions};

pub(super) fn zip_options<'a>(
    mut options: FullFileOptions<'a, 'a>,
    modified: SystemTime,
    zone: &TimeZone,
) -> Result<FullFileOptions<'a, 'a>> {
    if let Ok(ts) = Timestamp::try_from(modified) {
        let local = zone.to_datetime(ts);
        // Clamp only the DOS representation (1980..=2107, even seconds).
        let dos = match local.year() {
            ..1980 => zip::DateTime::default(),
            2108.. => zip::DateTime::from_date_and_time(2107, 12, 31, 23, 59, 58)?,
            _ => zip::DateTime::try_from(local)?,
        };
        options = options.last_modified_time(dos);
        // Emit UT only where signed and unsigned readers agree.
        if (0..=i32::MAX as i64).contains(&ts.as_second()) {
            options = options.with_extended_timestamp(Some(ts.as_second() as u32), None, None)?;
        }
    }
    if let Ok(nt) = NtTime::try_from(modified) {
        // 100 ns ticks. Do not disclose source access/creation times.
        options = options.with_ntfs_times(nt.into(), 0, 0)?;
    }
    Ok(options)
}

// NtTime's infallible conversion can panic on out-of-range input on Windows.
pub(super) fn filetime(ticks: u64) -> Option<SystemTime> {
    if ticks == 0 {
        return None;
    }
    let epoch = u64::from(NtTime::UNIX_EPOCH);
    let nanos = (i128::from(ticks) - i128::from(epoch)) * 100;
    Timestamp::from_nanosecond(nanos).ok()?.try_into().ok()
}

fn dos_time(dos: zip::DateTime, zone: &TimeZone) -> Option<SystemTime> {
    // A legacy UTC-as-DOS entry has no reliable marker. Never guess its writer.
    let wall = DateTime::try_from(dos).ok()?;
    let mapping = zone.to_ambiguous_timestamp(wall);
    // Skip nonexistent local times. In a fall-back fold use the first occurrence.
    if matches!(mapping.offset(), AmbiguousOffset::Gap { .. }) {
        return None;
    }
    mapping.earlier().ok()?.try_into().ok()
}

#[derive(Default)]
struct ExtraTimes {
    ntfs: Option<SystemTime>,
    unix: Option<SystemTime>,
}

impl ExtraTimes {
    fn merge<'a>(&mut self, fields: impl Iterator<Item = &'a ExtraField>) {
        for field in fields {
            match field {
                ExtraField::Ntfs(nt) if self.ntfs.is_none() => self.ntfs = filetime(nt.mtime()),
                ExtraField::ExtendedTimestamp(ut) if self.unix.is_none() => {
                    // Info-ZIP UT is a signed 32-bit Unix time on disk.
                    self.unix = ut.mod_time().and_then(|s| {
                        Timestamp::from_second(i64::from(s as i32))
                            .ok()?
                            .try_into()
                            .ok()
                    });
                }
                _ => {}
            }
        }
    }
}

pub(super) fn restore_zip<R: Read + Seek>(archive: ZipArchive<R>, dest: &Path) -> Result<()> {
    let zone = TimeZone::system();
    let metadata = archive.metadata();
    let mut reader = archive.into_inner();
    let mut times = Pending::default();
    for i in 0..metadata.len() {
        let entry = metadata.entry(i)?;
        if entry.is_symlink() {
            continue;
        }
        let Some(path) = entry.enclosed_name() else {
            continue;
        };
        let mut extra = ExtraTimes::default();
        let start = entry.header_start();
        let dos = entry.last_modified();
        let file = entry.with_reader(&mut reader, Default::default())?;
        extra.merge(file.extra_data_fields());
        let data_start = file.data_start();
        drop(file);

        // Some writers put timestamps only in the local header. Reuse zip's
        // parser, bounded to the header so dropping the stream cannot drain
        // the payload. Prefer central data within each precision class.
        if extra.ntfs.is_none()
            && let Some(len) = data_start.and_then(|end| end.checked_sub(start))
        {
            reader.seek(SeekFrom::Start(start))?;
            let mut header = (&mut reader).take(len);
            if let Ok(Some(local)) =
                zip::read::read_zipfile_from_stream_with_compressed_size(&mut header, 0)
                && local.name_raw() == metadata.entry(i)?.name_raw()
            {
                extra.merge(local.extra_data_fields());
            }
        }
        if let Some(time) = extra
            .ntfs
            .or(extra.unix)
            .or_else(|| dos.and_then(|d| dos_time(d, &zone)))
        {
            times.push(path, time);
        }
    }
    times.restore(dest)
}

// Run only after extraction succeeds and all writers have closed. Directories
// are included, even when their entries preceded their children.
#[derive(Default)]
pub(super) struct Pending(Vec<(PathBuf, SystemTime)>);

impl Pending {
    pub(super) fn push(&mut self, path: PathBuf, time: SystemTime) {
        if !path.as_os_str().is_empty() {
            self.0.push((path, time));
        }
    }

    pub(super) fn restore(self, dest: &Path) -> Result<()> {
        let root = fs::open_ambient_dir(dest, cap_primitives::ambient_authority())?;
        for (path, time) in self.0 {
            // Keep metadata writes confined to the staging directory, including
            // when a later entry replaced an earlier path with a link.
            set_mtime(&root, &path, time)
                .with_context(|| format!("restoring modification time of {}", path.display()))?;
        }
        Ok(())
    }
}

#[cfg(not(windows))]
fn set_mtime(root: &File, path: &Path, time: SystemTime) -> Result<()> {
    use rustix::fs::{AtFlags, Timespec, Timestamps, UTIME_OMIT, utimensat};

    // cap-primitives 4.0.3's Unix set_times_nofollow assumes a nonnegative
    // Unix time. Resolve the parent with it, then set the signed time by fd.
    let parent = path.parent().context("missing parent")?;
    let name = path.file_name().context("missing file name")?;
    let dir = if parent.as_os_str().is_empty() {
        None
    } else {
        Some(fs::open_dir(root, parent)?)
    };
    let last_modification = match time.duration_since(SystemTime::UNIX_EPOCH) {
        Ok(d) => Timespec::try_from(d)?,
        Err(e) => -Timespec::try_from(e.duration())?,
    };
    let times = Timestamps {
        last_access: Timespec {
            tv_sec: 0,
            tv_nsec: UTIME_OMIT,
        },
        last_modification,
    };
    utimensat(
        dir.as_ref().unwrap_or(root),
        name,
        &times,
        AtFlags::SYMLINK_NOFOLLOW,
    )?;
    Ok(())
}

#[cfg(windows)]
fn set_mtime(root: &File, path: &Path, time: SystemTime) -> Result<()> {
    use fs::OpenOptionsExt;
    use windows_sys::Win32::Storage::FileSystem::{
        FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT, FILE_WRITE_ATTRIBUTES,
    };
    // Directories and read-only files only need attribute access.
    let mut options = fs::OpenOptions::new();
    options
        .access_mode(FILE_WRITE_ATTRIBUTES)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT);
    fs::open(root, path, &options)?.set_modified(time)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, UNIX_EPOCH};

    #[test]
    fn dos_gap_and_fold() -> Result<()> {
        let zone = TimeZone::get("America/New_York")?;
        let dos = |month, day, hour| {
            zip::DateTime::from_date_and_time(2026, month, day, hour, 30, 0).unwrap()
        };
        assert_eq!(dos_time(dos(3, 8, 2), &zone), None);
        assert_eq!(
            dos_time(dos(11, 1, 1), &zone),
            Some(UNIX_EPOCH + Duration::from_secs(1_793_511_000))
        );
        Ok(())
    }

    #[test]
    fn signed_timestamps_and_dos_limits() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        let before = UNIX_EPOCH - Duration::new(1, 123_456_700);
        let after = UNIX_EPOCH + Duration::from_secs(4_500_000_000);
        for (name, time) in [("before", before), ("after", after)] {
            zip.start_file(
                name,
                zip_options(FullFileOptions::default(), time, &TimeZone::UTC)?,
            )?;
        }
        let mut archive = ZipArchive::new(zip.finish()?)?;
        for (i, year) in [1980, 2107].into_iter().enumerate() {
            let file = archive.by_index_raw(i)?;
            assert_eq!(file.last_modified().unwrap().year(), year);
            assert!(
                !file
                    .extra_data_fields()
                    .any(|field| matches!(field, ExtraField::ExtendedTimestamp(_)))
            );
        }
        archive.extract(tmp.path())?;
        restore_zip(archive, tmp.path())?;
        for (name, time) in [("before", before), ("after", after)] {
            assert_eq!(tmp.path().join(name).metadata()?.modified()?, time);
        }
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn timestamp_pass_cannot_escape_via_link() -> Result<()> {
        use std::os::unix::fs::symlink;
        let tmp = tempfile::tempdir()?;
        let root = tmp.path().join("out");
        std::fs::create_dir(&root)?;
        let other = tmp.path().join("other");
        let file = File::create(&other)?;
        let old = file.metadata()?.modified()?;
        symlink(&other, root.join("leaf"))?;
        symlink(tmp.path(), root.join("parent"))?;
        let mut times = Pending::default();
        times.push("leaf".into(), UNIX_EPOCH);
        times.push("parent/other".into(), UNIX_EPOCH);
        assert!(times.restore(&root).is_err());
        assert_eq!(file.metadata()?.modified()?, old);
        Ok(())
    }
}
