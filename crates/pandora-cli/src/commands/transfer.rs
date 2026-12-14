use anyhow::Result;
use pandora_core::config::Config;
use std::path::Path;

/// Pack every backup into one locked file, to move to another machine.
pub fn export(file: &Path, config: &Config) -> Result<()> {
    let path = pandora_core::backup::export(config, file)?;
    println!(
        "Wrote the backups to {}, locked with your password.",
        path.display()
    );
    Ok(())
}

/// Unpack a file made by `pandora export`.
pub fn import(file: &Path, config: &Config) -> Result<()> {
    let count = pandora_core::backup::import(config, file)?;
    println!("Brought in {count} files. Files that were already there were left alone.");
    Ok(())
}
