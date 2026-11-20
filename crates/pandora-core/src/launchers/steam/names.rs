//! Reading the names of installed games from Steam's manifests.

use super::library::library_folders_from_vdf;
use super::{HashMap, Launcher, Path, TitleDb, titledb};

/// Map each app ID to its name, from `steamapps/appmanifest_<id>.acf`.
///
/// Every library is searched, not just the main one.
pub(super) fn installed_app_names(base: &Path) -> HashMap<String, String> {
    let mut names = HashMap::new();

    let mut roots = vec![base.to_path_buf()];
    roots.extend(library_folders_from_vdf(base));
    if let Some(library) = crate::config::env_path(&["STEAM_LIBRARY_PATH", "STEAM_LIBRARY"]) {
        roots.push(library);
    }

    for root in roots {
        let Ok(entries) = std::fs::read_dir(root.join("steamapps")) else {
            continue;
        };
        for entry in entries.flatten() {
            let file = entry.file_name().to_string_lossy().to_string();
            let Some(app_id) = file
                .strip_prefix("appmanifest_")
                .and_then(|s| s.strip_suffix(".acf"))
            else {
                continue;
            };
            let Ok(text) = std::fs::read_to_string(entry.path()) else {
                continue;
            };
            if let Some(name) = acf_value(&text, "name") {
                names.entry(app_id.to_string()).or_insert(name);
            }
        }
    }
    names
}

/// Read one value from Valve's `KeyValues` format.
pub(super) fn acf_value(text: &str, key: &str) -> Option<String> {
    text.lines().find_map(|line| {
        let parts: Vec<&str> = line.split('"').collect();
        (parts.len() >= 4 && parts[1] == key).then(|| parts[3].to_string())
    })
}

/// The best name we have for a Steam app.
pub(super) fn game_label(
    app_id: &str,
    names: &HashMap<String, String>,
    titles: Option<&TitleDb>,
) -> String {
    if let Some(name) = names.get(app_id) {
        return name.clone();
    }
    let resolved = titledb::resolve_name(titles, Launcher::Steam, app_id);
    if resolved != app_id {
        return resolved;
    }
    format!("App {app_id}")
}
