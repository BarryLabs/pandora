use super::shared::print_json;
use super::style;
use anyhow::Result;
use clap::ValueEnum;
use pandora_core::backup;
use pandora_core::cli::{Launcher, OutputFormat};
use pandora_core::config::Config;
use serde::Serialize;

#[derive(Serialize)]
struct StatusLine {
    launcher: String,
    games: usize,
    backups: usize,
    outdated: usize,
}

/// Summarise the games, backups, and changed saves of every launcher.
pub fn run(format: OutputFormat, quiet: bool, config: &Config) -> Result<()> {
    let mut statuses = Vec::new();

    for launcher in Launcher::value_variants() {
        // A launcher that cannot be read is left out, rather than failing the
        // whole summary. `pandora list <launcher>` says why it failed.
        let Ok(games) = launcher.find_games(Some(config)) else {
            continue;
        };

        if games.is_empty() {
            continue;
        }

        let mut backup_count = 0usize;
        let mut outdated = 0usize;

        for g in &games {
            let backups = backup::list_backups(config, *launcher, &g.name).unwrap_or_default();
            backup_count += backups.len();

            // A game with no backup has nothing to compare against.
            if backup::is_outdated(config, *launcher, g).unwrap_or(true) {
                outdated += 1;
            }
        }

        statuses.push((launcher.to_string(), games.len(), backup_count, outdated));
    }

    match format {
        OutputFormat::Json => {
            let entries: Vec<StatusLine> = statuses
                .into_iter()
                .map(|(launcher, games, backups, outdated)| StatusLine {
                    launcher,
                    games,
                    backups,
                    outdated,
                })
                .collect();
            print_json(&entries)?;
        }
        OutputFormat::Text => {
            if statuses.is_empty() {
                if !quiet {
                    println!("No games found yet.");
                    println!(
                        "Run {} to see where Pandora looks.",
                        style::heading("pandora list")
                    );
                }
                return Ok(());
            }

            if !quiet {
                println!("{}", style::heading("Pandora status"));
                println!();
            }

            let rows: Vec<Vec<String>> = statuses
                .iter()
                .map(|(launcher, games, backups, outdated)| {
                    let state = if *outdated == 0 {
                        style::good("up to date")
                    } else {
                        style::warn(&format!("{outdated} need a backup"))
                    };
                    vec![
                        launcher.clone(),
                        style::num(games, 4),
                        style::num(backups, 7),
                        state,
                    ]
                })
                .collect();

            print!(
                "{}",
                style::table(&["LAUNCHER", "GAMES", "BACKUPS", "STATE"], &rows)
            );
        }
    }

    Ok(())
}
