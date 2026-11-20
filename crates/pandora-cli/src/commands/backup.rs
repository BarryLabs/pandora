use super::shared::{prompt_password, read_game_choice};
use super::style;
use anyhow::Result;
use pandora_core::backup;
use pandora_core::cli::{Launcher, Span};
use pandora_core::config::Config;
use std::path::Path;
use std::time::SystemTime;

/// What to back up.
#[derive(Clone, Copy)]
pub struct Scope {
    /// Back up every game, without asking.
    pub all: bool,
    /// Only back up games whose saves changed in the last few days.
    pub since: Option<Span>,
    /// Only back up games that changed since their last backup.
    pub only_outdated: bool,
}

/// Back up one game, every game of a launcher, or a game picked on the spot.
pub fn run(
    launcher: Launcher,
    game: Option<String>,
    output: Option<&Path>,
    encrypt: bool,
    keep_plaintext: bool,
    scope: Scope,
    config: &Config,
) -> Result<()> {
    let Scope {
        all,
        since,
        only_outdated,
    } = scope;

    // The settings file decides the default, and the flags decide on top.
    let encrypt = encrypt || config.backup.default_encrypt;
    // The unlocked copy only exists when the backup is locked.
    let keep_plaintext = encrypt && (keep_plaintext || config.backup.keep_plaintext);

    let password = if encrypt {
        Some(prompt_password("Enter encryption password...")?)
    } else {
        None
    };
    let password = password.as_ref().map(|p| p.as_str());

    if all {
        // The games are found once, and each one is then backed up directly.
        let games = launcher.find_games(Some(config))?;
        println!(
            "{} {} {}...",
            style::heading("Backing up"),
            games.len(),
            launcher
        );

        let mut done = 0usize;
        let mut failed: Vec<(String, String)> = Vec::new();

        for g in &games {
            if !wanted(g, since, only_outdated, config, launcher)? {
                continue;
            }

            // One game failing must not stop the others. Each failure is
            // reported at the end, and the exit code says something went wrong.
            match backup::backup_entry(
                config,
                launcher,
                g,
                output,
                encrypt,
                keep_plaintext,
                password,
            ) {
                Ok(path) => {
                    println!(
                        "  {} {} -> {}",
                        style::good("✓"),
                        g.name,
                        style::muted(&path.display().to_string())
                    );
                    done += 1;
                }
                Err(error) => {
                    println!("  {} {}", style::bad("✗"), g.name);
                    failed.push((g.name.clone(), format!("{error:#}")));
                }
            }
        }

        println!();
        if failed.is_empty() {
            println!("{}", style::good(&format!("Backed up {done} games.")));
            return Ok(());
        }

        println!(
            "{}",
            style::bad(&format!(
                "Backed up {done} games, but {} failed:",
                failed.len()
            ))
        );
        for (name, reason) in &failed {
            println!("  {}: {}", style::bad(name), reason);
        }
        anyhow::bail!(
            "{} of {} games could not be backed up",
            failed.len(),
            games.len()
        );
    }

    let entry = if let Some(name) = game {
        backup::find_game(config, launcher, &name)?
    } else {
        let games = launcher.find_games(Some(config))?;
        if games.is_empty() {
            println!("No games found for {launcher}.");
            return Ok(());
        }
        read_game_choice(&games)?.clone()
    };

    let path = backup::backup_entry(
        config,
        launcher,
        &entry,
        output,
        encrypt,
        keep_plaintext,
        password,
    )?;

    println!(
        "{} {} {}",
        style::good("Backed up"),
        entry.name,
        style::muted(&format!("-> {}", path.display()))
    );

    Ok(())
}

/// True when a game should be backed up.
///
/// `--since` keeps to the games whose saves changed recently, and
/// `--only-outdated` keeps to the games that changed since their last backup.
fn wanted(
    game: &pandora_core::Game,
    since: Option<Span>,
    only_outdated: bool,
    config: &Config,
    launcher: Launcher,
) -> Result<bool> {
    if let Some(span) = since {
        let cutoff = SystemTime::now() - span.0;
        let changed = game
            .save_path
            .metadata()
            .and_then(|m| m.modified())
            .is_ok_and(|time| time >= cutoff);
        if !changed {
            return Ok(false);
        }
    }

    if only_outdated && !backup::is_outdated(config, launcher, game)? {
        return Ok(false);
    }

    Ok(true)
}
