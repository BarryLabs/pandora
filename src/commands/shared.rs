//! Helpers shared by several subcommands: JSON output, prompts, and formatting.

use anyhow::{Context, Result, bail};
use pandora::Game;
use serde::Serialize;
use std::io::Write;

/// Print a value as pretty JSON on stdout.
pub fn print_json<T: Serialize>(value: &T) -> Result<()> {
    println!("{}", serde_json::to_string_pretty(value)?);
    Ok(())
}

/// Prompt for a password (or read `PANDORA_PASSWORD`), rejecting blank input.
pub fn prompt_password(label: &str) -> Result<String> {
    let pass = pandora::backup::crypto::read_password(label)?;
    let pass = pass.trim();
    if pass.is_empty() {
        bail!("Password cannot be empty...");
    }
    Ok(pass.to_string())
}

/// List games and ask the user to pick one by number or exact name.
pub fn read_game_choice(games: &[Game]) -> Result<&Game> {
    println!("Available games:");
    for (i, g) in games.iter().enumerate() {
        println!("  {}: {}", i + 1, g.name);
    }

    print!("Enter number or name: ");
    std::io::stdout().flush()?;

    let mut input = String::new();
    std::io::stdin().read_line(&mut input)?;
    let input = input.trim();

    if let Some(num) = input
        .parse::<usize>()
        .ok()
        .filter(|n| *n > 0 && *n <= games.len())
    {
        Ok(&games[num - 1])
    } else {
        games
            .iter()
            .find(|g| g.name.eq_ignore_ascii_case(input))
            .with_context(|| format!("Game '{}' not found...", input))
    }
}

/// Format a byte count for humans, e.g. `1.5 MB`.
pub fn human_bytes(size: u64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB"];
    if size == 0 {
        return "0 B".to_string();
    }
    let exp = (size as f64).log(1024.0).min(UNITS.len() as f64 - 1.0) as usize;
    let value = size as f64 / 1024_f64.powi(exp as i32);
    if exp == 0 {
        format!("{} {}", size, UNITS[0])
    } else {
        format!("{:.1} {}", value, UNITS[exp])
    }
}
