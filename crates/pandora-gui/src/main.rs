//! The graphical interface to Pandora.

use anyhow::Result;
use clap::Parser;
use std::path::PathBuf;

/// Start Pandora's graphical interface.
#[derive(Parser)]
#[command(
    name = "pandora-gui",
    version,
    about = "Keep your game saves safe, and move them anywhere."
)]
struct Args {
    /// Use a different settings file.
    #[arg(long, value_name = "PATH")]
    config: Option<PathBuf>,
    /// Keep the backups here.
    #[arg(long, value_name = "PATH")]
    backup_dir: Option<PathBuf>,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let config = pandora_core::config::Config::load_with_overrides(
        args.config.as_deref(),
        args.backup_dir.as_deref(),
        false,
    )?;
    pandora_gui::run(config)
}

#[cfg(test)]
mod tests {
    use super::Args;
    use clap::Parser;

    #[test]
    fn the_graphical_interface_takes_a_settings_path() {
        let args = Args::try_parse_from([
            "pandora-gui",
            "--config",
            "/tmp/pandora.toml",
            "--backup-dir",
            "/tmp/backups",
        ])
        .unwrap();
        assert_eq!(args.config.unwrap().to_str(), Some("/tmp/pandora.toml"));
        assert_eq!(args.backup_dir.unwrap().to_str(), Some("/tmp/backups"));
    }
}
