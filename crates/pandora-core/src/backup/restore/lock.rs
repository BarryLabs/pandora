//! The lock that stops two restores of the same save running at once.

use super::{Path, PathBuf, Result, bail, fs};

pub(super) struct Lockfile {
    path: PathBuf,
}

impl Lockfile {
    pub(super) fn new(path: &Path) -> Result<Self> {
        use std::io::Write as _;

        // `create_new` fails atomically if the file exists, so two restores
        // cannot both acquire the lock.
        let mut file = match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)
        {
            Ok(file) => file,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                // A lock left behind by a crashed run would block restores
                // forever, so an abandoned lock is taken over.
                if is_stale_lock(path) {
                    fs::remove_file(path)?;
                    fs::OpenOptions::new()
                        .write(true)
                        .create_new(true)
                        .open(path)?
                } else {
                    bail!(
                        "Restore already in progress. If no other restore is running, remove {} to continue...",
                        path.display()
                    );
                }
            }
            Err(e) => return Err(e.into()),
        };
        file.write_all(std::process::id().to_string().as_bytes())?;
        Ok(Self {
            path: path.to_path_buf(),
        })
    }
}

/// True when a lock file was left behind by a process that is no longer running.
///
/// The lock records the process id of the program that took it. When that
/// process is gone, the lock is stale. A lock whose owner cannot be read is
/// only treated as stale after a long time, so it is never removed while it
/// could still be in use.
pub(super) fn is_stale_lock(path: &Path) -> bool {
    let recorded = fs::read_to_string(path)
        .ok()
        .and_then(|text| text.trim().parse::<u32>().ok());

    recorded.map_or_else(
        || {
            fs::metadata(path)
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| t.elapsed().ok())
                .is_some_and(|age| age > std::time::Duration::from_secs(3600))
        },
        |pid| !crate::process::is_running(pid),
    )
}

impl Drop for Lockfile {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}
