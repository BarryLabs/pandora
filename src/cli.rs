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
    Steam,
    Yuzu,
    Dolphin,
}

impl std::fmt::Display for Launcher {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Launcher::Steam => write!(f, "steam"),
            Launcher::Yuzu => write!(f, "yuzu"),
            Launcher::Dolphin => write!(f, "dolphin"),
        }
    }
}
