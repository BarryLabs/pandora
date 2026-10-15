use super::shared::{human_bytes, print_json};
use anyhow::Result;
use pandora::Game;
use pandora::cli::{Launcher, OutputFormat};
use pandora::config::Config;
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

/// List backup archives for one game, or for every game of a launcher.
pub fn run(
    launcher: Launcher,
    game: Option<String>,
    format: OutputFormat,
    quiet: bool,
    config: &Config,
) -> Result<()> {
    let games: Vec<Game> = match game {
        Some(name) => vec![Game {
            name,
            save_path: PathBuf::new(),
            files: None,
        }],
        None => launcher.find_games(Some(config))?,
    };

    if games.is_empty() && !quiet {
        println!("No games found for {}", launcher);
        return Ok(());
    }

    let mut game_backups = Vec::new();

    for g in &games {
        let backups = pandora::backup::list_backups(config, launcher, &g.name)?;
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
            if backups.is_empty() && !quiet {
                println!("{} / {}: no backups", launcher, g.name);
                continue;
            }
            println!("{} / {}:", launcher, g.name);
            for entry in backups {
                let icon = if entry.encrypted { "🔒" } else { "📄" };
                let size = human_bytes(entry.size);
                println!(
                    "  {} {} {:<20} {} ({})",
                    icon,
                    entry.created,
                    entry.id,
                    size,
                    if entry.encrypted { "enc" } else { "plain" }
                );
            }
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
