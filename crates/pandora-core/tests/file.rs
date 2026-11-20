//! Moving files about, and the names that work on every system.

use pandora_core::file::{is_windows_reserved, replace_file, safe_name};
use std::fs;

#[test]
fn a_file_can_be_put_over_another_one() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let first = temp.path().join("first.txt");
    let second = temp.path().join("second.txt");

    fs::write(&first, "one")?;
    fs::write(&second, "two")?;

    replace_file(&first, &second)?;

    assert!(!first.exists(), "the old file should be gone");
    assert_eq!(fs::read_to_string(&second)?, "one");

    Ok(())
}

#[test]
#[cfg(unix)]
fn a_file_is_not_written_through_a_symlink() -> anyhow::Result<()> {
    use std::os::unix::fs::symlink;

    let temp = tempfile::tempdir()?;
    let victim = temp.path().join("victim");
    let link = temp.path().join("link");
    fs::write(&victim, "keep me")?;
    symlink(&victim, &link)?;

    let error = pandora_core::file::create_private_file(&link).unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
    assert_eq!(fs::read_to_string(victim)?, "keep me");

    Ok(())
}

#[test]
fn a_file_can_be_put_where_nothing_was() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let from = temp.path().join("from.txt");
    let to = temp.path().join("to.txt");

    fs::write(&from, "hello")?;
    replace_file(&from, &to)?;

    assert_eq!(fs::read_to_string(&to)?, "hello");

    Ok(())
}

#[test]
fn names_that_windows_keeps_for_itself_are_found() {
    for name in ["CON", "con", "PRN", "aux", "NUL", "COM1", "LPT9"] {
        assert!(is_windows_reserved(name), "{name} should be reserved");
    }

    for name in ["CONSOLE", "COM0", "LPT0", "Hollow Knight", ""] {
        assert!(!is_windows_reserved(name), "{name} should be allowed");
    }
}

#[test]
fn names_are_made_to_work_everywhere() {
    // The characters that are not allowed anywhere.
    assert_eq!(safe_name("a/b"), "a_b");
    assert_eq!(safe_name("a\\b"), "a_b");
    assert_eq!(safe_name("a:b*c?d"), "a_b_c_d");

    // The folders that point somewhere else.
    assert_eq!(safe_name(".."), "__");
    assert_eq!(safe_name("."), "_");
    assert_eq!(safe_name(""), "_");

    // The names Windows keeps for itself.
    assert_eq!(safe_name("CON"), "CON_");
    assert_eq!(safe_name("nul.txt"), "nul.txt_");

    // The endings Windows will not have.
    assert_eq!(safe_name("game."), "game");
    assert_eq!(safe_name("game "), "game");

    // The names that are fine.
    assert_eq!(safe_name("Hollow Knight"), "Hollow Knight");
    assert_eq!(safe_name("Escape from Tarkov"), "Escape from Tarkov");
}
