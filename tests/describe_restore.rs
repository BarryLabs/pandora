use pandora::cli::Launcher;
use pandora::config::{Config, EmulatorPaths};
use std::fs;

#[test]
fn describe_restore_returns_archive_details() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;

    let save_root = temp.path().join("yuzu/nand/user/save/0100000000010000");
    fs::create_dir_all(&save_root)?;
    fs::write(save_root.join("data.bin"), "save")?;

    let backup_dir = temp.path().join("backups");
    let config = Config {
        paths: EmulatorPaths {
            yuzu: Some(temp.path().join("yuzu")),
            backup_dir: Some(backup_dir.clone()),
            ..Default::default()
        },
        ..Default::default()
    };

    pandora::backup::backup(
        &config,
        Launcher::Yuzu,
        "Switch_0100000000010000",
        None,
        false,
        false,
        None,
    )?;

    let (archive, file_count, is_encrypted, target) = pandora::backup::describe_restore(
        &config,
        Launcher::Yuzu,
        "Switch_0100000000010000",
        None,
    )?;

    assert!(archive.exists());
    assert_eq!(archive.extension().and_then(|e| e.to_str()), Some("zip"));
    assert!(file_count > 0);
    assert!(!is_encrypted);
    assert_eq!(target.name, "Switch_0100000000010000");

    Ok(())
}
