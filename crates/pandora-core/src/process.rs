//! Asking the operating system whether a process is still running.
//!
//! This is the only place in Pandora that talks to the operating system
//! directly, so the platform-specific calls are kept together and reviewed
//! here. Each system has its own way of answering the question:
//!
//! - Linux exposes each process under `/proc`.
//! - Other Unix systems (macOS, FreeBSD and the rest) answer a signal-zero
//!   probe, which sends nothing.
//! - Windows asks for a handle to the process.

/// Whether a process with this id exists right now.
#[must_use]
pub fn is_running(pid: u32) -> bool {
    imp::is_running(pid)
}

#[cfg(target_os = "linux")]
mod imp {
    use std::path::Path;

    pub fn is_running(pid: u32) -> bool {
        Path::new(&format!("/proc/{pid}")).exists()
    }
}

#[cfg(all(unix, not(target_os = "linux")))]
mod imp {
    pub fn is_running(pid: u32) -> bool {
        let Ok(pid) = i32::try_from(pid) else {
            return false;
        };
        #[allow(unsafe_code)]
        // SAFETY: `kill` with signal 0 performs no action on the target.
        let result = unsafe { libc::kill(pid, 0) };
        result == 0 || std::io::Error::last_os_error().raw_os_error() == Some(libc::EPERM)
    }
}

#[cfg(windows)]
mod imp {
    use windows_sys::Win32::Foundation::{CloseHandle, WAIT_TIMEOUT};
    use windows_sys::Win32::System::Threading::{
        OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject,
    };

    pub fn is_running(pid: u32) -> bool {
        // SAFETY: the handle is checked before it is used, and closed after.
        #[allow(unsafe_code)]
        unsafe {
            let handle = OpenProcess(PROCESS_SYNCHRONIZE, 0, pid);
            if handle.is_null() {
                return false;
            }
            let running = WaitForSingleObject(handle, 0) == WAIT_TIMEOUT;
            CloseHandle(handle);
            running
        }
    }
}

#[cfg(test)]
mod tests {
    use super::is_running;

    #[test]
    fn this_process_is_running() {
        assert!(is_running(std::process::id()));
    }

    #[test]
    fn an_impossible_process_id_is_not_running() {
        assert!(!is_running(u32::MAX - 1));
    }
}
