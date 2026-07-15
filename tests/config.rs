use pandora::config::Config;
use std::fs;
use std::path::PathBuf;
use tempfile::tempdir;

#[test]
fn config_from_file_parses_paths_and_settings() -> anyhow::Result<()> {
    let dir = tempdir()?;
    let path = dir.path().join("pandora.toml");

    fs::write(
        &path,
        r#"
[paths]
cemu = "/games/cemu"
backup_dir = "/backups"

[backup]
compression_level = 3
pre_restore_backup = false

[encryption]
argon_memory = 32768
"#,
    )?;

    let config = Config::from_file(&path)?;

    assert_eq!(config.paths.cemu, Some(PathBuf::from("/games/cemu")));
    assert_eq!(config.paths.backup_dir, Some(PathBuf::from("/backups")));
    assert_eq!(config.backup.compression_level, 3);
    assert!(!config.backup.pre_restore_backup);
    assert_eq!(config.encryption.argon_memory, 32768);

    Ok(())
}

#[test]
fn config_from_file_uses_defaults_for_missing_fields() -> anyhow::Result<()> {
    let dir = tempdir()?;
    let path = dir.path().join("pandora.toml");

    fs::write(
        &path,
        r#"[paths]
steam = "/steam"
"#,
    )?;

    let config = Config::from_file(&path)?;

    assert_eq!(config.paths.steam, Some(PathBuf::from("/steam")));
    assert!(config.paths.cemu.is_none());
    assert_eq!(config.backup.compression_level, 6);
    assert!(config.backup.pre_restore_backup);

    Ok(())
}

#[test]
fn config_path_respects_pandora_config_env() -> anyhow::Result<()> {
    let dir = tempdir()?;
    let path = dir.path().join("custom.toml");

    unsafe { std::env::set_var("PANDORA_CONFIG", &path) };
    let resolved = Config::path()?;
    unsafe { std::env::remove_var("PANDORA_CONFIG") };

    assert_eq!(resolved, path);

    Ok(())
}
