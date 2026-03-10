use std::path::PathBuf;

use clap::{Parser, Subcommand, ValueEnum};

#[derive(Parser)]
#[command(name = "pandora", about = "Put your games in Pandora's Box!")]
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
        backup_id: Option<String>,
        #[arg(
            short,
            long,
            help = "Force decryption even if file doesn't end with '.enc'."
        )]
        decrypt: bool,
    },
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
            Launcher::Yuzu => write!(f, "yuzu"),
            Launcher::Torzu => write!(f, "torzu"),
        }
    }
}
