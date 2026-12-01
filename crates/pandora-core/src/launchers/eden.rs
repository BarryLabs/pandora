//! Eden, a Switch emulator in the Yuzu family.
//!
//! Eden keeps its data where Yuzu does: a `nand/` tree under the user folder,
//! with the saves of each profile under `nand/user/save/0000000000000000/`.
//! A portable install keeps that tree in a `user/` folder beside the
//! executable instead, which is why the base path is checked for one.
//!
//! The builds made from Eden's sources keep that layout and only differ in
//! what they call their folder, so the forks are looked for by the folder
//! names they use, as well as Eden's own.

use crate::Game;
use crate::config::{Config, EmulatorPaths};
use crate::launchers::Emulator;
use crate::titledb;
use anyhow::Result;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// The folders Eden builds keep their data in: Eden's own, and those of the
/// forks that are built from the same sources (Lichii, the Switch 2 fork, and
/// Fritchii before it).
const FOLDERS: [&str; 3] = ["eden", "lichii", "fritchii"];

pub struct Eden;

impl Emulator for Eden {
    const NAME: &'static str = "Eden";
    const ENV_VAR: &'static str = "EDEN_PATH";

    fn config_path(paths: &EmulatorPaths) -> Option<&PathBuf> {
        paths.eden.as_ref()
    }

    fn candidate_paths() -> Vec<PathBuf> {
        FOLDERS
            .iter()
            .flat_map(|folder| folder_paths(folder))
            .collect()
    }

    fn validate(path: &Path) -> bool {
        user_root(path).join("nand/user/save").exists()
    }

    fn find_games(base: &Path, config: Option<&Config>) -> Result<Vec<Game>> {
        let db = config.and_then(|c| c.title_db.as_ref());
        let saves = user_root(base).join("nand/user/save");

        let mut found: Vec<(String, String, PathBuf)> = Vec::new();
        collect_titles(&saves, None, 0, &mut found);

        let mut per_title: HashMap<String, usize> = HashMap::new();
        for (_, title, _) in &found {
            *per_title.entry(title.clone()).or_default() += 1;
        }

        let mut games = Vec::new();
        for (profile, title, path) in found {
            let name = titledb::resolve_name(db, crate::cli::Launcher::Eden, &title);
            let mut display_name = if name == title {
                format!("Switch_{title}")
            } else {
                format!("{name} [{title}]")
            };

            if per_title.get(title.as_str()).copied().unwrap_or(0) > 1 {
                let short: String = profile.chars().take(8).collect();
                display_name = format!("{display_name} (profile {short})");
            }

            games.push(Game::new(display_name, path));
        }

        Ok(games)
    }
}

/// Where one of those folders is looked for on this system.
fn folder_paths(folder: &str) -> Vec<PathBuf> {
    #[cfg(target_os = "linux")]
    let candidates = [
        dirs::data_dir().map(|d| d.join(folder)),
        dirs::home_dir().map(|h| h.join(".local/share").join(folder)),
    ];

    #[cfg(target_os = "windows")]
    let candidates = {
        let mut c = vec![
            dirs::data_dir().map(|d| d.join(folder)),
            dirs::document_dir().map(|d| d.join(folder)),
        ];
        for drive in 'D'..='Z' {
            c.push(Some(PathBuf::from(format!("{drive}:\\{folder}"))));
        }
        c
    };

    #[cfg(target_os = "macos")]
    let candidates = [dirs::data_dir().map(|d| d.join(folder))];

    #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
    let candidates: [Option<PathBuf>; 0] = [];

    candidates.into_iter().flatten().collect()
}

/// The folder that holds `nand/`: the base path, or the `user/` folder in it
/// when the install is portable.
fn user_root(base: &Path) -> PathBuf {
    let portable = base.join("user");
    if portable.join("nand/user/save").exists() {
        portable
    } else {
        base.to_path_buf()
    }
}

/// Find every folder named after a title ID under `dir`, however many
/// folders of profiles it sits behind.
///
/// The tree is only a few folders deep, so it is walked to a fixed depth
/// rather than searched without a limit.
fn collect_titles(
    dir: &Path,
    profile: Option<&str>,
    depth: usize,
    found: &mut Vec<(String, String, PathBuf)>,
) {
    for (name, path) in subdirs(dir) {
        if is_title_id(&name) {
            found.push((profile.unwrap_or_default().to_string(), name, path));
        } else if depth < 2 {
            collect_titles(&path, Some(&name), depth + 1, found);
        }
    }
}

/// The folders in a folder, by name. A folder that cannot be read is empty
/// rather than an error, so one odd profile does not hide the others.
fn subdirs(dir: &Path) -> Vec<(String, PathBuf)> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };

    entries
        .filter_map(std::result::Result::ok)
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .map(|entry| {
            (
                entry.file_name().to_string_lossy().to_string(),
                entry.path(),
            )
        })
        .collect()
}

/// True for a folder named after a title ID.
///
/// Switch titles start with `01` and Switch 2 titles with `04`. The all-zero
/// folder above them is 16 hexadecimal characters too, so the first two
/// characters are what tell a title from the folder that holds profiles.
fn is_title_id(name: &str) -> bool {
    name.len() == 16
        && name.chars().all(|c| c.is_ascii_hexdigit())
        && (name.starts_with("01") || name.starts_with("04"))
}
