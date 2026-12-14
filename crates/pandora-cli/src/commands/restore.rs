use super::shared::prompt_password;
use anyhow::{Result, bail};
use pandora_core::backup::integrity::{ChecksumStatus, checksum_status};
use pandora_core::cli::Launcher;
use pandora_core::config::Config;
use std::path::Path;

/// How a restore should be done.
#[derive(Clone, Copy)]
pub struct Options<'a> {
    /// Do it without asking.
    pub force: bool,
    /// The backup is locked with a password.
    pub decrypt: bool,
    /// Show what would happen, and change nothing.
    pub dry_run: bool,
    /// Put the saves here, instead of where they belong.
    pub to: Option<&'a Path>,
}

/// Restore a game's saves from a backup. Needs `--force`, unless it is a dry run.
pub fn run(
    launcher: Launcher,
    game: &str,
    backup_id: Option<&str>,
    options: Options<'_>,
    config: &Config,
) -> Result<()> {
    let Options {
        force,
        decrypt,
        dry_run,
        to,
    } = options;

    if !force && !dry_run {
        bail!("Restore will overwrite current saves for '{game}'. Use --force to proceed.");
    }

    let first = pandora_core::backup::describe_restore(config, launcher, game, backup_id, None)?;

    if decrypt && !first.encrypted {
        bail!(
            "Backup {} is not encrypted. Drop --decrypt to restore it...",
            first.archive.display()
        );
    }

    let password = if first.encrypted || decrypt {
        Some(prompt_password("Enter decryption password...")?)
    } else {
        None
    };
    let password = password.as_ref().map(|p| p.as_str());

    let preview = if first.encrypted {
        pandora_core::backup::describe_restore(config, launcher, game, backup_id, password)?
    } else {
        first
    };

    let checksum = checksum_status(&preview.archive)?;
    if matches!(checksum, ChecksumStatus::Mismatch | ChecksumStatus::Broken) {
        eprintln!("Warning: this backup failed its checksum. It may be damaged.");
    } else if checksum == ChecksumStatus::Missing {
        eprintln!(
            "Warning: no checksum found for this backup, so its integrity could not be verified."
        );
    }

    if dry_run {
        println!("Dry-run restore for {launcher} / {game}");
        println!("  Target: {}", preview.target.display());
        println!("  Archive: {}", preview.archive.display());
        match preview.entries {
            Some(count) => println!("  Entries: {count}"),
            None => println!("  Entries: unknown (encrypted)"),
        }
        println!(
            "  Encrypted: {}",
            if preview.encrypted { "yes" } else { "no" }
        );
        if let Some(manifest) = &preview.manifest {
            println!("  Made: {}", manifest.created);
        }
        return Ok(());
    }

    let report =
        pandora_core::backup::restore_to(config, launcher, game, backup_id, decrypt, password, to)?;

    if report.checksum == ChecksumStatus::Missing {
        eprintln!(
            "Warning: no checksum found for this backup, so its integrity could not be verified."
        );
    }

    match to {
        Some(to) => println!("Restored to {}", to.display()),
        None => println!("Restored {launcher} / {game}"),
    }

    Ok(())
}
