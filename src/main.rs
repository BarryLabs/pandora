mod backup;
mod cli;
mod launchers;
mod models;
mod utils;

use anyhow::Result;
use clap::Parser;
use cli::{Cli, Commands, Launcher};

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::List { launcher } => match launcher {
            Some(Launcher::Citra) => launchers::citra::list_citra()?,
            Some(Launcher::Dolphin) => launchers::dolphin::list_dolphin()?,
            Some(Launcher::Pcsx2) => launchers::pcsx2::list_pcsx2()?,
            Some(Launcher::Steam) => launchers::steam::list_steam()?,
            Some(Launcher::Torzu) => launchers::torzu::list_torzu()?,
            Some(Launcher::Yuzu) => launchers::yuzu::list_yuzu()?,
            None => {
                let mut found = false;

                if let Some(path) = launchers::citra::get_save_location() {
                    println!("citra: {}", path.display());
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
        Commands::Backup { launcher, game } => backup::backup(launcher, &game)?,
        Commands::Restore {
            launcher,
            game,
            backup,
        } => backup::restore(launcher, &game, backup.as_deref())?,
    }

    Ok(())
}
