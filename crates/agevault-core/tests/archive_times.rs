//! Run each TZ in a fresh process: changing TZ in a multithreaded test is unsafe
//! and would also mask time-zone discovery/cache problems.
use agevault_core::{
    archive::{ArchiveFormat::Zip, pack_folder, unpack},
    crypto::{DecryptKey, EncryptKey, KeyPair, load_identities_from_text, parse_recipients},
    jobs::{DecryptOptions, EncryptOptions, Progress, decrypt_path, encrypt_path},
};
use anyhow::Result;
use std::{
    env,
    fs::{self, File},
    path::Path,
    process::Command,
    time::{Duration, UNIX_EPOCH},
};

fn mtime(path: &Path) -> Duration {
    path.metadata()
        .unwrap()
        .modified()
        .unwrap()
        .duration_since(UNIX_EPOCH)
        .unwrap()
}

const DATES: [u64; 6] = [
    1_798_015_358,
    1_798_732_861,
    1_782_880_259,
    1_772_341_199,
    1_793_511_000,
    1_793_514_600,
];

#[test]
fn zip_across_zones() -> Result<()> {
    if let Some(dir) = env::var_os("AGEVAULT_TEST_TIME_DIR") {
        let dir = Path::new(&dir);
        return match env::var("AGEVAULT_TEST_TIME_STEP")?.as_str() {
            "pack" => pack_folder(
                &dir.join("in"),
                File::create(dir.join("out.zip"))?,
                Zip,
                &Progress::default(),
            ),
            "unpack" => unpack(&dir.join("out.zip"), &dir.join("out"), Zip),
            "external" => third_party_age(dir),
            _ => unreachable!(),
        };
    }
    for (zone, index, expected) in [
        ("Asia/Shanghai", 0, "2026-12-23 16:42:38"),
        ("Asia/Shanghai", 1, "2027-01-01 00:01:00"),
        ("UTC", 0, "2026-12-23 08:42:38"),
        ("Asia/Kathmandu", 0, "2026-12-23 14:27:38"),
        ("America/New_York", 0, "2026-12-23 03:42:38"),
        ("America/New_York", 2, "2026-07-01 00:30:58"),
        ("America/New_York", 3, "2026-02-28 23:59:58"),
        ("America/New_York", 4, "2026-11-01 01:30:00"),
        ("America/New_York", 5, "2026-11-01 01:30:00"),
    ] {
        let tmp = tempfile::tempdir()?;
        let dir = tmp.path();
        let run = |step: &str, tz: &str| -> Result<()> {
            let status = Command::new(env::current_exe()?)
                .args(["--exact", "zip_across_zones", "--quiet"])
                .env("AGEVAULT_TEST_TIME_DIR", dir)
                .env("AGEVAULT_TEST_TIME_STEP", step)
                .env("TZ", tz)
                .status()?;
            assert!(status.success(), "{step} in {tz}");
            Ok(())
        };
        fs::create_dir(dir.join("in"))?;
        fs::create_dir(dir.join("out"))?;
        let original = Duration::new(DATES[index], 123_456_700);
        File::create(dir.join("in/file"))?.set_modified(UNIX_EPOCH + original)?;
        run("pack", zone)?;

        // Inspect the stored wall clock independently of our extractor.
        let mut archive = zip::ZipArchive::new(File::open(dir.join("out.zip"))?)?;
        let file = archive.by_index_raw(0)?;
        let wall = jiff::civil::DateTime::try_from(file.last_modified().unwrap())?;
        assert_eq!(wall, expected.parse::<jiff::civil::DateTime>()?, "{zone}");
        assert!(file.extra_data_fields().any(|field| matches!(field,
            zip::ExtraField::ExtendedTimestamp(t) if t.mod_time() == Some(DATES[index] as u32))));
        assert!(file.extra_data_fields().any(|field| matches!(field,
            zip::ExtraField::Ntfs(t) if t.mtime() == 116_444_736_000_000_000 + original.as_nanos() as u64 / 100)));
        run(
            "unpack",
            if zone == "Asia/Shanghai" {
                "America/New_York"
            } else {
                "Asia/Shanghai"
            },
        )?;
        assert_eq!(mtime(&dir.join("out/file")), original);
        if index == 0 {
            run("external", zone)?;
        }
    }
    Ok(())
}

// Encrypt a ZIP created outside AgeVault, then auto-extract via the real job path.
fn third_party_age(dir: &Path) -> Result<()> {
    let input = dir.join("external.zip");
    fs::write(&input, include_bytes!("fixtures/times.zip"))?;
    let pair = KeyPair::generate(false);
    let progress = Progress::default();
    let enc = encrypt_path(
        &input,
        &EncryptOptions {
            key: EncryptKey::Recipients(parse_recipients(&pair.public)?),
            armor: false,
            format: Zip,
            output_dir: None,
        },
        &progress,
    )?;
    let output = decrypt_path(
        &enc.output,
        &DecryptOptions {
            key: DecryptKey::Identities(load_identities_from_text(
                &pair.identity_file_contents("now"),
            )?),
            auto_extract: true,
            output_dir: None,
        },
        &progress,
    )?
    .output;
    let local = match env::var("TZ")?.as_str() {
        "Asia/Shanghai" => 1_798_015_358,
        "UTC" => 1_798_044_158,
        "America/New_York" => 1_798_062_158,
        "Asia/Kathmandu" => 1_798_023_458,
        _ => unreachable!(),
    };
    for (name, seconds) in [
        ("dir", 1_700_000_001),
        ("dir/空.txt", 1_700_000_003),
        ("dos", local),
        ("fallback", 1_700_000_007),
        ("overflow", 1_700_000_009),
        ("local", 1_700_000_011),
    ] {
        assert_eq!(
            mtime(&output.join(name)),
            Duration::from_secs(seconds),
            "{name}"
        );
    }
    assert_eq!(
        mtime(&output.join("ntfs")),
        Duration::new(1_700_000_005, 123_456_700)
    );
    assert_eq!(fs::read(output.join("invalid"))?, b"no date");
    assert_eq!(fs::read(output.join("dos"))?, b"local");
    Ok(())
}

#[test]
fn rejects_parent_path() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let path = tmp.path().join("test.zip");
    let dest = tmp.path().join("out");
    fs::create_dir(&dest)?;
    let mut zip = zip::ZipWriter::new(File::create(&path)?);
    zip.start_file("../outside", zip::write::SimpleFileOptions::default())?;
    zip.finish()?;
    assert!(unpack(&path, &dest, Zip).is_err());
    assert!(!tmp.path().join("outside").exists());
    Ok(())
}

#[test]
fn seven_z_without_mtime_uses_extraction_time() -> Result<()> {
    use agevault_core::archive::ArchiveFormat::SevenZ;
    use sevenz_rust2::{ArchiveEntry, ArchiveWriter};

    let tmp = tempfile::tempdir()?;
    let archive = tmp.path().join("no-mtime.7z");
    let mut writer = ArchiveWriter::new(File::create(&archive)?)?;
    let entry = ArchiveEntry::new_file("data");
    assert!(!entry.has_last_modified_date);
    writer.push_archive_entry(entry, Some(&b"contents"[..]))?;
    writer.finish()?;
    let dest = tmp.path().join("out");
    fs::create_dir(&dest)?;
    let before = std::time::SystemTime::now() - Duration::from_secs(2);
    unpack(&archive, &dest, SevenZ)?;
    assert_eq!(fs::read(dest.join("data"))?, b"contents");
    let result = dest.join("data").metadata()?.modified()?;
    assert!(result >= before && result <= std::time::SystemTime::now());
    Ok(())
}
