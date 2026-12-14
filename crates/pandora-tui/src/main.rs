//! The `pandora-tui` binary: start Pandora's terminal interface right away.
//!
//! It is a separate binary so it can be installed on its own, without the
//! command line interface.

use clap::Parser;
use std::path::PathBuf;

/// Start Pandora's terminal interface.
#[derive(Parser)]
#[command(
    name = "pandora-tui",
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
    /// Do not use colour.
    #[arg(long)]
    no_color: bool,
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    let config = pandora_core::config::Config::load_with_overrides(
        args.config.as_deref(),
        args.backup_dir.as_deref(),
        args.no_color,
    )?;
    pandora_tui::run_tui_with_config(config)
}

#[cfg(test)]
mod tests {
    use super::Args;
    use clap::Parser;

    #[test]
    fn the_terminal_interface_takes_a_settings_path() {
        let args = Args::try_parse_from([
            "pandora-tui",
            "--config",
            "/tmp/pandora.toml",
            "--backup-dir",
            "/tmp/backups",
            "--no-color",
        ])
        .unwrap();
        assert_eq!(args.config.unwrap().to_str(), Some("/tmp/pandora.toml"));
        assert_eq!(args.backup_dir.unwrap().to_str(), Some("/tmp/backups"));
        assert!(args.no_color);
    }
}
