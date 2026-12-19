// SPDX-License-Identifier: AGPL-3.0-or-later

//! The refusals and the less used shapes of the MCP tools, spoken to over stdio as an agent
//! would: wrong arguments, paths the server must not open, and every kind of special object.

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use serde_json::{Value, json};

struct Session {
    child: Child,
    stdin: Option<ChildStdin>,
    stdout: BufReader<ChildStdout>,
    next_id: u64,
}

impl Session {
    fn start() -> Self {
        Self::spawn("en", &[])
    }

    /// A server in `lang`, with the extra environment variables.
    fn spawn(lang: &str, env: &[(&str, &Path)]) -> Self {
        let mut command = Command::new(env!("CARGO_BIN_EXE_freemapper-courseplan"));
        command
            .arg("mcp")
            .env("FREEMAPPER_LANG", lang)
            .env_remove("LC_ALL")
            .env_remove("LC_MESSAGES")
            .env("LANG", "C")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        for (name, value) in env {
            command.env(name, value);
        }
        let mut child = command.spawn().unwrap();
        let stdin = child.stdin.take().unwrap();
        let stdout = BufReader::new(child.stdout.take().unwrap());
        let mut session = Self {
            child,
            stdin: Some(stdin),
            stdout,
            next_id: 1,
        };
        session.request(
            "initialize",
            json!({
                "protocolVersion": "2025-06-18",
                "capabilities": {},
                "clientInfo": { "name": "test", "version": "1" }
            }),
        );
        session.send(json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }));
        session
    }

    fn send(&mut self, message: Value) {
        let stdin = self.stdin.as_mut().unwrap();
        writeln!(stdin, "{message}").unwrap();
        stdin.flush().unwrap();
    }

    fn request(&mut self, method: &str, params: Value) -> Value {
        let id = self.next_id;
        self.next_id += 1;
        self.send(json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }));
        loop {
            let mut line = String::new();
            assert!(
                self.stdout.read_line(&mut line).unwrap() > 0,
                "server closed"
            );
            let message: Value = serde_json::from_str(&line).unwrap();
            if message["id"] == id {
                return message["result"].clone();
            }
        }
    }

    /// Calls a tool; returns (is_error, text of the first content block).
    fn call(&mut self, tool: &str, arguments: Value) -> (bool, String) {
        let result = self.request(
            "tools/call",
            json!({ "name": tool, "arguments": arguments }),
        );
        let text = result["content"][0]["text"]
            .as_str()
            .unwrap_or_default()
            .to_string();
        (result["isError"] == true, text)
    }

    fn ok(&mut self, tool: &str, arguments: Value) -> Value {
        let (error, text) = self.call(tool, arguments);
        assert!(!error, "{tool}: {text}");
        let value: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(value["ok"], true, "{tool}: {text}");
        value
    }

    /// Calls a tool that must refuse; returns the text of the refusal.
    fn refused(&mut self, tool: &str, arguments: Value) -> String {
        let (error, text) = self.call(tool, arguments);
        assert!(error, "{tool} should refuse, answered: {text}");
        text
    }
}

impl Drop for Session {
    /// Closes the input so that the server exits normally and writes its coverage data.
    fn drop(&mut self) {
        drop(self.stdin.take());
        for _ in 0..100 {
            if matches!(self.child.try_wait(), Ok(Some(_))) {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// A temp dir with the Luebeck map, the project path, and a project created on it.
fn event(session: &mut Session) -> (tempfile::TempDir, PathBuf, Value) {
    let dir = tempfile::tempdir().unwrap();
    let map = dir.path().join("luebeck.omap");
    std::fs::copy(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/maps/luebeck.omap"),
        &map,
    )
    .unwrap();
    let project = dir.path().join("luebeck.courseplan.toml");
    session.ok("init_event", json!({ "map": map, "project": project }));
    let extent = session.ok("map_extent", json!({ "project": project }))["extent"].clone();
    (dir, project, extent)
}

fn point(extent: &Value, fx: f64, fy: f64) -> Value {
    let at = |axis: &str, f: f64| {
        let (lo, hi) = (
            extent["min"][axis].as_f64().unwrap(),
            extent["max"][axis].as_f64().unwrap(),
        );
        lo + (hi - lo) * f
    };
    json!({ "x": at("x", fx), "y": at("y", fy) })
}

/// Start S, finish F, controls 31 and 32, class H10 and course A over both.
fn course_a(session: &mut Session, project: &Path, extent: &Value) {
    let p = |fx, fy| point(extent, fx, fy);
    for (kind, id, at) in [("start", "S", p(0.3, 0.3)), ("finish", "F", p(0.7, 0.7))] {
        session.ok(
            "add_special",
            json!({ "project": project, "kind": kind, "id": id, "at": at }),
        );
    }
    for (code, at) in [("31", p(0.4, 0.5)), ("32", p(0.5, 0.4))] {
        session.ok(
            "add_control",
            json!({ "project": project, "code": code, "at": at }),
        );
    }
    session.ok("add_class", json!({ "project": project, "name": "H10" }));
    session.ok(
        "add_course",
        json!({
            "project": project, "name": "A", "start": "S", "finish": "F",
            "controls": ["31", "32"], "classes": ["H10"]
        }),
    );
}

#[test]
fn every_kind_of_special_object_is_listed_with_its_geometry() {
    let mut session = Session::start();
    let (_dir, project, extent) = event(&mut session);
    course_a(&mut session, &project, &extent);
    let ring = |fx: f64| {
        json!([
            point(&extent, fx, 0.1),
            point(&extent, fx + 0.05, 0.1),
            point(&extent, fx, 0.2)
        ])
    };
    for (kind, id, geometry) in [
        ("first_aid", "FA", json!({ "at": point(&extent, 0.8, 0.8) })),
        ("water", "WA", json!({ "at": point(&extent, 0.2, 0.8) })),
        ("marked_route", "MR", json!({ "points": ring(0.1) })),
        ("forbidden_route", "FR", json!({ "points": ring(0.3) })),
        ("out_of_bounds", "OB", json!({ "points": ring(0.5) })),
        ("dangerous_area", "DA", json!({ "points": ring(0.7) })),
    ] {
        let mut args = json!({ "project": project, "kind": kind, "id": id, "courses": ["A"] });
        for (key, value) in geometry.as_object().unwrap() {
            args[key] = value.clone();
        }
        assert_eq!(session.ok("add_special", args)["id"], id);
    }
    let listed = session.ok("list_specials", json!({ "project": project }));
    let specials = listed["specials"].as_array().unwrap();
    let find = |id: &str| specials.iter().find(|s| s["id"] == id).expect(id);
    for (id, kind) in [
        ("S", "start"),
        ("F", "finish"),
        ("FA", "first_aid"),
        ("WA", "water"),
        ("MR", "marked_route"),
        ("FR", "forbidden_route"),
        ("OB", "out_of_bounds"),
        ("DA", "dangerous_area"),
    ] {
        assert_eq!(find(id)["kind"], kind, "{listed}");
    }
    // A point object has `at`, a drawn one has `points`, never both.
    for id in ["S", "F", "FA", "WA"] {
        assert!(find(id)["at"]["x"].is_f64(), "{id}: {listed}");
        assert!(find(id).get("points").is_none(), "{id}: {listed}");
    }
    for id in ["MR", "FR", "OB", "DA"] {
        assert_eq!(find(id)["points"].as_array().unwrap().len(), 3, "{id}");
        assert!(find(id).get("at").is_none(), "{id}: {listed}");
    }
    // The courses a special applies to are listed for the kinds that have them.
    assert_eq!(find("WA")["courses"], json!(["A"]));
    assert_eq!(find("OB")["courses"], json!(["A"]));
    // Each can be removed again, and only that one.
    session.ok("remove_special", json!({ "project": project, "id": "OB" }));
    let after = session.ok("list_specials", json!({ "project": project }));
    assert_eq!(
        after["specials"].as_array().unwrap().len(),
        specials.len() - 1
    );
    assert!(
        after["specials"]
            .as_array()
            .unwrap()
            .iter()
            .all(|s| s["id"] != "OB")
    );
}

#[test]
fn a_special_object_with_the_wrong_geometry_is_refused_with_its_kind() {
    let mut session = Session::start();
    let (_dir, project, extent) = event(&mut session);
    let at = point(&extent, 0.5, 0.5);
    let points = json!([at, point(&extent, 0.6, 0.5), point(&extent, 0.6, 0.6)]);
    // A single-point kind needs `at`, and no `points`.
    for args in [
        json!({ "kind": "water", "id": "W" }),
        json!({ "kind": "water", "id": "W", "at": at, "points": points }),
    ] {
        let mut args = args;
        args["project"] = json!(project);
        let text = session.refused("add_special", args);
        assert!(
            text.contains("single point") && text.contains("water point"),
            "{text}"
        );
    }
    // A drawn kind needs `points`, and no `at`.
    for args in [
        json!({ "kind": "forbidden_route", "id": "R", "at": at }),
        json!({ "kind": "forbidden_route", "id": "R" }),
    ] {
        let mut args = args;
        args["project"] = json!(project);
        let text = session.refused("add_special", args);
        assert!(
            text.contains("drawn through points") && text.contains("forbidden route"),
            "{text}"
        );
    }
    // Start and finish apply to every course.
    let text = session.refused(
        "add_special",
        json!({ "project": project, "kind": "start", "id": "S", "at": at, "courses": ["A"] }),
    );
    assert!(
        text.contains("every course") && text.contains("start"),
        "{text}"
    );
    // Nothing of that reached the file.
    let listed = session.ok("list_specials", json!({ "project": project }));
    assert_eq!(listed["specials"], json!([]));
    // An id that is taken is refused, not overwritten.
    session.ok(
        "add_special",
        json!({ "project": project, "kind": "start", "id": "S", "at": at }),
    );
    session.refused(
        "add_special",
        json!({ "project": project, "kind": "finish", "id": "S", "at": at }),
    );
}

#[test]
fn the_kind_words_of_the_refusals_are_german_in_a_german_server() {
    let mut session = Session::spawn("de", &[]);
    let (_dir, project, extent) = event(&mut session);
    let text = session.refused(
        "add_special",
        json!({ "project": project, "kind": "water", "id": "W" }),
    );
    assert!(text.contains("einzelner Punkt"), "{text}");
    assert!(!text.contains("water point"), "{text}");
    let text = session.refused(
        "add_special",
        json!({ "project": project, "kind": "start", "id": "S",
                "at": point(&extent, 0.5, 0.5), "courses": ["A"] }),
    );
    assert!(text.contains("jede Bahn"), "{text}");
}

/// Only where the home folder comes from `HOME`: on Windows it comes from the system, and the
/// test cannot move it.
#[cfg(unix)]
#[test]
fn paths_with_a_tilde_are_resolved_in_the_home_folder() {
    let home = tempfile::tempdir().unwrap();
    let mut session = Session::spawn("en", &[("HOME", home.path())]);
    let (dir, project, _) = event(&mut session);
    std::fs::copy(&project, home.path().join("moved.courseplan.toml")).unwrap();
    std::fs::copy(
        dir.path().join("luebeck.omap"),
        home.path().join("luebeck.omap"),
    )
    .unwrap();
    let info = session.ok(
        "event_info",
        json!({ "project": "~/moved.courseplan.toml" }),
    );
    assert_eq!(info["counts"]["controls"], 0, "{info}");
    // The same file under a backslash tilde, as a Windows assistant writes it.
    let info = session.ok(
        "event_info",
        json!({ "project": "~\\moved.courseplan.toml" }),
    );
    assert_eq!(info["counts"]["courses"], 0, "{info}");
    // A tilde with a user name is no home path: it is a relative path.
    let text = session.refused(
        "event_info",
        json!({ "project": "~other/x.courseplan.toml" }),
    );
    assert!(text.contains("relative path"), "{text}");
}

#[test]
fn tools_that_open_or_write_files_refuse_the_wrong_kind_of_path() {
    let mut session = Session::start();
    let (dir, project, _) = event(&mut session);
    let root = dir.path();
    let wrong = |name: &str| root.join(name).display().to_string();
    let cases = [
        (
            "export_iof_xml",
            json!({ "project": project, "path": wrong("courses.txt") }),
            "not an XML file",
        ),
        (
            "export_ppen",
            json!({ "project": project, "path": wrong("courses.xml") }),
            "not a Purple Pen event",
        ),
        (
            "import_ppen",
            json!({ "project": project, "path": wrong("courses.xml") }),
            "not a Purple Pen event",
        ),
        (
            "init_event",
            json!({ "map": wrong("map.png"), "project": wrong("new.courseplan.toml") }),
            "not an OOM map",
        ),
        (
            "event_info",
            json!({ "project": wrong("luebeck.omap") }),
            ".toml",
        ),
    ];
    for (tool, args, expected) in cases {
        let text = session.refused(tool, args);
        assert!(text.contains(expected), "{tool}: {text}");
    }
    // A relative path is refused for the same tools before anything is read.
    for (tool, args) in [
        (
            "export_iof_xml",
            json!({ "project": project, "path": "out.xml" }),
        ),
        (
            "export_ppen",
            json!({ "project": project, "path": "out.ppen" }),
        ),
        (
            "import_ppen",
            json!({ "project": project, "path": "in.ppen" }),
        ),
        (
            "init_event",
            json!({ "map": "map.omap", "project": project }),
        ),
    ] {
        let text = session.refused(tool, args);
        assert!(text.contains("relative path"), "{tool}: {text}");
    }
    assert!(!root.join("courses.txt").exists() && !root.join("courses.xml").exists());
}

#[test]
fn a_project_that_is_not_there_is_refused_with_the_reason() {
    let mut session = Session::start();
    let dir = tempfile::tempdir().unwrap();
    let gone = dir.path().join("gone.courseplan.toml");
    for tool in ["event_info", "list_controls", "check", "map_extent"] {
        let text = session.refused(tool, json!({ "project": gone }));
        assert!(text.contains("gone.courseplan.toml"), "{tool}: {text}");
    }
    let text = session.refused("add_class", json!({ "project": gone, "name": "H10" }));
    assert!(text.contains("gone.courseplan.toml"), "{text}");
    // The tool does not create the file as a side effect.
    assert!(!gone.exists());
}

#[test]
fn set_leg_needs_exactly_one_target_and_a_leg_that_exists() {
    let mut session = Session::start();
    let (_dir, project, extent) = event(&mut session);
    course_a(&mut session, &project, &extent);
    let bend = point(&extent, 0.45, 0.45);
    for args in [
        json!({ "project": project, "name": "A" }),
        json!({ "project": project, "name": "A", "from_start": true, "after": 1 }),
    ] {
        let text = session.refused("set_leg", args);
        assert!(text.contains("from_start or after"), "{text}");
    }
    // The assistant counts legs from 1: zero and a leg past the end do not exist.
    for after in [0, 3, 40] {
        let text = session.refused(
            "set_leg",
            json!({ "project": project, "name": "A", "after": after, "bends": [bend] }),
        );
        assert!(
            text.contains("no control at position"),
            "after {after}: {text}"
        );
    }
    let text = session.refused(
        "set_leg",
        json!({ "project": project, "name": "NoSuchCourse", "after": 1, "bends": [bend] }),
    );
    assert!(text.contains("NoSuchCourse"), "{text}");
    // The first leg, from the start, takes bends and the marked-route flag.
    let set = session.ok(
        "set_leg",
        json!({ "project": project, "name": "A", "from_start": true, "bends": [bend], "taped": true }),
    );
    assert_eq!(
        (set["bends"].clone(), set["taped"].clone()),
        (json!(1), json!(true))
    );
    // The last leg is the one after the last control, and clearing it keeps the flag off.
    let set = session.ok(
        "set_leg",
        json!({ "project": project, "name": "A", "after": 2 }),
    );
    assert_eq!(
        (set["bends"].clone(), set["taped"].clone()),
        (json!(0), json!(false))
    );
}

#[test]
fn course_details_can_be_set_and_taken_back() {
    let mut session = Session::start();
    let (_dir, project, extent) = event(&mut session);
    course_a(&mut session, &project, &extent);
    let climb_of = |session: &mut Session| {
        let info = session.ok("list_courses", json!({ "project": project }));
        (
            info["courses"][0]["climb_m"].clone(),
            info["courses"][0]["print_scale"].clone(),
        )
    };
    assert_eq!(climb_of(&mut session), (Value::Null, Value::Null));
    session.ok(
        "set_course_details",
        json!({ "project": project, "name": "A", "climb_m": 35, "print_scale": 7500 }),
    );
    assert_eq!(climb_of(&mut session), (json!(35), json!(7500)));
    // A value wins over the flag that takes it back; the flag alone takes it back.
    session.ok(
        "set_course_details",
        json!({ "project": project, "name": "A", "climb_m": 40, "no_climb": true }),
    );
    assert_eq!(climb_of(&mut session), (json!(40), json!(7500)));
    session.ok(
        "set_course_details",
        json!({ "project": project, "name": "A", "no_climb": true, "no_print_scale": true }),
    );
    assert_eq!(climb_of(&mut session), (Value::Null, Value::Null));
    // Without any change the call is refused and names the possible ones.
    let text = session.refused(
        "set_course_details",
        json!({ "project": project, "name": "A" }),
    );
    assert!(
        text.contains("nothing to change") && text.contains("no_print_scale"),
        "{text}"
    );
    let text = session.refused(
        "set_course_details",
        json!({ "project": project, "name": "A", "no_climb": false, "no_print_scale": false }),
    );
    assert!(text.contains("nothing to change"), "{text}");
    // Classes are free names, as the design says: the list is replaced as given, and an empty
    // list takes them all away.
    session.ok(
        "set_course_details",
        json!({ "project": project, "name": "A", "classes": ["D99", "H10"] }),
    );
    let info = session.ok("list_courses", json!({ "project": project }));
    assert_eq!(info["courses"][0]["classes"], json!(["D99", "H10"]));
    session.ok(
        "set_course_details",
        json!({ "project": project, "name": "A", "classes": [] }),
    );
    let info = session.ok("list_courses", json!({ "project": project }));
    assert_eq!(info["courses"][0]["classes"], json!([]));
}

#[test]
fn number_placements_need_both_values_in_range() {
    let mut session = Session::start();
    let (_dir, project, extent) = event(&mut session);
    course_a(&mut session, &project, &extent);
    for (args, expected) in [
        (
            json!({ "direction": 90.0 }),
            "direction and gap_mm together",
        ),
        (json!({ "gap_mm": 1.0 }), "direction and gap_mm together"),
        (json!({}), "direction and gap_mm together"),
        (
            json!({ "direction": 90.0, "gap_mm": 1.0, "clear": true }),
            "direction and gap_mm together",
        ),
        (json!({ "direction": 90.0, "gap_mm": 0.0 }), "out of range"),
        (json!({ "direction": 90.0, "gap_mm": -1.0 }), "out of range"),
        (
            json!({ "direction": 90.0, "gap_mm": 5000.0 }),
            "out of range",
        ),
    ] {
        let mut full = json!({ "project": project, "code": "31" });
        for (k, v) in args.as_object().unwrap() {
            full[k] = v.clone();
        }
        let text = session.refused("set_control_number", full);
        assert!(text.contains(expected), "{args}: {text}");
    }
    // A direction is brought into 0 up to 360.
    let set = session.ok(
        "set_control_number",
        json!({ "project": project, "code": "31", "direction": 450.0, "gap_mm": 1.5 }),
    );
    assert_eq!(set["number"]["direction"], 90.0, "{set}");
    assert_eq!(set["number"]["gap_mm"], 1.5, "{set}");
    let set = session.ok(
        "set_control_number",
        json!({ "project": project, "code": "31", "direction": -90.0, "gap_mm": 1.5 }),
    );
    assert_eq!(set["number"]["direction"], 270.0, "{set}");
    let set = session.ok(
        "set_control_number",
        json!({ "project": project, "code": "31", "clear": true }),
    );
    assert_eq!(set["number"], Value::Null, "{set}");
    // The refusals changed nothing: the control still has no placement.
    let controls = session.ok("list_controls", json!({ "project": project }));
    assert_eq!(controls["controls"][0]["number"], Value::Null);
}

#[test]
fn controls_list_their_kind_and_the_description_columns_merge() {
    let mut session = Session::start();
    let (_dir, project, extent) = event(&mut session);
    session.ok(
        "add_control",
        json!({ "project": project, "code": "31", "at": point(&extent, 0.4, 0.4) }),
    );
    session.ok(
        "add_control",
        json!({ "project": project, "code": "X1", "at": point(&extent, 0.5, 0.5),
                "crossing_point": true }),
    );
    let listed = session.ok("list_controls", json!({ "project": project }));
    let kind_of = |code: &str| {
        listed["controls"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["code"] == code)
            .unwrap()["kind"]
            .clone()
    };
    assert_eq!(kind_of("31"), "control");
    assert_eq!(kind_of("X1"), "crossing_point");
    // Columns that are given replace, the others stay; `clear` starts from empty.
    session.ok(
        "describe_control",
        json!({ "project": project, "code": "31", "d": "1.1", "e": "2.1" }),
    );
    let merged = session.ok(
        "describe_control",
        json!({ "project": project, "code": "31", "e": "2.2" }),
    );
    assert_eq!(merged["description"]["d"], "1.1", "{merged}");
    assert_eq!(merged["description"]["e"], "2.2", "{merged}");
    let cleared = session.ok(
        "describe_control",
        json!({ "project": project, "code": "31", "clear": true, "d": "1.2" }),
    );
    assert_eq!(cleared["description"]["d"], "1.2", "{cleared}");
    assert_eq!(cleared["description"]["e"], Value::Null, "{cleared}");
    let text = session.refused(
        "describe_control",
        json!({ "project": project, "code": "99", "d": "1.1" }),
    );
    assert!(text.contains("99"), "{text}");
}

#[test]
fn mcp_describe_control_f_text() {
    let mut session = Session::start();
    let (_dir, project, extent) = event(&mut session);
    session.ok(
        "add_control",
        json!({ "project": project, "code": "31", "at": point(&extent, 0.4, 0.4) }),
    );
    let set = session.ok(
        "describe_control",
        json!({ "project": project, "code": "31", "f_text": " 5x5|3 " }),
    );
    assert_eq!(set["description"]["f_text"], "5x5|3", "{set}");
    let listed = session.ok("list_controls", json!({ "project": project }));
    assert_eq!(listed["controls"][0]["description"]["f_text"], "5x5|3");
    // Other columns keep the text; an empty string clears it.
    let set = session.ok(
        "describe_control",
        json!({ "project": project, "code": "31", "d": "1.1" }),
    );
    assert_eq!(set["description"]["f_text"], "5x5|3", "{set}");
    let cleared = session.ok(
        "describe_control",
        json!({ "project": project, "code": "31", "f_text": "" }),
    );
    assert_eq!(cleared["description"]["f_text"], Value::Null, "{cleared}");
    let text = session.refused(
        "describe_control",
        json!({ "project": project, "code": "31", "f_text": "a\nb" }),
    );
    assert!(text.contains("200"), "{text}");
}

#[test]
fn mcp_describe_special_start_and_finish() {
    let mut session = Session::start();
    let (_dir, project, extent) = event(&mut session);
    for (kind, id, f) in [("start", "S", 0.1), ("finish", "F", 0.9)] {
        session.ok(
            "add_special",
            json!({ "project": project, "kind": kind, "id": id, "at": point(&extent, f, f) }),
        );
    }
    let set = session.ok(
        "describe_special",
        json!({ "project": project, "id": "S", "d": "5.2", "f_text": " 5x5|3 " }),
    );
    assert_eq!(set["id"], "S", "{set}");
    assert_eq!(set["description"]["d"], "5.2", "{set}");
    assert_eq!(set["description"]["f_text"], "5x5|3", "{set}");
    let listed = session.ok("list_specials", json!({ "project": project }));
    let start = listed["specials"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["id"] == "S")
        .unwrap();
    assert_eq!(start["description"]["f_text"], "5x5|3", "{listed}");
    // The other columns stay; clear empties the description first.
    let kept = session.ok(
        "describe_special",
        json!({ "project": project, "id": "S", "e": "5.2" }),
    );
    assert_eq!(kept["description"]["d"], "5.2", "{kept}");
    let cleared = session.ok(
        "describe_special",
        json!({ "project": project, "id": "S", "clear": true }),
    );
    assert_eq!(cleared["description"], json!({}), "{cleared}");
    // A finish has one symbol; an object that is no start or finish has no description.
    session.ok(
        "describe_special",
        json!({ "project": project, "id": "F", "c": "16.1" }),
    );
    session.refused(
        "describe_special",
        json!({ "project": project, "id": "F", "d": "5.2" }),
    );
    session.ok(
        "add_special",
        json!({ "project": project, "kind": "first_aid", "id": "H1", "at": point(&extent, 0.5, 0.5) }),
    );
    let text = session.refused(
        "describe_special",
        json!({ "project": project, "id": "H1", "d": "5.2" }),
    );
    assert!(text.contains("H1"), "{text}");
}

#[test]
fn a_control_code_that_is_taken_or_a_course_name_that_is_taken_is_refused() {
    let mut session = Session::start();
    let (_dir, project, extent) = event(&mut session);
    course_a(&mut session, &project, &extent);
    session.ok(
        "add_course",
        json!({ "project": project, "name": "B", "start": "S", "finish": "F", "controls": ["32"] }),
    );
    let text = session.refused(
        "set_control_code",
        json!({ "project": project, "from": "31", "to": "32" }),
    );
    assert!(text.contains("32"), "{text}");
    let text = session.refused(
        "rename_course",
        json!({ "project": project, "from": "A", "to": "B" }),
    );
    assert!(text.contains('B'), "{text}");
    session.refused(
        "rename_course",
        json!({ "project": project, "from": "Z", "to": "Y" }),
    );
    // Both refusals left the names as they were.
    let courses = session.ok("list_courses", json!({ "project": project }));
    let names: Vec<&str> = courses["courses"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["A", "B"]);
    let controls = session.ok("list_controls", json!({ "project": project }));
    let codes: Vec<&str> = controls["controls"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["code"].as_str().unwrap())
        .collect();
    assert_eq!(codes, ["31", "32"]);
}

#[test]
fn mcp_set_circle_gaps() {
    let mut session = Session::start();
    let (_dir, project, extent) = event(&mut session);
    course_a(&mut session, &project, &extent);
    let set = session.ok(
        "set_circle_gaps",
        json!({ "project": project, "name": "A", "control": 1,
                "gaps": [{ "start": 100, "end": 120 }, { "start": -30, "end": 30 }] }),
    );
    assert_eq!(set["gaps"], 2);
    assert_eq!(set["same_scale_courses"], json!([]));
    let courses = session.ok("list_courses", json!({ "project": project }));
    assert_eq!(
        courses["courses"][0]["gaps"]["stops"][0],
        json!({ "after": 1, "code": "31", "circle": [[100.0, 120.0], [330.0, 390.0]] })
    );
    let set = session.ok(
        "set_circle_gaps",
        json!({ "project": project, "name": "A", "finish": true, "gaps": [{ "start": 0, "end": 10 }] }),
    );
    assert_eq!(set["gaps"], 1);
    let courses = session.ok("list_courses", json!({ "project": project }));
    assert_eq!(
        courses["courses"][0]["gaps"]["finish_circle"],
        json!([[0.0, 10.0]])
    );
    session.ok(
        "set_circle_gaps",
        json!({ "project": project, "name": "A", "control": 1, "gaps": [] }),
    );
    let courses = session.ok("list_courses", json!({ "project": project }));
    assert!(courses["courses"][0]["gaps"]["stops"].is_null());
}

#[test]
fn mcp_set_leg_gaps() {
    let mut session = Session::start();
    let (_dir, project, extent) = event(&mut session);
    course_a(&mut session, &project, &extent);
    let set = session.ok(
        "set_leg_gaps",
        json!({ "project": project, "name": "A", "from_start": true, "gaps": [{ "from": 0.5, "to": 1.0 }] }),
    );
    assert_eq!(set["gaps"], 1);
    session.ok(
        "set_leg_gaps",
        json!({ "project": project, "name": "A", "after": 1, "gaps": [{ "from": 0.2, "to": 0.4 }] }),
    );
    let courses = session.ok("list_courses", json!({ "project": project }));
    let gaps = &courses["courses"][0]["gaps"];
    assert_eq!(gaps["start_leg"], json!([[0.5, 1.0]]));
    assert_eq!(gaps["stops"][0]["leg"], json!([[0.2, 0.4]]));
    let text = session.refused(
        "set_leg_gaps",
        json!({ "project": project, "name": "A", "after": 1, "gaps": [{ "from": 0.2, "to": 1.0e6 }] }),
    );
    assert!(text.contains("beyond the leg"), "{text}");
}

#[test]
fn mcp_set_circle_gaps_needs_exactly_one_target() {
    let mut session = Session::start();
    let (_dir, project, extent) = event(&mut session);
    course_a(&mut session, &project, &extent);
    let gaps = json!([{ "start": 0, "end": 10 }]);
    for args in [
        json!({ "project": project, "name": "A", "gaps": gaps }),
        json!({ "project": project, "name": "A", "control": 1, "finish": true, "gaps": gaps }),
    ] {
        let text = session.refused("set_circle_gaps", args);
        assert!(text.contains("control or finish"), "{text}");
    }
    let text = session.refused(
        "set_circle_gaps",
        json!({ "project": project, "name": "A", "control": 0, "gaps": gaps }),
    );
    assert!(text.contains("no control at position"), "{text}");
}

#[test]
fn mcp_gap_errors_are_localised() {
    let mut session = Session::spawn("de", &[]);
    let (_dir, project, extent) = event(&mut session);
    course_a(&mut session, &project, &extent);
    let text = session.refused(
        "set_circle_gaps",
        json!({ "project": project, "name": "A", "control": 1, "gaps": [{ "start": 5, "end": 5 }] }),
    );
    assert!(text.contains("Lücke"), "{text}");
    let text = session.refused(
        "set_circle_gaps",
        json!({ "project": project, "name": "A", "gaps": [] }),
    );
    assert!(text.contains("control oder finish"), "{text}");
}

#[test]
fn mcp_set_circle_gaps_shares_by_default_and_opts_out() {
    let mut session = Session::start();
    let (_dir, project, extent) = event(&mut session);
    course_a(&mut session, &project, &extent);
    session.ok(
        "add_course",
        json!({ "project": project, "name": "B", "start": "S", "finish": "F", "controls": ["31"] }),
    );
    let set = session.ok(
        "set_circle_gaps",
        json!({ "project": project, "name": "A", "control": 1, "gaps": [{ "start": 10, "end": 40 }] }),
    );
    assert_eq!(set["same_scale_courses"], json!(["B"]));
    let set = session.ok(
        "set_circle_gaps",
        json!({ "project": project, "name": "A", "control": 1, "gaps": [{ "start": 50, "end": 60 }], "same_scale": false }),
    );
    assert_eq!(set["same_scale_courses"], json!([]));
    let courses = session.ok("list_courses", json!({ "project": project }));
    let b = &courses["courses"][1];
    assert_eq!(b["gaps"]["stops"][0]["circle"], json!([[10.0, 40.0]]));
}

#[test]
fn the_new_kinds_are_added_and_listed() {
    let mut session = Session::start();
    let (_dir, project, extent) = event(&mut session);
    let ring = |fx: f64| {
        json!([
            point(&extent, fx, 0.1),
            point(&extent, fx + 0.05, 0.1),
            point(&extent, fx, 0.2)
        ])
    };
    for (kind, id, args) in [
        ("boundary", "B1", json!({ "points": ring(0.1) })),
        ("line", "L1", json!({ "points": ring(0.3) })),
        ("white_out", "W1", json!({ "points": ring(0.5) })),
        (
            "text",
            "T1",
            json!({ "at": point(&extent, 0.7, 0.7), "text": "Hello", "size_mm": 4.5 }),
        ),
    ] {
        let mut call = json!({ "project": project, "kind": kind, "id": id });
        for (k, v) in args.as_object().unwrap() {
            call[k] = v.clone();
        }
        assert_eq!(session.ok("add_special", call)["id"], id);
    }
    let listed = session.ok("list_specials", json!({ "project": project }));
    let specials = listed["specials"].as_array().unwrap();
    let find = |id: &str| specials.iter().find(|s| s["id"] == id).expect(id);
    for (id, kind) in [
        ("B1", "boundary"),
        ("L1", "line"),
        ("W1", "white_out"),
        ("T1", "text"),
    ] {
        assert_eq!(find(id)["kind"], kind, "{listed}");
    }
    assert_eq!(find("W1")["points"].as_array().unwrap().len(), 3);
    assert_eq!(find("T1")["text"], "Hello");
    assert_eq!(find("T1")["size_mm"], 4.5);
    assert!(find("T1")["at"]["x"].is_f64());
    assert!(find("T1").get("points").is_none());
}

#[test]
fn a_text_without_text_is_an_error_sentence() {
    let mut session = Session::start();
    let (_dir, project, extent) = event(&mut session);
    let at = point(&extent, 0.5, 0.5);
    let text = session.refused(
        "add_special",
        json!({ "project": project, "kind": "text", "id": "T", "at": at }),
    );
    assert!(text.contains("text") && text.contains("needs"), "{text}");
    let text = session.refused(
        "add_special",
        json!({ "project": project, "kind": "water", "id": "W", "at": at, "text": "x" }),
    );
    assert!(
        text.contains("water point") && text.contains("text"),
        "{text}"
    );
    let text = session.refused(
        "add_special",
        json!({ "project": project, "kind": "text", "id": "T", "at": at, "text": "  " }),
    );
    assert!(text.contains("T"), "{text}");
    let text = session.refused(
        "add_special",
        json!({ "project": project, "kind": "line", "id": "L", "points": [at] }),
    );
    assert!(text.contains("L"), "{text}");
    let listed = session.ok("list_specials", json!({ "project": project }));
    assert_eq!(listed["specials"], json!([]));
}

#[test]
fn set_special_text_changes_a_text() {
    let mut session = Session::start();
    let (_dir, project, extent) = event(&mut session);
    let at = point(&extent, 0.5, 0.5);
    session.ok(
        "add_special",
        json!({ "project": project, "kind": "text", "id": "T", "at": at, "text": "old" }),
    );
    let answer = session.ok(
        "set_special_text",
        json!({ "project": project, "id": "T", "text": "new", "size_mm": 6.0 }),
    );
    assert_eq!(answer["id"], "T");
    assert_eq!(answer["text"], "new");
    assert_eq!(answer["size_mm"], 6.0);
    let listed = session.ok("list_specials", json!({ "project": project }));
    assert_eq!(listed["specials"][0]["text"], "new");
    session.refused("set_special_text", json!({ "project": project, "id": "T" }));
    session.refused(
        "set_special_text",
        json!({ "project": project, "id": "T", "size_mm": 0.1 }),
    );
    session.ok(
        "add_special",
        json!({ "project": project, "kind": "boundary", "id": "B",
                "points": [at, point(&extent, 0.6, 0.6)] }),
    );
    let text = session.refused(
        "set_special_text",
        json!({ "project": project, "id": "B", "text": "x" }),
    );
    assert!(text.contains("not a text"), "{text}");
}

#[test]
fn errors_for_the_new_kinds_are_german_in_a_german_server() {
    let mut session = Session::spawn("de", &[]);
    let (_dir, project, extent) = event(&mut session);
    let at = point(&extent, 0.5, 0.5);
    let text = session.refused(
        "add_special",
        json!({ "project": project, "kind": "text", "id": "T", "at": at }),
    );
    assert!(text.contains("Text"), "{text}");
    assert!(!text.contains("needs"), "{text}");
    session.ok(
        "add_special",
        json!({ "project": project, "kind": "boundary", "id": "B",
                "points": [at, point(&extent, 0.6, 0.6)] }),
    );
    let text = session.refused(
        "set_special_text",
        json!({ "project": project, "id": "B", "text": "x" }),
    );
    assert!(text.contains("kein Text"), "{text}");
}

#[test]
fn mcp_move_rotate_stretch_special() {
    let mut session = Session::start();
    let (_dir, project, extent) = event(&mut session);
    let (a, b) = (point(&extent, 0.5, 0.5), point(&extent, 0.6, 0.5));
    session.ok(
        "add_special",
        json!({ "project": project, "kind": "line", "id": "L", "points": [a, b] }),
    );
    let x0 = a["x"].as_f64().unwrap();
    let y0 = a["y"].as_f64().unwrap();
    let x1 = b["x"].as_f64().unwrap();
    let near = |v: &Value, want: f64| (v.as_f64().unwrap() - want).abs() < 0.0011;

    let moved = session.ok(
        "move_special",
        json!({ "project": project, "id": "L", "dx": 1.0, "dy": -2.0 }),
    );
    assert_eq!(moved["id"], "L");
    assert!(near(&moved["points"][0]["x"], x0 + 1.0), "{moved}");
    assert!(near(&moved["points"][0]["y"], y0 - 2.0), "{moved}");

    // a turn by 180 degrees about the box centre swaps the two ends
    let turned = session.ok(
        "rotate_special",
        json!({ "project": project, "id": "L", "degrees": 180 }),
    );
    assert!(near(&turned["points"][0]["x"], x1 + 1.0), "{turned}");
    assert!(near(&turned["points"][1]["x"], x0 + 1.0), "{turned}");

    // twice as long, about the first end
    let stretched = session.ok(
        "stretch_special",
        json!({ "project": project, "id": "L", "factor": 2.0,
                "pivot": turned["points"][0] }),
    );
    let len = (stretched["points"][1]["x"].as_f64().unwrap()
        - stretched["points"][0]["x"].as_f64().unwrap())
    .abs();
    assert!((len - 2.0 * (x1 - x0)).abs() < 0.002, "{stretched}");

    let listed = session.ok("list_specials", json!({ "project": project }));
    assert_eq!(listed["specials"][0]["points"], stretched["points"]);

    // a text answers its size too
    session.ok(
        "add_special",
        json!({ "project": project, "kind": "text", "id": "T", "at": a, "text": "hi" }),
    );
    let text = session.ok(
        "stretch_special",
        json!({ "project": project, "id": "T", "factor_x": 2.0, "factor_y": 2.0,
                "pivot": a }),
    );
    assert_eq!(text["text"], "hi");
    assert_eq!(text["size_mm"], 6.0);
}

#[test]
fn mcp_transform_errors_are_localised() {
    let mut session = Session::start();
    let (_dir, project, extent) = event(&mut session);
    let a = point(&extent, 0.5, 0.5);
    session.ok(
        "add_special",
        json!({ "project": project, "kind": "water", "id": "W", "at": a }),
    );
    let text = session.refused(
        "rotate_special",
        json!({ "project": project, "id": "W", "degrees": 10 }),
    );
    assert!(text.contains("pivot"), "{text}");
    let text = session.refused(
        "stretch_special",
        json!({ "project": project, "id": "W", "factor": 1.0, "pivot": a }),
    );
    assert!(text.contains("nothing would change"), "{text}");
    let text = session.refused(
        "stretch_special",
        json!({ "project": project, "id": "W", "factor": 2.0, "factor_x": 2.0, "pivot": a }),
    );
    assert!(text.contains("factor"), "{text}");
    let text = session.refused(
        "move_special",
        json!({ "project": project, "id": "W", "dx": 1.0e6, "dy": 0.0 }),
    );
    assert!(text.contains("outside the map"), "{text}");
    let text = session.refused(
        "move_special",
        json!({ "project": project, "id": "nope", "dx": 1.0, "dy": 0.0 }),
    );
    assert!(text.contains("nope"), "{text}");

    let mut german = Session::spawn("de", &[]);
    let (_dir, project, extent) = event(&mut german);
    let a = point(&extent, 0.5, 0.5);
    german.ok(
        "add_special",
        json!({ "project": project, "kind": "water", "id": "W", "at": a }),
    );
    let text = german.refused(
        "rotate_special",
        json!({ "project": project, "id": "W", "degrees": 10 }),
    );
    assert!(text.contains("Drehpunkt"), "{text}");
}

/// Course A as `list_courses` shows it.
fn listed_a(session: &mut Session, project: &Path) -> Value {
    session.ok("list_courses", json!({ "project": project }))["courses"][0].clone()
}

#[test]
fn mcp_set_course_details_new_values() {
    let mut session = Session::start();
    let (_dir, project, extent) = event(&mut session);
    course_a(&mut session, &project, &extent);
    let set = session.ok(
        "set_course_details",
        json!({
            "project": project, "name": "A", "secondary_title": " Night ", "length_override_m": 4100.04,
            "load": 30, "hide_from_reports": true, "first_control_number": 5
        }),
    );
    let a = listed_a(&mut session, &project);
    for (key, want) in [
        ("secondary_title", json!("Night")),
        ("length_override_m", json!(4100.0)),
        ("load", json!(30)),
        ("hide_from_reports", json!(true)),
        ("first_control_number", json!(5)),
    ] {
        assert_eq!(a[key], want, "{key}");
        assert_eq!(set[key], want, "{key}");
    }
    assert_eq!(a["length_m"], json!(4100.0));
    session.ok(
        "set_course_details",
        json!({
            "project": project, "name": "A", "no_secondary_title": true, "no_length_override": true,
            "no_load": true, "hide_from_reports": false, "first_control_number": 1
        }),
    );
    let a = listed_a(&mut session, &project);
    for key in ["secondary_title", "length_override_m", "load"] {
        assert_eq!(a[key], Value::Null, "{key}");
    }
    assert_eq!(a["hide_from_reports"], json!(false));
    // Every refused value names the course, a negative number too.
    for (key, value) in [
        ("first_control_number", json!(0)),
        ("first_control_number", json!(-1)),
        ("first_control_number", json!(10_000)),
        ("first_control_number", json!(4_294_967_296_u64)),
        ("length_override_m", json!(0)),
        ("load", json!(100_001)),
        ("secondary_title", json!("a\tb")),
    ] {
        let mut args = json!({ "project": project, "name": "A" });
        args[key] = value.clone();
        let text = session.refused("set_course_details", args);
        assert!(text.contains("course A"), "{key} {value}: {text}");
    }
}

#[test]
fn mcp_set_course_details_title_and_no_title_together_is_an_error_sentence() {
    let mut session = Session::start();
    let (_dir, project, extent) = event(&mut session);
    course_a(&mut session, &project, &extent);
    for (value, given, clear) in [
        (json!("Night"), "secondary_title", "no_secondary_title"),
        (json!(4000), "length_override_m", "no_length_override"),
        (json!(3), "load", "no_load"),
    ] {
        let mut args = json!({ "project": project, "name": "A" });
        args[given] = value;
        args[clear] = json!(true);
        let text = session.refused("set_course_details", args);
        assert!(
            text.contains(given) && text.contains(clear) && text.contains("not both"),
            "{text}"
        );
    }
}

#[test]
fn mcp_set_leg_flag_and_taped_together_is_refused() {
    let mut session = Session::start();
    let (_dir, project, extent) = event(&mut session);
    course_a(&mut session, &project, &extent);
    let text = session.refused(
        "set_leg",
        json!({
            "project": project, "name": "A", "after": 1, "bends": [point(&extent, 0.45, 0.45)],
            "taped": true, "flag": "end", "flag_bend": 1
        }),
    );
    assert!(
        text.contains("taped") && text.contains("not both"),
        "{text}"
    );
}

#[test]
fn mcp_set_leg_flag_bend_from_one() {
    let mut session = Session::start();
    let (_dir, project, extent) = event(&mut session);
    course_a(&mut session, &project, &extent);
    let bend = point(&extent, 0.45, 0.45);
    for (kind, from_one) in [("beginning", 1), ("end", 1), ("middle", 1)] {
        let set = session.ok(
            "set_leg",
            json!({
                "project": project, "name": "A", "after": 1, "bends": [bend],
                "flag": kind, "flag_bend": from_one
            }),
        );
        assert_eq!(set["flag"], json!(kind));
        assert_eq!(set["flag_bend"], json!(1));
        assert_eq!(set["taped"], json!(false));
        assert_eq!(listed_a(&mut session, &project)["legs"][1]["flag_bend"], 1);
    }
    for flag_bend in [0, 2, 70_000] {
        let text = session.refused(
            "set_leg",
            json!({
                "project": project, "name": "A", "after": 1, "bends": [bend],
                "flag": "end", "flag_bend": flag_bend
            }),
        );
        assert!(
            text.contains("course A") && text.contains(&format!("bend {flag_bend},")),
            "{text}"
        );
    }
    for lone in [json!({ "flag": "end" }), json!({ "flag_bend": 1 })] {
        let mut args = json!({ "project": project, "name": "A", "after": 1, "bends": [bend] });
        args.as_object_mut()
            .unwrap()
            .extend(lone.as_object().unwrap().clone());
        let text = session.refused("set_leg", args);
        assert!(text.contains("flag and flag_bend"), "{text}");
    }
}

#[test]
fn mcp_set_leg_without_flag_keeps_or_clears_as_taped_does() {
    let mut session = Session::start();
    let (_dir, project, extent) = event(&mut session);
    course_a(&mut session, &project, &extent);
    let (one, two) = (point(&extent, 0.45, 0.45), point(&extent, 0.42, 0.42));
    let leg = |session: &mut Session, more: Value| {
        let mut args = json!({ "project": project, "name": "A", "from_start": true });
        args.as_object_mut()
            .unwrap()
            .extend(more.as_object().unwrap().clone());
        let set = session.ok("set_leg", args);
        (
            set["taped"].clone(),
            set["flag"].clone(),
            set["flag_bend"].clone(),
            set["flag_removed"].clone(),
        )
    };
    let part = json!({ "bends": [one], "flag": "end", "flag_bend": 1 });
    leg(&mut session, part.clone());
    // Neither taped nor flag: the part follows its bend point.
    assert_eq!(
        leg(&mut session, json!({ "bends": [two, one] })),
        (json!(false), json!("end"), json!(2), json!(false))
    );
    // The flagged bend is gone: so is the part, and the answer says so.
    assert_eq!(
        leg(&mut session, json!({ "bends": [two] })),
        (json!(false), Value::Null, Value::Null, json!(true))
    );
    // `taped` given, true or false, decides the whole leg and drops the part.
    leg(&mut session, part.clone());
    assert_eq!(
        leg(&mut session, json!({ "bends": [one], "taped": false })),
        (json!(false), Value::Null, Value::Null, json!(true))
    );
    leg(&mut session, part);
    assert_eq!(
        leg(&mut session, json!({ "bends": [one], "taped": true })),
        (json!(true), Value::Null, Value::Null, json!(false))
    );
    // A leg taped as a whole loses the flag when `taped` is left out, as before.
    assert_eq!(
        leg(&mut session, json!({ "bends": [one] })),
        (json!(false), Value::Null, Value::Null, json!(false))
    );
}

#[test]
fn mcp_event_info_reports_both_lengths() {
    let mut session = Session::start();
    let (_dir, project, extent) = event(&mut session);
    course_a(&mut session, &project, &extent);
    session.ok(
        "set_course_details",
        json!({ "project": project, "name": "A", "length_override_m": 4100 }),
    );
    let a = session.ok("event_info", json!({ "project": project }))["courses"][0].clone();
    assert_eq!(a["length_m"], json!(4100.0));
    assert_eq!(a["length_km"], json!(4.1));
    assert_eq!(a["length_override_m"], json!(4100.0));
    let measured = a["measured_length_m"].as_f64().unwrap();
    assert!(measured > 0.0 && (measured - 4100.0).abs() > 1.0, "{a}");
}

#[test]
fn the_course_listings_describe_the_reported_length_and_the_legs() {
    for lang in ["en", "de"] {
        let mut session = Session::spawn(lang, &[]);
        let reply = session.request("tools/list", json!({}));
        let tools = reply["tools"].as_array().unwrap();
        for name in ["event_info", "list_courses"] {
            let tool = tools.iter().find(|t| t["name"] == name).unwrap();
            let text = tool["description"].as_str().unwrap();
            for word in [
                "length_m",
                "length_override_m",
                "measured_length_m",
                "legs",
                "flag_bend",
                "secondary_title",
                "first_control_number",
            ] {
                assert!(text.contains(word), "{lang} {name} {word}: {text}");
            }
        }
    }
}

#[test]
fn the_german_flag_refusals_start_with_a_capital() {
    let mut session = Session::spawn("de", &[]);
    let (_dir, project, extent) = event(&mut session);
    course_a(&mut session, &project, &extent);
    let text = session.refused(
        "set_leg",
        json!({
            "project": project, "name": "A", "after": 1, "taped": true,
            "flag": "end", "flag_bend": 1
        }),
    );
    assert!(text.contains("Gib entweder taped"), "{text}");
    let text = session.refused(
        "set_course_details",
        json!({ "project": project, "name": "A", "load": 1, "no_load": true }),
    );
    assert!(text.contains("Gib entweder load"), "{text}");
}

/// A file that passes the magic-byte check for a PNG.
fn png_file(dir: &Path, name: &str) -> PathBuf {
    let path = dir.join(name);
    let mut bytes = b"\x89PNG\r\n\x1a\n".to_vec();
    bytes.extend_from_slice(b"not really pixels, but enough for the format check");
    std::fs::write(&path, bytes).unwrap();
    path
}

#[test]
fn mcp_add_special_image_with_relative_path_is_refused() {
    let mut session = Session::start();
    let (_dir, project, extent) = event(&mut session);
    let args = json!({
        "project": project, "kind": "image", "id": "I1",
        "from": point(&extent, 0.2, 0.2), "to": point(&extent, 0.4, 0.4),
        "file": "logo.png",
    });
    let text = session.refused("add_special", args);
    assert!(text.contains("relative path"), "{text}");
    assert_eq!(
        session.ok("list_specials", json!({ "project": project }))["specials"],
        json!([])
    );
}

#[test]
fn mcp_add_special_image_names_an_unreadable_file_and_a_wrong_extension() {
    let mut session = Session::start();
    let (dir, project, extent) = event(&mut session);
    let corners = |file: &Path| {
        json!({
            "project": project, "kind": "image",
            "from": point(&extent, 0.2, 0.2), "to": point(&extent, 0.4, 0.4),
            "file": file,
        })
    };
    let missing = dir.path().join("missing.png");
    let text = session.refused("add_special", corners(&missing));
    assert!(
        text.contains("cannot read") && text.contains("missing.png"),
        "{text}"
    );
    let text_file = dir.path().join("notes.txt");
    std::fs::write(&text_file, "hello").unwrap();
    let text = session.refused("add_special", corners(&text_file));
    assert!(
        text.contains("notes.txt") && text.contains(".png"),
        "{text}"
    );
    let fake = dir.path().join("fake.png");
    std::fs::write(&fake, "no image here").unwrap();
    let text = session.refused("add_special", corners(&fake));
    assert!(text.contains("not a PNG"), "{text}");
}

#[test]
fn mcp_list_specials_hides_image_data() {
    let mut session = Session::start();
    let (dir, project, extent) = event(&mut session);
    let png = png_file(dir.path(), "logo.png");
    let added = session.ok(
        "add_special",
        json!({
            "project": project, "kind": "image",
            "from": point(&extent, 0.2, 0.2), "to": point(&extent, 0.4, 0.4),
            "file": png,
        }),
    );
    let id = added["id"].as_str().unwrap().to_owned();
    assert!(!id.is_empty(), "{added}");
    let (error, raw) = session.call("list_specials", json!({ "project": project }));
    assert!(!error, "{raw}");
    assert!(!raw.contains("iVBORw0KGg"), "image data in {raw}");
    let listed: Value = serde_json::from_str(&raw).unwrap();
    let image = &listed["specials"][0];
    assert_eq!(image["kind"], "image", "{listed}");
    assert_eq!(image["format"], "png", "{listed}");
    assert!(image["bytes"].as_u64().unwrap() > 8, "{listed}");
    assert!(image["hash"].as_str().unwrap().len() >= 8, "{listed}");
    assert_eq!(image["points"].as_array().unwrap().len(), 2, "{listed}");
}

#[test]
fn mcp_new_kinds_are_added_listed_and_numbered_per_kind() {
    let mut session = Session::start();
    let (_dir, project, extent) = event(&mut session);
    let p = |fx, fy| point(&extent, fx, fy);
    let add = |session: &mut Session, args: Value| {
        let mut args = args;
        args["project"] = json!(project);
        session.ok("add_special", args)["id"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    let first = add(
        &mut session,
        json!({ "kind": "registration_mark", "at": p(0.1, 0.1) }),
    );
    let second = add(
        &mut session,
        json!({ "kind": "registration_mark", "at": p(0.2, 0.1) }),
    );
    assert_ne!(first, second);
    add(
        &mut session,
        json!({ "kind": "optional_crossing", "id": "OC", "at": p(0.3, 0.3),
                "orientation_deg": 30.0, "stretch": 1.5 }),
    );
    add(
        &mut session,
        json!({ "kind": "temporary_construction", "id": "TC",
                "points": [p(0.5, 0.5), p(0.6, 0.5), p(0.6, 0.6)] }),
    );
    add(
        &mut session,
        json!({ "kind": "descriptions", "id": "D", "from": p(0.7, 0.7), "to": p(0.9, 0.9),
                "columns": 8 }),
    );
    let listed = session.ok("list_specials", json!({ "project": project }));
    let find = |id: &str| {
        listed["specials"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["id"] == id)
            .unwrap_or_else(|| panic!("{id} in {listed}"))
            .clone()
    };
    assert_eq!(find(&first)["kind"], "registration_mark");
    assert_eq!(find("OC")["orientation_deg"], 30.0, "{listed}");
    assert_eq!(find("OC")["stretch"], 1.5, "{listed}");
    assert_eq!(find("TC")["points"].as_array().unwrap().len(), 3);
    assert_eq!(find("D")["columns"], 8, "{listed}");
    // Wrong shapes are refused with the kind named.
    let refuse = |session: &mut Session, args: Value| {
        let mut args = args;
        args["project"] = json!(project);
        session.refused("add_special", args)
    };
    let text = refuse(
        &mut session,
        json!({ "kind": "image", "from": p(0.2, 0.2), "to": p(0.3, 0.3) }),
    );
    assert!(text.contains("file"), "{text}");
    let text = refuse(
        &mut session,
        json!({ "kind": "descriptions", "at": p(0.2, 0.2) }),
    );
    assert!(text.contains("from") && text.contains("to"), "{text}");
    let text = refuse(
        &mut session,
        json!({ "kind": "registration_mark", "at": p(0.2, 0.2), "orientation_deg": 5.0 }),
    );
    assert!(text.contains("optional_crossing"), "{text}");
}

#[test]
fn mcp_stores_the_corners_of_a_rectangle_and_an_ellipse_in_order() {
    let mut session = Session::start();
    let (_dir, project, extent) = event(&mut session);
    let p = |fx, fy| point(&extent, fx, fy);
    for (kind, id) in [("rectangle", "RECT1"), ("ellipse", "ELLIPSE1")] {
        session.ok(
            "add_special",
            json!({ "project": project, "kind": kind, "from": p(0.6, 0.3), "to": p(0.4, 0.1) }),
        );
        let listed = session.ok("list_specials", json!({ "project": project }));
        let shape = listed["specials"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["id"] == id)
            .unwrap_or_else(|| panic!("{id} in {listed}"))
            .clone();
        let pts = shape["points"].as_array().unwrap();
        assert!(
            pts[0]["x"].as_f64() < pts[1]["x"].as_f64()
                && pts[0]["y"].as_f64() < pts[1]["y"].as_f64(),
            "{shape}"
        );
    }
}

#[test]
fn mcp_adds_a_rectangle_and_an_ellipse_with_a_look_and_refuses_the_wrong_arguments() {
    let mut session = Session::start();
    let (_dir, project, extent) = event(&mut session);
    let p = |fx, fy| point(&extent, fx, fy);
    let first = session.ok(
        "add_special",
        json!({ "project": project, "kind": "rectangle", "from": p(0.1, 0.1), "to": p(0.3, 0.2),
                "corner_radius_mm": 2.0 }),
    );
    assert_eq!(first["id"], "RECT1", "{first}");
    let second = session.ok(
        "add_special",
        json!({ "project": project, "kind": "ellipse", "from": p(0.4, 0.1), "to": p(0.6, 0.3) }),
    );
    assert_eq!(second["id"], "ELLIPSE1", "{second}");
    for id in ["RECT1", "ELLIPSE1"] {
        session.ok(
            "set_line_appearance",
            json!({ "project": project, "id": id, "kind": "dashed", "width_mm": 0.6,
                    "gap_mm": 1.0, "dash_mm": 2.0, "color": "black" }),
        );
    }
    let radius = session.ok(
        "set_line_appearance",
        json!({ "project": project, "id": "RECT1", "corner_radius_mm": 4.0 }),
    );
    assert_eq!(radius["corner_radius_mm"], 4.0, "{radius}");
    assert_eq!(radius["appearance"]["kind"], "dashed", "{radius}");
    session.refused(
        "set_line_appearance",
        json!({ "project": project, "id": "ELLIPSE1", "corner_radius_mm": 4.0 }),
    );
    let listed = session.ok("list_specials", json!({ "project": project }));
    let find = |id: &str| {
        listed["specials"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["id"] == id)
            .unwrap_or_else(|| panic!("{id} in {listed}"))
            .clone()
    };
    assert_eq!(find("RECT1")["kind"], "rectangle", "{listed}");
    assert_eq!(find("RECT1")["corner_radius_mm"], 4.0, "{listed}");
    assert_eq!(find("RECT1")["points"].as_array().unwrap().len(), 2);
    assert_eq!(find("RECT1")["appearance"]["kind"], "dashed", "{listed}");
    assert_eq!(find("ELLIPSE1")["kind"], "ellipse", "{listed}");
    assert_eq!(find("ELLIPSE1")["appearance"]["width_mm"], 0.6, "{listed}");
    assert!(
        find("ELLIPSE1").get("corner_radius_mm").is_none(),
        "{listed}"
    );
    let before = std::fs::read_to_string(&project).unwrap();
    let refuse = |session: &mut Session, args: Value| {
        let mut args = args;
        args["project"] = json!(project);
        session.refused("add_special", args)
    };
    let text = refuse(
        &mut session,
        json!({ "kind": "ellipse", "from": p(0.4, 0.1), "to": p(0.6, 0.3), "corner_radius_mm": 1.0 }),
    );
    assert!(text.contains("rectangle"), "{text}");
    let text = refuse(
        &mut session,
        json!({ "kind": "rectangle", "at": p(0.2, 0.2) }),
    );
    assert!(text.contains("from") && text.contains("to"), "{text}");
    refuse(
        &mut session,
        json!({ "kind": "rectangle", "from": p(0.4, 0.1), "to": p(0.6, 0.3),
                "corner_radius_mm": 51.0 }),
    );
    refuse(
        &mut session,
        json!({ "kind": "rectangle", "from": p(0.4, 0.1), "to": p(0.4, 0.3) }),
    );
    // Neither shape turns, and a refused turn changes nothing.
    for id in ["RECT1", "ELLIPSE1"] {
        session.refused(
            "rotate_special",
            json!({ "project": project, "id": id, "degrees": 10.0 }),
        );
    }
    assert_eq!(std::fs::read_to_string(&project).unwrap(), before);
}

#[test]
fn mcp_style_tools_change_a_text_and_a_line_and_refuse_the_wrong_kind() {
    let mut session = Session::start();
    let (_dir, project, extent) = event(&mut session);
    let p = |fx, fy| point(&extent, fx, fy);
    session.ok(
        "add_special",
        json!({ "project": project, "kind": "text", "id": "T", "at": p(0.2, 0.2), "text": "Hi" }),
    );
    session.ok(
        "add_special",
        json!({ "project": project, "kind": "line", "id": "L",
                "points": [p(0.3, 0.3), p(0.5, 0.5)] }),
    );
    let styled = session.ok(
        "set_text_style",
        json!({ "project": project, "id": "T", "font": "Arial", "bold": true,
                "box_width_mm": 40.0, "box_height_mm": 8.0, "color": "cmyk:0,0.5,1,0" }),
    );
    assert_eq!(styled["id"], "T", "{styled}");
    assert_eq!(styled["style"]["bold"], true, "{styled}");
    assert_eq!(
        styled["style"]["color"]["cmyk"],
        json!([0.0, 0.5, 1.0, 0.0]),
        "{styled}"
    );
    let looked = session.ok(
        "set_line_appearance",
        json!({ "project": project, "id": "L", "kind": "dashed", "width_mm": 0.6,
                "gap_mm": 1.0, "dash_mm": 2.0, "color": "black" }),
    );
    assert_eq!(looked["appearance"]["kind"], "dashed", "{looked}");
    let listed = session.ok("list_specials", json!({ "project": project }));
    assert_eq!(listed["specials"][0]["style"]["font"], "Arial", "{listed}");
    assert_eq!(
        listed["specials"][1]["appearance"]["width_mm"], 0.6,
        "{listed}"
    );
    let before = std::fs::read_to_string(&project).unwrap();
    for (tool, args) in [
        ("set_text_style", json!({ "id": "L", "bold": true })),
        ("set_line_appearance", json!({ "id": "T", "width_mm": 1.0 })),
        ("set_text_style", json!({ "id": "T" })),
        ("set_text_style", json!({ "id": "T", "color": "green" })),
    ] {
        let mut args = args;
        args["project"] = json!(project);
        session.refused(tool, args);
    }
    assert_eq!(std::fs::read_to_string(&project).unwrap(), before);
}

#[test]
fn mcp_tool_descriptions_exist_in_de_and_en() {
    for lang in ["en", "de"] {
        let mut session = Session::spawn(lang, &[]);
        let reply = session.request("tools/list", json!({}));
        let tools = reply["tools"].as_array().unwrap();
        for name in ["set_text_style", "set_line_appearance", "add_special"] {
            let tool = tools.iter().find(|t| t["name"] == name).unwrap();
            let description = tool["description"].as_str().unwrap();
            assert!(
                description.len() > 40 && !description.starts_with("mcp-"),
                "{lang} {name}: {description}"
            );
            for (param, property) in tool["inputSchema"]["properties"].as_object().unwrap() {
                let text = property["description"].as_str().unwrap_or_default();
                assert!(
                    text.len() > 8 && !text.starts_with("mcp-"),
                    "{lang} {name}.{param}: {text:?}"
                );
            }
        }
    }
}

#[test]
fn order_special_answers_position_and_count_and_refuses_two_choices() {
    let mut session = Session::start();
    let (_dir, project, extent) = event(&mut session);
    for (id, fx) in [("A", 0.3), ("B", 0.5), ("C", 0.7)] {
        session.ok(
            "add_special",
            json!({ "project": project, "kind": "line", "id": id,
                    "points": [point(&extent, fx, 0.5), point(&extent, fx + 0.05, 0.5)] }),
        );
    }
    let answer = session.ok(
        "order_special",
        json!({ "project": project, "id": "A", "front": true }),
    );
    assert_eq!(
        (answer["position"].clone(), answer["count"].clone()),
        (json!(3), json!(3))
    );
    session.refused(
        "order_special",
        json!({ "project": project, "id": "A", "front": true, "back": true }),
    );
}

#[test]
fn description_texts_are_set_listed_and_refused_when_bad() {
    let mut session = Session::start();
    let (_dir, project, extent) = event(&mut session);
    course_a(&mut session, &project, &extent);
    let answer = session.ok(
        "set_control_text",
        json!({ "project": project, "code": "31", "text": "Gate", "line_before": "Above" }),
    );
    assert_eq!(answer["text"], "Gate");
    assert_eq!(answer["line_before"], "Above");
    assert_eq!(answer["line_after"], Value::Null);
    session.ok(
        "set_special_text_lines",
        json!({ "project": project, "id": "S", "line_after": "Go" }),
    );
    let visit = session.ok(
        "set_visit_text",
        json!({ "project": project, "name": "A", "after": 2, "line_before": "Care" }),
    );
    assert_eq!(visit["line_before"], "Care");
    session.ok(
        "set_symbol_text",
        json!({ "project": project, "symbol": "6.2", "lang": "en", "text": "flamingo" }),
    );
    session.ok(
        "set_description_settings",
        json!({ "project": project, "standard": "2004", "language": "en" }),
    );
    let controls = session.ok("list_controls", json!({ "project": project }));
    let first = controls["controls"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["code"] == "31")
        .unwrap();
    assert_eq!(first["texts"]["text"], "Gate");
    let specials = session.ok("list_specials", json!({ "project": project }));
    let start = specials["specials"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["id"] == "S")
        .unwrap();
    assert_eq!(start["texts"]["line_after"], "Go");
    let courses = session.ok("list_courses", json!({ "project": project }));
    assert_eq!(courses["courses"][0]["visit_texts"][0]["after"], 2);
    let info = session.ok("event_info", json!({ "project": project }));
    assert_eq!(info["descriptions"]["standard"], "2004");
    assert_eq!(info["descriptions"]["symbols"][0]["symbol"], "6.2");
    // Refusals leave the project as it was.
    for (tool, args) in [
        ("set_control_text", json!({ "code": "31" })),
        ("set_control_text", json!({ "code": "99", "text": "x" })),
        (
            "set_control_text",
            json!({ "code": "31", "text": "x".repeat(201) }),
        ),
        ("set_special_text_lines", json!({ "id": "A", "text": "x" })),
        (
            "set_visit_text",
            json!({ "name": "A", "after": 0, "line_before": "x" }),
        ),
        (
            "set_visit_text",
            json!({ "name": "A", "after": 9, "line_before": "x" }),
        ),
        ("set_description_settings", json!({ "standard": "1999" })),
        (
            "set_description_settings",
            json!({ "standard": "2004", "no_standard": true }),
        ),
        (
            "set_symbol_text",
            json!({ "symbol": "99.9", "lang": "en", "text": "x" }),
        ),
        ("set_symbol_text", json!({ "symbol": "6.2", "lang": "en" })),
        (
            "set_symbol_text",
            json!({ "symbol": "5.2", "remove": true }),
        ),
    ] {
        let mut args = args;
        args["project"] = json!(project);
        let text = session.refused(tool, args);
        assert!(!text.is_empty(), "{tool}");
    }
    let again = session.ok("list_controls", json!({ "project": project }));
    assert_eq!(again, controls);
}

#[test]
fn removing_a_symbol_text_with_a_form_removes_only_that_form() {
    let mut session = Session::start();
    let (_dir, project, _extent) = event(&mut session);
    for (text, plural) in [("flamingo", false), ("flamingos", true)] {
        session.ok(
            "set_symbol_text",
            json!({ "project": project, "symbol": "6.2", "lang": "en", "text": text, "plural": plural }),
        );
    }
    let answer = session.ok(
        "set_symbol_text",
        json!({ "project": project, "symbol": "6.2", "lang": "en", "plural": true, "remove": true }),
    );
    assert_eq!(answer["removed"], true);
    let info = session.ok("event_info", json!({ "project": project }));
    let texts = &info["descriptions"]["symbols"][0]["texts"];
    assert_eq!(texts.as_array().unwrap().len(), 1, "{info}");
    assert_eq!(texts[0]["text"], "flamingo");
    // Without a form, the whole language goes.
    session.ok(
        "set_symbol_text",
        json!({ "project": project, "symbol": "6.2", "lang": "en", "remove": true }),
    );
    let info = session.ok("event_info", json!({ "project": project }));
    assert!(
        info.get("descriptions").is_none() || info["descriptions"]["symbols"] == json!([]),
        "{info}"
    );
}

#[test]
fn punch_patterns_and_the_card_are_set_listed_and_refused_when_bad() {
    let mut session = Session::start();
    let (_dir, project, extent) = event(&mut session);
    course_a(&mut session, &project, &extent);
    let answer = session.ok(
        "set_punch_pattern",
        json!({ "project": project, "code": "31", "rows": ["10", "01"] }),
    );
    assert_eq!(answer["size"], 2);
    assert_eq!(answer["rows"], json!(["10", "01"]));
    let card = session.ok(
        "set_punch_card",
        json!({ "project": project, "rows": 4, "top_to_bottom": true }),
    );
    assert_eq!(card["rows"], 4);
    assert_eq!(card["columns"], Value::Null);
    let controls = session.ok("list_controls", json!({ "project": project }));
    let first = controls["controls"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["code"] == "31")
        .unwrap();
    assert_eq!(first["punch"], json!(["10", "01"]));
    let info = session.ok("event_info", json!({ "project": project }));
    assert_eq!(info["punch_card"]["top_to_bottom"], true);
    // Refusals leave the project as it was.
    for (tool, args) in [
        ("set_punch_pattern", json!({ "code": "31" })),
        ("set_punch_pattern", json!({ "code": "99", "rows": ["1"] })),
        (
            "set_punch_pattern",
            json!({ "code": "31", "rows": ["10", "1"] }),
        ),
        (
            "set_punch_pattern",
            json!({ "code": "31", "rows": ["12", "01"] }),
        ),
        (
            "set_punch_pattern",
            json!({ "code": "31", "rows": ["1"], "clear": true }),
        ),
        ("set_punch_card", json!({})),
        ("set_punch_card", json!({ "rows": 0 })),
        ("set_punch_card", json!({ "columns": 17 })),
        ("set_punch_card", json!({ "rows": 3, "none": true })),
    ] {
        let mut args = args;
        args["project"] = json!(project);
        session.refused(tool, args);
    }
    let after = session.ok("list_controls", json!({ "project": project }));
    assert_eq!(after, controls);
    session.ok(
        "set_punch_pattern",
        json!({ "project": project, "code": "31", "clear": true }),
    );
    session.ok(
        "set_punch_card",
        json!({ "project": project, "none": true }),
    );
    let info = session.ok("event_info", json!({ "project": project }));
    assert!(info.get("punch_card").is_none());
}

#[test]
fn the_appearance_is_set_listed_refused_when_bad_and_reset() {
    let mut session = Session::start();
    let (_dir, project, extent) = event(&mut session);
    course_a(&mut session, &project, &extent);
    let info = session.ok("event_info", json!({ "project": project }));
    assert!(info.get("appearance").is_none());
    let answer = session.ok(
        "set_appearance",
        json!({
            "project": project,
            "circle_size_ratio": 1.5,
            "blend": "layer",
            "layer": 2,
            "purple_cmyk": [0.1, 0.2, 0.3, 0.4],
        }),
    );
    assert_eq!(answer["circle_size_ratio"], 1.5);
    assert_eq!(answer["blend"], "layer");
    assert_eq!(answer["layer"], 2);
    assert_eq!(answer["line_width_ratio"], Value::Null);
    assert_eq!(answer["scale_sizes"], Value::Null);
    // a second call changes only the values it gives
    let answer = session.ok(
        "set_appearance",
        json!({ "project": project, "number_font": "Arial", "scale_sizes": "relative_to_15000" }),
    );
    assert_eq!(answer["circle_size_ratio"], 1.5);
    assert_eq!(answer["number_font"], "Arial");
    assert_eq!(answer["scale_sizes"], "relative_to_15000");
    let info = session.ok("event_info", json!({ "project": project }));
    let mut shown = answer.clone();
    shown.as_object_mut().unwrap().remove("ok");
    assert_eq!(info["appearance"], shown);
    // Refusals leave the project as it was.
    let before = info;
    for args in [
        json!({}),
        json!({ "circle_size_ratio": 0.05 }),
        json!({ "circle_size_ratio": 11 }),
        json!({ "center_dot_mm": -1 }),
        json!({ "auto_leg_gap_mm": 21 }),
        json!({ "purple_cmyk": [0, 0, 2, 0] }),
        json!({ "purple_cmyk": [0, 0, 0] }),
        json!({ "number_font": "Comic Sans" }),
        json!({ "scale_sizes": "huge" }),
        json!({ "blend": "mix" }),
        json!({ "blend": "layer" }),
        json!({ "blend": "off", "layer": 3 }),
        json!({ "blend": "layer", "layer": 1001 }),
        json!({ "blend": "layer", "layer": -1 }),
        json!({ "layer": 3 }),
        json!({ "purple_cmyk": [0, 0, 0, 0], "default_purple": true }),
        json!({ "reset": true, "circle_size_ratio": 2 }),
    ] {
        let mut args = args;
        args["project"] = json!(project);
        session.refused("set_appearance", args);
    }
    let after = session.ok("event_info", json!({ "project": project }));
    assert_eq!(after, before);
    let answer = session.ok(
        "set_appearance",
        json!({ "project": project, "default_purple": true }),
    );
    assert_eq!(answer["purple_cmyk"], Value::Null);
    assert_eq!(answer["circle_size_ratio"], 1.5);
    session.ok(
        "set_appearance",
        json!({ "project": project, "reset": true }),
    );
    let info = session.ok("event_info", json!({ "project": project }));
    assert!(info.get("appearance").is_none());
}

#[test]
fn unset_takes_appearance_values_back_to_not_set() {
    let mut session = Session::start();
    let (_dir, project, extent) = event(&mut session);
    course_a(&mut session, &project, &extent);
    session.ok(
        "set_appearance",
        json!({ "project": project, "number_bold": true, "circle_size_ratio": 2 }),
    );
    let answer = session.ok(
        "set_appearance",
        json!({ "project": project, "unset": ["number_bold"] }),
    );
    assert_eq!(answer["number_bold"], Value::Null);
    assert_eq!(answer["circle_size_ratio"], 2.0);
    for args in [
        json!({ "unset": ["colour"] }),
        json!({ "unset": ["circle_size_ratio"], "circle_size_ratio": 3 }),
        json!({ "unset": ["circle_size_ratio"], "reset": true }),
    ] {
        let mut args = args;
        args["project"] = json!(project);
        session.refused("set_appearance", args);
    }
    let info = session.ok("event_info", json!({ "project": project }));
    assert_eq!(info["appearance"]["circle_size_ratio"], 2.0);
}
