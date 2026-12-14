//! The lock that stops two restores of the same save running at once.
//!
//! The lock is the operating system's own file lock, not a file that exists or
//! does not. The system drops it when the process that holds it exits for any
//! reason, including a crash or a power cut, so a restore can never be blocked
//! by a lock that describes a process which is no longer running. Nothing is
//! removed automatically: the holder of the lock is the only thing that can
//! release it.

use super::{Path, Result, bail, fs};
use std::io::Write as _;

pub(super) struct Lockfile {
    file: fs::File,
}

impl Lockfile {
    /// Take the lock, refusing quickly if another restore holds it.
    pub(super) fn new(path: &Path) -> Result<Self> {
        let mut file = fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(path)?;

        if !try_lock(&file)? {
            bail!(
                "Restore already in progress ({}). It will unlock by itself when that \
                 restore finishes or its process exits...",
                describe_holder(path)
            );
        }

        file.set_len(0)?;
        writeln!(file, "{}", std::process::id())?;
        file.flush()?;

        Ok(Self { file })
    }
}

impl Drop for Lockfile {
    fn drop(&mut self) {
        let _ = unlock(&self.file);
    }
}

/// Who is holding the lock, as far as the advisory contents say.
fn describe_holder(path: &Path) -> String {
    let pid = fs::read_to_string(path)
        .ok()
        .and_then(|text| text.trim().parse::<u32>().ok());
    match pid {
        Some(pid) if crate::process::is_running(pid) => format!("process {pid}"),
        Some(pid) => format!("process {pid}, which is no longer running"),
        None => "another process".to_string(),
    }
}

#[cfg(windows)]
fn try_lock(file: &fs::File) -> Result<bool> {
    use std::os::windows::io::AsRawHandle as _;
    use windows_sys::Win32::Foundation::{ERROR_LOCK_VIOLATION, GetLastError};
    use windows_sys::Win32::Storage::FileSystem::{
        LOCKFILE_EXCLUSIVE_LOCK, LOCKFILE_FAIL_IMMEDIATELY, LockFileEx,
    };
    use windows_sys::Win32::System::IO::OVERLAPPED;

    // `LockFile` has no flags, so it would block until the other holder lets
    // go. `LockFileEx` is the one that can fail at once instead.
    let mut overlapped = OVERLAPPED::default();

    // SAFETY: the handle is valid for as long as `file` is, the advisory
    // byte range is within the file, and `overlapped` outlives the call.
    #[allow(unsafe_code)]
    let ok = unsafe {
        LockFileEx(
            file.as_raw_handle(),
            LOCKFILE_EXCLUSIVE_LOCK | LOCKFILE_FAIL_IMMEDIATELY,
            0,
            1,
            0,
            &mut overlapped,
        )
    };
    if ok != 0 {
        return Ok(true);
    }
    // SAFETY: `GetLastError` takes no arguments and has no preconditions.
    #[allow(unsafe_code)]
    let err = unsafe { GetLastError() };
    if err == ERROR_LOCK_VIOLATION {
        return Ok(false);
    }
    Err(std::io::Error::from_raw_os_error(i32::try_from(err).unwrap_or(-1)).into())
}

#[cfg(windows)]
fn unlock(file: &fs::File) -> std::io::Result<()> {
    use std::os::windows::io::AsRawHandle as _;
    use windows_sys::Win32::Storage::FileSystem::UnlockFile;

    // SAFETY: the handle is valid, and unlocks the range that `try_lock` took.
    #[allow(unsafe_code)]
    let ok = unsafe { UnlockFile(file.as_raw_handle(), 0, 0, 1, 0) };
    if ok == 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}

#[cfg(unix)]
fn try_lock(file: &fs::File) -> Result<bool> {
    use std::os::unix::io::AsRawFd as _;

    #[allow(unsafe_code)]
    // SAFETY: the descriptor is owned by `file`, and `flock` only changes the
    // lock state of that open file.
    let result = unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) };
    if result == 0 {
        return Ok(true);
    }
    let error = std::io::Error::last_os_error();
    match error.raw_os_error() {
        Some(libc::EWOULDBLOCK) => Ok(false),
        // Some network filesystems do not support `flock`. Refusing to restore
        // is safer than pretending to hold a lock that does nothing.
        _ => Err(error).map_err(|e| {
            anyhow::anyhow!(
                "Could not lock the save folder ({e}). Restoring is refused so two \
                 restores cannot run at once..."
            )
        }),
    }
}

#[cfg(unix)]
fn unlock(file: &fs::File) -> std::io::Result<()> {
    use std::os::unix::io::AsRawFd as _;
    #[allow(unsafe_code)]
    // SAFETY: the descriptor is owned by `file` and was locked by `try_lock`.
    let result = unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_UN) };
    if result != 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}
