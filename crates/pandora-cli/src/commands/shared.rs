//! Helpers shared by several subcommands: JSON output, prompts, and formatting.

use anyhow::{Context, Result, bail};
use pandora_core::Game;
use serde::Serialize;
use std::io::Write;
use zeroize::Zeroizing;

/// Print a value as pretty JSON on stdout.
pub fn print_json<T: Serialize>(value: &T) -> Result<()> {
    println!("{}", serde_json::to_string_pretty(value)?);
    Ok(())
}

/// Ask for a password, or read `PANDORA_PASSWORD_FILE`. Blank is not allowed.
///
/// The password is returned unchanged, so it may start or end with a space.
pub fn prompt_password(label: &str) -> Result<Zeroizing<String>> {
    let pass = pandora_core::backup::crypto::read_password(label)?;
    if pass.trim().is_empty() {
        bail!("Password cannot be empty...");
    }
    Ok(pass)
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

    let by_number = input
        .parse::<usize>()
        .ok()
        .filter(|n| *n > 0 && *n <= games.len());

    by_number.map_or_else(
        || {
            games
                .iter()
                .find(|g| g.name.eq_ignore_ascii_case(input))
                .with_context(|| format!("Game '{input}' not found..."))
        },
        |num| Ok(&games[num - 1]),
    )
}

/// Format a byte count for humans, e.g. `1.5 MB`.
pub use pandora_core::format::human_bytes;
