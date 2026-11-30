// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

fn args(list: &[&str]) -> Vec<OsString> {
    list.iter().map(OsString::from).collect()
}

#[test]
fn a_bare_call_on_a_console_starts_the_page() {
    let start = bare_start(&args(&["p"]), true).unwrap();
    assert_eq!(
        start,
        BareStart {
            open: true,
            port: 0
        }
    );
    assert_eq!(
        bare_start(
            &args(&["p", "--lang", "de", "--no-browser", "--port", "8123"]),
            true
        )
        .unwrap(),
        BareStart {
            open: false,
            port: 8123
        }
    );
    assert_eq!(
        bare_start(&args(&["p", "--lang=en", "--port=9"]), true)
            .unwrap()
            .port,
        9
    );
}

#[test]
fn scripts_and_every_other_call_keep_the_normal_parser() {
    // Not a console: the help, as before.
    assert_eq!(bare_start(&args(&["p"]), false), None);
    for other in [
        &["p", "--help"][..],
        &["p", "--version"],
        &["p", "info", "x"],
        &["p", "--port", "x"],
        &["p", "--lang"],
        &["p", "--no-browser", "edit", "x"],
        &["p", "-h"],
    ] {
        assert_eq!(bare_start(&args(other), true), None, "{other:?}");
    }
}

fn map_in(dir: &std::path::Path) -> PathBuf {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let map = dir.join("luebeck.omap");
    std::fs::copy(root.join("tests/fixtures/maps/luebeck.omap"), &map).unwrap();
    map
}

#[test]
fn a_map_gets_its_project_next_to_it_and_an_existing_one_is_kept() {
    let tmp = tempfile::tempdir().unwrap();
    let map = map_in(tmp.path());
    let lang = Lang::english();
    let project = project_for(&map, &lang).unwrap();
    assert_eq!(project, tmp.path().join("luebeck.courseplan.toml"));
    assert!(project.is_file());
    std::fs::write(&project, "mine").unwrap();
    assert_eq!(project_for(&map, &lang).unwrap(), project);
    assert_eq!(
        std::fs::read_to_string(&project).unwrap(),
        "mine",
        "never overwritten"
    );
    assert_eq!(project_for(&project, &lang).unwrap(), project);
}

#[test]
fn paths_that_are_no_map_or_project_are_refused_with_a_text() {
    let tmp = tempfile::tempdir().unwrap();
    let lang = Lang::english();
    let notes = tmp.path().join("notes.txt");
    std::fs::write(&notes, "").unwrap();
    for (path, id) in [
        (PathBuf::from("relative/map.omap"), "path"),
        (tmp.path().join("gone.omap"), "found"),
        (notes, "map"),
    ] {
        let error = project_for(&path, &lang).unwrap_err();
        assert!(
            error.len() > 10 && !error.starts_with("editor-"),
            "{id}: {error}"
        );
    }
}
