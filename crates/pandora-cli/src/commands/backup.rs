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
    /// Answer yes to prompts, such as picking the first game.
    pub yes: bool,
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
        yes,
    } = scope;

    let encrypt = encrypt || config.backup.default_encrypt;
    let keep_plaintext = encrypt && (keep_plaintext || config.backup.keep_plaintext);

    let password = if encrypt {
        Some(prompt_password("Enter encryption password...")?)
    } else {
        None
    };
    let password = password.as_ref().map(|p| p.as_str());

    if all {
        return backup_all(
            launcher,
            output,
            encrypt,
            keep_plaintext,
            password,
            scope,
            config,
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
        if yes {
            println!(
                "Backing up {} (--yes picked the first game).",
                games[0].name
            );
            games[0].clone()
        } else {
            read_game_choice(&games)?.clone()
        }
    };

    if !wanted(&entry, since, only_outdated, config, launcher)? {
        println!(
            "{} has no changes in the requested period; nothing to back up.",
            entry.name
        );
        return Ok(());
    }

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

/// Back up every game of a launcher, reporting each failure without stopping.
fn backup_all(
    launcher: Launcher,
    output: Option<&Path>,
    encrypt: bool,
    keep_plaintext: bool,
    password: Option<&str>,
    scope: Scope,
    config: &Config,
) -> Result<()> {
    let Scope {
        since,
        only_outdated,
        ..
    } = scope;
    if let Some(output) = output
        && !output.is_dir()
        && (output.exists() || output.extension().is_some())
    {
        anyhow::bail!(
            "With --all, --output must be a folder so each game gets its own file: {}...",
            output.display()
        );
    }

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
        // A span longer than the system clock can represent reaches back to
        // the beginning of time, so every save qualifies.
        let cutoff = SystemTime::now().checked_sub(span.0);
        let changed = cutoff
            .is_none_or(|cutoff| backup::newest_save_time(game).is_some_and(|time| time >= cutoff));
        if !changed {
            return Ok(false);
        }
    }

    if only_outdated && !backup::is_outdated(config, launcher, game)? {
        return Ok(false);
    }

    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use pandora_core::cli::Span;
    use pandora_core::config::{Config, EmulatorPaths};
    use std::time::{Duration, SystemTime};

    #[test]
    fn since_sees_edits_to_files_inside_a_save_directory() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let save = dir.path().join("saves");
        std::fs::create_dir_all(&save)?;
        let file = save.join("slot.sav");
        std::fs::write(&file, "one")?;

        // Writing a file inside a directory does not change the directory's
        // own modification time on Linux, so wait a moment before the edit.
        std::thread::sleep(Duration::from_millis(1100));
        std::fs::write(&file, "two")?;

        let game = pandora_core::Game {
            name: "Game".to_string(),
            save_path: save,
            files: None,
        };
        let config = Config {
            paths: EmulatorPaths {
                xemu: Some(dir.path().join("xemu")),
                backup_dir: Some(dir.path().join("backups")),
                ..Default::default()
            },
            ..Default::default()
        };

        assert!(wanted(
            &game,
            Some(Span(Duration::from_hours(1))),
            false,
            &config,
            Launcher::Xemu
        )?);

        std::fs::OpenOptions::new()
            .write(true)
            .open(&file)?
            .set_modified(SystemTime::now() - Duration::from_hours(2))?;
        assert!(!wanted(
            &game,
            Some(Span(Duration::from_hours(1))),
            false,
            &config,
            Launcher::Xemu
        )?);
        Ok(())
    }

    #[test]
    fn an_unrepresentably_long_span_does_not_panic() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let save = dir.path().join("slot.sav");
        std::fs::write(&save, "one")?;
        let game = pandora_core::Game {
            name: "Game".to_string(),
            save_path: save,
            files: None,
        };
        let config = Config::default();
        let huge = Span(Duration::MAX);
        assert!(wanted(&game, Some(huge), false, &config, Launcher::Xemu)?);
        Ok(())
    }
}
