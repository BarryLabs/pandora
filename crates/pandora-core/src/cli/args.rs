//! The arguments and subcommands the command line understands.

use super::{Launcher, Parser, PathBuf, Span, Subcommand, ValueEnum};

/// Command-line interface for Pandora.
#[derive(Parser)]
#[command(
    name = "pandora",
    version,
    about = "Keep your game saves safe, and move them anywhere."
)]
pub struct Cli {
    /// Use a different settings file.
    #[arg(long, global = true, value_name = "PATH")]
    pub config: Option<PathBuf>,
    /// Keep the backups here.
    #[arg(long, global = true, value_name = "PATH")]
    pub backup_dir: Option<PathBuf>,
    /// Say yes to everything, so nothing asks.
    #[arg(short = 'y', long, global = true)]
    pub yes: bool,
    /// Do not use colour.
    #[arg(long, global = true)]
    pub no_color: bool,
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
    /// Write a starter settings file.
    Init,
    /// Show what Pandora found.
    List {
        launcher: Option<Launcher>,
        /// Show every supported launcher, with whether each one was found.
        #[arg(short, long, conflicts_with = "launcher")]
        all: bool,
        /// How to print the list.
        #[arg(short, long, value_enum, default_value_t = OutputFormat::Text)]
        format: OutputFormat,
        /// Hide the extra messages.
        #[arg(short, long)]
        quiet: bool,
    },
    /// Back up a game.
    Backup {
        launcher: Launcher,
        game: Option<String>,
        /// Where to write the backup. A folder gets a timestamped file inside it.
        #[arg(short, long)]
        output: Option<PathBuf>,
        /// Lock the backup with a password.
        #[arg(short = 'e', long)]
        encrypt: bool,
        /// Keep the unlocked copy as well. Only makes sense with a locked backup.
        #[arg(short = 'k', long)]
        keep_plaintext: bool,
        /// Back up every game, without asking.
        #[arg(short = 'a', long, group = "backup_scope")]
        all: bool,
        /// Only back up games whose saves changed in the last few days.
        ///
        /// A number of days, or a span like `12h` or `2w`.
        #[arg(long, value_name = "WHEN")]
        since: Option<Span>,
        /// Only back up games that changed since their last backup.
        #[arg(long)]
        only_outdated: bool,
    },
    /// Put a backup back.
    Restore {
        launcher: Launcher,
        game: String,
        #[arg(help = "Backup timestamp/ID to restore. Defaults to the most recent backup.")]
        backup_id: Option<String>,
        /// Do it without asking.
        #[arg(short, long)]
        force: bool,
        /// The backup is locked with a password.
        #[arg(short, long)]
        decrypt: bool,
        /// Show what would happen, and change nothing.
        #[arg(long)]
        dry_run: bool,
        /// Put the saves here, instead of where they belong.
        #[arg(long, value_name = "PATH")]
        to: Option<PathBuf>,
    },
    /// Remove one backup.
    Delete {
        launcher: Launcher,
        game: String,
        backup_id: String,
    },
    /// Show what is backed up.
    Backups {
        /// Only this launcher. Without one, every launcher with backups is shown.
        launcher: Option<Launcher>,
        game: Option<String>,
        /// Output format.
        #[arg(short, long, value_enum, default_value_t = OutputFormat::Text)]
        format: OutputFormat,
        /// Suppress informational messages.
        #[arg(short, long)]
        quiet: bool,
    },
    /// Remove the oldest backups.
    Prune {
        launcher: Option<Launcher>,
        game: Option<String>,
        /// Show what would go, and remove nothing.
        #[arg(short, long)]
        dry_run: bool,
        /// Output format.
        #[arg(short, long, value_enum, default_value_t = OutputFormat::Text)]
        format: OutputFormat,
        /// Suppress informational messages.
        #[arg(short, long)]
        quiet: bool,
    },
    /// Check that the backups are still good.
    Verify {
        launcher: Option<Launcher>,
        game: Option<String>,
        /// Output format.
        #[arg(short, long, value_enum, default_value_t = OutputFormat::Text)]
        format: OutputFormat,
        /// Suppress informational messages.
        #[arg(short, long)]
        quiet: bool,
    },
    /// Show what changed since the last backup.
    Diff {
        launcher: Launcher,
        game: String,
        /// Output format.
        #[arg(short, long, value_enum, default_value_t = OutputFormat::Text)]
        format: OutputFormat,
    },
    /// Pack every backup into one file, to move to another machine.
    Export {
        /// The file to write.
        file: PathBuf,
    },
    /// Unpack a file made by `pandora export`.
    Import {
        /// The file to read.
        file: PathBuf,
    },
    /// Show the settings file.
    Config {
        /// Print the whole file.
        #[arg(short, long)]
        show: bool,
        /// Change a setting.
        #[command(subcommand)]
        action: Option<ConfigAction>,
    },
    /// Show a summary of your games and backups.
    Status {
        /// Output format.
        #[arg(short, long, value_enum, default_value_t = OutputFormat::Text)]
        format: OutputFormat,
        /// Suppress informational messages.
        #[arg(short, long)]
        quiet: bool,
    },
}

/// Changes to the settings file.
#[derive(Subcommand)]
pub enum ConfigAction {
    /// Change a setting.
    Set {
        /// The setting, such as `backup.retention_count`.
        key: String,
        /// The new value.
        value: String,
    },
    /// Show one setting.
    Get {
        /// The setting, such as `backup.retention_count`.
        key: String,
    },
    /// Remove a setting.
    Unset {
        /// The setting, such as `backup.retention_count`.
        key: String,
    },
}
