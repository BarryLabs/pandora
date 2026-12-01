//! Passwords come from a private file, and an empty or exposed one is refused.
//!
//! Setting environment variables in the test process is `unsafe` and races
//! with other tests, so each case runs a tiny child process with its own
//! environment. The child is this same test binary, run with a filter.

use pandora_core::backup::crypto::read_password;
use std::io::Write;
use std::process::Command;
use tempfile::tempdir;

const CHILD: &str = "PANDORA_TEST_CHILD_CASE";

/// Only runs in the child process. Prints the outcome for the parent to read.
#[test]
fn password_child() {
    if std::env::var(CHILD).is_err() {
        return;
    }
    match read_password("Enter password") {
        Ok(p) => println!("OK:{}", p.as_str()),
        Err(e) => println!("ERR:{e}"),
    }
}

/// Run the child with a password file, and no environment password at all.
fn run_child_with_file(contents: &[u8], mode: u32) -> String {
    let dir = tempdir().unwrap();
    let file = dir.path().join("password");
    {
        let mut f = std::fs::File::create(&file).unwrap();
        f.write_all(contents).unwrap();
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(mode)).unwrap();
    }
    #[cfg(not(unix))]
    let _ = mode;

    run_child(&file.to_string_lossy())
}

fn run_child(password_file: &str) -> String {
    let exe = std::env::current_exe().unwrap();
    let out = Command::new(exe)
        .args(["password_env::password_child", "--exact", "--nocapture"])
        .env(CHILD, "1")
        .env("PANDORA_PASSWORD_FILE", password_file)
        .env("PANDORA_PASSWORD", "must-not-be-used")
        .output()
        .unwrap();
    String::from_utf8_lossy(&out.stdout).into_owned()
}

#[test]
fn a_private_password_file_is_used() {
    let out = run_child_with_file(b"from_file\n", 0o600);
    assert!(out.contains("OK:from_file"), "got: {out}");
    assert!(
        !out.contains("must-not-be-used"),
        "the environment password was used: {out}"
    );
}

#[test]
fn a_password_keeps_its_trailing_spaces() {
    let out = run_child_with_file(b"spaces  \r\n", 0o600);
    assert!(out.contains("OK:spaces  "), "got: {out}");
}

#[test]
fn an_empty_password_file_is_refused() {
    let out = run_child_with_file(b"\n", 0o600);
    assert!(out.contains("ERR:") && !out.contains("OK:"), "got: {out}");
}

#[test]
#[cfg(unix)]
fn a_password_file_others_can_read_is_refused() {
    let out = run_child_with_file(b"world readable\n", 0o644);
    assert!(
        out.contains("ERR:") && out.contains("readable by other users"),
        "got: {out}"
    );
}

#[test]
#[cfg(unix)]
fn a_missing_password_file_is_an_error_not_a_prompt() {
    let out = run_child("/nonexistent/pandora/password");
    assert!(
        out.contains("ERR:") && out.contains("Failed to open the password file"),
        "got: {out}"
    );
}
