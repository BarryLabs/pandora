//! An export pack is one locked file, and an older plain zip pack still opens.
//!
//! The passwords come from the environment, and setting environment variables
//! is `unsafe` and races with other tests, so each case runs a small child
//! process with its own environment, like `password_env` does.

use pandora_core::backup::{export, import};
use pandora_core::config::{Config, EmulatorPaths};
use std::io::Write;
use std::path::Path;
use std::process::Command;
use tempfile::tempdir;

const CHILD: &str = "PANDORA_TEST_PACK_CHILD";
const DIR: &str = "PANDORA_TEST_PACK_DIR";

fn config_for(backup_dir: &Path) -> Config {
    Config {
        paths: EmulatorPaths {
            backup_dir: Some(backup_dir.to_path_buf()),
            ..Default::default()
        },
        ..Default::default()
    }
}

fn write_password(path: &Path, password: &str) {
    let mut file = std::fs::File::create(path).unwrap();
    file.write_all(password.as_bytes()).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600)).unwrap();
    }
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    haystack.windows(needle.len()).any(|w| w == needle)
}

/// A backup folder holding one game, whose names would be readable in a plain
/// zip.
fn make_backups(src: &Path) {
    let game = src.join("steam").join("Secret Game");
    std::fs::create_dir_all(&game).unwrap();
    std::fs::write(game.join("20260101_120000.zip"), b"SECRET-GAME-NAME").unwrap();
    std::fs::write(game.join("20260101_120000.zip.sha"), b"checksum").unwrap();
}

/// Only runs in the child process. Prints the outcome for the parent to read.
#[test]
fn pack_child() {
    let Some(case) = std::env::var_os(CHILD) else {
        return;
    };
    let dir = std::path::PathBuf::from(std::env::var(DIR).unwrap());

    let result = match case.to_str() {
        Some("round_trip") => round_trip(&dir),
        Some("wrong_password") => wrong_password(&dir),
        Some("auto_prefix_and_existing_dest") => auto_prefix_and_existing_dest(&dir),
        other => Err(anyhow::anyhow!("unknown case {other:?}")),
    };

    match result {
        Ok(message) => println!("OK:{message}"),
        Err(error) => println!("ERR:{error}"),
    }
}

fn round_trip(dir: &Path) -> anyhow::Result<String> {
    let src = dir.join("src");
    make_backups(&src);
    let pack = dir.join("pack.pndr");

    export(&config_for(&src), &pack)?;

    let bytes = std::fs::read(&pack)?;
    if &bytes[..4] != b"PNDR" {
        anyhow::bail!("the pack is not a locked file");
    }
    for name in [b"Secret Game".as_slice(), b"steam".as_slice()] {
        if contains(&bytes, name) {
            anyhow::bail!("the pack shows the name {}", String::from_utf8_lossy(name));
        }
    }

    let dst = dir.join("dst");
    let count = import(&config_for(&dst), &pack)?;

    let copied = std::fs::read(dst.join("steam/Secret Game/20260101_120000.zip"))?;
    if copied != b"SECRET-GAME-NAME" {
        anyhow::bail!("the imported backup differs from the one exported");
    }

    Ok(format!("{count} files"))
}

fn wrong_password(dir: &Path) -> anyhow::Result<String> {
    let src = dir.join("src");
    make_backups(&src);
    let pack = dir.join("pack.pndr");
    export(&config_for(&src), &pack)?;

    let file = dir.join("password");
    write_password(&file, "a different password");

    let dst = dir.join("dst");
    let refused = import(&config_for(&dst), &pack).is_err();
    if !refused {
        anyhow::bail!("a pack was opened with the wrong password");
    }

    Ok("refused".to_string())
}

fn run_child(case: &str, password: &Path) -> String {
    let out = Command::new(std::env::current_exe().unwrap())
        .args(["pack::pack_child", "--exact", "--nocapture"])
        .env(CHILD, case)
        .env(DIR, password.parent().unwrap())
        .env("PANDORA_PASSWORD_FILE", password)
        .output()
        .unwrap();
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn auto_prefix_and_existing_dest(dir: &Path) -> anyhow::Result<String> {
    let src = dir.join("src");
    make_backups(&src);
    std::fs::write(
        src.join("steam/Secret Game/auto_pre_restore_20260101_120000.zip"),
        b"SAFETY-COPY",
    )?;
    let other = src.join("steam/My auto_ game");
    std::fs::create_dir_all(&other)?;
    std::fs::write(other.join("20260101_120001.zip"), b"OTHER-GAME")?;

    let pack = dir.join("pack.pndr");
    export(&config_for(&src), &pack)?;
    let before = std::fs::read(&pack)?;
    let dst = dir.join("dst");
    let count = import(&config_for(&dst), &pack)?;
    if count != 3 {
        anyhow::bail!("expected 3 files, got {count}");
    }
    if dst
        .join("steam/Secret Game/auto_pre_restore_20260101_120000.zip")
        .exists()
    {
        anyhow::bail!("internal safety copy was exported");
    }
    if !dst.join("steam/My auto_ game/20260101_120001.zip").exists() {
        anyhow::bail!("a game with auto_ inside its name was skipped");
    }

    if export(&config_for(&src), &pack).is_ok() {
        anyhow::bail!("export overwrote an existing pack");
    }
    if std::fs::read(&pack)? != before {
        anyhow::bail!("the existing pack was changed");
    }
    Ok("checked".to_string())
}

#[test]
fn only_internal_auto_files_are_skipped_and_existing_packs_are_not_clobbered() {
    let dir = tempdir().unwrap();
    let password = dir.path().join("password");
    write_password(&password, "correct horse battery staple");

    let out = run_child("auto_prefix_and_existing_dest", &password);
    assert!(out.contains("OK:checked"), "got: {out}");
}

#[test]
fn a_pack_is_locked_and_comes_back_the_same() {
    let dir = tempdir().unwrap();
    let password = dir.path().join("password");
    write_password(&password, "correct horse battery staple");

    let out = run_child("round_trip", &password);
    assert!(out.contains("OK:2 files"), "got: {out}");
}

#[test]
fn a_pack_needs_the_password_it_was_written_with() {
    let dir = tempdir().unwrap();
    let password = dir.path().join("password");
    write_password(&password, "correct horse battery staple");

    let out = run_child("wrong_password", &password);
    assert!(out.contains("OK:refused"), "got: {out}");
}

#[test]
fn an_old_plain_zip_pack_still_imports() {
    let dir = tempdir().unwrap();
    let pack = dir.path().join("old.zip");
    {
        let mut zip = zip::ZipWriter::new(std::fs::File::create(&pack).unwrap());
        zip.start_file(
            "steam/Secret Game/20260101_120000.zip",
            zip::write::SimpleFileOptions::default(),
        )
        .unwrap();
        zip.write_all(b"SECRET-GAME-NAME").unwrap();
        zip.finish().unwrap();
    }

    let dst = dir.path().join("dst");
    let count = import(&config_for(&dst), &pack).unwrap();

    assert_eq!(count, 1);
    let copied = std::fs::read(dst.join("steam/Secret Game/20260101_120000.zip")).unwrap();
    assert_eq!(copied, b"SECRET-GAME-NAME");
}
