// SPDX-License-Identifier: AGPL-3.0-or-later

//! `list`, `map` and `event start-window --none` on the command line (ADR 0059): `--json` equals the MCP
//! tool's answer on the Luebeck example, and the errors are the CLI's.

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use serde_json::{Value, json};

const BIN: &str = env!("CARGO_BIN_EXE_freemapper-courseplan");

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A temp dir with the Luebeck example project, its map beside it, and the project path.
fn luebeck() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    std::fs::copy(
        repo_root().join("tests/fixtures/maps/luebeck.omap"),
        dir.path().join("luebeck.omap"),
    )
    .unwrap();
    let text = std::fs::read_to_string(
        repo_root().join("tests/fixtures/luebeck-sprint/luebeck-sprint.courseplan.toml"),
    )
    .unwrap()
    .replace("../maps/luebeck.omap", "luebeck.omap");
    let project = dir.path().join("event.courseplan.toml");
    std::fs::write(&project, text).unwrap();
    (dir, project)
}

fn run(lang: &str, args: &[&str]) -> Output {
    Command::new(BIN)
        .env_remove("FREEMAPPER_LANG")
        .env_remove("LC_ALL")
        .env_remove("LC_MESSAGES")
        .env("LANG", "C")
        .arg("--lang")
        .arg(lang)
        .args(args)
        .output()
        .unwrap()
}

fn out(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

fn err(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

/// What the MCP tool answers over stdio, parsed.
fn mcp(tool: &str, arguments: Value) -> Value {
    let mut child = Command::new(BIN)
        .arg("mcp")
        .env("FREEMAPPER_LANG", "en")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let mut stdout = BufReader::new(child.stdout.take().unwrap());
    let mut ask = |id: u64, method: &str, params: Value| -> Value {
        let mut message = json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params });
        if id == 0 {
            message.as_object_mut().unwrap().remove("id");
        }
        writeln!(stdin, "{message}").unwrap();
        stdin.flush().unwrap();
        if id == 0 {
            return Value::Null;
        }
        loop {
            let mut line = String::new();
            assert!(stdout.read_line(&mut line).unwrap() > 0, "server closed");
            let reply: Value = serde_json::from_str(&line).unwrap();
            if reply["id"] == id {
                return reply["result"].clone();
            }
        }
    };
    ask(
        1,
        "initialize",
        json!({
            "protocolVersion": "2025-06-18",
            "capabilities": {},
            "clientInfo": { "name": "test", "version": "1" }
        }),
    );
    ask(0, "notifications/initialized", json!({}));
    let result = ask(
        2,
        "tools/call",
        json!({ "name": tool, "arguments": arguments }),
    );
    drop(ask);
    drop(stdin);
    let _ = child.wait();
    assert_ne!(result["isError"], true, "{result}");
    serde_json::from_str(result["content"][0]["text"].as_str().unwrap()).unwrap()
}

/// The `--json` output of the CLI equals the MCP answer, for one command and tool.
fn same(cli: &[&str], tool: &str, extra: Value) {
    let (_dir, project) = luebeck();
    let path = project.to_str().unwrap();
    let mut args = cli.to_vec();
    args.insert(2.min(args.len()), path);
    args.push("--json");
    let o = run("en", &args);
    assert_eq!(o.status.code(), Some(0), "{}", err(&o));
    let mut arguments = json!({ "project": path });
    for (k, v) in extra.as_object().into_iter().flatten() {
        arguments[k] = v.clone();
    }
    let via_mcp = mcp(tool, arguments);
    let via_cli: Value = serde_json::from_str(&out(&o)).unwrap();
    assert_eq!(via_cli, via_mcp);
}

#[test]
fn list_controls_json_is_the_mcp_answer() {
    same(&["list", "controls"], "list_controls", json!({}));
}

#[test]
fn list_courses_json_is_the_mcp_answer() {
    same(&["list", "courses"], "list_courses", json!({}));
}

#[test]
fn list_specials_json_is_the_mcp_answer() {
    same(&["list", "specials"], "list_specials", json!({}));
}

#[test]
fn list_classes_json_is_the_mcp_answer() {
    same(&["list", "classes"], "list_classes", json!({}));
}

#[test]
fn map_extent_json_is_the_mcp_answer() {
    same(&["map", "extent"], "map_extent", json!({}));
}

#[test]
fn map_near_json_is_the_mcp_answer() {
    same(
        &[
            "map",
            "near",
            "--at",
            "-50.1,-3.6",
            "--radius",
            "12.5",
            "--limit",
            "5",
        ],
        "map_features_near",
        json!({ "x": -50.1, "y": -3.6, "radius_mm": 12.5, "limit": 5 }),
    );
}

#[test]
fn tables_name_what_the_project_has() {
    let (_dir, project) = luebeck();
    let p = project.to_str().unwrap();
    let controls = out(&run("en", &["list", "controls", p]));
    assert!(controls.starts_with("code  kind"), "{controls}");
    assert!(controls.contains("31    control  -50.1,-3.6"), "{controls}");
    let courses = out(&run("en", &["list", "courses", p]));
    assert!(
        courses.contains("individual") && courses.contains("1.287"),
        "{courses}"
    );
    let specials = out(&run("de", &["list", "specials", p]));
    assert!(
        specials.contains("Start") && specials.contains("S1"),
        "{specials}"
    );
    let classes = out(&run("en", &["list", "classes", p]));
    assert!(classes.contains("Offen"), "{classes}");
    let extent = out(&run("de", &["map", "extent", p]));
    assert!(extent.contains("Umfang: -127.55,-102.063 bis"), "{extent}");
    let near = out(&run(
        "en",
        &[
            "map", "near", p, "--at", "0,0", "--radius", "20", "--limit", "2",
        ],
    ));
    assert!(
        near.contains("2 of ") && near.contains("objects shown"),
        "{near}"
    );
}

#[test]
fn start_window_can_be_removed_and_set_again() {
    let (_dir, project) = luebeck();
    let p = project.to_str().unwrap();
    let set = run("en", &["event", "start-window", p, "90"]);
    assert_eq!(set.status.code(), Some(0), "{}", err(&set));
    assert!(
        std::fs::read_to_string(&project)
            .unwrap()
            .contains("start_window_min")
    );
    let none = run("en", &["event", "start-window", p, "--none"]);
    assert_eq!(none.status.code(), Some(0), "{}", err(&none));
    assert_eq!(out(&none).trim(), "removed the start window");
    assert!(
        !std::fs::read_to_string(&project)
            .unwrap()
            .contains("start_window_min")
    );
    let de = run("de", &["event", "start-window", p, "--none"]);
    assert_eq!(out(&de).trim(), "Startfenster entfernt");
    let again = run("en", &["event", "start-window", p, "45"]);
    assert_eq!(again.status.code(), Some(0));
    assert!(
        std::fs::read_to_string(&project)
            .unwrap()
            .contains("start_window_min = 45")
    );
}

#[test]
fn start_window_wants_exactly_one_of_minutes_and_none() {
    let (_dir, project) = luebeck();
    let p = project.to_str().unwrap();
    assert_eq!(
        run("en", &["event", "start-window", p]).status.code(),
        Some(2)
    );
    let both = run("en", &["event", "start-window", p, "5", "--none"]);
    assert_eq!(both.status.code(), Some(2));
    assert_eq!(out(&both), "");
}

#[test]
fn errors_go_to_stderr_with_the_exit_codes() {
    let (dir, project) = luebeck();
    let p = project.to_str().unwrap();
    let missing = dir.path().join("none.courseplan.toml");
    let m = missing.to_str().unwrap();
    for args in [
        vec!["list", "controls", m],
        vec!["list", "courses", m, "--json"],
        vec!["map", "extent", m],
        vec!["map", "near", m, "--at", "0,0", "--radius", "5"],
    ] {
        let o = run("en", &args);
        assert_eq!(o.status.code(), Some(1), "{args:?}");
        assert_eq!(out(&o), "");
        assert!(err(&o).starts_with("error: "), "{}", err(&o));
    }
    for (args, needle) in [
        (
            vec!["map", "near", p, "--at", "1;2", "--radius", "5"],
            "not a point",
        ),
        (
            vec!["map", "near", p, "--at", "0,0", "--radius", "0"],
            "not a radius",
        ),
        (
            vec![
                "map", "near", p, "--at", "0,0", "--radius", "5", "--limit", "x",
            ],
            "whole number",
        ),
    ] {
        let o = run("en", &args);
        assert_eq!(o.status.code(), Some(2), "{args:?}");
        assert!(err(&o).contains(needle), "{}", err(&o));
    }
    let de = run("de", &["list", "controls", m]);
    assert!(err(&de).starts_with("Fehler: "), "{}", err(&de));
    // A map that is gone is reported without a trace on stdout.
    std::fs::remove_file(dir.path().join("luebeck.omap")).unwrap();
    let o = run("en", &["map", "extent", p]);
    assert_eq!(o.status.code(), Some(1));
    assert_eq!(out(&o), "");
}

#[test]
fn course_set_json_equals_the_mcp_answer() {
    same(
        &[
            "course",
            "set",
            "A",
            "--secondary-title",
            "Night",
            "--length",
            "4100",
            "--load",
            "30",
            "--hide-from-reports",
            "--first-number",
            "5",
        ],
        "set_course_details",
        json!({
            "name": "A", "secondary_title": "Night", "length_override_m": 4100.0, "load": 30,
            "hide_from_reports": true, "first_control_number": 5
        }),
    );
}

const REPORTS: [(&str, &str); 4] = [
    ("courses", "report_courses"),
    ("cross-reference", "report_cross_reference"),
    ("leg-lengths", "report_leg_lengths"),
    ("load", "report_load"),
];

#[test]
fn report_courses_json_is_the_mcp_answer() {
    same(&["report", "courses"], "report_courses", json!({}));
}

#[test]
fn report_cross_reference_json_is_the_mcp_answer() {
    same(
        &["report", "cross-reference"],
        "report_cross_reference",
        json!({}),
    );
}

#[test]
fn report_leg_lengths_json_is_the_mcp_answer() {
    same(&["report", "leg-lengths"], "report_leg_lengths", json!({}));
}

#[test]
fn report_load_json_is_the_mcp_answer() {
    same(&["report", "load"], "report_load", json!({}));
}

#[test]
fn report_json_has_the_library_names_and_whole_metres() {
    let (_dir, project) = luebeck();
    let p = project.to_str().unwrap();
    let report = |kind: &str| -> Value {
        let o = run("en", &["report", kind, p, "--json"]);
        assert_eq!(o.status.code(), Some(0), "{}", err(&o));
        serde_json::from_str(&out(&o)).unwrap()
    };
    assert_eq!(
        report("courses")["courses"][0],
        json!({
            "name": "A", "score": false, "controls": 7, "length_m": 1287, "climb_m": 5,
            "load": null, "classes": ["Offen"]
        })
    );
    let cross = report("cross-reference");
    assert_eq!(cross["courses"], json!(["A"]));
    assert_eq!(cross["rows"][0], json!({ "code": "31", "visits": [[1]] }));
    let legs = report("leg-lengths");
    let course = &legs["courses"][0];
    assert_eq!(course["course"], "A");
    assert_eq!(course["legs"][0]["from"], "S1");
    assert_eq!(course["legs"][0]["to"], "31");
    for value in [
        &course["legs"][0]["length_m"],
        &course["min_m"],
        &course["max_m"],
        &course["mean_m"],
    ] {
        assert!(value.is_u64(), "{value}");
    }
    let load = report("load");
    assert_eq!(
        load["controls"][0],
        json!({ "code": "31", "courses": ["A"], "load": 0, "courses_without_load": 1 })
    );
    assert_eq!(load["legs"][0]["courses"], json!(["A"]));
}

/// The words of each line, so that the tests do not depend on the column widths.
fn lines(o: &Output) -> Vec<String> {
    out(o)
        .lines()
        .map(|l| l.split_whitespace().collect::<Vec<_>>().join(" "))
        .collect()
}

#[test]
fn report_tables_have_a_header_and_the_rows() {
    let (_dir, project) = luebeck();
    let p = project.to_str().unwrap();
    let report = |kind: &str| {
        let o = run("en", &["report", kind, p]);
        assert_eq!(o.status.code(), Some(0), "{}", err(&o));
        lines(&o)
    };
    let courses = report("courses");
    assert_eq!(courses[0], "name kind controls km climb m load classes");
    assert_eq!(courses[1], "A individual 7 1.287 5 Offen");
    let cross = report("cross-reference");
    assert_eq!(cross[0], "code A");
    assert_eq!(cross[1], "31 1");
    let legs = report("leg-lengths");
    assert_eq!(legs[0], "course from to km");
    assert!(legs[1].starts_with("A S1 31 0."), "{legs:?}");
    assert!(
        legs.contains(&"course min km max km mean km".to_owned()),
        "{legs:?}"
    );
    let load = report("load");
    assert_eq!(load[0], "code courses load without load");
    assert_eq!(load[1], "31 A 0 1");
    assert!(
        load.contains(&"from to courses load without load".to_owned()),
        "{load:?}"
    );
    let de = run("de", &["report", "courses", p]);
    assert!(out(&de).starts_with("Name "), "{}", out(&de));
}

#[test]
fn report_cross_reference_prints_x_for_a_score_course() {
    let (_dir, project) = luebeck();
    let p = project.to_str().unwrap();
    for args in [
        vec![
            "course",
            "add",
            p,
            "R",
            "--kind",
            "score",
            "--start",
            "S1",
            "--finish",
            "F1",
            "--time-limit",
            "30",
        ],
        vec!["score", "controls", p, "R", "31"],
    ] {
        let o = run("en", &args);
        assert_eq!(o.status.code(), Some(0), "{args:?}: {}", err(&o));
    }
    let table = lines(&run("en", &["report", "cross-reference", p]));
    assert_eq!(table[0], "code A R");
    assert_eq!(table[1], "31 1 x");
    assert_eq!(table[2], "32 2");
    let json: Value = serde_json::from_str(&out(&run(
        "en",
        &["report", "cross-reference", p, "--json"],
    )))
    .unwrap();
    assert_eq!(json["rows"][0]["visits"], json!([[1], [0]]));
}

#[test]
fn reports_of_an_empty_project_exit_with_zero() {
    let (dir, _project) = luebeck();
    let project = dir.path().join("empty.courseplan.toml");
    let p = project.to_str().unwrap();
    let map = dir.path().join("luebeck.omap");
    let o = run("en", &["init", map.to_str().unwrap(), "--project", p]);
    assert_eq!(o.status.code(), Some(0), "{}", err(&o));
    for (kind, _) in REPORTS {
        let o = run("en", &["report", kind, p]);
        assert_eq!(o.status.code(), Some(0), "{kind}: {}", err(&o));
        assert_eq!(out(&o).trim(), "nothing to list", "{kind}");
        let o = run("en", &["report", kind, p, "--json"]);
        assert_eq!(o.status.code(), Some(0), "{kind}: {}", err(&o));
    }
}

#[test]
fn reports_of_a_missing_project_are_errors() {
    let (dir, _project) = luebeck();
    let missing = dir.path().join("none.courseplan.toml");
    for (kind, _) in REPORTS {
        let o = run("en", &["report", kind, missing.to_str().unwrap()]);
        assert_eq!(o.status.code(), Some(1), "{kind}");
        assert_eq!(out(&o), "");
        assert!(err(&o).starts_with("error: "), "{}", err(&o));
    }
}

#[test]
fn report_courses_writes_a_whole_kilometre_as_list_courses_does() {
    let (_dir, project) = luebeck();
    let p = project.to_str().unwrap();
    let set = run("en", &["course", "set", p, "A", "--length", "2000"]);
    assert_eq!(set.status.code(), Some(0), "{}", err(&set));
    for args in [["list", "courses", p], ["report", "courses", p]] {
        let o = run("en", &args);
        let row = lines(&o)[1].clone();
        assert!(row.split(' ').any(|w| w == "2.0"), "{args:?}: {row}");
    }
}
