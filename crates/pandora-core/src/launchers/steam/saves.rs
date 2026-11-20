//! Finding the save folders Steam keeps: the user data, and the Proton prefixes.

use super::names::{game_label, installed_app_names};
use super::{Game, HashMap, HashSet, Path, PathBuf, Result, TitleDb, WalkDir};

pub fn find_common_directories(libraries: &[PathBuf]) -> Result<Vec<Game>> {
    let common_dirs: Vec<PathBuf> = libraries
        .iter()
        .map(|lib| lib.join("steamapps/common"))
        .filter(|p| p.is_dir())
        .collect();

    if common_dirs.is_empty() {
        anyhow::bail!("No Steam 'common' directories found. Try setting STEAM_PATH...");
    }

    let mut games = Vec::new();
    let mut seen_names = HashSet::new();

    for common in common_dirs {
        let entries = match std::fs::read_dir(&common) {
            Ok(e) => e,
            Err(e) => {
                eprintln!("Warning: Cannot read {}: {}", common.display(), e);
                continue;
            }
        };

        for entry in entries.filter_map(std::result::Result::ok) {
            let Ok(file_type) = entry.file_type() else {
                continue;
            };
            if !file_type.is_dir() {
                continue;
            }

            let name = entry.file_name().to_string_lossy().into_owned();

            if name.starts_with('.') {
                continue;
            }

            let is_non_game = [
                "Proton",
                "SteamLinuxRuntime",
                "Steamworks Shared",
                "Steamworks",
                "Steam Controller",
                "SteamVR",
                "tools",
                "sdk",
                "redistributables",
            ]
            .iter()
            .any(|&prefix| name.starts_with(prefix));

            if is_non_game {
                continue;
            }

            let name_lower = name.to_lowercase();
            if seen_names.insert(name_lower) {
                games.push(Game {
                    name,
                    save_path: entry.path(),
                    files: None,
                });
            }
        }
    }

    Ok(games)
}

/// True when a name is a Steam app ID.
///
/// Steam keeps its own folders next to the games, and those have names like
/// `config` and `ugc` instead of a number.
#[must_use]
pub fn is_app_id(name: &str) -> bool {
    !name.is_empty() && name.chars().all(|c| c.is_ascii_digit())
}

/// True when a name belongs to one of Steam's own tools.
///
/// The Proton runtimes and the Steam runtimes are installed like games, and
/// they have save folders of their own. They are big, and they are not
/// anything a person wants to back up.
#[must_use]
pub fn is_steam_tool(name: &str) -> bool {
    const TOOLS: &[&str] = &[
        "proton",
        "steam linux runtime",
        "steamlinuxruntime",
        "steamworks",
        "steam controller",
        "steamvr",
        "steam devtools",
        "steamvrbenchmark",
    ];

    let name = name.to_lowercase();
    TOOLS.iter().any(|tool| name.starts_with(tool))
}

/// One place where a Steam game keeps its saves.
pub(super) struct SaveEntry {
    label: String,
    app_id: String,
    path: PathBuf,
}

/// Where each Steam game keeps its saves.
///
/// The name comes from the installed game, then the title database, and
/// finally `App <id>`. Games that end up with the same name get the app ID
/// added.
pub fn find_steam_save_folders(base: &Path, titles: Option<&TitleDb>) -> Result<Vec<Game>> {
    let names = installed_app_names(base);
    let mut entries: Vec<SaveEntry> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();

    // The key has to point at one folder, so it includes the user: two
    // people can have saves for the same game.
    let mut add = |kind: &str, suffix: &str, app_id: &str, path: PathBuf| {
        let key = format!("{kind}:{app_id}:{}", path.display());
        if seen.insert(key) {
            entries.push(SaveEntry {
                label: format!("{} ({})", game_label(app_id, &names, titles), suffix),
                app_id: app_id.to_string(),
                path,
            });
        }
    };

    let userdata = base.join("userdata");
    if userdata.exists() {
        // With more than one account, the label needs the user id, or the
        // entries would look the same.
        let mut users: Vec<(String, PathBuf)> = Vec::new();
        for user_entry in std::fs::read_dir(&userdata)? {
            let user_entry = user_entry?;
            if !user_entry.file_type()?.is_dir() {
                continue;
            }
            let user_id = user_entry.file_name().to_string_lossy().to_string();
            users.push((user_id, user_entry.path()));
        }
        users.sort();

        let multi_user = users.len() > 1;

        for (user_id, user_path) in users {
            for app_entry in std::fs::read_dir(&user_path)? {
                let app_entry = app_entry?;
                if !app_entry.file_type()?.is_dir() {
                    continue;
                }
                let app_id = app_entry.file_name().to_string_lossy().to_string();

                // Steam keeps its own folders here, like `config` and `ugc`.
                // They are not games.
                if !is_app_id(&app_id)
                    || is_steam_tool(names.get(&app_id).map_or("", String::as_str))
                {
                    continue;
                }

                let suffix = if multi_user {
                    format!("Steam data, user {user_id}")
                } else {
                    "Steam data".to_string()
                };
                add("steam", &suffix, &app_id, app_entry.path());
            }
        }
    }

    let compatdata = base.join("steamapps/compatdata");
    if compatdata.exists() {
        for entry in std::fs::read_dir(&compatdata)? {
            let entry = entry?;
            if !entry.file_type()?.is_dir() {
                continue;
            }

            let app_id = entry.file_name().to_string_lossy().to_string();

            // `compatdata/0` holds the shared Proton files, and the Proton
            // runtimes have prefixes of their own. Neither is a game.
            if app_id == "0" || is_steam_tool(names.get(&app_id).map_or("", String::as_str)) {
                continue;
            }

            let prefix_saves = entry.path().join("pfx/drive_c/users");

            if prefix_saves.exists() {
                for walk_entry in WalkDir::new(&prefix_saves).max_depth(6) {
                    let Ok(walk_entry) = walk_entry else { continue };
                    if walk_entry.file_name() == "My Documents" && walk_entry.file_type().is_dir() {
                        add(
                            "proton",
                            "Proton documents",
                            &app_id,
                            walk_entry.path().to_path_buf(),
                        );
                    }
                }
            }

            add("prefix", "Wine prefix", &app_id, entry.path());
        }
    }

    // Two apps can share a label. Add the app ID to every label used more than once.
    let mut counts: HashMap<String, usize> = HashMap::new();
    for entry in &entries {
        *counts.entry(entry.label.clone()).or_insert(0) += 1;
    }

    let mut games: Vec<Game> = entries
        .into_iter()
        .map(|entry| {
            let name = if counts.get(&entry.label).copied().unwrap_or(0) > 1 {
                format!("{} [{}]", entry.label, entry.app_id)
            } else {
                entry.label
            };
            Game {
                name,
                save_path: entry.path,
                files: None,
            }
        })
        .collect();

    games.sort_by_key(|g| g.name.to_lowercase());
    Ok(games)
}
