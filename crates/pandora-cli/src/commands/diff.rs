use super::shared::print_json;
use crate::args::OutputFormat;
use anyhow::Result;
use pandora_core::cli::Launcher;
use pandora_core::config::Config;
use serde::Serialize;

/// What changed since the last backup.
#[derive(Serialize)]
struct Difference {
    launcher: String,
    game: String,
    added: Vec<String>,
    removed: Vec<String>,
    changed: Vec<String>,
    unchanged: bool,
}

/// Show what changed since the last backup.
pub fn run(launcher: Launcher, game: &str, format: OutputFormat, config: &Config) -> Result<()> {
    let difference = pandora_core::backup::diff_since_last_backup(config, launcher, game)?;

    if format == OutputFormat::Json {
        print_json(&Difference {
            launcher: launcher.to_string(),
            game: game.to_string(),
            added: difference.added.clone(),
            removed: difference.removed.clone(),
            changed: difference.changed.clone(),
            unchanged: difference.is_empty(),
        })?;
        return Ok(());
    }

    println!("{launcher} / {game}");

    if difference.is_empty() {
        println!("  Nothing has changed since the last backup.");
        return Ok(());
    }

    for name in &difference.added {
        println!("  + {name} (new)");
    }
    for name in &difference.removed {
        println!("  - {name} (gone)");
    }
    for name in &difference.changed {
        println!("  ~ {name} (changed)");
    }

    Ok(())
}
