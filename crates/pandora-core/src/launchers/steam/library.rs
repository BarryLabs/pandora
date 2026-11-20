//! Finding the Steam libraries, and the games installed in them.

use super::emulator::{MAX_DEPTH, SKIP_SYSTEM_DIRS};
use super::saves::find_common_directories;
use super::{Game, HashSet, Path, PathBuf, Result, WalkDir};

#[must_use]
pub fn is_steam_library(path: &Path) -> bool {
    path.join("steamapps/common").is_dir()
}

#[must_use]
pub fn normalize_library(path: PathBuf) -> Option<PathBuf> {
    if is_steam_library(&path) {
        Some(std::fs::canonicalize(&path).unwrap_or(path))
    } else if path.file_name() == Some("steamapps".as_ref()) {
        Some(path.parent().unwrap_or(&path).to_path_buf())
    } else {
        None
    }
}

/// Read the extra library folders from `steamapps/libraryfolders.vdf`.
/// This is the canonical registry on modern Steam installs and avoids costly
pub(super) fn library_folders_from_vdf(base: &Path) -> Vec<PathBuf> {
    let path = base.join("steamapps/libraryfolders.vdf");
    let Ok(content) = std::fs::read_to_string(&path) else {
        return Vec::new();
    };

    let mut folders = Vec::new();
    for line in content.lines() {
        let mut tokens = line.split('"').map(str::trim).filter(|s| !s.is_empty());
        if let Some(key) = tokens.next()
            && key.eq_ignore_ascii_case("path")
            && let Some(value) = tokens.next()
        {
            folders.push(PathBuf::from(value.replace("\\\\", "\\")));
        }
    }
    folders
}

/// Find the library folders under a directory.
pub(super) fn find_steamapps_below(
    root: &Path,
    max_depth: usize,
    skip_system_dirs: bool,
) -> Vec<PathBuf> {
    if !root.exists() {
        return Vec::new();
    }

    let walker = WalkDir::new(root)
        .max_depth(max_depth)
        .follow_links(false)
        .same_file_system(false);

    let mut libraries = Vec::new();

    for entry in walker {
        let Ok(entry) = entry else {
            continue;
        };

        if skip_system_dirs
            && let Some(name) = entry.file_name().to_str()
            && SKIP_SYSTEM_DIRS.contains(&name)
        {
            continue;
        }

        if entry.file_name() == "steamapps"
            && entry.file_type().is_dir()
            && let Some(parent) = entry.path().parent()
        {
            libraries.push(parent.to_path_buf());
        }
    }

    libraries
}

pub(super) fn discover_all_libraries_from(base: &Path) -> Result<Vec<Game>> {
    let mut libraries = Vec::new();
    let mut seen = HashSet::new();

    let mut add_library = |path: PathBuf| {
        if let Some(lib) = normalize_library(path)
            && seen.insert(lib.clone())
        {
            libraries.push(lib);
        }
    };

    add_library(base.to_path_buf());

    if let Some(library) = crate::config::env_path(&["STEAM_LIBRARY_PATH", "STEAM_LIBRARY"]) {
        add_library(library);
    }

    for lib in library_folders_from_vdf(base) {
        add_library(lib);
    }

    // Drives people mount by hand, and the places removable disks appear.
    // Linux and FreeBSD both keep these in the same spots.
    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    {
        #[cfg(target_os = "linux")]
        let search_roots: &[&str] = &["/mnt", "/media", "/run/media", "/opt", "/persist"];
        #[cfg(target_os = "freebsd")]
        let search_roots: &[&str] = &["/mnt", "/media"];

        for root in search_roots.iter().map(Path::new) {
            for library in find_steamapps_below(root, MAX_DEPTH, true) {
                add_library(library);
            }
        }
    }

    #[cfg(target_os = "windows")]
    {
        for drive in 'A'..='Z' {
            let drive_root = PathBuf::from(format!("{}:\\", drive));
            if !drive_root.exists() {
                continue;
            }

            let patterns = [
                format!("{}:\\Steam", drive),
                format!("{}:\\SteamLibrary", drive),
                format!("{}:\\Games\\Steam", drive),
                format!("{}:\\Games\\SteamLibrary", drive),
            ];
            for p in patterns.iter().map(PathBuf::from) {
                add_library(p);
            }

            for library in find_steamapps_below(&drive_root, MAX_DEPTH, false) {
                add_library(library);
            }
        }
    }

    // UNTESTED: written without access to a Mac. Verify before relying on it.

    #[cfg(target_os = "macos")]
    {
        let home = dirs::home_dir().unwrap_or_default();

        for root in [home.as_path(), Path::new("/Volumes")] {
            for library in find_steamapps_below(root, MAX_DEPTH, false) {
                add_library(library);
            }
        }
    }

    // On the other systems, the libraries are looked for under the home
    // folder.
    #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
    {
        let home = dirs::home_dir().unwrap_or_default();

        for library in find_steamapps_below(&home, MAX_DEPTH, false) {
            add_library(library);
        }
    }

    find_common_directories(&libraries)
}
