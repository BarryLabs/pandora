//! Small helpers for moving files about, the same way on every system.

use std::fs;
use std::io;
use std::path::Path;

/// Move a file over another one.
///
/// On Windows a file cannot be renamed over one that is already there, so the
/// old file is taken away first. Everywhere else the rename is done straight
/// away, which keeps the file in place until the new one is ready.
pub fn replace_file(from: &Path, to: &Path) -> io::Result<()> {
    match fs::rename(from, to) {
        Ok(()) => Ok(()),
        Err(e) if to.exists() && can_replace(&e) => {
            fs::remove_file(to)?;
            fs::rename(from, to)
        }
        Err(e) => Err(e),
    }
}

/// Whether the error means the file is in the way, rather than something
/// being wrong.
fn can_replace(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::AlreadyExists | io::ErrorKind::PermissionDenied
    )
}

/// Whether a name can be used as a file or folder name on Windows.
///
/// Windows keeps a list of names for its own devices, and does not allow a
/// name to end in a dot or a space. A game with one of those names would
/// fail to be backed up.
/// The names Windows keeps for its own devices.
const RESERVED: &[&str] = &[
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
    "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

#[must_use]
pub fn is_windows_reserved(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or(name).to_ascii_uppercase();

    RESERVED.contains(&stem.as_str()) || name.ends_with('.') || name.ends_with(' ')
}

/// Make a name that every system will accept as a file or folder name.
///
/// The characters that are not allowed anywhere are replaced, and the names
/// that Windows keeps for itself are given an extra letter.
#[must_use]
pub fn safe_name(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
            c if (c as u32) < 0x20 => '_',
            c => c,
        })
        .collect();

    // "." and ".." would point at another folder.
    let cleaned = match cleaned.as_str() {
        "." | ".." => cleaned.replace('.', "_"),
        _ => cleaned,
    };

    // A name that is left with nothing is no use to anyone.
    if cleaned.is_empty() {
        return "_".to_string();
    }

    // Windows does not allow a name to end in a dot or a space.
    let trimmed = cleaned.trim_end_matches(['.', ' ']).to_string();

    if is_windows_reserved(&trimmed) {
        return format!("{trimmed}_");
    }

    trimmed
}

/// Keep a file to its owner: readable and writable by the user only.
///
/// Backups hold save data and config holds paths, so neither should be
/// readable by other users on the machine. On Windows the file's own access
/// list is used instead, so this does nothing there.
pub fn restrict(path: &Path) -> io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o600))?;
    }
    #[cfg(not(unix))]
    let _ = path;
    Ok(())
}

/// Create a folder, and keep it to its owner, so the files inside cannot be
/// listed by other users.
pub fn create_private_dir(path: &Path) -> io::Result<()> {
    fs::create_dir_all(path)?;
    restrict_dir(path)
}

/// Keep a folder to its owner, so the files inside cannot be listed by others.
pub fn restrict_dir(path: &Path) -> io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o700))?;
    }
    #[cfg(not(unix))]
    let _ = path;
    Ok(())
}

/// Create a file that only its owner can read or write.
///
/// The permissions are set when the file is created, so there is never a
/// moment when it is readable by others. Overwriting an existing file keeps
/// the permissions it was given when it was first made, so this is also
/// applied after creation for any file that was already there.
pub fn create_private_file(path: &Path) -> io::Result<fs::File> {
    if fs::symlink_metadata(path).is_ok_and(|metadata| metadata.file_type().is_symlink()) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "refusing to write through a symbolic link",
        ));
    }

    let mut options = fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
        options.custom_flags(libc::O_NOFOLLOW);
    }
    let file = options.open(path)?;
    restrict(path)?;
    Ok(file)
}

/// Create a new private file without replacing an existing one.
///
/// This is used to reserve names atomically before another process can claim
/// them.
pub fn create_private_file_new(path: &Path) -> io::Result<fs::File> {
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let file = options.open(path)?;
    restrict(path)?;
    Ok(file)
}
