use super::shared::prompt_password;
use anyhow::{Result, bail};
use pandora::backup::integrity::ChecksumStatus;
use pandora::cli::Launcher;
use pandora::config::Config;

/// Restore a game's saves from a backup. Requires `--force` unless `--dry-run`.
pub fn run(
    launcher: Launcher,
    game: String,
    backup_id: Option<String>,
    force: bool,
    decrypt: bool,
    dry_run: bool,
    config: &Config,
) -> Result<()> {
    if !force && !dry_run {
        bail!(
            "Restore will overwrite current saves for '{}'. Use --force to proceed.",
            game
        );
    }

    if dry_run {
        let (backup_file, file_count, is_encrypted, target) =
            pandora::backup::describe_restore(config, launcher, &game, backup_id.as_deref())?;

        println!("Dry-run restore for {} / {}", launcher, game);
        println!("  Target: {}", target.save_path.display());
        println!("  Archive: {}", backup_file.display());
        println!("  Entries: {}", file_count);
        println!("  Encrypted: {}", if is_encrypted { "yes" } else { "no" });
        return Ok(());
    }

    let password_string = if decrypt {
        Some(prompt_password("Enter decryption password...")?)
    } else {
        None
    };
    let password = password_string.as_deref();

    let report = pandora::backup::restore_with_report(
        config,
        launcher,
        &game,
        backup_id.as_deref(),
        decrypt,
        password,
    )?;

    if report.checksum == ChecksumStatus::Missing {
        eprintln!(
            "Warning: no checksum found for this backup, so its integrity could not be verified."
        );
    }

    Ok(())
}
