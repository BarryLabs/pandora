use super::shared::print_json;
use super::style;
use anyhow::Result;
use clap::ValueEnum;
use pandora_core::cli::{Launcher, OutputFormat};
use pandora_core::config::Config;
use pandora_core::launchers::Presence;
use serde::Serialize;
use std::path::PathBuf;

#[derive(Serialize)]
struct ListedLauncher {
    launcher: String,
    /// One of `found`, `broken`, `needs_setup`, `not_found`.
    state: &'static str,
    /// Where the saves are, when they were found.
    save_location: Option<PathBuf>,
    /// The folder that was given but is not valid, when there is one.
    given_path: Option<PathBuf>,
    /// The places that were looked at, when nothing was found.
    checked: Vec<PathBuf>,
    /// How many games were found there, when the launcher was found.
    games: Option<usize>,
}

#[derive(Serialize)]
struct ListedGame {
    name: String,
    save_path: PathBuf,
    kind: &'static str,
}

/// List the games of one launcher, every supported launcher with `--all`, or
/// the launchers that were found.
pub fn run(
    launcher: Option<Launcher>,
    all: bool,
    format: OutputFormat,
    quiet: bool,
    config: &Config,
) -> Result<()> {
    if let Some(launcher) = launcher {
        return one_launcher(launcher, format, quiet, config);
    }

    let rows: Vec<ListedLauncher> = Launcher::value_variants()
        .iter()
        .map(|l| describe(*l, config))
        .filter(|row| all || row.state == "found")
        .collect();

    match format {
        OutputFormat::Json => print_json(&rows)?,
        OutputFormat::Text => print_table(&rows, all, quiet),
    }

    Ok(())
}

/// Describe one launcher in the form the table and JSON both use.
fn describe(launcher: Launcher, config: &Config) -> ListedLauncher {
    let name = launcher.to_string();
    match launcher.presence(Some(config)) {
        Presence::Found { location } => {
            let games = launcher.find_games(Some(config)).map(|g| g.len()).ok();
            ListedLauncher {
                launcher: name,
                state: "found",
                save_location: Some(location),
                given_path: None,
                checked: Vec::new(),
                games,
            }
        }
        Presence::Broken { given } => ListedLauncher {
            launcher: name,
            state: "broken",
            save_location: None,
            given_path: Some(given),
            checked: Vec::new(),
            games: None,
        },
        Presence::NeedsSetup => ListedLauncher {
            launcher: name,
            state: "needs_setup",
            save_location: None,
            given_path: None,
            checked: Vec::new(),
            games: None,
        },
        Presence::NotFound { checked } => ListedLauncher {
            launcher: name,
            state: "not_found",
            save_location: None,
            given_path: None,
            checked,
            games: None,
        },
    }
}

/// The text table: one line per launcher, with the state and what to do.
fn print_table(rows: &[ListedLauncher], all: bool, quiet: bool) {
    if rows.is_empty() {
        if !quiet {
            println!("No supported launchers were found on this machine.");
            println!(
                "Run {} to see every supported launcher and where Pandora looks.",
                style::heading("pandora list --all")
            );
        }
        return;
    }

    let table: Vec<Vec<String>> = rows
        .iter()
        .map(|row| vec![row.launcher.clone(), state_cell(row), detail_cell(row)])
        .collect();
    print!("{}", style::table(&["LAUNCHER", "STATE", "DETAIL"], &table));

    if all && !quiet {
        println!();
        println!(
            "{}",
            style::muted(
                "Point a launcher at its saves with its environment variable (shown by `pandora list <launcher>`), or with paths.<launcher> in the settings file."
            )
        );
    }
}

/// The state, coloured by how good it is.
fn state_cell(row: &ListedLauncher) -> String {
    match row.state {
        "found" => style::good(
            &row.games
                .map_or_else(|| "found".to_string(), |count| format!("found ({count})")),
        ),
        "broken" => style::bad("broken"),
        "needs_setup" => style::warn("needs setup"),
        _ => style::muted("not found"),
    }
}

/// What the user needs to know: where it is, or what to do.
fn detail_cell(row: &ListedLauncher) -> String {
    match row.state {
        "found" => row
            .save_location
            .as_ref()
            .map(|p| p.display().to_string())
            .unwrap_or_default(),
        "broken" => format!(
            "{} is not a valid install",
            row.given_path
                .as_ref()
                .map(|p| p.display().to_string())
                .unwrap_or_default()
        ),
        "needs_setup" => format!("set it in the settings file as paths.{}", row.launcher),
        _ => row.checked.first().map_or_else(
            || "no default location".to_string(),
            |place| format!("looked in {}", place.display()),
        ),
    }
}

/// The games of one launcher, or the reason it has none.
fn one_launcher(
    launcher: Launcher,
    format: OutputFormat,
    quiet: bool,
    config: &Config,
) -> Result<()> {
    // Say why there is nothing before looking for games, so the message is the
    // same as the one `pandora list --all` gives.
    let row = describe(launcher, config);
    if row.state != "found" && format == OutputFormat::Text {
        let reason = match row.state {
            "broken" => format!(
                "{} is not a valid {} install...",
                row.given_path
                    .as_ref()
                    .map(|p| p.display().to_string())
                    .unwrap_or_default(),
                launcher
            ),
            "needs_setup" => format!(
                "{launcher} has no default save folder. Set paths.{launcher} in the settings file, or {}...",
                env_var_name(launcher)
            ),
            _ => format!(
                "No {launcher} saves were found in the usual places. Set {} or paths.{launcher} to point Pandora at them...",
                env_var_name(launcher)
            ),
        };
        anyhow::bail!(reason);
    }
    let games = launcher.find_games(Some(config))?;

    match format {
        OutputFormat::Json => {
            let entries: Vec<ListedGame> = games
                .into_iter()
                .map(|g| ListedGame {
                    kind: if g.save_path.is_file() { "file" } else { "dir" },
                    name: g.name,
                    save_path: g.save_path,
                })
                .collect();
            print_json(&entries)?;
        }
        OutputFormat::Text => {
            if games.is_empty() {
                if !quiet {
                    println!("No {launcher} saves found.");
                    println!(
                        "If a game keeps its saves somewhere else, tell Pandora where they are:\n  pandora config set \"saves.{launcher}:<game>\" <path>"
                    );
                }
                return Ok(());
            }
            for g in games {
                let tag = if g.save_path.is_file() {
                    "[file]"
                } else {
                    "[dir]"
                };
                println!("{} {} ({})", g.name, tag, g.save_path.display());
            }
        }
    }

    Ok(())
}

/// The environment variable that points Pandora at a launcher's saves.
fn env_var_name(launcher: Launcher) -> String {
    format!("{}_PATH", launcher.to_string().to_uppercase())
}
