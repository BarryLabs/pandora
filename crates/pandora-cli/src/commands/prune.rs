use super::shared::print_json;
use crate::args::OutputFormat;
use anyhow::{Result, anyhow};
use pandora_core::cli::Launcher;
use pandora_core::config::Config;
use serde::Serialize;

#[derive(Serialize)]
struct PruneAction {
    launcher: String,
    game: String,
    removed: Vec<String>,
}

/// Remove the oldest backups, keeping `backup.retention_count` of them.
pub fn run(
    launcher: Option<Launcher>,
    game: Option<String>,
    dry_run: bool,
    format: OutputFormat,
    quiet: bool,
    config: &Config,
) -> Result<()> {
    let retention = config
        .backup
        .retention_count
        .ok_or_else(|| anyhow!("Set backup.retention_count in config to enable pruning."))?;

    let targets = prune_targets(launcher, game, config)?;

    if targets.is_empty() && !quiet && format == OutputFormat::Text {
        println!("No games matched the given filter.");
        return Ok(());
    }

    let mut actions = Vec::new();
    let mut total_removed = 0;

    for (launcher, game) in targets {
        let removed = pandora_core::backup::prune(config, launcher, &game, retention, dry_run)?;
        if !removed.is_empty() {
            total_removed += removed.len();
            actions.push(PruneAction {
                launcher: launcher.to_string(),
                game: game.clone(),
                removed: removed.clone(),
            });

            if format == OutputFormat::Text {
                let action = if dry_run { "Would remove" } else { "Removed" };
                println!(
                    "{} / {}: {} {} backups",
                    launcher,
                    game,
                    action,
                    removed.len()
                );
                if !dry_run {
                    for id in removed {
                        println!("  - {id}");
                    }
                }
            }
        }
    }

    if format == OutputFormat::Json {
        print_json(&actions)?;
    } else if total_removed == 0 && !quiet {
        println!("No backups exceed the retention count of {retention}.");
    } else if total_removed > 0 && !dry_run && !quiet {
        println!(
            "Removed {total_removed} backups older than the latest {retention} retained per game."
        );
    }

    Ok(())
}

/// The games a prune request applies to.
///
/// The games are found by looking in the backup folder, so the backups of a
/// game that is no longer installed are pruned too.
fn prune_targets(
    launcher: Option<Launcher>,
    game: Option<String>,
    config: &Config,
) -> Result<Vec<(Launcher, String)>> {
    let mut targets = pandora_core::backup::games_with_backups(config)?;

    if let Some(launcher) = launcher {
        targets.retain(|(l, _)| *l == launcher);
    }

    if let Some(game) = game {
        targets.retain(|(_, g)| g == &game);
    }

    Ok(targets)
}
