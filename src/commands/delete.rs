use anyhow::Result;
use pandora::cli::Launcher;
use pandora::config::Config;

/// Delete one backup archive and its checksum.
pub fn run(launcher: Launcher, game: String, backup_id: String, config: &Config) -> Result<()> {
    pandora::backup::delete(config, launcher, &game, &backup_id)?;
    println!("Deleted backup '{}' for {} / {}", backup_id, launcher, game);
    Ok(())
}
