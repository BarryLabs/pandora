//! Lutris (Linux): Wine games are backed up as their whole prefix.
//!
//! Lutris stores one YAML file per game in `<config>/games/`. For Wine games,
//! `game.prefix` names the prefix directory. The prefix holds the game's saves,
//! its registry, and the game itself, so backing up and restoring the whole
//! prefix keeps all of that consistent.
//!
//! Native (non-Wine) games are skipped, because their saves live wherever each
//! game puts them. Games that share a prefix produce one entry, named after the
//! first game in file order.

use crate::Game;
use crate::config::{Config, EmulatorPaths};
use crate::launchers::Emulator;
use anyhow::{Context, Result};
use serde::Deserialize;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

pub struct Lutris;

/// The parts of a Lutris game file that this module reads.
#[derive(Deserialize)]
struct GameFile {
    name: Option<String>,
    game: Option<GameSection>,
}

#[derive(Deserialize)]
struct GameSection {
    prefix: Option<PathBuf>,
}

impl Emulator for Lutris {
    const NAME: &'static str = "Lutris";
    const ENV_VAR: &'static str = "LUTRIS_PATH";

    fn config_path(paths: &EmulatorPaths) -> Option<&PathBuf> {
        paths.lutris.as_ref()
    }

    fn candidate_paths() -> Vec<PathBuf> {
        // Lutris is Linux-only.
        #[cfg(target_os = "linux")]
        let candidates = [
            dirs::config_dir().map(|d| d.join("lutris")),
            dirs::home_dir().map(|h| h.join(".var/app/net.lutris.Lutris/config/lutris")),
        ];

        #[cfg(not(target_os = "linux"))]
        let candidates: [Option<PathBuf>; 0] = [];

        candidates.into_iter().flatten().collect()
    }

    fn validate(path: &Path) -> bool {
        path.join("games").is_dir()
    }

    fn find_games(base: &Path, _config: Option<&Config>) -> Result<Vec<Game>> {
        let games_dir = base.join("games");
        if !games_dir.is_dir() {
            return Ok(Vec::new());
        }

        let mut files: Vec<PathBuf> = fs::read_dir(&games_dir)?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| {
                p.is_file()
                    && matches!(p.extension().and_then(|e| e.to_str()), Some("yml" | "yaml"))
            })
            .collect();
        files.sort();

        let mut games = Vec::new();
        let mut seen_prefixes = HashSet::new();

        for file in files {
            let text = fs::read_to_string(&file).with_context(|| {
                format!("Failed to read Lutris game file: {}...", file.display())
            })?;
            let parsed: GameFile = serde_yaml_ng::from_str(&text).with_context(|| {
                format!("Failed to parse Lutris game file: {}...", file.display())
            })?;

            let Some(prefix) = parsed.game.and_then(|g| g.prefix) else {
                continue; // Native game, or no prefix recorded.
            };
            if !prefix.is_dir() || !seen_prefixes.insert(prefix.clone()) {
                continue;
            }

            let name = parsed.name.unwrap_or_else(|| {
                file.file_stem()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_default()
            });
            games.push(Game {
                name,
                save_path: prefix,
                files: None,
            });
        }

        Ok(games)
    }
}
