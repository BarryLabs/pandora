use std::path::PathBuf;

use crate::Game;
use crate::config::Config;
use anyhow::Result;
use clap::{Parser, Subcommand, ValueEnum};

#[derive(Parser)]
#[command(
    name = "pandora",
    about = "Make your games portable with Pandora's Box!"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    Init,
    List {
        launcher: Option<Launcher>,
    },
    Backup {
        launcher: Launcher,
        game: Option<String>,
        /// Override the backup output path. If given a directory (or a path with no
        /// extension), a timestamped archive is written inside. Otherwise the path is
        /// used as the archive file name.
        #[arg(short, long)]
        output: Option<PathBuf>,
        #[arg(short = 'e', long)]
        encrypt: bool,
        #[arg(short = 'k', long, requires = "encrypt")]
        keep_plaintext: bool,
        #[arg(short = 'a', long, group = "backup_scope")]
        all: bool,
    },
    Restore {
        launcher: Launcher,
        game: String,
        #[arg(help = "Backup timestamp/ID to restore. Defaults to the most recent backup.")]
        backup_id: Option<String>,
        /// Skip the overwrite confirmation prompt.
        #[arg(short, long)]
        force: bool,
        #[arg(
            short,
            long,
            help = "Force decryption even if file doesn't end with '.enc'."
        )]
        decrypt: bool,
        /// Show what would be restored without writing anything.
        #[arg(long)]
        dry_run: bool,
    },
    Delete {
        launcher: Launcher,
        game: String,
        backup_id: String,
    },
    Backups {
        launcher: Launcher,
        game: Option<String>,
    },
    Prune {
        launcher: Option<Launcher>,
        game: Option<String>,
        /// Actually delete old backups. Without this flag, report what would be removed.
        #[arg(short, long)]
        dry_run: bool,
    },
    Config {
        /// Print the full config file contents.
        #[arg(short, long)]
        show: bool,
    },
    Status,
    Tui,
}

#[derive(Clone, Copy, Debug, ValueEnum, PartialEq, Eq)]
pub enum Launcher {
    Cemu,
    Citra,
    Citron,
    Dolphin,
    Pcsx2,
    Shadps4,
    Steam,
    Torzu,
    Yuzu,
}

impl std::fmt::Display for Launcher {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Launcher::Cemu => write!(f, "cemu"),
            Launcher::Citra => write!(f, "citra"),
            Launcher::Citron => write!(f, "citron"),
            Launcher::Dolphin => write!(f, "dolphin"),
            Launcher::Pcsx2 => write!(f, "pcsx2"),
            Launcher::Shadps4 => write!(f, "shadps4"),
            Launcher::Steam => write!(f, "steam"),
            Launcher::Torzu => write!(f, "torzu"),
            Launcher::Yuzu => write!(f, "yuzu"),
        }
    }
}

impl Launcher {
    /// True if this launcher typically uses technical IDs for game folders
    /// and benefits from a title database mapping.
    pub fn uses_title_db(self) -> bool {
        matches!(self, Launcher::Yuzu | Launcher::Citron | Launcher::Torzu)
    }

    /// Extract the raw ID portion of a generated game name, if this launcher
    /// uses title IDs.
    pub fn raw_id_from_name(self, name: &str) -> Option<&str> {
        if !self.uses_title_db() {
            return None;
        }

        match self {
            Launcher::Yuzu | Launcher::Citron | Launcher::Torzu => name.strip_prefix("Switch_"),
            _ => None,
        }
    }

    /// Discover the save directory for this launcher.
    pub fn get_save_location(self, config: Option<&Config>) -> Option<PathBuf> {
        use crate::launchers;
        match self {
            Launcher::Cemu => launchers::get_save_location::<launchers::cemu::Cemu>(config),
            Launcher::Citra => launchers::get_save_location::<launchers::citra::Citra>(config),
            Launcher::Citron => launchers::get_save_location::<launchers::citron::Citron>(config),
            Launcher::Dolphin => {
                launchers::get_save_location::<launchers::dolphin::Dolphin>(config)
            }
            Launcher::Pcsx2 => launchers::get_save_location::<launchers::pcsx2::Pcsx2>(config),
            Launcher::Shadps4 => {
                launchers::get_save_location::<launchers::shadps4::Shadps4>(config)
            }
            Launcher::Steam => launchers::get_save_location::<launchers::steam::Steam>(config),
            Launcher::Torzu => launchers::get_save_location::<launchers::torzu::Torzu>(config),
            Launcher::Yuzu => launchers::get_save_location::<launchers::yuzu::Yuzu>(config),
        }
    }

    /// Enumerate individual games/saves for this launcher.
    pub fn find_games(self, config: Option<&Config>) -> Result<Vec<Game>> {
        use crate::launchers;
        match self {
            Launcher::Cemu => launchers::find_games::<launchers::cemu::Cemu>(config),
            Launcher::Citra => launchers::find_games::<launchers::citra::Citra>(config),
            Launcher::Citron => launchers::find_games::<launchers::citron::Citron>(config),
            Launcher::Dolphin => launchers::find_games::<launchers::dolphin::Dolphin>(config),
            Launcher::Pcsx2 => launchers::find_games::<launchers::pcsx2::Pcsx2>(config),
            Launcher::Shadps4 => launchers::find_games::<launchers::shadps4::Shadps4>(config),
            Launcher::Steam => launchers::find_games::<launchers::steam::Steam>(config),
            Launcher::Torzu => launchers::find_games::<launchers::torzu::Torzu>(config),
            Launcher::Yuzu => launchers::find_games::<launchers::yuzu::Yuzu>(config),
        }
    }

    /// Print the discovered games/saves for this launcher.
    pub fn list_games(self, config: Option<&Config>) -> Result<()> {
        use crate::launchers;
        match self {
            Launcher::Cemu => launchers::list_games::<launchers::cemu::Cemu>(config),
            Launcher::Citra => launchers::list_games::<launchers::citra::Citra>(config),
            Launcher::Citron => launchers::list_games::<launchers::citron::Citron>(config),
            Launcher::Dolphin => launchers::list_games::<launchers::dolphin::Dolphin>(config),
            Launcher::Pcsx2 => launchers::list_games::<launchers::pcsx2::Pcsx2>(config),
            Launcher::Shadps4 => launchers::list_games::<launchers::shadps4::Shadps4>(config),
            Launcher::Steam => launchers::steam::list_steam(config),
            Launcher::Torzu => launchers::list_games::<launchers::torzu::Torzu>(config),
            Launcher::Yuzu => launchers::list_games::<launchers::yuzu::Yuzu>(config),
        }
    }
}
