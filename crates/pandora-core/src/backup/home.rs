//! Checking that a path is inside the user's home folder, which backups and
//! restores are confined to.

use super::{Path, PathBuf};

/// True when a path is inside the user's home folder, after resolving any
/// `..` parts. A path that cannot be checked is treated as outside.
#[must_use]
pub fn is_within_home(path: &Path) -> bool {
    let Some(home) = dirs::home_dir() else {
        return false;
    };
    if !path.is_absolute() {
        return false;
    }

    let normalised = normalise(path);
    let normalised_home = normalise(&home);
    if !same_start(&normalised, &normalised_home) {
        return false;
    }

    // The lexical check above rejects `..` escapes. The canonical check also
    // rejects paths that leave home through a symlinked directory.
    let Ok(canonical_home) = home.canonicalize() else {
        return false;
    };
    let Some(canonical_path) = canonicalize_with_missing_leaf(&normalised) else {
        return false;
    };
    canonical_path.starts_with(canonical_home)
}

/// Canonicalize a path whose leaf may not exist yet.
///
/// The nearest existing ancestor is canonicalized, then the missing suffix is
/// appended. This still detects a symlinked parent while allowing a restore
/// to create a new save folder.
pub(super) fn canonicalize_with_missing_leaf(path: &Path) -> Option<PathBuf> {
    let mut missing = Vec::new();
    let mut existing = path;

    loop {
        if let Ok(canonical) = existing.canonicalize() {
            let mut result = canonical;
            for part in missing.iter().rev() {
                result.push(part);
            }
            return Some(result);
        }

        let name = existing.file_name()?;
        missing.push(name.to_os_string());
        existing = existing.parent()?;
    }
}

/// True when `path` starts with `base`, comparing the way the system does.
///
/// Windows and macOS keep their file names in a case-insensitive form by
/// default, so `C:\Users` and `c:\users` are the same folder there. Other
/// systems are case-sensitive, and are compared exactly.
pub(super) fn same_start(path: &Path, base: &Path) -> bool {
    compares_case_insensitively(path, base, cfg!(any(windows, target_os = "macos")))
}

/// Whether `base` is the start of `path`, with the case rule given by the
/// caller. Split out so both rules can be tested on any system.
pub(super) fn compares_case_insensitively(path: &Path, base: &Path, insensitive: bool) -> bool {
    if !insensitive {
        return path.starts_with(base);
    }

    let mut path_parts = path.components();
    base.components().all(|part| {
        path_parts
            .next()
            .is_some_and(|other| part.as_os_str().eq_ignore_ascii_case(other.as_os_str()))
    })
}

/// Remove `.` and `..` parts without touching the disk.
pub(super) fn normalise(path: &Path) -> PathBuf {
    use std::path::Component;
    let mut out = PathBuf::new();
    for part in path.components() {
        match part {
            Component::ParentDir => {
                out.pop();
            }
            Component::CurDir => {}
            other => out.push(other.as_os_str()),
        }
    }
    out
}

#[cfg(test)]
mod home_path_tests {
    use super::{compares_case_insensitively, is_within_home};
    use std::path::Path;

    #[test]
    fn a_case_insensitive_system_treats_case_as_the_same_folder() {
        let home = Path::new("/home/Chandler");
        assert!(compares_case_insensitively(
            Path::new("/home/chandler/Saves"),
            home,
            true
        ));
        assert!(!compares_case_insensitively(
            Path::new("/home/chandler/Saves"),
            home,
            false
        ));
    }

    #[test]
    fn a_path_outside_home_is_refused_under_either_rule() {
        let home = Path::new("/home/chandler");
        for insensitive in [true, false] {
            assert!(!compares_case_insensitively(
                Path::new("/home/chandlerx/Saves"),
                home,
                insensitive
            ));
            assert!(!compares_case_insensitively(
                Path::new("/etc/passwd"),
                home,
                insensitive
            ));
        }
    }

    #[test]
    #[cfg(unix)]
    fn a_symlink_cannot_leave_home() {
        let Some(home) = dirs::home_dir() else {
            return;
        };
        let inside = tempfile::tempdir_in(&home).unwrap();
        let outside = tempfile::tempdir().unwrap();
        std::os::unix::fs::symlink(outside.path(), inside.path().join("link")).unwrap();

        assert!(!is_within_home(&inside.path().join("link/save.sav")));
        assert!(is_within_home(&inside.path().join("save.sav")));
    }
}
