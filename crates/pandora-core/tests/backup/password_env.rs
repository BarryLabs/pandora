//! `PANDORA_PASSWORD` is read by the core, and an empty value is refused.
//!
//! Setting environment variables in the test process is `unsafe` and races
//! with other tests, so each case runs a tiny child process with its own
//! environment. The child is this same test binary, run with a filter.

use pandora_core::backup::crypto::read_password;
use std::process::Command;

const CHILD: &str = "PANDORA_TEST_CHILD_CASE";

/// Only runs in the child process. Prints the outcome for the parent to read.
#[test]
fn password_child() {
    let Ok(case) = std::env::var(CHILD) else {
        return; // Not the child: nothing to do.
    };
    match read_password("Enter password") {
        Ok(p) => println!("OK:{}", p.as_str()),
        Err(e) => println!("ERR:{e}"),
    }
    let _ = case;
}

fn run_child(value: &str) -> String {
    let exe = std::env::current_exe().unwrap();
    let out = Command::new(exe)
        .args(["password_env::password_child", "--exact", "--nocapture"])
        .env(CHILD, value)
        .env("PANDORA_PASSWORD", value)
        .output()
        .unwrap();
    String::from_utf8_lossy(&out.stdout).into_owned()
}

#[test]
fn an_env_password_is_used_as_given() {
    let out = run_child("from_env");
    assert!(out.contains("OK:from_env"), "got: {out}");
}

#[test]
fn an_empty_env_password_is_refused() {
    let out = run_child("");
    assert!(out.contains("ERR:") && !out.contains("OK:"), "got: {out}");
}
