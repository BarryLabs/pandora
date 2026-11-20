use anyhow::Result;
use pandora_core::cli::Launcher;
use pandora_core::config::Config;

/// Delete one backup and its checksum.
pub fn run(launcher: Launcher, game: &str, backup_id: &str, config: &Config) -> Result<()> {
    pandora_core::backup::delete(config, launcher, game, backup_id)?;
    println!("Deleted backup '{backup_id}' for {launcher} / {game}");
    Ok(())
}
