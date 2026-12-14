use super::shared::{human_bytes, print_json};
use super::style;
use crate::args::OutputFormat;
use anyhow::Result;
use pandora_core::Game;
use pandora_core::cli::Launcher;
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
        Some(name) => vec![
            pandora_core::backup::find_game(config, launcher, &name).unwrap_or(Game {
                name,
                save_path: PathBuf::new(),
                files: None,
            }),
        ],
        None => games_for_launcher(config, launcher)?,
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

/// All installed games of a launcher, plus games whose backups are still here
/// even though the game is no longer installed.
fn games_for_launcher(config: &Config, launcher: Launcher) -> Result<Vec<Game>> {
    let mut games = launcher.find_games(Some(config)).unwrap_or_default();
    for (other_launcher, name) in pandora_core::backup::games_with_backups(config)? {
        if other_launcher == launcher && !games.iter().any(|g| g.name == name) {
            games.push(Game {
                name,
                save_path: PathBuf::new(),
                files: None,
            });
        }
    }
    games.sort_by_key(|g| g.name.to_lowercase());
    Ok(games)
}

/// Every launcher that has backups, and how many games and backups each has.
fn overview(format: OutputFormat, quiet: bool, config: &Config) -> Result<()> {
    let mut lines = Vec::new();
    let mut by_launcher: std::collections::BTreeMap<Launcher, (usize, usize)> =
        std::collections::BTreeMap::new();

    for (launcher, game) in pandora_core::backup::games_with_backups(config)? {
        let count =
            pandora_core::backup::list_backups(config, launcher, &game).map_or(0, |b| b.len());
        let entry = by_launcher.entry(launcher).or_default();
        entry.0 += 1;
        entry.1 += count;
    }
    for (launcher, (games, backups)) in by_launcher {
        lines.push((launcher.to_string(), games, backups));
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

#[cfg(test)]
mod tests {
    use super::games_for_launcher;
    use pandora_core::backup::{backup_entry, games_with_backups};
    use pandora_core::cli::Launcher;
    use pandora_core::config::{Config, EmulatorPaths};

    #[test]
    fn backups_of_uninstalled_games_are_listed() -> anyhow::Result<()> {
        if std::env::var_os("XEMU_PATH").is_some() {
            return Ok(());
        }
        let dir = tempfile::tempdir()?;
        let config = Config {
            paths: EmulatorPaths {
                xemu: Some(dir.path().join("xemu")),
                backup_dir: Some(dir.path().join("backups")),
                ..Default::default()
            },
            ..Default::default()
        };
        let xemu = config.paths.xemu.as_ref().unwrap();
        std::fs::create_dir_all(xemu)?;
        std::fs::write(xemu.join("xbox_hdd.qcow2"), "save")?;

        let game = pandora_core::Game {
            name: "Old Game".to_string(),
            save_path: xemu.join("xbox_hdd.qcow2"),
            files: None,
        };
        backup_entry(&config, Launcher::Xemu, &game, None, false, false, None)?;

        assert!(games_with_backups(&config)?.contains(&(Launcher::Xemu, "Old Game".to_string())));
        let games = games_for_launcher(&config, Launcher::Xemu)?;
        let names: Vec<&str> = games.iter().map(|g| g.name.as_str()).collect();
        assert!(names.contains(&"Old Game"), "got: {names:?}");
        Ok(())
    }
}
