//! The arguments and subcommands the command line understands.
//!
//! The engine knows the launchers and the spans of time; the words that name
//! them on the command line are here, with the command line, so `pandora-core`
//! carries no argument parser of its own.

use clap::builder::{PossibleValue, TypedValueParser};
use clap::error::{ContextKind, ContextValue, ErrorKind};
use clap::{Arg, Command, Error, Parser, Subcommand, ValueEnum};
use pandora_core::cli::{Launcher, Span, all_launchers};
use std::ffi::OsStr;
use std::path::PathBuf;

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
    /// Say yes to prompts, such as restoring or picking the first game.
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
        #[arg(value_parser = Launchers)]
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
        #[arg(value_parser = Launchers)]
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
        #[arg(value_parser = Launchers)]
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
        #[arg(value_parser = Launchers)]
        launcher: Launcher,
        game: String,
        backup_id: String,
    },
    /// Show what is backed up.
    Backups {
        /// Only this launcher. Without one, every launcher with backups is shown.
        #[arg(value_parser = Launchers)]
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
        #[arg(value_parser = Launchers)]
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
        #[arg(value_parser = Launchers)]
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
        #[arg(value_parser = Launchers)]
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
    /// Give games their names, instead of their IDs.
    Titles {
        #[command(subcommand)]
        action: TitlesAction,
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

/// Changes `pandora titles` can make.
#[derive(Subcommand)]
pub enum TitlesAction {
    /// Show every name that is known.
    List {
        /// Output format.
        #[arg(short, long, value_enum, default_value_t = OutputFormat::Text)]
        format: OutputFormat,
    },
    /// Name a game.
    Set {
        /// A launcher and an ID, like `eden:0400486024DEC000`, or a family of
        /// launchers that share their IDs, like `switch:0400486024DEC000`.
        key: String,
        /// The name to show.
        name: String,
    },
    /// Forget a name.
    Unset {
        /// The same launcher and ID that named it.
        key: String,
    },
    /// Read names from a title database made by another program.
    Import {
        /// The file to read, such as `titles.US.en.json` from a Switch title
        /// database.
        file: PathBuf,
        /// Give the names to this launcher, instead of to `switch`.
        #[arg(long, value_parser = Launchers)]
        launcher: Option<Launcher>,
        /// Replace names that are already set.
        #[arg(long)]
        overwrite: bool,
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

/// Reads a launcher's name on the command line.
///
/// The names come from the launchers themselves, so a launcher added to the
/// engine is accepted, and offered in `--help`, without being listed again
/// here.
#[derive(Clone, Copy, Debug)]
pub struct Launchers;

impl TypedValueParser for Launchers {
    type Value = Launcher;

    fn parse_ref(
        &self,
        cmd: &Command,
        arg: Option<&Arg>,
        value: &OsStr,
    ) -> Result<Self::Value, Error> {
        let text = value.to_string_lossy();
        if let Ok(launcher) = text.parse::<Launcher>() {
            return Ok(launcher);
        }

        let mut error = Error::new(ErrorKind::InvalidValue).with_cmd(cmd);
        if let Some(arg) = arg {
            error.insert(
                ContextKind::InvalidArg,
                ContextValue::String(arg.to_string()),
            );
        }
        error.insert(
            ContextKind::InvalidValue,
            ContextValue::String(text.to_string()),
        );
        error.insert(
            ContextKind::ValidValue,
            ContextValue::Strings(
                all_launchers()
                    .iter()
                    .map(|l| l.slug().to_string())
                    .collect(),
            ),
        );
        Err(error)
    }

    fn possible_values(&self) -> Option<Box<dyn Iterator<Item = PossibleValue> + '_>> {
        Some(Box::new(
            all_launchers()
                .into_iter()
                .map(|launcher| PossibleValue::new(launcher.slug())),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::{Cli, Commands};
    use clap::Parser;

    #[test]
    fn the_global_options_are_read() {
        let cli = Cli::try_parse_from([
            "pandora",
            "--config",
            "/tmp/pandora.toml",
            "--backup-dir",
            "/tmp/backups",
            "--no-color",
            "--yes",
            "list",
        ])
        .unwrap();

        assert_eq!(cli.config, Some("/tmp/pandora.toml".into()));
        assert_eq!(cli.backup_dir, Some("/tmp/backups".into()));
        assert!(cli.no_color);
        assert!(cli.yes);
    }

    #[test]
    fn backups_works_without_a_launcher() {
        let cli = Cli::try_parse_from(["pandora", "backups"]).unwrap();
        assert!(matches!(
            cli.command,
            Commands::Backups { launcher: None, .. }
        ));

        let cli = Cli::try_parse_from(["pandora", "backups", "steam"]).unwrap();
        assert!(matches!(
            cli.command,
            Commands::Backups {
                launcher: Some(_),
                ..
            }
        ));
    }

    #[test]
    fn list_has_an_all_flag_that_conflicts_with_a_launcher() {
        let cli = Cli::try_parse_from(["pandora", "list", "--all"]).unwrap();
        assert!(matches!(cli.command, Commands::List { all: true, .. }));

        assert!(Cli::try_parse_from(["pandora", "list", "steam", "--all"]).is_err());
    }

    #[test]
    fn every_launcher_can_be_named_on_the_command_line() {
        use pandora_core::cli::all_launchers;

        for launcher in all_launchers() {
            let cli = Cli::try_parse_from(["pandora", "backup", &launcher.to_string()]).unwrap();
            assert!(
                matches!(cli.command, Commands::Backup { launcher: named, .. } if named == launcher),
                "'{launcher}' was read as something else"
            );
        }
    }

    #[test]
    fn a_launcher_is_read_whatever_the_case() {
        let cli = Cli::try_parse_from(["pandora", "backup", "EDEN"]).unwrap();
        assert!(matches!(
            cli.command,
            Commands::Backup {
                launcher: pandora_core::cli::Launcher::Eden,
                ..
            }
        ));
    }

    #[test]
    fn a_misspelled_launcher_is_refused_with_the_ones_that_work() {
        let Err(error) = Cli::try_parse_from(["pandora", "backup", "enden"]) else {
            panic!("'enden' was accepted as a launcher");
        };

        let text = error.to_string();
        assert!(text.contains("enden"));
        assert!(text.contains("eden"));
    }
}
