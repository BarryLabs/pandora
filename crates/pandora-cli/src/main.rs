//! Command-line entry point. Parses arguments, loads configuration, and
//! dispatches to the handler for each subcommand in [`commands`].

mod args;
mod commands;

use crate::args::{Cli, Commands, ConfigAction, TitlesAction};
use anyhow::{Context, Result};
use clap::Parser;
use pandora_core::config::Config;
use std::path::Path;

/// The exit codes Pandora uses.
pub mod code {
    /// Everything went well.
    pub const OK: i32 = 0;
    /// Something went wrong.
    pub const ERROR: i32 = 1;
    /// Something was not found.
    pub const NOT_FOUND: i32 = 2;
    /// Something is broken.
    pub const CORRUPT: i32 = 3;
}

fn main() {
    let code = match run() {
        Ok(()) => code::OK,
        Err(e) => {
            eprintln!("Error: {e:#}");
            code_for(&e)
        }
    };

    std::process::exit(code);
}

/// The exit code for an error.
fn code_for(error: &anyhow::Error) -> i32 {
    if is_kind::<pandora_core::error::NotFound>(error) {
        code::NOT_FOUND
    } else if is_kind::<pandora_core::error::Corrupt>(error) {
        code::CORRUPT
    } else {
        code::ERROR
    }
}

/// True when the error is, or leads to, an error of this kind.
fn is_kind<E: std::error::Error + 'static>(error: &anyhow::Error) -> bool {
    error
        .chain()
        .any(<dyn std::error::Error + 'static>::is::<E>)
}

/// Load the settings file.
///
/// A missing file means defaults, but a broken one is an error, so settings
/// are never silently ignored.
fn load_config(
    config_path: Option<&Path>,
    backup_dir: Option<&Path>,
    no_color: bool,
) -> Result<Config> {
    let mut config = match config_path {
        Some(path) => Config::from_file(path).with_context(|| {
            format!(
                "Could not load the settings file {}. Fix it, or remove it to use the defaults...",
                path.display()
            )
        })?,
        None => Config::load().context(
            "Could not load configuration. Fix or remove the config file, \
         or run `pandora config` to see its location.",
        )?,
    };

    if let Some(dir) = backup_dir {
        config.paths.backup_dir = Some(dir.to_path_buf());
    }
    if no_color {
        config.ui.no_color = true;
    }

    Ok(config)
}

fn run() -> Result<()> {
    let cli = Cli::parse();
    let Cli {
        config: config_path,
        backup_dir,
        yes,
        no_color,
        command,
    } = cli;

    let configured_no_color =
        load_config(config_path.as_deref(), None, false).is_ok_and(|c| c.ui.no_color);
    commands::style::init(no_color || configured_no_color);

    let settings = || load_config(config_path.as_deref(), backup_dir.as_deref(), no_color);

    match command {
        Commands::Init => commands::init::run(),
        Commands::List {
            launcher,
            all,
            format,
            quiet,
        } => commands::list::run(launcher, all, format, quiet, &settings()?),
        Commands::Backup {
            launcher,
            game,
            output,
            encrypt,
            keep_plaintext,
            all,
            since,
            only_outdated,
        } => commands::backup::run(
            launcher,
            game,
            output.as_deref(),
            encrypt,
            keep_plaintext,
            commands::backup::Scope {
                all,
                since,
                only_outdated,
            },
            &settings()?,
        ),
        Commands::Restore {
            launcher,
            game,
            backup_id,
            force,
            decrypt,
            dry_run,
            to,
        } => commands::restore::run(
            launcher,
            &game,
            backup_id.as_deref(),
            commands::restore::Options {
                force: force || yes,
                decrypt,
                dry_run,
                to: to.as_deref(),
            },
            &settings()?,
        ),
        Commands::Delete {
            launcher,
            game,
            backup_id,
        } => commands::delete::run(launcher, &game, &backup_id, &settings()?),
        Commands::Backups {
            launcher,
            game,
            format,
            quiet,
        } => commands::backups::run(launcher, game, format, quiet, &settings()?),
        Commands::Prune {
            launcher,
            game,
            dry_run,
            format,
            quiet,
        } => commands::prune::run(launcher, game, dry_run, format, quiet, &settings()?),
        Commands::Verify {
            launcher,
            game,
            format,
            quiet,
        } => commands::verify::run(launcher, game.as_deref(), format, quiet, &settings()?),
        Commands::Diff {
            launcher,
            game,
            format,
        } => commands::diff::run(launcher, &game, format, &settings()?),
        Commands::Export { file } => commands::transfer::export(&file, &settings()?),
        Commands::Import { file } => commands::transfer::import(&file, &settings()?),
        Commands::Config { show, action } => run_config(config_path.as_deref(), show, action),
        Commands::Titles { action } => run_titles(config_path.as_deref(), &action),
        Commands::Status { format, quiet } => commands::status::run(format, quiet, &settings()?),
    }
}

/// The title name commands. The names live beside the settings file, so that
/// is where they are looked for, whether or not the file itself is there.
fn run_titles(config_path: Option<&Path>, action: &TitlesAction) -> Result<()> {
    let path = match config_path {
        Some(path) => path.to_path_buf(),
        None => Config::path()?,
    };

    commands::titles::run(&path, action)
}

/// The settings commands.
fn run_config(config_path: Option<&Path>, show: bool, action: Option<ConfigAction>) -> Result<()> {
    let path = match config_path {
        Some(path) => path.to_path_buf(),
        None => Config::path()?,
    };

    match action {
        Some(ConfigAction::Set { key, value }) => commands::config::set(&path, &key, &value),
        Some(ConfigAction::Get { key }) => commands::config::get(&path, &key),
        Some(ConfigAction::Unset { key }) => commands::config::unset(&path, &key),
        None => commands::config::run(show),
    }
}
