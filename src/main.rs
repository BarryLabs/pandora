use anyhow::{Context, Result};
use clap::Parser;
use pandora::cli::{Cli, Commands, Launcher};
use pandora::config::Config;
use pandora::launchers;

fn main() -> Result<()> {
    let cli = Cli::parse();
    let config = Config::load().unwrap_or_default();

    match cli.command {
        Commands::Init => {
            let config_dir = dirs::config_dir()
                .context("Could not determine config directory...")?
                .join("pandora");
            let config_path = config_dir.join("config.toml");

            if config_path.exists() {
                println!("Config already exists at: {}", config_path.display());
                println!("Delete it first if you want to regenerate.");
                return Ok(());
            }

            if !config_dir.exists() {
                std::fs::create_dir_all(&config_dir)?;
            }

            Config::save_example(&config_path)?;
            println!("Created example config at: {}", config_path.display());
            println!("Edit this file to customize your paths and settings.");
        }

        Commands::List { launcher } => match launcher {
            Some(Launcher::Cemu) => launchers::cemu::list_cemu(Some(&config))?,
            Some(Launcher::Citra) => launchers::citra::list_citra(Some(&config))?,
            Some(Launcher::Citron) => launchers::citron::list_citron(Some(&config))?,
            Some(Launcher::Dolphin) => launchers::dolphin::list_dolphin(Some(&config))?,
            Some(Launcher::Pcsx2) => launchers::pcsx2::list_pcsx2(Some(&config))?,
            Some(Launcher::Shadps4) => launchers::shadps4::list_shadps4(Some(&config))?,
            Some(Launcher::Steam) => launchers::steam::list_steam()?,
            Some(Launcher::Torzu) => launchers::torzu::list_torzu(Some(&config))?,
            Some(Launcher::Yuzu) => launchers::yuzu::list_yuzu(Some(&config))?,
            None => {
                let mut found = false;

                if let Some(path) = launchers::cemu::get_save_location(Some(&config)) {
                    println!("cemu: {}", path.display());
                    found = true;
                }
                if let Some(path) = launchers::citra::get_save_location(Some(&config)) {
                    println!("citra: {}", path.display());
                    found = true;
                }
                if let Some(path) = launchers::citron::get_save_location(Some(&config)) {
                    println!("citron: {}", path.display());
                    found = true;
                }
                if let Some(path) = launchers::dolphin::get_save_location(Some(&config)) {
                    println!("dolphin: {}", path.display());
                    found = true;
                }
                if let Some(path) = launchers::pcsx2::get_save_location(Some(&config)) {
                    println!("pcsx2: {}", path.display());
                    found = true;
                }
                if let Some(path) = launchers::shadps4::get_save_location(Some(&config)) {
                    println!("shadps4: {}", path.display());
                    found = true;
                }
                if let Some(path) = launchers::steam::get_save_location() {
                    println!("steam: {}", path.display());
                    found = true;
                }
                if let Some(path) = launchers::torzu::get_save_location(Some(&config)) {
                    println!("torzu: {}", path.display());
                    found = true;
                }
                if let Some(path) = launchers::yuzu::get_save_location(Some(&config)) {
                    println!("yuzu: {}", path.display());
                    found = true;
                }

                if !found {
                    println!("No save sources detected on this system...");
                }
            }
        },

        Commands::Backup {
            launcher,
            game,
            output: _,
            encrypt,
            keep_plaintext,
            all,
        } => {
            let password_string = if encrypt {
                use std::io::{self, Write};
                print!("Enter encryption password: ");
                io::stdout().flush()?;
                let mut pass = String::new();
                io::stdin().read_line(&mut pass)?;
                let pass = pass.trim();
                if pass.is_empty() {
                    anyhow::bail!("Password cannot be empty...");
                }
                Some(pass.to_string())
            } else {
                None
            };
            let password = password_string.as_deref();

            if all {
                let games = pandora::backup::find_games(&config, launcher)?;
                println!("Found {} games for {}", games.len(), launcher);

                for g in &games {
                    println!("  - {}", g.name);
                    pandora::backup::backup(
                        &config,
                        launcher,
                        &g.name,
                        encrypt,
                        keep_plaintext,
                        password,
                    )?;
                }
            } else if let Some(game_name) = game {
                pandora::backup::backup(
                    &config,
                    launcher,
                    &game_name,
                    encrypt,
                    keep_plaintext,
                    password,
                )?;
            } else {
                let games = pandora::backup::find_games(&config, launcher)?;

                if games.is_empty() {
                    println!("No games found for {}", launcher);
                    return Ok(());
                }

                println!("Available games for {}:", launcher);
                for (i, g) in games.iter().enumerate() {
                    println!("  {}: {}", i + 1, g.name);
                }

                use std::io::{self, Write};
                print!("Enter number or name: ");
                io::stdout().flush()?;

                let mut input = String::new();
                io::stdin().read_line(&mut input)?;
                let input = input.trim();

                let selected = if let Ok(num) = input.parse::<usize>() {
                    games
                        .get(num - 1)
                        .ok_or_else(|| anyhow::anyhow!("Invalid selection..."))?
                } else {
                    games
                        .iter()
                        .find(|g| g.name.eq_ignore_ascii_case(input))
                        .ok_or_else(|| anyhow::anyhow!("Game '{}' not found...", input))?
                };

                pandora::backup::backup(
                    &config,
                    launcher,
                    &selected.name,
                    encrypt,
                    keep_plaintext,
                    password,
                )?;
            }
        }

        Commands::Restore {
            launcher,
            game,
            backup_id,
            decrypt,
        } => {
            let password_string = if decrypt {
                use std::io::{self, Write};
                print!("Enter decryption password: ");
                io::stdout().flush()?;
                let mut pass = String::new();
                io::stdin().read_line(&mut pass)?;
                let pass = pass.trim();
                if pass.is_empty() {
                    anyhow::bail!("Password cannot be empty...");
                }
                Some(pass.to_string())
            } else {
                None
            };
            let password = password_string.as_deref();

            pandora::backup::restore(
                &config,
                launcher,
                &game,
                backup_id.as_deref(),
                decrypt,
                password,
            )?;
        }

        Commands::Tui => {
            pandora::tui::run_tui()?;
        }
    }

    Ok(())
}
