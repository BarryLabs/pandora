//! The commands the command line understands.

use clap::Parser;
use pandora_core::cli::{Cli, Commands};

#[test]
fn the_global_options_are_read() {
    let cli = Cli::try_parse_from([
        "pandora",
        "--config",
        "/tmp/pandora.toml",
        "--backup-dir",
        "/tmp/backups",
        "--no-color",
        "--yes",
        "list",
    ])
    .unwrap();

    assert_eq!(cli.config, Some("/tmp/pandora.toml".into()));
    assert_eq!(cli.backup_dir, Some("/tmp/backups".into()));
    assert!(cli.no_color);
    assert!(cli.yes);
}

#[test]
fn backups_works_without_a_launcher() {
    // Making the launcher optional means `pandora backups` alone is valid.
    let cli = Cli::try_parse_from(["pandora", "backups"]).unwrap();
    assert!(matches!(
        cli.command,
        Commands::Backups { launcher: None, .. }
    ));

    let cli = Cli::try_parse_from(["pandora", "backups", "steam"]).unwrap();
    assert!(matches!(
        cli.command,
        Commands::Backups {
            launcher: Some(_),
            ..
        }
    ));
}

#[test]
fn list_has_an_all_flag_that_conflicts_with_a_launcher() {
    use clap::Parser;
    let cli = Cli::try_parse_from(["pandora", "list", "--all"]).unwrap();
    assert!(matches!(cli.command, Commands::List { all: true, .. }));

    // A single launcher and --all together make no sense, so clap refuses it.
    assert!(Cli::try_parse_from(["pandora", "list", "steam", "--all"]).is_err());
}
