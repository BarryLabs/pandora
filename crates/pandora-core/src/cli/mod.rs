//! The command line: the arguments, the launchers, and the spans of time.
//!
//! The argument types are in `args`, the launchers in `launcher`, and the
//! `--older-than` style time spans in `span`.

mod args;
mod launcher;
mod span;

pub use args::*;
pub use launcher::*;
pub use span::*;

use std::path::PathBuf;

use crate::Game;
use crate::config::Config;
use anyhow::Result;
use clap::{Parser, Subcommand, ValueEnum};
