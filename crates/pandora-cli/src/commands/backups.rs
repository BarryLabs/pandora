use super::shared::{human_bytes, print_json};
use super::style;
use anyhow::Result;
use clap::ValueEnum;
use pandora_core::Game;
use pandora_core::cli::{Launcher, OutputFormat};
use pandora_core::config::Config;
use serde::Serialize;
use std::path::PathBuf;

#[derive(Serialize)]
struct BackupEntryJson {
    id: String,
    created: String,
    size: u64,
    encrypted: bool,
    size_human: String,
}

#[derive(Serialize)]
struct GameBackups {
    game: String,
    backups: Vec<BackupEntryJson>,
}

#[derive(Serialize)]
struct LauncherBackups {
    launcher: String,
    games: Vec<GameBackups>,
}

/// List the backups of one game, or of every game of a launcher. Without a
/// launcher, shows which launchers have backups at all.
pub fn run(
    launcher: Option<Launcher>,
    game: Option<String>,
    format: OutputFormat,
    quiet: bool,
    config: &Config,
) -> Result<()> {
    let Some(launcher) = launcher else {
        return overview(format, quiet, config);
    };

    let games: Vec<Game> = match game {
        // The game's own name is used for the folder, so a backup made by ID
        // is still found when it is asked for by name.
        Some(name) => vec![
            pandora_core::backup::find_game(config, launcher, &name).unwrap_or(Game {
                name,
                save_path: PathBuf::new(),
                files: None,
            }),
        ],
        None => launcher.find_games(Some(config))?,
    };

    if games.is_empty() && !quiet && format == OutputFormat::Text {
        println!("No games found for {launcher}");
        return Ok(());
    }

    let mut game_backups = Vec::new();

    for g in &games {
        let backups = pandora_core::backup::list_backups(config, launcher, &g.name)?;
        let entry_jsons: Vec<BackupEntryJson> = backups
            .iter()
            .map(|b| BackupEntryJson {
                id: b.id.clone(),
                created: b.created.clone(),
                size: b.size,
                encrypted: b.encrypted,
                size_human: human_bytes(b.size),
            })
            .collect();

        game_backups.push(GameBackups {
            game: g.name.clone(),
            backups: entry_jsons,
        });

        if format == OutputFormat::Text {
            if backups.is_empty() {
                if !quiet {
                    println!(
                        "{} {}",
                        style::heading(&format!("{launcher} / {}", g.name)),
                        style::muted("has no backups yet")
                    );
                }
                continue;
            }
            println!("{}", style::heading(&format!("{launcher} / {}", g.name)));
            let rows: Vec<Vec<String>> = backups
                .iter()
                .map(|entry| {
                    vec![
                        entry.created.clone(),
                        entry.id.clone(),
                        style::num(human_bytes(entry.size), 9),
                        if entry.encrypted {
                            style::good("locked")
                        } else {
                            style::muted("plain")
                        },
                    ]
                })
                .collect();
            print!("{}", style::table(&["WHEN", "ID", "SIZE", "KIND"], &rows));
            println!();
        }
    }

    if format == OutputFormat::Json {
        print_json(&LauncherBackups {
            launcher: launcher.to_string(),
            games: game_backups,
        })?;
    }

    Ok(())
}

/// Every launcher that has backups, and how many games and backups each has.
fn overview(format: OutputFormat, quiet: bool, config: &Config) -> Result<()> {
    let mut lines = Vec::new();

    for launcher in Launcher::value_variants() {
        let Ok(games) = launcher.find_games(Some(config)) else {
            continue;
        };
        let mut backup_count = 0usize;
        let mut games_with_backups = 0usize;
        for g in &games {
            let count = pandora_core::backup::list_backups(config, *launcher, &g.name)
                .map_or(0, |b| b.len());
            backup_count += count;
            if count > 0 {
                games_with_backups += 1;
            }
        }
        if backup_count > 0 {
            lines.push((launcher.to_string(), games_with_backups, backup_count));
        }
    }

    match format {
        OutputFormat::Json => {
            let entries: Vec<_> = lines
                .iter()
                .map(|(launcher, games, backups)| {
                    serde_json::json!({ "launcher": launcher, "games": games, "backups": backups })
                })
                .collect();
            print_json(&entries)?;
        }
        OutputFormat::Text => {
            if lines.is_empty() {
                if !quiet {
                    println!("No backups yet.");
                    println!(
                        "Back one up with {}",
                        style::heading("pandora backup <launcher> <game>")
                    );
                }
                return Ok(());
            }
            let rows: Vec<Vec<String>> = lines
                .iter()
                .map(|(launcher, games, backups)| {
                    vec![
                        launcher.clone(),
                        style::num(games, 5),
                        style::num(backups, 7),
                    ]
                })
                .collect();
            print!("{}", style::table(&["LAUNCHER", "GAMES", "BACKUPS"], &rows));
            if !quiet {
                println!();
                println!(
                    "{}",
                    style::muted(&format!(
                        "See one launcher: {}",
                        "pandora backups <launcher>"
                    ))
                );
            }
        }
    }

    Ok(())
}
