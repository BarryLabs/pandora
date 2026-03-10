use anyhow::Result;
use clap::Parser;
use cli::{Cli, Commands, Launcher};

use pandora::cli;
use pandora::launchers;

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Init => {
            let config_path = dirs::config_dir().unwrap().join("pandora/config.toml");

            Config::save_example(&config_path)?;
            println!("Created example config at: {}...", config_path.display());
            println!("Edit this file to customize your paths and settings.");
        }
        Commands::List { launcher } => match launcher {
            Some(Launcher::Cemu) => launchers::cemu::list_cemu()?,
            Some(Launcher::Citra) => launchers::citra::list_citra()?,
            Some(Launcher::Citron) => launchers::citron::list_citron()?,
            Some(Launcher::Dolphin) => launchers::dolphin::list_dolphin()?,
            Some(Launcher::Pcsx2) => launchers::pcsx2::list_pcsx2()?,
            Some(Launcher::Shadps4) => launchers::shadps4::list_shadps4()?,
            Some(Launcher::Steam) => launchers::steam::list_steam()?,
            Some(Launcher::Torzu) => launchers::torzu::list_torzu()?,
            Some(Launcher::Yuzu) => launchers::yuzu::list_yuzu()?,
            None => {
                let mut found = false;

                if let Some(path) = launchers::cemu::get_save_location() {
                    println!("cemu: {}", path.display());
                    found = true;
                }

                if let Some(path) = launchers::citra::get_save_location() {
                    println!("citra: {}", path.display());
                    found = true;
                }

                if let Some(path) = launchers::citron::get_save_location() {
                    println!("citron: {}", path.display());
                    found = true;
                }

                if let Some(path) = launchers::dolphin::get_save_location() {
                    println!("dolphin: {}", path.display());
                    found = true;
                }

                if let Some(path) = launchers::pcsx2::get_save_location() {
                    println!("pcsx2: {}", path.display());
                    found = true;
                }

                if let Some(path) = launchers::shadps4::get_save_location() {
                    println!("shadps4: {}", path.display());
                    found = true;
                }

                if let Some(path) = launchers::steam::get_save_location() {
                    println!("steam: {}", path.display());
                    found = true;
                }

                if let Some(path) = launchers::torzu::get_save_location() {
                    println!("torzu: {}", path.display());
                    found = true;
                }

                if let Some(path) = launchers::yuzu::get_save_location() {
                    println!("yuzu: {}", path.display());
                    found = true;
                }

                if !found {
                    println!("No save sources detected on this system.");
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
                let games = match launcher {
                    Launcher::Cemu => pandora::launchers::cemu::find_cemu_games()?,
                    Launcher::Citra => pandora::launchers::citra::find_citra_games()?,
                    Launcher::Citron => pandora::launchers::citron::find_citron_games()?,
                    Launcher::Dolphin => pandora::launchers::dolphin::find_dolphin_games()?,
                    Launcher::Pcsx2 => pandora::launchers::pcsx2::find_pcsx2_games()?,
                    Launcher::Shadps4 => pandora::launchers::shadps4::find_shadps4_games()?,
                    Launcher::Steam => pandora::launchers::steam::find_steam_games()?,
                    Launcher::Torzu => pandora::launchers::torzu::find_torzu_games()?,
                    Launcher::Yuzu => pandora::launchers::yuzu::find_yuzu_games()?,
                };

                println!("Found {} games for {}", games.len(), launcher);
                for g in &games {
                    println!("  - {}", g.name);
                    pandora::backup::backup(launcher, &g.name, encrypt, keep_plaintext, password)?;
                }
            } else if let Some(game_name) = game {
                pandora::backup::backup(launcher, &game_name, encrypt, keep_plaintext, password)?;
            } else {
                let games = match launcher {
                    Launcher::Cemu => pandora::launchers::cemu::find_cemu_games()?,
                    Launcher::Citra => pandora::launchers::citra::find_citra_games()?,
                    Launcher::Citron => pandora::launchers::citron::find_citron_games()?,
                    Launcher::Dolphin => pandora::launchers::dolphin::find_dolphin_games()?,
                    Launcher::Pcsx2 => pandora::launchers::pcsx2::find_pcsx2_games()?,
                    Launcher::Shadps4 => pandora::launchers::shadps4::find_shadps4_games()?,
                    Launcher::Steam => pandora::launchers::steam::find_steam_games()?,
                    Launcher::Torzu => pandora::launchers::torzu::find_torzu_games()?,
                    Launcher::Yuzu => pandora::launchers::yuzu::find_yuzu_games()?,
                };

                if games.is_empty() {
                    println!("No games found for {}...", launcher);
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

            pandora::backup::restore(launcher, &game, backup_id.as_deref(), decrypt, password)?;
        }
        Commands::Tui => {
            pandora::tui::run_tui()?;
        }
    }

    Ok(())
}
