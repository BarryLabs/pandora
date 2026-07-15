use super::shared::print_json;
use anyhow::Result;
use clap::ValueEnum;
use pandora::cli::{Launcher, OutputFormat};
use pandora::config::Config;
use serde::Serialize;

#[derive(Serialize)]
struct StatusLine {
    launcher: String,
    games: usize,
    backups: usize,
    outdated: usize,
}

/// Summarize detected games, backups, and games whose saves changed since the
/// latest backup, for every launcher that has games.
pub fn run(format: OutputFormat, quiet: bool, config: &Config) -> Result<()> {
    let mut statuses = Vec::new();

    for launcher in Launcher::value_variants() {
        let games = match launcher.find_games(Some(config)) {
            Ok(g) => g,
            Err(_) => continue,
        };

        if games.is_empty() {
            continue;
        }

        let backup_count: usize = games
            .iter()
            .map(|g| {
                pandora::backup::list_backups(config, *launcher, &g.name).map_or(0, |b| b.len())
            })
            .sum();

        let outdated: usize = games
            .iter()
            .filter(|g| {
                pandora::backup::list_backups(config, *launcher, &g.name)
                    .map(|b| {
                        let latest = b.first();
                        latest.is_none_or(|latest| {
                            let latest_path =
                                pandora::backup::get_backup_dir(config, *launcher, &g.name)
                                    .ok()
                                    .map(|d| {
                                        if latest.encrypted {
                                            d.join(format!("{}.zip.enc", latest.id))
                                        } else {
                                            d.join(format!("{}.zip", latest.id))
                                        }
                                    });
                            let latest_mtime = latest_path
                                .and_then(|p| std::fs::metadata(p).ok())
                                .and_then(|m| m.modified().ok());
                            let save_mtime = std::fs::metadata(&g.save_path)
                                .ok()
                                .and_then(|m| m.modified().ok());
                            match (save_mtime, latest_mtime) {
                                (Some(save), Some(latest)) => save > latest,
                                _ => true,
                            }
                        })
                    })
                    .unwrap_or(true)
            })
            .count();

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
            if !quiet {
                println!("Pandora status");
                println!();
            }
            for (launcher, games, backups, outdated) in statuses {
                println!(
                    "{:<10} {:>3} games  {:>3} backups  {:>3} outdated",
                    launcher, games, backups, outdated
                );
            }
        }
    }

    Ok(())
}
