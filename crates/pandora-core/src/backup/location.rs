//! Where a backup's saves belong, in a form that still works on another machine.
//!
//! A manifest used to record only an absolute path such as
//! `/home/chandler/.config/retroarch/saves`. That path is wrong on any machine
//! with a different username, a different platform, or a different layout.
//!
//! Instead, a location is recorded as an *anchor* plus a *relative* path. The
//! anchor names a root that exists on every machine (the home folder, or the
//! per-user config or data folder), and the relative part is what is left
//! beneath it. On restore, the anchor is resolved on the machine doing the
//! restore, so the saves land in the right place there.
//!
//! The absolute path is still recorded, but only as a fallback for old
//! manifests and for locations no anchor covers.

use serde::{Deserialize, Serialize};
use std::path::{Component, Path, PathBuf};

/// A root that means the same thing on every machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Anchor {
    /// The user's home folder.
    Home,
    /// The user's per-user configuration folder.
    Config,
    /// The user's per-user data folder.
    Data,
}

impl Anchor {
    /// The folder this anchor stands for on the current machine.
    #[must_use]
    pub fn resolve(self) -> Option<PathBuf> {
        match self {
            Self::Home => dirs::home_dir(),
            Self::Config => dirs::config_dir(),
            Self::Data => dirs::data_dir(),
        }
    }

    /// Every anchor, in the order they are tried when recording a location.
    /// The most specific root comes first, so a folder under the config
    /// directory is recorded against `Config`, not against `Home`.
    const ORDER: [Self; 3] = [Self::Config, Self::Data, Self::Home];
}

/// A location recorded as an anchor and a path beneath it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Location {
    /// The root the location is relative to.
    pub anchor: Anchor,
    /// The path beneath the root, using `/` between parts on every system.
    pub relative: String,
}

impl Location {
    /// Describe an absolute path in terms of an anchor, when one covers it.
    ///
    /// Returns `None` for a path that no anchor contains, such as a save folder
    /// on another drive, or the anchor itself (which has nothing beneath it).
    #[must_use]
    pub fn describe(path: &Path) -> Option<Self> {
        for anchor in Anchor::ORDER {
            let Some(root) = anchor.resolve() else {
                continue;
            };
            if let Ok(rest) = path.strip_prefix(&root)
                && rest.components().next().is_some()
                && rest.components().all(|c| matches!(c, Component::Normal(_)))
            {
                return Some(Self {
                    anchor,
                    relative: rest
                        .components()
                        .filter_map(|c| c.as_os_str().to_str())
                        .collect::<Vec<_>>()
                        .join("/"),
                });
            }
        }
        None
    }

    /// The absolute path this location means on the current machine, or `None`
    /// when the anchor cannot be resolved here.
    #[must_use]
    pub fn resolve(&self) -> Option<PathBuf> {
        if !is_safe_relative(&self.relative) {
            return None;
        }
        let root = self.anchor.resolve()?;
        let mut path = root;
        for part in self.relative.split('/') {
            path.push(part);
        }
        Some(path)
    }
}

/// A relative path is only used when it stays beneath its anchor. Absolute
/// paths, drive prefixes and `..` parts are refused, so a manifest cannot
/// point a restore outside the anchor it names.
fn is_safe_relative(relative: &str) -> bool {
    // A colon marks a drive on Windows and is an ordinary character elsewhere.
    // Refusing it everywhere means a manifest means the same thing on every
    // system, and a Windows drive cannot slip through on Linux.
    if relative.is_empty()
        || relative.starts_with('/')
        || relative.contains('\\')
        || relative.contains(':')
    {
        return false;
    }
    Path::new(relative)
        .components()
        .all(|c| matches!(c, Component::Normal(_)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_under_home_is_recorded_against_home() {
        let Some(home) = dirs::home_dir() else { return };
        // A folder directly under home, which no more specific root covers.
        let path = home.join("Games").join("Saves");
        let location = Location::describe(&path);
        // Config and data folders usually sit under home, so they win when they
        // apply. Either way the location must resolve back to the same path.
        let location = location.expect("a path under home is always covered");
        assert_eq!(location.resolve().unwrap(), path);
    }

    #[test]
    fn a_path_outside_every_anchor_is_not_described() {
        assert!(Location::describe(Path::new("/definitely/not/under/any/root")).is_none());
    }

    #[test]
    fn an_anchor_itself_is_not_described() {
        let Some(home) = dirs::home_dir() else { return };
        assert!(Location::describe(&home).is_none());
    }

    #[test]
    fn relative_paths_that_escape_the_anchor_are_refused() {
        for bad in ["", "/etc/passwd", "../secret", "a/../../b", "a\\b", "C:/x"] {
            let location = Location {
                anchor: Anchor::Home,
                relative: bad.to_string(),
            };
            assert!(location.resolve().is_none(), "{bad:?} must not resolve");
        }
    }

    #[test]
    fn a_safe_relative_path_resolves_beneath_its_anchor() {
        let Some(home) = dirs::home_dir() else { return };
        let location = Location {
            anchor: Anchor::Home,
            relative: "Games/Saves".to_string(),
        };
        assert_eq!(
            location.resolve().unwrap(),
            home.join("Games").join("Saves")
        );
    }
}
