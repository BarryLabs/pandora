use pandora_core::backup::archive::{should_exclude, unzip_file, zip_dir};
use std::fs;
use std::path::Path;

#[test]
fn patterns_match_the_path_inside_the_save_folder() {
    let patterns = ["*.dat".to_string()];

    assert!(should_exclude(Path::new("cache.dat"), &patterns));
    assert!(should_exclude(Path::new("saves/cache.dat"), &patterns));
    assert!(!should_exclude(Path::new("saves/save.sav"), &patterns));

    assert!(!should_exclude(
        Path::new("save.sav"),
        &["cache".to_string()]
    ));
    assert!(should_exclude(
        Path::new("cache/save.dat"),
        &["cache".to_string()]
    ));
}

#[test]
fn globs_match_a_single_path_component() {
    assert!(should_exclude(
        Path::new("saves/cache.dat"),
        &["*.dat".to_string()]
    ));
    assert!(should_exclude(
        Path::new("saves/slot1.sav"),
        &["slot?.sav".to_string()]
    ));
    assert!(!should_exclude(
        Path::new("saves/slot12.sav"),
        &["slot?.sav".to_string()]
    ));
    assert!(should_exclude(
        Path::new("saves/tmp/cache"),
        &["tmp*".to_string()]
    ));
}

#[test]
fn an_excluded_folder_is_left_out_entirely() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let src = temp.path().join("source");
    let dst = temp.path().join("archive.zip");
    let extract = temp.path().join("extracted");

    fs::create_dir_all(src.join("keep"))?;
    fs::create_dir_all(src.join("skip"))?;
    fs::write(src.join("keep/save.dat"), "save data")?;
    fs::write(src.join("skip/other.dat"), "other data")?;

    zip_dir(&src, &dst, 6, &["skip".to_string()])?;
    unzip_file(&dst, &extract)?;

    assert!(extract.join("keep/save.dat").exists());
    assert!(!extract.join("skip").exists());

    Ok(())
}

#[test]
#[cfg(unix)]
fn symlinked_files_inside_the_backup_are_archived() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let src = temp.path().join("source");
    let dst = temp.path().join("archive.zip");
    let extract = temp.path().join("extracted");

    fs::create_dir_all(&src)?;
    fs::write(src.join("real.sav"), "real save")?;
    std::os::unix::fs::symlink(src.join("real.sav"), src.join("link.sav"))?;

    zip_dir(&src, &dst, 6, &[])?;
    unzip_file(&dst, &extract)?;

    assert!(extract.join("real.sav").exists());
    assert_eq!(fs::read_to_string(extract.join("link.sav"))?, "real save");

    Ok(())
}

#[test]
#[cfg(unix)]
fn symlinked_files_outside_the_backup_are_not_archived() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let src = temp.path().join("source");
    let outside = temp.path().join("outside.sav");
    let dst = temp.path().join("archive.zip");
    let extract = temp.path().join("extracted");

    fs::create_dir_all(&src)?;
    fs::write(&outside, "not a save")?;
    std::os::unix::fs::symlink(&outside, src.join("link.sav"))?;

    zip_dir(&src, &dst, 6, &[])?;
    unzip_file(&dst, &extract)?;

    assert!(!extract.join("link.sav").exists());

    Ok(())
}

#[test]
#[cfg(unix)]
fn a_symlinked_backup_root_is_archived() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let real = temp.path().join("real");
    let link = temp.path().join("link");
    let dst = temp.path().join("archive.zip");
    let extract = temp.path().join("extracted");

    fs::create_dir_all(&real)?;
    fs::write(real.join("save.sav"), "save")?;
    std::os::unix::fs::symlink(&real, &link)?;

    zip_dir(&link, &dst, 6, &[])?;
    unzip_file(&dst, &extract)?;

    assert_eq!(fs::read_to_string(extract.join("save.sav"))?, "save");

    Ok(())
}

#[test]
fn a_zipped_folder_comes_back_unchanged() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let src = temp.path().join("source");
    let dst = temp.path().join("archive.zip");
    let extract = temp.path().join("extracted");

    fs::create_dir_all(src.join("subdir"))?;
    fs::write(src.join("save.dat"), "save data")?;
    fs::write(src.join("subdir/nested.txt"), "nested")?;

    zip_dir(&src, &dst, 6, &[])?;
    unzip_file(&dst, &extract)?;

    assert_eq!(fs::read_to_string(extract.join("save.dat"))?, "save data");
    assert_eq!(
        fs::read_to_string(extract.join("subdir/nested.txt"))?,
        "nested"
    );

    Ok(())
}

#[test]
fn glob_backtracking_handles_multiple_stars() {
    let m = |p: &str| should_exclude(Path::new("a/b/aXbXc.log"), &[p.to_string()]);
    assert!(m("*X*c*"));
    assert!(m("a*b*c.log"));
    assert!(m("*.log"));
    assert!(!m("*X*d*"));
    assert!(!m("*Y*"));
    assert!(should_exclude(Path::new("aaab"), &["*ab".to_string()]));
    assert!(!should_exclude(Path::new("aaa"), &["*ab".to_string()]));
}

#[test]
#[cfg(unix)]
fn an_archive_with_a_symlink_entry_is_refused() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let archive = temp.path().join("hostile.zip");
    let extract = temp.path().join("extracted");

    let mut zip = zip::ZipWriter::new(fs::File::create(&archive)?);
    zip.add_symlink(
        "save.sav",
        "/etc/passwd",
        zip::write::SimpleFileOptions::default(),
    )?;
    zip.finish()?;

    let err = unzip_file(&archive, &extract).expect_err("a symlink entry must be refused");
    assert!(format!("{err:#}").contains("symbolic link"));
    assert!(!extract.join("save.sav").exists());

    Ok(())
}
