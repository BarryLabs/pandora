//! Handlers for each CLI subcommand. Each module exposes a `run` function that
//! `main` dispatches to. Output formatting and prompts shared between commands
//! live in [`shared`].

pub mod backup;
pub mod backups;
pub mod config;
pub mod delete;
pub mod diff;
pub mod init;
pub mod list;
pub mod prune;
pub mod restore;
pub mod shared;
pub mod status;
pub mod style;
pub mod titles;
pub mod transfer;
pub mod verify;
