use super::shared::print_json;
use crate::args::OutputFormat;
use anyhow::Result;
use pandora_core::backup::integrity::ChecksumStatus;
use pandora_core::cli::Launcher;
use pandora_core::config::Config;
use serde::Serialize;

/// One checked backup.
#[derive(Serialize)]
struct CheckedBackup {
    launcher: String,
    game: String,
    id: String,
    archive: String,
    status: &'static str,
    valid: bool,
}

/// Check every backup against its checksum.
pub fn run(
    launcher: Option<Launcher>,
    game: Option<&str>,
    format: OutputFormat,
    quiet: bool,
    config: &Config,
) -> Result<()> {
    let checks = pandora_core::backup::verify_backups(config, launcher, game)?;

    let broken = checks
        .iter()
        .filter(|c| matches!(c.status, ChecksumStatus::Mismatch | ChecksumStatus::Broken))
        .count();
    let unchecked = checks
        .iter()
        .filter(|c| c.status == ChecksumStatus::Missing)
        .count();

    if format == OutputFormat::Json {
        let entries: Vec<CheckedBackup> = checks
            .iter()
            .map(|c| CheckedBackup {
                launcher: c.launcher.to_string(),
                game: c.game.clone(),
                id: c.id.clone(),
                archive: c.archive.display().to_string(),
                status: status_name(c.status),
                valid: c.status == ChecksumStatus::Valid,
            })
            .collect();
        print_json(&entries)?;
    } else {
        for c in &checks {
            let mark = match c.status {
                ChecksumStatus::Valid => "✓",
                ChecksumStatus::Mismatch => "✗",
                ChecksumStatus::Missing | ChecksumStatus::Broken => "?",
            };
            println!(
                "{mark} {} / {} / {}  ({})",
                c.launcher,
                c.game,
                c.id,
                status_name(c.status)
            );
        }

        if !quiet {
            println!();
            println!(
                "{} backups checked, {broken} broken, {unchecked} without a checksum.",
                checks.len()
            );
        }
    }

    if broken > 0 {
        std::process::exit(crate::code::CORRUPT);
    }

    Ok(())
}

/// The name of a checksum result.
const fn status_name(status: ChecksumStatus) -> &'static str {
    match status {
        ChecksumStatus::Valid => "valid",
        ChecksumStatus::Mismatch => "corrupted",
        ChecksumStatus::Missing => "no checksum",
        ChecksumStatus::Broken => "bad checksum",
    }
}
