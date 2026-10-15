use pandora::gametdb;
use std::fs;

const SAMPLE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<datafile>
  <game>
    <id>GMSE01</id>
    <type>GameCube</type>
    <locale lang="KO">
      <title>슈퍼 마리오 선샤인</title>
    </locale>
    <locale lang="EN">
      <title>Super Mario Sunshine</title>
    </locale>
  </game>
  <game>
    <id>GMSE02</id>
    <locale lang="EN">
      <title>Super Mario Sunshine (Second Print)</title>
    </locale>
  </game>
  <game>
    <id>RSBE01</id>
    <locale lang="EN">
      <title>Super Mario Galaxy</title>
    </locale>
  </game>
  <game>
    <id>GZLE01</id>
    <locale lang="FR">
      <title>Zelda (French only)</title>
    </locale>
  </game>
</datafile>
"#;

#[test]
fn gametdb_maps_codes_to_english_titles() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("wiitdb.xml");
    fs::write(&path, SAMPLE).unwrap();

    let titles = gametdb::load(&path).unwrap();
    // The first English title for a code wins, and other languages are ignored.
    assert_eq!(
        titles.get("GMSE").map(String::as_str),
        Some("Super Mario Sunshine")
    );
    assert_eq!(
        titles.get("RSBE").map(String::as_str),
        Some("Super Mario Galaxy")
    );
    assert!(!titles.contains_key("GZLE"));
}

#[test]
fn gametdb_missing_file_is_empty_not_an_error() {
    let dir = tempfile::tempdir().unwrap();
    let titles = gametdb::load(&dir.path().join("wiitdb.xml")).unwrap();
    assert!(titles.is_empty());
}

#[test]
fn gametdb_malformed_file_is_an_error() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("wiitdb.xml");
    fs::write(&path, "<datafile><game><id>GMSE01</id></game></oops>").unwrap();

    assert!(gametdb::load(&path).is_err());
}

#[test]
fn gametdb_prefers_the_base_game_over_revisions_with_the_same_code() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("wiitdb.xml");
    fs::write(
        &path,
        r#"<datafile>
  <game><id>GMSE02</id><locale lang="EN"><title>Super Mario Sunshine Multiplayer</title></locale></game>
  <game><id>GMSE01</id><locale lang="EN"><title>Super Mario Sunshine</title></locale></game>
  <game><id>GMSE04</id><locale lang="EN"><title>Super Mario Eclipse</title></locale></game>
</datafile>"#,
    )
    .unwrap();

    let titles = gametdb::load(&path).unwrap();
    assert_eq!(
        titles.get("GMSE").map(String::as_str),
        Some("Super Mario Sunshine")
    );
}

#[test]
fn gametdb_decodes_xml_entities_in_titles() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("wiitdb.xml");
    fs::write(
        &path,
        r#"<datafile><game><id>RSBE01</id><locale lang="EN"><title>Mario &amp; Luigi &lt;3</title></locale></game></datafile>"#,
    )
    .unwrap();

    let titles = gametdb::load(&path).unwrap();
    assert_eq!(
        titles.get("RSBE").map(String::as_str),
        Some("Mario & Luigi <3")
    );
}
