use super::shared::print_json;
use anyhow::Result;
use clap::ValueEnum;
use pandora::cli::{Launcher, OutputFormat};
use pandora::config::Config;
use serde::Serialize;
use std::path::PathBuf;

#[derive(Serialize)]
struct ListedLauncher {
    launcher: String,
    save_location: PathBuf,
}

#[derive(Serialize)]
struct ListedGame {
    name: String,
    save_path: PathBuf,
    kind: &'static str,
}

/// List games for one launcher, or detected save locations for all launchers.
pub fn run(
    launcher: Option<Launcher>,
    format: OutputFormat,
    quiet: bool,
    config: &Config,
) -> Result<()> {
    if let Some(launcher) = launcher {
        let games = launcher.find_games(Some(config))?;
        match format {
            OutputFormat::Json => {
                let entries: Vec<ListedGame> = games
                    .into_iter()
                    .map(|g| ListedGame {
                        name: g.name,
                        save_path: g.save_path.clone(),
                        kind: if g.save_path.is_file() { "file" } else { "dir" },
                    })
                    .collect();
                print_json(&entries)?;
            }
            OutputFormat::Text => {
                if games.is_empty() && !quiet {
                    println!("No {} saves found...", launcher);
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
        return Ok(());
    }

    let sources: Vec<_> = Launcher::value_variants()
        .iter()
        .filter_map(|l| {
            l.get_save_location(Some(config))
                .map(|p| (l.to_string(), p))
        })
        .collect();

    match format {
        OutputFormat::Json => {
            let entries: Vec<_> = sources
                .into_iter()
                .map(|(launcher, save_location)| ListedLauncher {
                    launcher,
                    save_location,
                })
                .collect();
            print_json(&entries)?;
        }
        OutputFormat::Text => {
            if sources.is_empty() && !quiet {
                println!("No save sources detected on this system...");
                return Ok(());
            }
            for (launcher, path) in sources {
                println!("{}: {}", launcher, path.display());
            }
        }
    }

    Ok(())
}
