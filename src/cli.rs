use clap::{Parser, Subcommand, ValueEnum};

#[derive(Parser)]
#[command(name = "pandora", about = "Put your games in Pandora's Box!")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    List {
        launcher: Option<Launcher>,
    },
    Backup {
        launcher: Launcher,
        game: String,
    },
    Restore {
        launcher: Launcher,
        game: String,
        #[arg(short, long)]
        backup: Option<String>,
    },
}

#[derive(Clone, Copy, Debug, ValueEnum)]
pub enum Launcher {
    Citra,
    Dolphin,
    Pcsx2,
    Steam,
    Torzu,
    Yuzu,
}

impl std::fmt::Display for Launcher {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Launcher::Citra => write!(f, "citra"),
            Launcher::Dolphin => write!(f, "dolphin"),
            Launcher::Pcsx2 => write!(f, "pcsx2"),
            Launcher::Steam => write!(f, "steam"),
            Launcher::Yuzu => write!(f, "yuzu"),
            Launcher::Torzu => write!(f, "torzu"),
        }
    }
}
