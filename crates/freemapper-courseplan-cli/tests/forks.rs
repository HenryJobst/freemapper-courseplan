// SPDX-License-Identifier: AGPL-3.0-or-later

//! Courses with forks and loops on the command line and through MCP (ADR 0138).

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const BIN: &str = env!("CARGO_BIN_EXE_freemapper-courseplan");

fn run(cwd: &Path, args: &[&str]) -> Output {
    Command::new(BIN)
        .current_dir(cwd)
        .env_remove("FREEMAPPER_LANG")
        .env("LANG", "C")
        .args(["--lang", "en"])
        .args(args)
        .output()
        .unwrap()
}

/// A 1:10000 map with a point at two opposite corners around the controls of `variations.ppen`.
const MAP: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<map xmlns="http://openorienteering.org/apps/mapper/xml/v2" version="9">
<notes></notes>
<georeferencing scale="10000"></georeferencing>
<colors count="0"></colors>
<barrier version="6" required="0.6.0">
<symbols count="1" id="ISSprOM 2019"><symbol type="1" id="0" code="999" name="corner"><point_symbol/></symbol></symbols>
<parts count="1" current="0"><part name="default part"><objects count="2">
<object type="0" symbol="0"><coords count="1">-10000 -200000;</coords></object>
<object type="0" symbol="0"><coords count="1">230000 50000;</coords></object>
</objects></part></parts>
<templates count="0"></templates>
<view><grid/></view>
</barrier>
</map>
"#;

/// A project made from `variations.ppen` in a temp dir.
fn forked() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("v.omap"), MAP).unwrap();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    std::fs::copy(
        root.join("tests/fixtures/ppen/variations.ppen"),
        dir.path().join("v.ppen"),
    )
    .unwrap();
    let out = run(dir.path(), &["init", "v.omap", "--ppen", "v.ppen"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let project = dir.path().join("v.courseplan.toml");
    (dir, project)
}

#[test]
fn list_courses_json_shows_the_forked_courses_and_their_variations() {
    let (dir, project) = forked();
    let out = run(
        dir.path(),
        &["list", "courses", project.to_str().unwrap(), "--json"],
    );
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let courses = json["courses"].as_array().unwrap();
    let find = |name: &str| courses.iter().find(|c| c["name"] == name).unwrap();
    assert_eq!(find("Course 1")["kind"], "forked");
    assert_eq!(find("Course 1")["variations"], 37);
    assert_eq!(find("SimpleForks")["variations"], 4);
}
