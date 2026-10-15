use std::path::PathBuf;

use crate::Game;
use crate::config::Config;
use anyhow::Result;
use clap::{Parser, Subcommand, ValueEnum};

/// Command-line interface for Pandora.
#[derive(Parser)]
#[command(
    name = "pandora",
    version,
    about = "Make your games portable with Pandora's Box!"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Clone, Copy, Debug, Default, ValueEnum, PartialEq, Eq)]
pub enum OutputFormat {
    /// Human-readable text output.
    #[default]
    Text,
    /// Machine-readable JSON output.
    Json,
}

/// Available subcommands.
#[derive(Subcommand)]
pub enum Commands {
    /// Create an example configuration file.
    Init,
    /// List detected launchers or games/saves.
    List {
        launcher: Option<Launcher>,
        /// Output format.
        #[arg(short, long, value_enum, default_value_t = OutputFormat::Text)]
        format: OutputFormat,
        /// Suppress informational messages.
        #[arg(short, long)]
        quiet: bool,
    },
    /// Create a backup archive for one or more games.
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
    /// Restore a game from a backup archive.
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
    /// Delete a specific backup archive.
    Delete {
        launcher: Launcher,
        game: String,
        backup_id: String,
    },
    /// List backup archives for one or more games.
    Backups {
        launcher: Launcher,
        game: Option<String>,
        /// Output format.
        #[arg(short, long, value_enum, default_value_t = OutputFormat::Text)]
        format: OutputFormat,
        /// Suppress informational messages.
        #[arg(short, long)]
        quiet: bool,
    },
    /// Remove old backups beyond the configured retention count.
    Prune {
        launcher: Option<Launcher>,
        game: Option<String>,
        /// Actually delete old backups. Without this flag, report what would be removed.
        #[arg(short, long)]
        dry_run: bool,
        /// Output format.
        #[arg(short, long, value_enum, default_value_t = OutputFormat::Text)]
        format: OutputFormat,
        /// Suppress informational messages.
        #[arg(short, long)]
        quiet: bool,
    },
    /// Show the configuration file path and contents.
    Config {
        /// Print the full config file contents.
        #[arg(short, long)]
        show: bool,
    },
    /// Show a summary of detected games, backups, and outdated saves.
    Status {
        /// Output format.
        #[arg(short, long, value_enum, default_value_t = OutputFormat::Text)]
        format: OutputFormat,
        /// Suppress informational messages.
        #[arg(short, long)]
        quiet: bool,
    },
    /// Launch the interactive terminal UI.
    Tui,
}

/// Supported game launchers and emulators.
#[derive(Clone, Copy, Debug, ValueEnum, PartialEq, Eq)]
#[value(rename_all = "lower")]
pub enum Launcher {
    Ares,
    Azahar,
    Cemu,
    Citra,
    Citron,
    Dolphin,
    Duckstation,
    Flycast,
    Lutris,
    Mame,
    Mednafen,
    MelonDS,
    Mesen,
    Mgba,
    Mupen64Plus,
    Nestopia,
    Pcsx2,
    Ppsspp,
    RetroArch,
    Rpcs3,
    SameBoy,
    ScummVm,
    Shadps4,
    Steam,
    Torzu,
    Vita3k,
    Xemu,
    Xenia,
    Yuzu,
}

impl std::fmt::Display for Launcher {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Launcher::Ares => write!(f, "ares"),
            Launcher::Azahar => write!(f, "azahar"),
            Launcher::Cemu => write!(f, "cemu"),
            Launcher::Citra => write!(f, "citra"),
            Launcher::Citron => write!(f, "citron"),
            Launcher::Dolphin => write!(f, "dolphin"),
            Launcher::Duckstation => write!(f, "duckstation"),
            Launcher::Flycast => write!(f, "flycast"),
            Launcher::Lutris => write!(f, "lutris"),
            Launcher::Mame => write!(f, "mame"),
            Launcher::Mednafen => write!(f, "mednafen"),
            Launcher::MelonDS => write!(f, "melonds"),
            Launcher::Mesen => write!(f, "mesen"),
            Launcher::Mgba => write!(f, "mgba"),
            Launcher::Mupen64Plus => write!(f, "mupen64plus"),
            Launcher::Nestopia => write!(f, "nestopia"),
            Launcher::Pcsx2 => write!(f, "pcsx2"),
            Launcher::Ppsspp => write!(f, "ppsspp"),
            Launcher::RetroArch => write!(f, "retroarch"),
            Launcher::Rpcs3 => write!(f, "rpcs3"),
            Launcher::SameBoy => write!(f, "sameboy"),
            Launcher::ScummVm => write!(f, "scummvm"),
            Launcher::Shadps4 => write!(f, "shadps4"),
            Launcher::Steam => write!(f, "steam"),
            Launcher::Torzu => write!(f, "torzu"),
            Launcher::Vita3k => write!(f, "vita3k"),
            Launcher::Xemu => write!(f, "xemu"),
            Launcher::Xenia => write!(f, "xenia"),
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
    /// uses title IDs. Handles both `Switch_<id>` and `<name> [<id>]` formats.
    pub fn raw_id_from_name(self, name: &str) -> Option<&str> {
        if !self.uses_title_db() {
            return None;
        }

        match self {
            Launcher::Yuzu | Launcher::Citron | Launcher::Torzu => {
                name.strip_prefix("Switch_").or_else(|| {
                    name.rsplit_once('[')
                        .and_then(|(_, id)| id.strip_suffix(']'))
                })
            }
            _ => None,
        }
    }

    /// Discover the save directory for this launcher.
    pub fn get_save_location(self, config: Option<&Config>) -> Option<PathBuf> {
        use crate::launchers;
        match self {
            Launcher::Ares => launchers::get_save_location::<launchers::ares::Ares>(config),
            Launcher::Azahar => launchers::get_save_location::<launchers::azahar::Azahar>(config),
            Launcher::Cemu => launchers::get_save_location::<launchers::cemu::Cemu>(config),
            Launcher::Citra => launchers::get_save_location::<launchers::citra::Citra>(config),
            Launcher::Citron => launchers::get_save_location::<launchers::citron::Citron>(config),
            Launcher::Dolphin => {
                launchers::get_save_location::<launchers::dolphin::Dolphin>(config)
            }
            Launcher::Duckstation => {
                launchers::get_save_location::<launchers::duckstation::DuckStation>(config)
            }
            Launcher::Flycast => {
                launchers::get_save_location::<launchers::flycast::Flycast>(config)
            }
            Launcher::Lutris => launchers::get_save_location::<launchers::lutris::Lutris>(config),
            Launcher::Mame => launchers::get_save_location::<launchers::mame::Mame>(config),
            Launcher::Mednafen => {
                launchers::get_save_location::<launchers::mednafen::Mednafen>(config)
            }
            Launcher::MelonDS => {
                launchers::get_save_location::<launchers::melonds::MelonDs>(config)
            }
            Launcher::Mesen => launchers::get_save_location::<launchers::mesen::Mesen>(config),
            Launcher::Mgba => launchers::get_save_location::<launchers::mgba::Mgba>(config),
            Launcher::Mupen64Plus => {
                launchers::get_save_location::<launchers::mupen64plus::Mupen64Plus>(config)
            }
            Launcher::Nestopia => {
                launchers::get_save_location::<launchers::nestopia::Nestopia>(config)
            }
            Launcher::Pcsx2 => launchers::get_save_location::<launchers::pcsx2::Pcsx2>(config),
            Launcher::Ppsspp => launchers::get_save_location::<launchers::ppsspp::Ppsspp>(config),
            Launcher::RetroArch => {
                launchers::get_save_location::<launchers::retroarch::RetroArch>(config)
            }
            Launcher::Rpcs3 => launchers::get_save_location::<launchers::rpcs3::Rpcs3>(config),
            Launcher::SameBoy => {
                launchers::get_save_location::<launchers::sameboy::SameBoy>(config)
            }
            Launcher::ScummVm => {
                launchers::get_save_location::<launchers::scummvm::ScummVm>(config)
            }
            Launcher::Shadps4 => {
                launchers::get_save_location::<launchers::shadps4::Shadps4>(config)
            }
            Launcher::Steam => launchers::get_save_location::<launchers::steam::Steam>(config),
            Launcher::Torzu => launchers::get_save_location::<launchers::torzu::Torzu>(config),
            Launcher::Vita3k => launchers::get_save_location::<launchers::vita3k::Vita3k>(config),
            Launcher::Xemu => launchers::get_save_location::<launchers::xemu::Xemu>(config),
            Launcher::Xenia => launchers::get_save_location::<launchers::xenia::Xenia>(config),
            Launcher::Yuzu => launchers::get_save_location::<launchers::yuzu::Yuzu>(config),
        }
    }

    /// Enumerate individual games/saves for this launcher.
    pub fn find_games(self, config: Option<&Config>) -> Result<Vec<Game>> {
        use crate::launchers;
        match self {
            Launcher::Ares => launchers::find_games::<launchers::ares::Ares>(config),
            Launcher::Azahar => launchers::find_games::<launchers::azahar::Azahar>(config),
            Launcher::Cemu => launchers::find_games::<launchers::cemu::Cemu>(config),
            Launcher::Citra => launchers::find_games::<launchers::citra::Citra>(config),
            Launcher::Citron => launchers::find_games::<launchers::citron::Citron>(config),
            Launcher::Dolphin => launchers::find_games::<launchers::dolphin::Dolphin>(config),
            Launcher::Duckstation => {
                launchers::find_games::<launchers::duckstation::DuckStation>(config)
            }
            Launcher::Flycast => launchers::find_games::<launchers::flycast::Flycast>(config),
            Launcher::Lutris => launchers::find_games::<launchers::lutris::Lutris>(config),
            Launcher::Mame => launchers::find_games::<launchers::mame::Mame>(config),
            Launcher::Mednafen => launchers::find_games::<launchers::mednafen::Mednafen>(config),
            Launcher::MelonDS => launchers::find_games::<launchers::melonds::MelonDs>(config),
            Launcher::Mesen => launchers::find_games::<launchers::mesen::Mesen>(config),
            Launcher::Mgba => launchers::find_games::<launchers::mgba::Mgba>(config),
            Launcher::Mupen64Plus => {
                launchers::find_games::<launchers::mupen64plus::Mupen64Plus>(config)
            }
            Launcher::Nestopia => launchers::find_games::<launchers::nestopia::Nestopia>(config),
            Launcher::Pcsx2 => launchers::find_games::<launchers::pcsx2::Pcsx2>(config),
            Launcher::Ppsspp => launchers::find_games::<launchers::ppsspp::Ppsspp>(config),
            Launcher::RetroArch => launchers::find_games::<launchers::retroarch::RetroArch>(config),
            Launcher::Rpcs3 => launchers::find_games::<launchers::rpcs3::Rpcs3>(config),
            Launcher::SameBoy => launchers::find_games::<launchers::sameboy::SameBoy>(config),
            Launcher::ScummVm => launchers::find_games::<launchers::scummvm::ScummVm>(config),
            Launcher::Shadps4 => launchers::find_games::<launchers::shadps4::Shadps4>(config),
            Launcher::Steam => launchers::find_games::<launchers::steam::Steam>(config),
            Launcher::Torzu => launchers::find_games::<launchers::torzu::Torzu>(config),
            Launcher::Vita3k => launchers::find_games::<launchers::vita3k::Vita3k>(config),
            Launcher::Xemu => launchers::find_games::<launchers::xemu::Xemu>(config),
            Launcher::Xenia => launchers::find_games::<launchers::xenia::Xenia>(config),
            Launcher::Yuzu => launchers::find_games::<launchers::yuzu::Yuzu>(config),
        }
    }
}
