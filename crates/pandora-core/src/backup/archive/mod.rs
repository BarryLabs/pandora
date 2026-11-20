//! Creating and extracting zip archives of save data.
//!
//! Choosing and reading the files is in `collect`, the filters are in `filter`,
//! writing archives is in `write`, and taking archives apart is in `extract`.

mod collect;
mod extract;
mod filter;
mod time;
mod write;

pub use extract::*;
pub use filter::*;
pub use write::*;

use crate::backup::{crypto, manifest};
use crate::config::BackupSettings;
use anyhow::{Context, Result};
use chrono::{DateTime, Datelike, Local, TimeZone, Timelike};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use walkdir::WalkDir;
use zip::write::{FileOptions, SimpleFileOptions};
