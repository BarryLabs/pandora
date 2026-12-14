//! End-to-end tests that run the real `pandora` binary with its own settings,
//! saves and password file, so the command-line contract is checked the same
//! way a person uses it.

use anyhow::Result;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

struct Cli {
    temp: tempfile::TempDir,
    config: PathBuf,
    saves: PathBuf,
    backups: PathBuf,
    password: PathBuf,
}

impl Cli {
    fn new() -> Result<Self> {
        let temp = tempfile::tempdir()?;
        let saves = temp.path().join("xemu");
        let backups = temp.path().join("backups");
        fs::create_dir_all(&saves)?;
        fs::write(saves.join("xbox_hdd.qcow2"), "save")?;

        let config = temp.path().join("config.toml");
        let password = temp.path().join("password");
        fs::write(&config, config_text(&saves, &backups))?;
        fs::write(&password, "secret\n")?;
        restrict_private(&password)?;

        Ok(Self {
            temp,
            config,
            saves,
            backups,
            password,
        })
    }

    /// Run the binary with this test's settings file.
    fn run(&self, args: &[&str]) -> Result<Output> {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_pandora"));
        cmd.arg("--config")
            .arg(&self.config)
            .args(args)
            .env("XEMU_PATH", &self.saves)
            .env_remove("PANDORA_PASSWORD_FILE")
            .env_remove("PANDORA_CONFIG")
            .env_remove("PANDORA_CONFIG_PATH");
        Ok(cmd.output()?)
    }

    /// Run the binary with `PANDORA_PASSWORD_FILE` set to this test's file.
    fn run_with_password(&self, args: &[&str], password: &Path) -> Result<Output> {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_pandora"));
        cmd.arg("--config")
            .arg(&self.config)
            .args(args)
            .env("XEMU_PATH", &self.saves)
            .env("PANDORA_PASSWORD_FILE", password)
            .env_remove("PANDORA_CONFIG")
            .env_remove("PANDORA_CONFIG_PATH");
        Ok(cmd.output()?)
    }

    fn stdout(output: &Output) -> String {
        String::from_utf8_lossy(&output.stdout).into_owned()
    }

    fn stderr(output: &Output) -> String {
        String::from_utf8_lossy(&output.stderr).into_owned()
    }
}

fn config_text(saves: &Path, backups: &Path) -> String {
    format!(
        "[paths]\nxemu = \"{}\"\nbackup_dir = \"{}\"\n[encryption]\nargon_memory = 32\nargon_iterations = 1\n",
        saves.display(),
        backups.display()
    )
}

fn restrict_private(path: &Path) -> Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o600))?;
    }
    Ok(())
}

fn backup_dir(cli: &Cli) -> PathBuf {
    cli.backups.join("xemu").join("Xemu")
}

#[test]
fn config_shows_and_checks_the_file_given_with_global_config() -> Result<()> {
    let cli = Cli::new()?;

    let out = cli.run(&["config"])?;
    assert!(out.status.success(), "{}", Cli::stderr(&out));
    assert!(Cli::stdout(&out).contains(&format!("Config path: {}", cli.config.display())));
    assert!(Cli::stdout(&out).contains("Status: valid"));

    fs::write(&cli.config, "ui = [broken\n")?;
    let out = cli.run(&["config"])?;
    assert!(out.status.success(), "{}", Cli::stderr(&out));
    let text = Cli::stdout(&out);
    assert!(text.contains("Status: INVALID"), "{text}");
    assert!(text.contains(&cli.config.display().to_string()));

    Ok(())
}

#[test]
fn a_huge_since_span_is_refused_without_panicking() -> Result<()> {
    let cli = Cli::new()?;
    let out = cli.run(&["backup", "--since", "999999999999999999w", "xemu", "--all"])?;
    assert!(!out.status.success());
    let err = Cli::stderr(&out);
    assert!(err.contains("too long a span"), "{err}");
    assert!(!err.contains("panicked"), "{err}");
    Ok(())
}

#[test]
fn a_password_file_symlink_is_refused_and_only_the_first_line_is_used() -> Result<()> {
    let cli = Cli::new()?;
    #[cfg(unix)]
    {
        let link = cli.temp.path().join("password-link");
        std::os::unix::fs::symlink(&cli.password, &link)?;

        let out = cli.run_with_password(&["export", "pack.pndr"], &link)?;
        assert!(!out.status.success());
        assert!(
            Cli::stderr(&out).contains("symbolic link"),
            "{}",
            Cli::stderr(&out)
        );
    }

    let multi = cli.temp.path().join("multi-line");
    fs::write(&multi, "secret\nsecond-line\n")?;
    restrict_private(&multi)?;
    let out = cli.run_with_password(&["backup", "xemu", "Xemu", "--encrypt"], &multi)?;
    assert!(out.status.success(), "{}", Cli::stderr(&out));

    let wrong = cli.temp.path().join("wrong-line");
    fs::write(&wrong, "second-line\n")?;
    restrict_private(&wrong)?;
    let out = cli.run_with_password(&["diff", "xemu", "Xemu"], &wrong)?;
    assert!(
        !out.status.success(),
        "the second line must not be the password"
    );

    let out = cli.run_with_password(&["diff", "xemu", "Xemu"], &cli.password)?;
    assert!(out.status.success(), "{}", Cli::stderr(&out));
    Ok(())
}

#[test]
fn setting_under_a_scalar_does_not_destroy_the_scalar() -> Result<()> {
    let cli = Cli::new()?;
    let path = cli.temp.path().join("scalar.toml");
    fs::write(&path, "backup = \"oops\"\n")?;

    let mut cmd = Command::new(env!("CARGO_BIN_EXE_pandora"));
    let out = cmd
        .arg("--config")
        .arg(&path)
        .args(["config", "set", "backup.retention_count", "3"])
        .output()?;
    assert!(!out.status.success());
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("is not a table"),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(fs::read_to_string(&path)?, "backup = \"oops\"\n");
    Ok(())
}

#[test]
fn only_outdated_sees_edits_to_files_inside_a_save_folder() -> Result<()> {
    let cli = Cli::new()?;
    let out = cli.run(&["backup", "xemu", "Xemu"])?;
    assert!(out.status.success(), "{}", Cli::stderr(&out));

    // Editing an existing file does not change the folder's own mtime.
    std::thread::sleep(std::time::Duration::from_millis(1100));
    fs::write(cli.saves.join("xbox_hdd.qcow2"), "save-edited")?;

    let count_zips = || -> Result<usize> {
        Ok(fs::read_dir(backup_dir(&cli))?
            .filter_map(Result::ok)
            .filter(|e| e.path().extension().is_some_and(|ext| ext == "zip"))
            .count())
    };
    let before = count_zips()?;
    let out = cli.run(&["backup", "--only-outdated", "xemu", "Xemu"])?;
    assert!(out.status.success(), "{}", Cli::stderr(&out));
    assert_eq!(
        count_zips()?,
        before + 1,
        "the edited save must be backed up"
    );
    Ok(())
}

#[test]
fn diff_reads_encrypted_backups() -> Result<()> {
    let cli = Cli::new()?;
    let out = cli.run_with_password(&["backup", "xemu", "Xemu", "--encrypt"], &cli.password)?;
    assert!(out.status.success(), "{}", Cli::stderr(&out));

    fs::write(cli.saves.join("xbox_hdd.qcow2"), "a much longer save")?;
    let out = cli.run_with_password(&["diff", "xemu", "Xemu"], &cli.password)?;
    assert!(out.status.success(), "{}", Cli::stderr(&out));
    assert!(
        Cli::stdout(&out).contains("(changed)"),
        "{}",
        Cli::stdout(&out)
    );
    Ok(())
}

#[test]
fn backups_show_games_that_are_no_longer_installed() -> Result<()> {
    let cli = Cli::new()?;
    let out = cli.run(&["backup", "xemu", "Xemu"])?;
    assert!(out.status.success(), "{}", Cli::stderr(&out));

    fs::remove_file(cli.saves.join("xbox_hdd.qcow2"))?;
    let out = cli.run(&["backups"])?;
    assert!(out.status.success(), "{}", Cli::stderr(&out));
    assert!(Cli::stdout(&out).contains("xemu"), "{}", Cli::stdout(&out));

    for args in [
        vec!["backups", "xemu"],
        vec!["backups", "xemu", "-f", "json"],
    ] {
        let out = cli.run(&args)?;
        assert!(out.status.success(), "{args:?}: {}", Cli::stderr(&out));
        assert!(
            Cli::stdout(&out).contains("Xemu"),
            "{args:?}: {}",
            Cli::stdout(&out)
        );
    }
    Ok(())
}

#[test]
fn restore_dry_run_checks_decrypt_and_checksum() -> Result<()> {
    let cli = Cli::new()?;
    let plain = backup_dir(&cli).join("20200101_120000.zip");
    fs::create_dir_all(plain.parent().unwrap())?;
    let out = cli.run(&["backup", "xemu", "Xemu", "-o", &plain.display().to_string()])?;
    assert!(out.status.success(), "{}", Cli::stderr(&out));

    let out = cli.run(&[
        "restore",
        "xemu",
        "Xemu",
        "20200101_120000",
        "--dry-run",
        "--decrypt",
    ])?;
    assert!(!out.status.success());
    assert!(
        Cli::stderr(&out).contains("is not encrypted"),
        "{}",
        Cli::stderr(&out)
    );

    let out = cli.run(&["restore", "xemu", "Xemu", "20200101_120000", "--dry-run"])?;
    assert!(out.status.success(), "{}", Cli::stderr(&out));
    let text = Cli::stdout(&out);
    assert!(text.contains("Entries: 1"), "{text}");
    assert!(!text.contains("Files:"), "{text}");

    fs::write(plain.with_extension("zip.sha256"), "garbage\n")?;
    let out = cli.run(&["restore", "xemu", "Xemu", "20200101_120000", "--dry-run"])?;
    assert!(
        Cli::stderr(&out).contains("failed its checksum"),
        "{}",
        Cli::stderr(&out)
    );

    let out = cli.run(&["verify", "xemu", "Xemu"])?;
    assert_eq!(out.status.code(), Some(3));
    assert!(
        Cli::stdout(&out).contains("bad checksum"),
        "{}",
        Cli::stdout(&out)
    );
    Ok(())
}

#[test]
fn batch_backup_refuses_a_file_output_and_yes_picks_the_first_game() -> Result<()> {
    let cli = Cli::new()?;
    let single = cli.temp.path().join("single.zip");
    let out = cli.run(&[
        "backup",
        "xemu",
        "--all",
        "-o",
        &single.display().to_string(),
    ])?;
    assert!(!out.status.success());
    assert!(
        Cli::stderr(&out).contains("must be a folder"),
        "{}",
        Cli::stderr(&out)
    );

    let out = cli.run(&["-y", "backup", "xemu"])?;
    assert!(out.status.success(), "{}", Cli::stderr(&out));
    assert!(
        Cli::stdout(&out).contains("picked the first game"),
        "{}",
        Cli::stdout(&out)
    );
    Ok(())
}

#[test]
fn custom_encrypted_output_name_keeps_its_stem() -> Result<()> {
    let cli = Cli::new()?;
    let out_path = cli.temp.path().join("hades.save");
    let out = cli.run_with_password(
        &[
            "backup",
            "xemu",
            "Xemu",
            "--encrypt",
            "-o",
            &out_path.display().to_string(),
        ],
        &cli.password,
    )?;
    assert!(out.status.success(), "{}", Cli::stderr(&out));
    assert!(!out_path.exists(), "no plaintext file should remain");
    assert!(out_path.with_extension("save.enc").exists());
    assert!(!cli.temp.path().join("hades.zip.enc").exists());
    Ok(())
}

#[test]
fn prune_dry_run_lists_the_backup_ids_it_would_remove() -> Result<()> {
    let cli = Cli::new()?;
    let mut config = fs::read_to_string(&cli.config)?;
    config.push_str("[backup]\nretention_count = 1\n");
    fs::write(&cli.config, config)?;

    let dir = backup_dir(&cli);
    fs::create_dir_all(&dir)?;
    for id in ["20200101_120000", "20200102_120000"] {
        let out = cli.run(&[
            "backup",
            "xemu",
            "Xemu",
            "-o",
            &dir.join(format!("{id}.zip")).display().to_string(),
        ])?;
        assert!(out.status.success(), "{}", Cli::stderr(&out));
    }

    let out = cli.run(&["prune", "--dry-run"])?;
    assert!(out.status.success(), "{}", Cli::stderr(&out));
    let text = Cli::stdout(&out);
    assert!(text.contains("Would remove"), "{text}");
    assert!(text.contains("- 20200101_120000"), "{text}");
    assert!(dir.join("20200101_120000.zip").exists());
    Ok(())
}

#[test]
fn diff_only_compares_the_files_of_a_shared_save_folder() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let dolphin = temp.path().join("dolphin");
    let card = dolphin.join("GC").join("Card A");
    fs::create_dir_all(&card)?;
    fs::write(card.join("AB-RABE-one.gci"), "save one")?;
    fs::write(card.join("AB-RABE-two.gci"), "save two")?;

    let backups = temp.path().join("backups");
    let config = temp.path().join("config.toml");
    fs::write(
        &config,
        format!(
            "[paths]\ndolphin = \"{}\"\nbackup_dir = \"{}\"\n",
            dolphin.display(),
            backups.display()
        ),
    )?;

    let cmd = |args: &[&str]| -> Result<Output> {
        Ok(Command::new(env!("CARGO_BIN_EXE_pandora"))
            .arg("--config")
            .arg(&config)
            .args(args)
            .env("DOLPHIN_PATH", &dolphin)
            .env_remove("PANDORA_PASSWORD_FILE")
            .env_remove("PANDORA_CONFIG")
            .env_remove("PANDORA_CONFIG_PATH")
            .output()?)
    };

    let out = cmd(&["backup", "dolphin", "RABE"])?;
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );

    // A file belonging to a different game in the same memory-card folder.
    fs::write(card.join("AB-OTHER-one.gci"), "different game")?;
    let out = cmd(&["diff", "dolphin", "RABE"])?;
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("Nothing has changed"), "{text}");

    // Editing a file that does belong to RABE shows up.
    fs::write(card.join("AB-RABE-one.gci"), "a longer save one")?;
    let out = cmd(&["diff", "dolphin", "RABE"])?;
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("(changed)"), "{text}");
    Ok(())
}
