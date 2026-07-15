use super::shared::print_json;
use anyhow::{Result, anyhow};
use clap::ValueEnum;
use pandora::cli::{Launcher, OutputFormat};
use pandora::config::Config;
use serde::Serialize;

#[derive(Serialize)]
struct PruneAction {
    launcher: String,
    game: String,
    removed: Vec<String>,
}

/// Remove backups beyond `backup.retention_count`, optionally limited to one
/// launcher and/or game. With `dry_run`, only report what would be removed.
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

    if targets.is_empty() && !quiet {
        println!("No games matched the given filter.");
        return Ok(());
    }

    let mut actions = Vec::new();
    let mut total_removed = 0;

    for (launcher, game) in targets {
        let removed = pandora::backup::prune(config, launcher, &game, retention, dry_run)?;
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
                        println!("  - {}", id);
                    }
                }
            }
        }
    }

    if format == OutputFormat::Json {
        print_json(&actions)?;
    } else if total_removed == 0 && !quiet {
        println!("No backups exceed the retention count of {}.", retention);
    } else if total_removed > 0 && !dry_run && !quiet {
        println!(
            "Removed {} backups older than the latest {} retained per game.",
            total_removed, retention
        );
    }

    Ok(())
}

/// Resolve the `(launcher, game)` pairs a prune request applies to.
fn prune_targets(
    launcher: Option<Launcher>,
    game: Option<String>,
    config: &Config,
) -> Result<Vec<(Launcher, String)>> {
    Ok(match (launcher, game) {
        (Some(l), Some(g)) => vec![(l, g)],
        (Some(l), None) => l
            .find_games(Some(config))?
            .into_iter()
            .map(|g| (l, g.name))
            .collect(),
        (None, Some(g)) => Launcher::value_variants()
            .iter()
            .filter_map(|l| {
                l.find_games(Some(config))
                    .ok()
                    .and_then(|games| games.into_iter().find(|game| game.name == g))
                    .map(|_| (*l, g.clone()))
            })
            .collect(),
        (None, None) => {
            let mut targets = Vec::new();
            for l in Launcher::value_variants() {
                if let Ok(games) = l.find_games(Some(config)) {
                    for g in games {
                        targets.push((*l, g.name));
                    }
                }
            }
            targets
        }
    })
}
