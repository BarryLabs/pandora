use super::shared::{prompt_password, read_game_choice};
use anyhow::Result;
use pandora::cli::Launcher;
use pandora::config::Config;
use std::path::Path;

/// Create a backup for one game, for all games of a launcher, or for a game
/// chosen interactively.
pub fn run(
    launcher: Launcher,
    game: Option<String>,
    output: Option<&Path>,
    encrypt: bool,
    keep_plaintext: bool,
    all: bool,
    config: &Config,
) -> Result<()> {
    let password_string = if encrypt {
        Some(prompt_password("Enter encryption password...")?)
    } else {
        None
    };
    let password = password_string.as_deref();

    if all {
        let games = launcher.find_games(Some(config))?;
        println!("Found {} games for {}", games.len(), launcher);

        for g in &games {
            println!("  - {}", g.name);
            pandora::backup::backup(
                config,
                launcher,
                &g.name,
                output,
                encrypt,
                keep_plaintext,
                password,
            )?;
        }

        return Ok(());
    }

    let game_name = match game {
        Some(name) => name,
        None => {
            let games = launcher.find_games(Some(config))?;
            if games.is_empty() {
                println!("No games found for {}.", launcher);
                return Ok(());
            }
            read_game_choice(&games)?.name.clone()
        }
    };

    pandora::backup::backup(
        config,
        launcher,
        &game_name,
        output,
        encrypt,
        keep_plaintext,
        password,
    )?;

    Ok(())
}
