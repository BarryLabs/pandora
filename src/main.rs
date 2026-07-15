use anyhow::{Context, Result, bail};
use clap::{Parser, ValueEnum};
use pandora::Game;
use pandora::cli::{Cli, Commands, Launcher};
use pandora::config::Config;
use std::io::Write;

fn prompt_password(label: &str) -> Result<String> {
    let pass = pandora::crypto::read_password(label)?;
    let pass = pass.trim();
    if pass.is_empty() {
        bail!("Password cannot be empty...");
    }
    Ok(pass.to_string())
}

fn read_game_choice(games: &[Game]) -> Result<&Game> {
    println!("Available games:");
    for (i, g) in games.iter().enumerate() {
        println!("  {}: {}", i + 1, g.name);
    }

    print!("Enter number or name: ");
    std::io::stdout().flush()?;

    let mut input = String::new();
    std::io::stdin().read_line(&mut input)?;
    let input = input.trim();

    if let Some(num) = input
        .parse::<usize>()
        .ok()
        .filter(|n| *n > 0 && *n <= games.len())
    {
        Ok(&games[num - 1])
    } else {
        games
            .iter()
            .find(|g| g.name.eq_ignore_ascii_case(input))
            .with_context(|| format!("Game '{}' not found...", input))
    }
}

fn handle_init() -> Result<()> {
    let config_dir = dirs::config_dir()
        .context("Could not determine config directory...")?
        .join("pandora");
    let config_path = config_dir.join("config.toml");

    if config_path.exists() {
        println!("Config already exists at: {}", config_path.display());
        println!("Delete it first if you want to regenerate.");
        return Ok(());
    }

    std::fs::create_dir_all(&config_dir)?;
    Config::save_example(&config_path)?;
    println!("Created example config at: {}", config_path.display());

    Ok(())
}

fn handle_list(launcher: Option<Launcher>, config: &Config) -> Result<()> {
    if let Some(launcher) = launcher {
        launcher.list_games(Some(config))?;
        return Ok(());
    }

    let mut found = false;
    for launcher in Launcher::value_variants() {
        if let Some(path) = launcher.get_save_location(Some(config)) {
            println!("{}: {}", launcher, path.display());
            found = true;
        }
    }

    if !found {
        println!("No save sources detected on this system...");
    }

    Ok(())
}

fn handle_backup(
    launcher: Launcher,
    game: Option<String>,
    output: Option<&std::path::Path>,
    encrypt: bool,
    keep_plaintext: bool,
    all: bool,
    config: &Config,
) -> Result<()> {
    let password_string = if encrypt {
        Some(prompt_password("Enter encryption password")?)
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
                println!("No games found for {}", launcher);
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

fn handle_restore(
    launcher: Launcher,
    game: String,
    backup_id: Option<String>,
    force: bool,
    decrypt: bool,
    dry_run: bool,
    config: &Config,
) -> Result<()> {
    if !force && !dry_run {
        bail!(
            "Restore will overwrite current saves for '{}'. Use --force to proceed.",
            game
        );
    }

    if dry_run {
        let (backup_file, file_count, is_encrypted, target) =
            pandora::backup::describe_restore(config, launcher, &game, backup_id.as_deref())?;

        println!("Dry-run restore for {} / {}", launcher, game);
        println!("  Target: {}", target.save_path.display());
        println!("  Archive: {}", backup_file.display());
        println!("  Entries: {}", file_count);
        println!("  Encrypted: {}", if is_encrypted { "yes" } else { "no" });
        return Ok(());
    }

    let password_string = if decrypt {
        Some(prompt_password("Enter decryption password")?)
    } else {
        None
    };
    let password = password_string.as_deref();

    pandora::backup::restore(
        config,
        launcher,
        &game,
        backup_id.as_deref(),
        decrypt,
        password,
    )?;

    Ok(())
}

fn handle_delete(
    launcher: Launcher,
    game: String,
    backup_id: String,
    config: &Config,
) -> Result<()> {
    pandora::backup::delete(config, launcher, &game, &backup_id)?;
    println!("Deleted backup '{}' for {} / {}", backup_id, launcher, game);
    Ok(())
}

fn handle_backups(launcher: Launcher, game: Option<String>, config: &Config) -> Result<()> {
    let games: Vec<Game> = match game {
        Some(name) => vec![Game {
            name,
            save_path: std::path::PathBuf::new(),
        }],
        None => launcher.find_games(Some(config))?,
    };

    if games.is_empty() {
        println!("No games found for {}", launcher);
        return Ok(());
    }

    for g in &games {
        let backups = pandora::backup::list_backups(config, launcher, &g.name)?;

        if backups.is_empty() {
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

    Ok(())
}

fn handle_prune(
    launcher: Option<Launcher>,
    game: Option<String>,
    dry_run: bool,
    config: &Config,
) -> Result<()> {
    let retention = config.backup.retention_count.ok_or_else(|| {
        anyhow::anyhow!("Set backup.retention_count in config to enable pruning...")
    })?;

    let targets: Vec<(Launcher, String)> = match (launcher, game) {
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
    };

    if targets.is_empty() {
        println!("No games matched the given filter.");
        return Ok(());
    }

    let mut total_removed = 0;
    for (launcher, game) in targets {
        let removed = pandora::backup::prune(config, launcher, &game, retention, dry_run)?;
        if !removed.is_empty() {
            total_removed += removed.len();
            let action = if dry_run { "Would remove" } else { "Removed" };
            println!(
                "{} / {}: {} {} backups",
                launcher,
                game,
                action,
                removed.len()
            );
            if !dry_run && !removed.is_empty() {
                for id in removed {
                    println!("  - {}", id);
                }
            }
        }
    }

    if total_removed == 0 {
        println!("No backups exceed the retention count of {}.", retention);
    } else {
        let action = if dry_run { "would be" } else { "were" };
        println!(
            "{} backups {} older than the latest {} retained per game.",
            total_removed, action, retention
        );
    }

    Ok(())
}

fn handle_config(show: bool) -> Result<()> {
    let path = Config::path()?;
    println!("Config path: {}", path.display());
    println!(
        "Status: {}",
        if path.exists() { "exists" } else { "not found" }
    );

    if show {
        if path.exists() {
            println!();
            println!("{}", std::fs::read_to_string(&path)?);
        } else {
            println!("No config file to display.");
        }
    }

    Ok(())
}

fn handle_status(config: &Config) -> Result<()> {
    println!("Pandora status");
    println!();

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

        println!(
            "{:<10} {:>3} games  {:>3} backups  {:>3} outdated",
            launcher.to_string(),
            games.len(),
            backup_count,
            outdated
        );
    }

    Ok(())
}

fn human_bytes(size: u64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB"];
    if size == 0 {
        return "0 B".to_string();
    }
    let exp = (size as f64).log(1024.0).min(UNITS.len() as f64 - 1.0) as usize;
    let value = size as f64 / 1024_f64.powi(exp as i32);
    if exp == 0 {
        format!("{} {}", size, UNITS[0])
    } else {
        format!("{:.1} {}", value, UNITS[exp])
    }
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let config = Config::load().unwrap_or_default();

    match cli.command {
        Commands::Init => handle_init(),
        Commands::List { launcher } => handle_list(launcher, &config),
        Commands::Backup {
            launcher,
            game,
            output,
            encrypt,
            keep_plaintext,
            all,
        } => handle_backup(
            launcher,
            game,
            output.as_deref(),
            encrypt,
            keep_plaintext,
            all,
            &config,
        ),
        Commands::Restore {
            launcher,
            game,
            backup_id,
            force,
            decrypt,
            dry_run,
        } => handle_restore(launcher, game, backup_id, force, decrypt, dry_run, &config),
        Commands::Delete {
            launcher,
            game,
            backup_id,
        } => handle_delete(launcher, game, backup_id, &config),
        Commands::Backups { launcher, game } => handle_backups(launcher, game, &config),
        Commands::Prune {
            launcher,
            game,
            dry_run,
        } => handle_prune(launcher, game, dry_run, &config),
        Commands::Config { show } => handle_config(show),
        Commands::Status => handle_status(&config),
        Commands::Tui => pandora::tui::run_tui(),
    }
}
