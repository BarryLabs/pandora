//! Command-line entry point. Parses arguments, loads configuration, and
//! dispatches to the handler for each subcommand in [`commands`].

mod commands;

use anyhow::{Context, Result};
use clap::Parser;
use pandora::cli::{Cli, Commands};
use pandora::config::Config;

/// Load configuration for commands that depend on it.
///
/// A missing config file means defaults. A malformed one is an error, so that
/// settings are never silently ignored. Commands that don't need configuration
/// (`init`, `config`, `tui`) do not call this.
fn load_config() -> Result<Config> {
    Config::load().context(
        "Could not load configuration. Fix or remove the config file, \
         or run `pandora config` to see its location.",
    )
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Init => commands::init::run(),
        Commands::List {
            launcher,
            format,
            quiet,
        } => commands::list::run(launcher, format, quiet, &load_config()?),
        Commands::Backup {
            launcher,
            game,
            output,
            encrypt,
            keep_plaintext,
            all,
        } => commands::backup::run(
            launcher,
            game,
            output.as_deref(),
            encrypt,
            keep_plaintext,
            all,
            &load_config()?,
        ),
        Commands::Restore {
            launcher,
            game,
            backup_id,
            force,
            decrypt,
            dry_run,
        } => commands::restore::run(
            launcher,
            game,
            backup_id,
            force,
            decrypt,
            dry_run,
            &load_config()?,
        ),
        Commands::Delete {
            launcher,
            game,
            backup_id,
        } => commands::delete::run(launcher, game, backup_id, &load_config()?),
        Commands::Backups {
            launcher,
            game,
            format,
            quiet,
        } => commands::backups::run(launcher, game, format, quiet, &load_config()?),
        Commands::Prune {
            launcher,
            game,
            dry_run,
            format,
            quiet,
        } => commands::prune::run(launcher, game, dry_run, format, quiet, &load_config()?),
        Commands::Config { show } => commands::config::run(show),
        Commands::Status { format, quiet } => commands::status::run(format, quiet, &load_config()?),
        Commands::Tui => pandora::tui::run_tui(),
    }
}
