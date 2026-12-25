// SPDX-License-Identifier: AGPL-3.0-or-later

//! `--json` of `info`, `check`, `init`, `export`, `import`, `print` and `update --check`: the output is the
//! answer of the MCP tool of the same name (ADR 0115), and the exit codes stay as they are.

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use serde_json::{Value, json};

#[cfg(unix)]
#[path = "support/print_stub.rs"]
mod print_stub;

const BIN: &str = env!("CARGO_BIN_EXE_freemapper-courseplan");

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A temp dir with the Luebeck map, the sprint project and the score project beside it.
struct Event {
    _tmp: tempfile::TempDir,
    dir: PathBuf,
    project: PathBuf,
    score: PathBuf,
    ppen: PathBuf,
}

fn event() -> Event {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("event");
    std::fs::create_dir_all(&dir).unwrap();
    let fixtures = repo_root().join("tests/fixtures");
    std::fs::copy(fixtures.join("maps/luebeck.omap"), dir.join("luebeck.omap")).unwrap();
    let copy = |name: &str, to: &str| {
        let text = std::fs::read_to_string(fixtures.join("luebeck-sprint").join(name))
            .unwrap()
            .replace("../maps/luebeck.omap", "luebeck.omap");
        std::fs::write(dir.join(to), text).unwrap();
        dir.join(to)
    };
    let project = copy("luebeck-sprint.courseplan.toml", "event.courseplan.toml");
    let score = copy("luebeck-score.courseplan.toml", "score.courseplan.toml");
    let ppen = copy("luebeck-sprint.ppen", "source.ppen");
    Event {
        _tmp: tmp,
        dir,
        project,
        score,
        ppen,
    }
}

fn run_in(lang: &str, args: &[&str], envs: &[(&str, &Path)]) -> Output {
    let mut command = Command::new(BIN);
    command
        .env_remove("FREEMAPPER_LANG")
        .env_remove("FREEMAPPER_PRINT")
        .env_remove("LC_ALL")
        .env_remove("LC_MESSAGES")
        .env("LANG", "C")
        .arg("--lang")
        .arg(lang)
        .args(args);
    for (key, value) in envs {
        command.env(key, value);
    }
    command.output().unwrap()
}

fn run(args: &[&str]) -> Output {
    run_in("en", args, &[])
}

fn out(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

fn err(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

fn json_of(o: &Output) -> Value {
    serde_json::from_str(&out(o)).unwrap_or_else(|e| panic!("{e}: {} / {}", out(o), err(o)))
}

/// The raw result of an MCP tool call over stdio.
fn mcp_result(tool: &str, arguments: Value, envs: &[(&str, &Path)]) -> Value {
    let mut command = Command::new(BIN);
    command
        .arg("mcp")
        .env("FREEMAPPER_LANG", "en")
        .env_remove("FREEMAPPER_PRINT")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    for (key, value) in envs {
        command.env(key, value);
    }
    let mut child = command.spawn().unwrap();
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
    result
}

fn mcp(tool: &str, arguments: Value) -> Value {
    let result = mcp_result(tool, arguments, &[]);
    serde_json::from_str(result["content"][0]["text"].as_str().unwrap()).unwrap()
}

/// `value` with the folder of the event replaced, so that two copies can be compared.
fn without_dir(value: &Value, dir: &Path) -> Value {
    let mut text = value.to_string();
    for form in [dir.to_path_buf(), dir.canonicalize().unwrap_or_default()] {
        let plain = form.display().to_string();
        // In JSON text a Windows path has its backslashes doubled.
        text = text.replace(&plain.replace('\\', "\\\\"), "<DIR>");
        text = text.replace(&plain, "<DIR>");
    }
    serde_json::from_str(&text).unwrap()
}

fn s(path: &Path) -> &str {
    path.to_str().unwrap()
}

#[test]
fn info_json_is_the_mcp_answer() {
    let e = event();
    let o = run(&["info", s(&e.project), "--json"]);
    assert_eq!(o.status.code(), Some(0), "{}", err(&o));
    assert_eq!(
        json_of(&o),
        mcp("event_info", json!({ "project": s(&e.project) }))
    );
}

#[test]
fn check_json_is_the_mcp_answer_with_and_without_all() {
    let e = event();
    for all in [false, true] {
        let mut args = vec!["check", s(&e.project), "--json"];
        if all {
            args.push("--all");
        }
        let o = run(&args);
        assert_eq!(o.status.code(), Some(0), "{}", err(&o));
        let via_mcp = mcp("check", json!({ "project": s(&e.project), "all": all }));
        assert_eq!(json_of(&o), via_mcp, "all = {all}");
    }
}

#[test]
fn mcp_check_lists_accepted_findings_and_skipped_rules_only_with_all() {
    let e = event();
    let project = json!({ "project": s(&e.project) });
    let short = mcp("check", project.clone());
    let all = mcp("check", json!({ "project": s(&e.project), "all": true }));
    assert_eq!(short["accepted"], json!([]));
    assert_eq!(short["unmatched"], json!([]));
    assert!(
        short["skipped"]
            .as_array()
            .unwrap()
            .iter()
            .all(|x| x["rule"].is_null()),
        "{short}"
    );
    assert_eq!(short["summary"], all["summary"]);
    assert_eq!(all["accepted"].as_array().unwrap().len(), 1, "{all}");
    assert!(!all["skipped"].as_array().unwrap().is_empty(), "{all}");
    assert_eq!(
        mcp("check", json!({ "project": s(&e.project), "all": false })),
        short
    );
}

#[test]
fn check_json_exits_1_on_an_error_finding_and_0_otherwise() {
    let e = event();
    let moved = run(&["control", "move", s(&e.project), "32", "--at=-50.0,-4.0"]);
    assert_eq!(moved.status.code(), Some(0), "{}", err(&moved));
    let o = run(&["check", s(&e.project), "--json"]);
    assert_eq!(o.status.code(), Some(1), "{}", err(&o));
    let answer = json_of(&o);
    assert_eq!(answer["summary"]["errors"], 1, "{answer}");
    assert_eq!(answer["ok"], true);
}

#[test]
fn init_json_is_the_mcp_answer() {
    let (a, b) = (event(), event());
    let cli_project = a.dir.join("new.courseplan.toml");
    let mcp_project = b.dir.join("new.courseplan.toml");
    let o = run(&[
        "init",
        s(&a.dir.join("luebeck.omap")),
        "--project",
        s(&cli_project),
        "--title",
        "T",
        "--json",
    ]);
    assert_eq!(o.status.code(), Some(0), "{}", err(&o));
    let via_mcp = mcp(
        "init_event",
        json!({
            "map": s(&b.dir.join("luebeck.omap")),
            "project": s(&mcp_project),
            "title": "T",
        }),
    );
    assert_eq!(
        without_dir(&json_of(&o), &a.dir),
        without_dir(&via_mcp, &b.dir)
    );
    assert!(cli_project.exists());
}

#[test]
fn init_json_with_a_purple_pen_event_names_the_project_and_the_import() {
    let e = event();
    let project = e.dir.join("fresh.courseplan.toml");
    let o = run(&[
        "init",
        s(&e.dir.join("luebeck.omap")),
        "--project",
        s(&project),
        "--ppen",
        s(&e.ppen),
        "--json",
    ]);
    assert_eq!(o.status.code(), Some(0), "{}", err(&o));
    let answer = json_of(&o);
    assert_eq!(answer["ok"], true);
    assert!(
        answer["project"]
            .as_str()
            .unwrap()
            .ends_with("fresh.courseplan.toml")
    );
    assert!(answer["controls"].as_u64().unwrap() > 0, "{answer}");
    assert!(answer["notes"].is_array(), "{answer}");
}

#[test]
fn export_json_is_the_mcp_answer_for_all_four_forms() {
    let forms: [(&str, &str, Value); 4] = [
        ("--iof-xml", "out.xml", json!({})),
        ("--ppen", "out.ppen", json!({})),
        ("--csv", "out.csv", json!({ "course": "Score 15" })),
        ("--sheet", "out.md", json!({ "course": "Score 15" })),
    ];
    let tools = [
        "export_iof_xml",
        "export_ppen",
        "export_score_csv",
        "export_score_sheet",
    ];
    for ((flag, file, extra), tool) in forms.iter().zip(tools) {
        let (a, b) = (event(), event());
        let (pa, pb) = if extra.is_null() || extra.as_object().unwrap().is_empty() {
            (&a.project, &b.project)
        } else {
            (&a.score, &b.score)
        };
        let target = a.dir.join(file);
        let mut args = vec!["export", s(pa), flag, s(&target), "--json"];
        if let Some(course) = extra["course"].as_str() {
            args.extend(["--course", course]);
        }
        let o = run(&args);
        assert_eq!(o.status.code(), Some(0), "{flag}: {}", err(&o));
        let mut arguments = json!({ "project": s(pb), "path": s(&b.dir.join(file)) });
        for (k, v) in extra.as_object().unwrap() {
            arguments[k] = v.clone();
        }
        let via_mcp = mcp(tool, arguments);
        assert_eq!(
            without_dir(&json_of(&o), &a.dir),
            without_dir(&via_mcp, &b.dir),
            "{flag}"
        );
        assert!(a.dir.join(file).exists(), "{flag}");
    }
}

#[test]
fn export_json_refuses_several_targets_with_exit_2() {
    let e = event();
    let o = run(&[
        "export",
        s(&e.project),
        "--iof-xml",
        s(&e.dir.join("a.xml")),
        "--ppen",
        s(&e.dir.join("a.ppen")),
        "--json",
    ]);
    assert_eq!(o.status.code(), Some(2), "{}", err(&o));
    assert!(!e.dir.join("a.xml").exists());
    assert!(!e.dir.join("a.ppen").exists());
}

#[test]
fn import_json_is_the_mcp_answer() {
    let (a, b) = (event(), event());
    let o = run(&[
        "import",
        s(&a.project),
        "--ppen",
        s(&a.ppen),
        "--replace",
        "--json",
    ]);
    assert_eq!(o.status.code(), Some(0), "{}", err(&o));
    let via_mcp = mcp(
        "import_ppen",
        json!({ "project": s(&b.project), "path": s(&b.ppen), "replace": true }),
    );
    assert_eq!(json_of(&o), via_mcp);
}

#[test]
fn import_json_without_replace_fails_like_the_text_command() {
    let e = event();
    let text = run(&["import", s(&e.project), "--ppen", s(&e.ppen)]);
    let json = run(&["import", s(&e.project), "--ppen", s(&e.ppen), "--json"]);
    assert_eq!(text.status.code(), Some(1));
    assert_eq!(json.status.code(), Some(1));
    assert_eq!(err(&text), err(&json));
    assert_eq!(out(&json), "");
}

#[cfg(unix)]
mod print {
    use super::*;

    use super::print_stub;

    #[test]
    fn print_json_is_the_mcp_answer() {
        let (a, b) = (event(), event());
        let script = print_stub::StubScript::default();
        let stub_a = print_stub::write(&a.dir.join(".."), &script);
        let stub_b = print_stub::write(&b.dir.join(".."), &script);
        let o = run_in(
            "en",
            &["print", s(&a.project), "--json"],
            &[
                ("FREEMAPPER_PRINT", &stub_a),
                ("PATH", Path::new("/usr/bin:/bin")),
            ],
        );
        assert_eq!(o.status.code(), Some(0), "{}", err(&o));
        let result = mcp_result(
            "print_courses",
            json!({ "project": s(&b.project) }),
            &[
                ("FREEMAPPER_PRINT", &stub_b),
                ("PATH", Path::new("/usr/bin:/bin")),
            ],
        );
        let via_mcp: Value =
            serde_json::from_str(result["content"][0]["text"].as_str().unwrap()).unwrap();
        assert_eq!(
            without_dir(&json_of(&o), &a.dir),
            without_dir(&via_mcp, &b.dir)
        );
        assert_eq!(json_of(&o)["pdfs"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn print_json_with_a_failing_print_exits_1_and_prints_no_json() {
        let e = event();
        let script = print_stub::StubScript {
            export_exit: 1,
            ..print_stub::StubScript::default()
        };
        let stub = print_stub::write(&e.dir.join(".."), &script);
        let o = run_in(
            "en",
            &["print", s(&e.project), "--json"],
            &[
                ("FREEMAPPER_PRINT", &stub),
                ("PATH", Path::new("/usr/bin:/bin")),
            ],
        );
        assert_eq!(o.status.code(), Some(1));
        assert_eq!(out(&o), "");
        assert!(err(&o).contains("exit code 1"), "{}", err(&o));
    }
}

#[test]
fn update_check_json_carries_the_text_of_check_update() {
    let config = tempfile::tempdir().unwrap();
    let o = run_in(
        "en",
        &["update", "--check", "--json"],
        &[("FREEMAPPER_COURSEPLAN_CONFIG_DIR", config.path())],
    );
    assert_eq!(o.status.code(), Some(0), "{}", err(&o));
    let answer = json_of(&o);
    assert_eq!(answer["ok"], true);
    assert_eq!(answer["update_available"], false);
    let tool = mcp_result("check_update", json!({}), &[]);
    assert_eq!(answer["message"], tool["content"][0]["text"], "{answer}");
}

#[test]
fn update_json_needs_check() {
    let o = run(&["update", "--json"]);
    assert_eq!(o.status.code(), Some(2), "{}", err(&o));
}

// ---------------------------------------------------------------------------------------------
// `control`, `special` and `class` commands (Task 2): `--json` is the answer of the tool of the
// same name, and text output, refusals and exit codes stay as they were.

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap()
}

/// Runs the CLI command with `--json` on one copy of the event and the tool on another, and checks
/// that the answers and the resulting project files are equal. `{P}` in `cli` is the project.
fn parity(cli: &[&str], tool: &str, arguments: Value) -> Value {
    parity_after(&[], cli, tool, arguments)
}

/// [`parity`] after the commands in `setup` ran on both copies.
fn parity_after(setup: &[&[&str]], cli: &[&str], tool: &str, arguments: Value) -> Value {
    let (a, b) = (event(), event());
    for e in [&a, &b] {
        for step in setup {
            let args: Vec<String> = step
                .iter()
                .map(|x| x.replace("{P}", s(&e.project)))
                .collect();
            let refs: Vec<&str> = args.iter().map(String::as_str).collect();
            let o = run(&refs);
            assert_eq!(o.status.code(), Some(0), "{step:?}: {}", err(&o));
        }
    }
    let mut args: Vec<String> = cli
        .iter()
        .map(|x| x.replace("{P}", s(&a.project)))
        .collect();
    args.push("--json".to_owned());
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    let o = run(&refs);
    assert_eq!(o.status.code(), Some(0), "{cli:?}: {}", err(&o));
    let mut arguments = arguments;
    arguments["project"] = json!(s(&b.project));
    let via_mcp = mcp(tool, arguments);
    let answer = json_of(&o);
    assert_eq!(answer["ok"], true, "{answer}");
    assert_eq!(answer, via_mcp, "{cli:?}");
    assert_eq!(read(&a.project), read(&b.project), "{cli:?}");
    answer
}

/// Runs a command in English on a fresh event: exit code, stdout and stderr.
fn text_of(cli: &[&str]) -> (i32, String, String) {
    let e = event();
    let args: Vec<String> = cli
        .iter()
        .map(|x| x.replace("{P}", s(&e.project)))
        .collect();
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    let o = run(&refs);
    (o.status.code().unwrap(), out(&o), err(&o))
}

/// A refused command: the exit code, the one error line and the project file byte for byte.
fn refused(cli: &[&str], code: i32, message: &str) {
    let e = event();
    let before = read(&e.project);
    let args: Vec<String> = cli
        .iter()
        .map(|x| x.replace("{P}", s(&e.project)))
        .collect();
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    for json in [false, true] {
        let mut refs = refs.clone();
        if json {
            refs.push("--json");
        }
        let o = run(&refs);
        assert_eq!(o.status.code(), Some(code), "{cli:?}: {}", err(&o));
        assert_eq!(err(&o).trim_end(), message, "{cli:?} json = {json}");
        assert_eq!(out(&o), "", "{cli:?} json = {json}");
        assert_eq!(read(&e.project), before, "{cli:?}");
    }
}

#[test]
fn control_add_remove_describe_number_json_are_the_mcp_answers() {
    parity(
        &["control", "add", "{P}", "--at", "10,10"],
        "add_control",
        json!({ "at": { "x": 10.0, "y": 10.0 } }),
    );
    parity(
        &["control", "add", "{P}", "--at", "11,11", "--crossing-point"],
        "add_control",
        json!({ "at": { "x": 11.0, "y": 11.0 }, "crossing_point": true }),
    );
    let warned = parity(
        &["control", "add", "{P}", "--at", "12,12", "--code", "0123"],
        "add_control",
        json!({ "at": { "x": 12.0, "y": 12.0 }, "code": "0123" }),
    );
    assert_eq!(warned["warnings"].as_array().unwrap().len(), 2, "{warned}");
    let removed = parity(
        &["control", "remove", "{P}", "33"],
        "remove_control",
        json!({ "code": "33" }),
    );
    assert_eq!(removed["left_courses"], json!(["A"]), "{removed}");
    parity(
        &[
            "control", "describe", "{P}", "34", "--f", "10.1", "--f-text", " 5x5|3 ",
        ],
        "describe_control",
        json!({ "code": "34", "f": "10.1", "f_text": " 5x5|3 " }),
    );
    parity(
        &["control", "describe", "{P}", "34", "--clear"],
        "describe_control",
        json!({ "code": "34", "clear": true }),
    );
    parity(
        &[
            "control",
            "number",
            "{P}",
            "34",
            "--direction",
            "370",
            "--gap",
            "3",
        ],
        "set_control_number",
        json!({ "code": "34", "direction": 370.0, "gap_mm": 3.0 }),
    );
    parity(
        &["control", "number", "{P}", "34", "--clear"],
        "set_control_number",
        json!({ "code": "34", "clear": true }),
    );
}

#[test]
fn clear_f_text_is_an_empty_f_text_for_the_tool() {
    let (a, b) = (event(), event());
    for e in [&a, &b] {
        let o = run(&["control", "describe", s(&e.project), "34", "--f-text", "x"]);
        assert_eq!(o.status.code(), Some(0), "{}", err(&o));
    }
    let o = run(&[
        "control",
        "describe",
        s(&a.project),
        "34",
        "--clear-f-text",
        "--json",
    ]);
    assert_eq!(o.status.code(), Some(0), "{}", err(&o));
    let via_mcp = mcp(
        "describe_control",
        json!({ "project": s(&b.project), "code": "34", "f_text": "" }),
    );
    assert_eq!(json_of(&o), via_mcp);
    assert_eq!(read(&a.project), read(&b.project));
}

#[test]
fn special_add_remove_describe_json_are_the_mcp_answers() {
    parity(
        &[
            "special",
            "add",
            "{P}",
            "--kind",
            "water",
            "--id",
            "W1",
            "--at",
            "5,5",
            "--courses",
            "A",
        ],
        "add_special",
        json!({ "kind": "water", "id": "W1", "at": { "x": 5.0, "y": 5.0 }, "courses": ["A"] }),
    );
    parity(
        &[
            "special", "add", "{P}", "--kind", "boundary", "--id", "B1", "--point", "1,1",
            "--point", "2,2",
        ],
        "add_special",
        json!({
            "kind": "boundary",
            "id": "B1",
            "points": [{ "x": 1.0, "y": 1.0 }, { "x": 2.0, "y": 2.0 }],
        }),
    );
    parity(
        &[
            "special",
            "add",
            "{P}",
            "--kind",
            "text",
            "--id",
            "T1",
            "--at",
            "3,3",
            "--text",
            "Hallo",
            "--size-mm",
            "4",
        ],
        "add_special",
        json!({
            "kind": "text", "id": "T1", "at": { "x": 3.0, "y": 3.0 }, "text": "Hallo", "size_mm": 4.0,
        }),
    );
    parity_after(
        &[&[
            "special", "add", "{P}", "--kind", "water", "--id", "W1", "--at", "5,5",
        ]],
        &["special", "remove", "{P}", "W1"],
        "remove_special",
        json!({ "id": "W1" }),
    );
    parity(
        &[
            "special", "describe", "{P}", "S1", "--d", "5.2", "--f-text", "5x5|3",
        ],
        "describe_special",
        json!({ "id": "S1", "d": "5.2", "f_text": "5x5|3" }),
    );
    parity(
        &["special", "describe", "{P}", "S1", "--clear"],
        "describe_special",
        json!({ "id": "S1", "clear": true }),
    );
}

#[test]
fn special_text_and_courses_json_are_the_mcp_answers() {
    // These need a text and a water point first; both copies get them the same way.
    let (a, b) = (event(), event());
    for e in [&a, &b] {
        for args in [
            vec![
                "special",
                "add",
                s(&e.project),
                "--kind",
                "text",
                "--id",
                "T1",
                "--at",
                "3,3",
                "--text",
                "Hallo",
            ],
            vec![
                "special",
                "add",
                s(&e.project),
                "--kind",
                "water",
                "--id",
                "W1",
                "--at",
                "5,5",
            ],
        ] {
            let o = run(&args);
            assert_eq!(o.status.code(), Some(0), "{}", err(&o));
        }
    }
    let cases: [(&[&str], &str, Value); 3] = [
        (
            &[
                "special",
                "text",
                "<P>",
                "T1",
                "--text",
                " Neu ",
                "--size-mm",
                "4.123",
            ],
            "set_special_text",
            json!({ "id": "T1", "text": " Neu ", "size_mm": 4.123 }),
        ),
        (
            &["special", "courses", "<P>", "W1", "A"],
            "set_special_courses",
            json!({ "id": "W1", "courses": ["A"] }),
        ),
        (
            &["special", "courses", "<P>", "W1", "--all"],
            "set_special_courses",
            json!({ "id": "W1", "all": true }),
        ),
    ];
    for (cli, tool, mut arguments) in cases {
        let mut args: Vec<&str> = cli.to_vec();
        for x in &mut args {
            if *x == "<P>" {
                *x = s(&a.project);
            }
        }
        args.push("--json");
        let o = run(&args);
        assert_eq!(o.status.code(), Some(0), "{cli:?}: {}", err(&o));
        arguments["project"] = json!(s(&b.project));
        assert_eq!(json_of(&o), {
            let mut answer = mcp(tool, arguments);
            answer["ok"] = json!(true);
            answer
        });
        assert_eq!(read(&a.project), read(&b.project), "{cli:?}");
    }
}

#[test]
fn class_add_set_remove_json_are_the_mcp_answers() {
    parity(
        &[
            "class",
            "add",
            "{P}",
            "K1",
            "--rule-category",
            "X",
            "--starters",
            "5",
        ],
        "add_class",
        json!({ "name": "K1", "rule_category": "X", "expected_starters": 5 }),
    );
    parity(
        &[
            "class",
            "set",
            "{P}",
            "Offen",
            "--rule-category",
            "Y",
            "--starters",
            "7",
        ],
        "set_class",
        json!({ "name": "Offen", "rule_category": "Y", "expected_starters": 7 }),
    );
    parity(
        &[
            "class",
            "set",
            "{P}",
            "Offen",
            "--no-rule-category",
            "--no-starters",
        ],
        "set_class",
        json!({ "name": "Offen", "no_rule_category": true, "no_expected_starters": true }),
    );
    parity(
        &["class", "remove", "{P}", "Offen"],
        "remove_class",
        json!({ "name": "Offen" }),
    );
}

#[test]
fn control_special_class_text_output_is_unchanged() {
    let cases: [(&[&str], &str); 15] = [
        (
            &["control", "add", "{P}", "--at", "10,10"],
            "added control 38 at 10,10\n",
        ),
        (
            &["control", "add", "{P}", "--at", "11,11", "--crossing-point"],
            "added crossing point 38 at 11,11\n",
        ),
        (
            &["control", "add", "{P}", "--at", "12,12", "--code", "0123"],
            "added control 0123 at 12,12\nwarning: the code 0123 has more than 3 characters\nwarning: the code 0123 starts with 0\n",
        ),
        (
            &["control", "remove", "{P}", "33"],
            "removed control 33 and its visits in A\n",
        ),
        (
            &[
                "control", "describe", "{P}", "34", "--f", "10.1", "--f-text", " 5x5|3 ",
            ],
            "description of control 34: F 10.1, F text 5x5|3\n",
        ),
        (
            &[
                "control",
                "number",
                "{P}",
                "34",
                "--direction",
                "370",
                "--gap",
                "3",
            ],
            "control 34 number: direction 10 degrees, gap 3 mm\n",
        ),
        (
            &["control", "number", "{P}", "34", "--clear"],
            "control 34 number placement cleared\n",
        ),
        (
            &[
                "special", "add", "{P}", "--kind", "water", "--id", "W1", "--at", "5,5",
            ],
            "added water point W1 at 5,5\n",
        ),
        (
            &[
                "special", "add", "{P}", "--kind", "boundary", "--id", "B1", "--point", "1,1",
                "--point", "2,2",
            ],
            "added boundary B1 with 2 points\n",
        ),
        (
            &[
                "special", "describe", "{P}", "S1", "--d", "5.2", "--f-text", "5x5|3",
            ],
            "description of special object S1: D 5.2, F text 5x5|3\n",
        ),
        (
            &[
                "class",
                "add",
                "{P}",
                "K1",
                "--rule-category",
                "X",
                "--starters",
                "5",
            ],
            "added class K1\n",
        ),
        (
            &[
                "class",
                "set",
                "{P}",
                "Offen",
                "--no-rule-category",
                "--starters",
                "7",
            ],
            "changed class Offen\n",
        ),
        (
            &["class", "remove", "{P}", "Offen"],
            "removed class Offen\n",
        ),
        (
            &[
                "special",
                "add",
                "{P}",
                "--kind",
                "water",
                "--id",
                "W1",
                "--at",
                "5,5",
                "--courses",
                "A",
            ],
            "added water point W1 at 5,5\n",
        ),
        (
            &[
                "special", "add", "{P}", "--kind", "text", "--id", "T1", "--at", "3,3", "--text",
                "Hallo",
            ],
            "added text T1 at 3,3\n",
        ),
    ];
    for (cli, expected) in cases {
        let (code, stdout, stderr) = text_of(cli);
        assert_eq!((code, stderr.as_str()), (0, ""), "{cli:?}");
        assert_eq!(stdout, expected, "{cli:?}");
    }
}

#[test]
fn special_text_and_courses_text_output_is_unchanged() {
    let e = event();
    let p = s(&e.project);
    for args in [
        vec![
            "special", "add", p, "--kind", "text", "--id", "T1", "--at", "3,3", "--text", "Hallo",
        ],
        vec![
            "special", "add", p, "--kind", "water", "--id", "W1", "--at", "5,5",
        ],
    ] {
        assert_eq!(run(&args).status.code(), Some(0));
    }
    let lines = [
        (
            vec![
                "special",
                "text",
                p,
                "T1",
                "--text",
                " Neu ",
                "--size-mm",
                "4.123",
            ],
            "special object T1: text \" Neu \", size 4.12 mm\n",
        ),
        (
            vec!["special", "courses", p, "W1", "A"],
            "special object W1 now belongs to A\n",
        ),
        (
            vec!["special", "courses", p, "W1", "--all"],
            "special object W1 now applies to all courses\n",
        ),
        (
            vec!["special", "remove", p, "W1"],
            "removed special object W1\n",
        ),
    ];
    for (args, expected) in lines {
        let o = run(&args);
        assert_eq!(o.status.code(), Some(0), "{args:?}: {}", err(&o));
        assert_eq!(out(&o), expected, "{args:?}");
    }
}

#[test]
fn control_special_class_refusals_keep_message_exit_code_and_file() {
    refused(
        &["control", "remove", "{P}", "99"],
        1,
        "error: there is no control 99",
    );
    refused(
        &["control", "describe", "{P}", "34", "--c", "1.1"],
        1,
        "error: symbol 1.1 cannot be used in column C of a control description; pick a symbol that column offers",
    );
    refused(
        &[
            "control",
            "number",
            "{P}",
            "34",
            "--direction",
            "10",
            "--gap",
            "0",
        ],
        2,
        "error: 0 is not a usable gap; give more than 0 and at most 10 print millimetres",
    );
    refused(
        &["special", "remove", "{P}", "nope"],
        1,
        "error: there is no special object nope",
    );
    refused(
        &["class", "remove", "{P}", "nope"],
        1,
        "error: there is no class nope",
    );
    refused(
        &["class", "add", "{P}", "K2", "--starters", "x"],
        2,
        "error: x is not a whole number",
    );
    refused(
        &[
            "event",
            "appearance",
            "{P}",
            "--blend",
            "layer",
            "--layer",
            "1001",
        ],
        1,
        "error: the map layer is 1001; use 0 to 1000",
    );
    refused(
        &["class", "add", "{P}", "Offen"],
        1,
        "error: the change would make the event inconsistent: class Offen is defined more than once",
    );
}

// ---------------------------------------------------------------------------------------------
// `course`, `finding` and `event` commands (Task 3): `--json` is the answer of the tool of the
// same name, and text output, refusals and exit codes stay as they were.

#[test]
fn course_add_controls_rename_remove_json_are_the_mcp_answers() {
    let added = parity(
        &[
            "course",
            "add",
            "{P}",
            "N",
            "--start",
            "S1",
            "--finish",
            "F1",
            "--controls",
            "31,32",
            "--classes",
            "Offen",
            "--climb",
            "12",
            "--print-scale",
            "5000",
        ],
        "add_course",
        json!({
            "name": "N", "start": "S1", "finish": "F1", "controls": ["31", "32"],
            "classes": ["Offen"], "climb_m": 12, "print_scale": 5000,
        }),
    );
    assert_eq!(added["name"], "N");
    parity(
        &[
            "course", "add", "{P}", "N", "--start", "S1", "--finish", "F1",
        ],
        "add_course",
        json!({ "name": "N", "start": "S1", "finish": "F1" }),
    );
    let controls = parity(
        &["course", "controls", "{P}", "A", "33, 34"],
        "set_course_controls",
        json!({ "name": "A", "codes": ["33", "34"] }),
    );
    assert_eq!(
        controls["dropped_acceptances"].as_array().unwrap().len(),
        1,
        "{controls}"
    );
    parity(
        &["course", "rename", "{P}", "A", "B"],
        "rename_course",
        json!({ "from": "A", "to": "B" }),
    );
    parity(
        &["course", "remove", "{P}", "A"],
        "remove_course",
        json!({ "name": "A" }),
    );
}

#[test]
fn course_leg_gap_number_numbers_json_are_the_mcp_answers() {
    let leg = parity(
        &[
            "course",
            "leg",
            "{P}",
            "A",
            "--after",
            "1",
            "--bend=-60,-20",
            "--bend=-61,-21",
            "--flag",
            "middle",
            "--flag-bend",
            "2",
        ],
        "set_leg",
        json!({
            "name": "A", "after": 1, "bends": [{ "x": -60.0, "y": -20.0 }, { "x": -61.0, "y": -21.0 }],
            "flag": "middle", "flag_bend": 2,
        }),
    );
    assert_eq!(leg["bends"], 2, "{leg}");
    parity(
        &["course", "leg", "{P}", "A", "--from-start", "--taped"],
        "set_leg",
        json!({ "name": "A", "from_start": true, "taped": true }),
    );
    parity(
        &["course", "leg", "{P}", "A", "--after", "2", "--no-flag"],
        "set_leg",
        json!({ "name": "A", "after": 2, "taped": false }),
    );
    parity(
        &[
            "course",
            "gap",
            "{P}",
            "A",
            "--control",
            "1",
            "--range",
            "10,20",
            "--range",
            "30,40",
        ],
        "set_circle_gaps",
        json!({
            "name": "A", "control": 1,
            "gaps": [{ "start": 10.0, "end": 20.0 }, { "start": 30.0, "end": 40.0 }],
        }),
    );
    parity(
        &[
            "course",
            "gap",
            "{P}",
            "A",
            "--finish",
            "--range",
            "10,20",
            "--no-same-scale",
        ],
        "set_circle_gaps",
        json!({
            "name": "A", "finish": true, "gaps": [{ "start": 10.0, "end": 20.0 }],
            "same_scale": false,
        }),
    );
    parity(
        &[
            "course",
            "gap",
            "{P}",
            "A",
            "--leg-after",
            "1",
            "--range",
            "5,9",
        ],
        "set_leg_gaps",
        json!({ "name": "A", "after": 1, "gaps": [{ "from": 5.0, "to": 9.0 }] }),
    );
    parity(
        &["course", "gap", "{P}", "A", "--leg-from-start", "--clear"],
        "set_leg_gaps",
        json!({ "name": "A", "from_start": true, "gaps": [] }),
    );
    parity(
        &[
            "course",
            "number",
            "{P}",
            "A",
            "--after",
            "2",
            "--direction",
            "90",
            "--gap",
            "2",
        ],
        "set_course_number",
        json!({ "name": "A", "after": 2, "direction": 90.0, "gap_mm": 2.0 }),
    );
    parity(
        &["course", "number", "{P}", "A", "--after", "2", "--clear"],
        "set_course_number",
        json!({ "name": "A", "after": 2, "clear": true }),
    );
    parity(
        &["course", "numbers", "{P}", "A", "--overwrite"],
        "place_numbers",
        json!({ "name": "A", "overwrite": true }),
    );
    parity(
        &["course", "numbers", "{P}", "A"],
        "place_numbers",
        json!({ "name": "A" }),
    );
}

#[test]
fn finding_and_event_json_are_the_mcp_answers() {
    let accepted = parity(
        &[
            "finding",
            "accept",
            "{P}",
            "wkb2026.distance.min",
            "--controls",
            "31,32",
            "--note",
            "x",
        ],
        "accept_finding",
        json!({ "rule": "wkb2026.distance.min", "controls": ["31", "32"], "note": "x" }),
    );
    assert_eq!(accepted["replaced"], false, "{accepted}");
    let replaced = parity(
        &[
            "finding",
            "accept",
            "{P}",
            "wkb2026.leg.acute_angle_hint",
            "--leg",
            "A:6",
            "--note",
            "z",
        ],
        "accept_finding",
        json!({
            "rule": "wkb2026.leg.acute_angle_hint", "legs": [{ "course": "A", "after": 6 }], "note": "z",
        }),
    );
    assert_eq!(replaced["replaced"], true, "{replaced}");
    parity(
        &[
            "finding",
            "remove",
            "{P}",
            "wkb2026.leg.acute_angle_hint",
            "--leg",
            "A:6",
        ],
        "remove_accepted_finding",
        json!({ "rule": "wkb2026.leg.acute_angle_hint", "legs": [{ "course": "A", "after": 6 }] }),
    );
    parity(
        &[
            "event",
            "profile",
            "{P}",
            "wkb-2026",
            "--overlay",
            "nor-bb-2021",
        ],
        "set_rule_profile",
        json!({ "base": "wkb-2026", "overlays": ["nor-bb-2021"] }),
    );
    parity(
        &["event", "start-window", "{P}", "5"],
        "set_start_window",
        json!({ "minutes": 5 }),
    );
    parity(
        &["event", "start-window", "{P}", "--none"],
        "set_start_window",
        json!({ "no_start_window": true }),
    );
    parity(
        &[
            "event",
            "set",
            "{P}",
            "--date",
            "2026-05-01",
            "--organizer",
            "Club",
        ],
        "set_event_details",
        json!({ "date": "2026-05-01", "organizer": "Club" }),
    );
    parity(
        &["event", "set", "{P}", "--no-date", "--no-organizer"],
        "set_event_details",
        json!({ "no_date": true, "no_organizer": true }),
    );
}

#[test]
fn course_finding_event_text_output_is_unchanged() {
    let cases: [(&[&str], &str); 21] = [
        (
            &[
                "course",
                "add",
                "{P}",
                "N",
                "--start",
                "S1",
                "--finish",
                "F1",
                "--controls",
                "31,32",
            ],
            "added course N\n",
        ),
        (
            &["course", "controls", "{P}", "A", "33,34"],
            "course A now visits 33, 34\ncourse A: dropped the accepted finding on the leg 36 to 37, which no longer exists\n",
        ),
        (
            &["course", "rename", "{P}", "A", "B"],
            "renamed course A to B\n",
        ),
        (
            &["course", "rename", "{P}", "A", "A"],
            "course A keeps its name; nothing changed\n",
        ),
        (&["course", "remove", "{P}", "A"], "removed course A\n"),
        (
            &[
                "course",
                "leg",
                "{P}",
                "A",
                "--after",
                "1",
                "--bend=-60,-20",
                "--taped",
            ],
            "set the leg after position 1 of course A: bends 1, taped\n",
        ),
        (
            &["course", "leg", "{P}", "A", "--from-start"],
            "set the leg from the start of course A: bends 0, not taped\n",
        ),
        (
            &[
                "course",
                "leg",
                "{P}",
                "A",
                "--after",
                "1",
                "--bend=-60,-20",
                "--flag",
                "end",
                "--flag-bend",
                "1",
            ],
            "set the leg after position 1 of course A: bends 1, flagged from bend 1 to the end of the leg\n",
        ),
        (
            &[
                "course",
                "gap",
                "{P}",
                "A",
                "--control",
                "1",
                "--range",
                "10,20",
            ],
            "set the circle gaps at position 1 of course A, ranges: 1\n",
        ),
        (
            &["course", "gap", "{P}", "A", "--finish", "--range", "10,20"],
            "set the circle gaps at the finish of course A, ranges: 1\n",
        ),
        (
            &[
                "course",
                "gap",
                "{P}",
                "A",
                "--leg-after",
                "1",
                "--range",
                "5,9",
            ],
            "set the gaps of the leg after position 1 of course A, ranges: 1\n",
        ),
        (
            &[
                "course",
                "gap",
                "{P}",
                "A",
                "--leg-from-start",
                "--range",
                "5,9",
            ],
            "set the gaps of the leg from the start of course A, ranges: 1\n",
        ),
        (
            &[
                "course",
                "number",
                "{P}",
                "A",
                "--after",
                "2",
                "--direction",
                "90",
                "--gap",
                "2",
            ],
            "course A, position 2: number at direction 90 degrees, gap 2 mm\n",
        ),
        (
            &["course", "number", "{P}", "A", "--after", "2", "--clear"],
            "course A, position 2: number placement cleared\n",
        ),
        (
            &["course", "numbers", "{P}", "A", "--overwrite"],
            "placed 7 control numbers on course A\n",
        ),
        (
            &[
                "finding",
                "accept",
                "{P}",
                "wkb2026.distance.min",
                "--controls",
                "31,32",
                "--note",
                "x",
            ],
            "accepted finding wkb2026.distance.min at controls 31, 32\n",
        ),
        (
            &[
                "finding",
                "accept",
                "{P}",
                "wkb2026.leg.acute_angle_hint",
                "--leg",
                "A:6",
                "--note",
                "z",
            ],
            "replaced the note of accepted finding wkb2026.leg.acute_angle_hint at course A, leg 36\u{2013}37\n",
        ),
        (
            &[
                "finding",
                "remove",
                "{P}",
                "wkb2026.leg.acute_angle_hint",
                "--leg",
                "A:6",
            ],
            "removed accepted finding wkb2026.leg.acute_angle_hint at course A, leg 36\u{2013}37\n",
        ),
        (
            &[
                "event",
                "profile",
                "{P}",
                "wkb-2026",
                "--overlay",
                "nor-bb-2021",
            ],
            "set rule profile wkb-2026 with overlay nor-bb-2021\n",
        ),
        (
            &["event", "start-window", "{P}", "5"],
            "set the start window to 5 minutes\n",
        ),
        (
            &[
                "event",
                "set",
                "{P}",
                "--date",
                "2026-05-01",
                "--organizer",
                "Club",
            ],
            "set the date to 2026-05-01\nset the organizer to Club\n",
        ),
    ];
    for (cli, expected) in cases {
        let (code, stdout, stderr) = text_of(cli);
        assert_eq!((code, stderr.as_str()), (0, ""), "{cli:?}");
        assert_eq!(stdout, expected, "{cli:?}");
    }
    for (cli, expected) in [
        (
            &["event", "start-window", "{P}", "--none"][..],
            "removed the start window\n",
        ),
        (
            &["event", "set", "{P}", "--no-date", "--no-organizer"][..],
            "removed the date\nremoved the organizer\n",
        ),
    ] {
        let (code, stdout, stderr) = text_of(cli);
        assert_eq!((code, stderr.as_str()), (0, ""), "{cli:?}");
        assert_eq!(stdout, expected, "{cli:?}");
    }
}

#[test]
fn course_numbers_and_cleared_legs_text_is_unchanged() {
    let e = event();
    let p = s(&e.project);
    let lines = [
        (
            vec![
                "course",
                "leg",
                p,
                "A",
                "--after",
                "2",
                "--bend=-60,-20",
                "--taped",
            ],
            "set the leg after position 2 of course A: bends 1, taped\n",
        ),
        (
            vec!["course", "numbers", p, "A"],
            "placed no control numbers on course A, because every control has its number already; --overwrite places the course numbers again\n",
        ),
        (
            vec!["course", "leg", p, "A", "--after", "2", "--no-flag"],
            "set the leg after position 2 of course A: bends 0, not taped\n",
        ),
    ];
    for (args, expected) in lines {
        let o = run(&args);
        assert_eq!(o.status.code(), Some(0), "{args:?}: {}", err(&o));
        assert_eq!(out(&o), expected, "{args:?}");
    }
    // A leg that loses its bends because the course changes is reported line by line.
    let o = run(&["course", "leg", p, "A", "--after", "2", "--bend=-60,-20"]);
    assert_eq!(o.status.code(), Some(0), "{}", err(&o));
    let o = run(&["course", "controls", p, "A", "31,33,35"]);
    assert_eq!(o.status.code(), Some(0), "{}", err(&o));
    assert_eq!(
        out(&o),
        "course A now visits 31, 33, 35\ncourse A: dropped the accepted finding on the leg 36 to 37, which no longer exists\n"
    );
}

#[test]
fn course_finding_event_refusals_keep_message_exit_code_and_file() {
    let cases: [(&[&str], i32, &str); 19] = [
        (
            &[
                "course", "add", "{P}", "A", "--start", "S1", "--finish", "F1",
            ],
            1,
            "error: the change would make the event inconsistent: course A is defined more than once",
        ),
        (
            &[
                "course", "add", "{P}", "X", "--start", "S9", "--finish", "F1",
            ],
            1,
            "error: the change would make the event inconsistent: course X has start S9, which is not defined",
        ),
        (
            &["course", "controls", "{P}", "Nope", "33"],
            1,
            "error: there is no course Nope",
        ),
        (
            &["course", "controls", "{P}", "A", "99"],
            1,
            "error: there is no control 99",
        ),
        (
            &["course", "rename", "{P}", "Nope", "Q"],
            1,
            "error: there is no course Nope",
        ),
        (
            &["course", "remove", "{P}", "Nope"],
            1,
            "error: there is no course Nope",
        ),
        (
            &["course", "leg", "{P}", "A", "--after", "0"],
            1,
            "error: course A has no control at position 0",
        ),
        (
            &["course", "leg", "{P}", "A", "--after", "9"],
            1,
            "error: course A has no control at position 9",
        ),
        (
            &[
                "course",
                "leg",
                "{P}",
                "A",
                "--after",
                "1",
                "--flag",
                "end",
                "--flag-bend",
                "1",
            ],
            1,
            "error: course A: the flagging names bend 1, but the number of bends on the leg is 0",
        ),
        (
            &[
                "course",
                "gap",
                "{P}",
                "A",
                "--leg-after",
                "0",
                "--range",
                "5,9",
            ],
            1,
            "error: course A has no control at position 0",
        ),
        (
            &[
                "course",
                "gap",
                "{P}",
                "A",
                "--control",
                "99",
                "--range",
                "5,9",
            ],
            1,
            "error: course A has no control at position 99",
        ),
        (
            &["course", "number", "{P}", "A", "--after", "0", "--clear"],
            1,
            "error: course A has no control at position 0",
        ),
        (
            &["course", "numbers", "{P}", "Nope"],
            1,
            "error: there is no course Nope",
        ),
        (
            &[
                "finding",
                "remove",
                "{P}",
                "wkb2026.distance.min",
                "--controls",
                "31,32",
            ],
            1,
            "error: there is no accepted finding of rule wkb2026.distance.min at this place",
        ),
        (
            &[
                "finding",
                "accept",
                "{P}",
                "wkb2026.distance.min",
                "--leg",
                "A:x",
                "--note",
                "y",
            ],
            2,
            "error: A:x is not a leg; write COURSE:N, for example A:3, where N is a position in the course and 0 is the start",
        ),
        (
            &["event", "profile", "{P}", "nope"],
            1,
            "error: unknown rule profile nope; available: wkb-2026, nor-bb-2021",
        ),
        (
            &["event", "start-window", "{P}", "0"],
            1,
            "error: the start window must be at least 1 minute",
        ),
        (
            &["event", "set", "{P}", "--date", "31.12."],
            1,
            "error: the change would make the event inconsistent: event date 31.12. is not a date; write it as YYYY-MM-DD, without time or offset",
        ),
        (
            &[
                "course",
                "gap",
                "{P}",
                "A",
                "--control",
                "1",
                "--range",
                "x",
            ],
            2,
            "error: x is not a range; write A,B with a dot as decimal separator, for example 100,140",
        ),
    ];
    for (cli, code, message) in cases {
        refused(cli, code, message);
    }
}

// The S3b kinds and looks: `--json` is the answer of the tool, a file is read by the CLI and its data
// is never printed.

/// A file that passes the magic-byte check for a PNG.
fn png_file(dir: &Path) -> PathBuf {
    let path = dir.join("logo.png");
    let mut bytes = b"\x89PNG\r\n\x1a\n".to_vec();
    bytes.extend_from_slice(b"not really pixels, but enough for the format check");
    std::fs::write(&path, bytes).unwrap();
    path
}

#[test]
fn cli_special_add_each_new_kind_json_equals_mcp_answer() {
    let png = tempfile::tempdir().unwrap();
    let file = png_file(png.path());
    let file = s(&file);
    parity(
        &[
            "special",
            "add",
            "{P}",
            "--kind",
            "registration-mark",
            "--id",
            "R1",
            "--at",
            "5,5",
        ],
        "add_special",
        json!({ "kind": "registration_mark", "id": "R1", "at": { "x": 5.0, "y": 5.0 } }),
    );
    // Without an id the next free one of the kind is taken, on both surfaces alike.
    parity(
        &[
            "special",
            "add",
            "{P}",
            "--kind",
            "registration-mark",
            "--at",
            "5,5",
        ],
        "add_special",
        json!({ "kind": "registration_mark", "at": { "x": 5.0, "y": 5.0 } }),
    );
    parity(
        &[
            "special",
            "add",
            "{P}",
            "--kind",
            "optional-crossing",
            "--id",
            "O1",
            "--at",
            "6,6",
            "--orientation",
            "30",
            "--stretch",
            "1.5",
        ],
        "add_special",
        json!({
            "kind": "optional_crossing", "id": "O1", "at": { "x": 6.0, "y": 6.0 },
            "orientation_deg": 30.0, "stretch": 1.5,
        }),
    );
    parity(
        &[
            "special",
            "add",
            "{P}",
            "--kind",
            "temporary-construction",
            "--id",
            "T1",
            "--point",
            "1,1",
            "--point",
            "9,1",
            "--point",
            "9,9",
        ],
        "add_special",
        json!({
            "kind": "temporary_construction", "id": "T1",
            "points": [{ "x": 1.0, "y": 1.0 }, { "x": 9.0, "y": 1.0 }, { "x": 9.0, "y": 9.0 }],
        }),
    );
    parity(
        &[
            "special",
            "add",
            "{P}",
            "--kind",
            "descriptions",
            "--id",
            "D1",
            "--from",
            "10,10",
            "--to",
            "30,30",
            "--columns",
            "8",
        ],
        "add_special",
        json!({
            "kind": "descriptions", "id": "D1", "from": { "x": 10.0, "y": 10.0 },
            "to": { "x": 30.0, "y": 30.0 }, "columns": 8,
        }),
    );
    parity(
        &[
            "special", "add", "{P}", "--kind", "image", "--id", "I1", "--from", "10,10", "--to",
            "30,30", "--file", file,
        ],
        "add_special",
        json!({
            "kind": "image", "id": "I1", "from": { "x": 10.0, "y": 10.0 },
            "to": { "x": 30.0, "y": 30.0 }, "file": file,
        }),
    );
}

#[test]
fn cli_special_add_rectangle_and_ellipse_json_equals_tool() {
    parity(
        &[
            "special",
            "add",
            "{P}",
            "--kind",
            "rectangle",
            "--id",
            "R1",
            "--from",
            "10,10",
            "--to",
            "30,20",
            "--corner-radius",
            "2",
        ],
        "add_special",
        json!({
            "kind": "rectangle", "id": "R1", "from": { "x": 10.0, "y": 10.0 },
            "to": { "x": 30.0, "y": 20.0 }, "corner_radius_mm": 2.0,
        }),
    );
    parity(
        &[
            "special", "add", "{P}", "--kind", "ellipse", "--from", "10,10", "--to", "30,20",
        ],
        "add_special",
        json!({
            "kind": "ellipse", "from": { "x": 10.0, "y": 10.0 }, "to": { "x": 30.0, "y": 20.0 },
        }),
    );
}

#[test]
fn cli_special_line_style_corner_radius_json_equals_tool() {
    parity_after(
        &[&[
            "special",
            "add",
            "{P}",
            "--kind",
            "rectangle",
            "--id",
            "R1",
            "--from",
            "10,10",
            "--to",
            "30,20",
        ]],
        &[
            "special",
            "line-style",
            "{P}",
            "R1",
            "--corner-radius",
            "4",
            "--width-mm",
            "0.5",
        ],
        "set_line_appearance",
        json!({ "id": "R1", "corner_radius_mm": 4.0, "width_mm": 0.5 }),
    );
}

#[test]
fn cli_special_line_style_on_an_ellipse_json_equals_tool() {
    parity_after(
        &[&[
            "special", "add", "{P}", "--kind", "ellipse", "--id", "E1", "--from", "10,10", "--to",
            "30,20",
        ]],
        &[
            "special",
            "line-style",
            "{P}",
            "E1",
            "--kind",
            "dashed",
            "--width-mm",
            "0.6",
            "--gap-mm",
            "1",
            "--dash-mm",
            "2",
            "--color",
            "black",
        ],
        "set_line_appearance",
        json!({
            "id": "E1", "kind": "dashed", "width_mm": 0.6, "gap_mm": 1.0, "dash_mm": 2.0,
            "color": "black",
        }),
    );
}

#[test]
fn cli_special_text_style_json_equals_tool() {
    parity_after(
        &[&[
            "special", "add", "{P}", "--kind", "text", "--id", "T1", "--at", "3,3", "--text", "Hi",
        ]],
        &[
            "special",
            "text-style",
            "{P}",
            "T1",
            "--font",
            "Arial",
            "--bold",
            "true",
            "--box-width-mm",
            "40",
            "--box-height-mm",
            "8",
            "--color",
            "cmyk:0,0.5,1,0",
        ],
        "set_text_style",
        json!({
            "id": "T1", "font": "Arial", "bold": true, "box_width_mm": 40.0,
            "box_height_mm": 8.0, "color": "cmyk:0,0.5,1,0",
        }),
    );
}

#[test]
fn cli_special_line_style_json_equals_tool() {
    parity_after(
        &[&[
            "special", "add", "{P}", "--kind", "line", "--id", "L1", "--point", "1,1", "--point",
            "9,9",
        ]],
        &[
            "special",
            "line-style",
            "{P}",
            "L1",
            "--kind",
            "dashed",
            "--width-mm",
            "0.6",
            "--gap-mm",
            "1",
            "--dash-mm",
            "2",
            "--color",
            "black",
        ],
        "set_line_appearance",
        json!({
            "id": "L1", "kind": "dashed", "width_mm": 0.6, "gap_mm": 1.0, "dash_mm": 2.0,
            "color": "black",
        }),
    );
}

#[test]
fn cli_special_add_image_reads_file_and_never_prints_data() {
    let e = event();
    let file = png_file(&e.dir);
    let args = [
        "special",
        "add",
        s(&e.project),
        "--kind",
        "image",
        "--id",
        "I1",
        "--from",
        "10,10",
        "--to",
        "30,30",
        "--file",
        s(&file),
    ];
    let o = run(&args);
    assert_eq!(o.status.code(), Some(0), "{}", err(&o));
    assert!(!out(&o).contains("iVBORw0KGg"), "{}", out(&o));
    assert!(out(&o).len() < 400, "{}", out(&o));
    let mut json_args = args.to_vec();
    json_args.push("--json");
    let o = run(&["special", "remove", s(&e.project), "I1"]);
    assert_eq!(o.status.code(), Some(0), "{}", err(&o));
    let o = run(&json_args);
    assert_eq!(o.status.code(), Some(0), "{}", err(&o));
    assert!(!out(&o).contains("iVBORw0KGg"), "{}", out(&o));
    // The data is in the project file, and a relative path works from the current folder.
    assert!(read(&e.project).contains("iVBORw0KGg"));
    let o = run_in_dir(
        &e.dir,
        &[
            "special",
            "add",
            s(&e.project),
            "--kind",
            "image",
            "--id",
            "I2",
            "--from",
            "10,10",
            "--to",
            "30,30",
            "--file",
            "logo.png",
        ],
    );
    assert_eq!(o.status.code(), Some(0), "{}", err(&o));
}

/// Runs the CLI with `dir` as the working folder.
fn run_in_dir(dir: &Path, args: &[&str]) -> Output {
    Command::new(BIN)
        .args(args)
        .current_dir(dir)
        .env("FREEMAPPER_LANG", "en")
        .output()
        .unwrap()
}

#[test]
fn cli_refused_change_exits_1_and_leaves_file_unchanged() {
    // On Windows `/nonexistent` is completed with the current drive, so the message differs there.
    if !cfg!(windows) {
        refused(
            &[
                "special",
                "add",
                "{P}",
                "--kind",
                "image",
                "--id",
                "I1",
                "--from",
                "10,10",
                "--to",
                "30,30",
                "--file",
                "/nonexistent/folder/logo.png",
            ],
            1,
            "error: cannot read the image file /nonexistent/folder/logo.png",
        );
    }
    refused(
        &["special", "text-style", "{P}", "nope", "--bold", "true"],
        1,
        "error: there is no special object nope",
    );
    refused(
        &["special", "line-style", "{P}", "S1", "--width-mm", "1"],
        1,
        "error: special object S1 is a start; this change works on line, rectangle or ellipse only",
    );
}

#[test]
fn event_transform_moves_a_control_and_json_equals_mcp() {
    let moved = parity(
        &[
            "event",
            "transform",
            "{P}",
            "--move",
            "0.5,-0.5",
            "--rotate",
            "0",
        ],
        "transform_event",
        json!({ "dx": 0.5, "dy": -0.5, "rotate_deg": 0.0, "dry_run": false }),
    );
    assert_eq!(moved["dry_run"], false, "{moved}");
    assert!(moved["controls"].as_u64().unwrap() > 0, "{moved}");
    assert!(moved["extent"]["min"]["x"].is_number(), "{moved}");
    parity(
        &[
            "event",
            "transform",
            "{P}",
            "--scale",
            "1.01",
            "--rotate",
            "5",
            "--pivot",
            "100,100",
        ],
        "transform_event",
        json!({ "scale": 1.01, "rotate_deg": 5.0, "pivot": { "x": 100.0, "y": 100.0 }, "dry_run": false }),
    );
}

#[test]
fn event_transform_dry_run_writes_nothing() {
    let e = event();
    let before = read(&e.project);
    let o = run(&[
        "event",
        "transform",
        s(&e.project),
        "--move",
        "1,1",
        "--dry-run",
    ]);
    assert_eq!(o.status.code(), Some(0), "{}", err(&o));
    assert!(out(&o).contains("dry run"), "{}", out(&o));
    assert_eq!(read(&e.project), before);
    let o = run(&["event", "transform", s(&e.project), "--move", "1,1"]);
    assert_eq!(o.status.code(), Some(0), "{}", err(&o));
    assert_ne!(read(&e.project), before);
}

#[test]
fn event_transform_refused_off_map_exits_1_and_keeps_file() {
    let e = event();
    let before = read(&e.project);
    let o = run(&["event", "transform", s(&e.project), "--move", "50000,0"]);
    assert_eq!(o.status.code(), Some(1), "{}", err(&o));
    assert!(err(&o).starts_with("error: point"), "{}", err(&o));
    assert_eq!(read(&e.project), before);
}

#[test]
fn event_set_map_json_is_the_mcp_answer_and_keeps_the_project_valid() {
    let (a, b) = (event(), event());
    for e in [&a, &b] {
        std::fs::copy(e.dir.join("luebeck.omap"), e.dir.join("other.omap")).unwrap();
    }
    let cli = run(&[
        "event",
        "set-map",
        s(&a.project),
        s(&a.dir.join("other.omap")),
        "--json",
    ]);
    assert_eq!(cli.status.code(), Some(0), "{}", err(&cli));
    let via_mcp = mcp(
        "set_event_map",
        json!({ "project": s(&b.project), "map": s(&b.dir.join("other.omap")) }),
    );
    let answer = json_of(&cli);
    assert_eq!(answer["ok"], true, "{answer}");
    assert_eq!(answer, via_mcp);
    assert_eq!(answer["map"], "other.omap");
    assert_eq!(read(&a.project), read(&b.project));
    assert!(read(&a.project).contains("other.omap"));
    // The project still checks against the new map.
    let o = run(&["info", s(&a.project)]);
    assert_eq!(o.status.code(), Some(0), "{}", err(&o));
}

#[test]
fn event_set_map_refuses_a_file_that_is_no_map_and_keeps_the_project() {
    let e = event();
    let before = read(&e.project);
    std::fs::write(e.dir.join("note.txt"), "x").unwrap();
    let o = run(&[
        "event",
        "set-map",
        s(&e.project),
        s(&e.dir.join("note.txt")),
    ]);
    assert_ne!(o.status.code(), Some(0));
    assert_eq!(read(&e.project), before);
}

#[test]
fn course_exchange_json_equals_the_mcp_tool_in_both_forms() {
    let added = parity(
        &[
            "course",
            "exchange",
            "{P}",
            "A",
            "--after",
            "1",
            "--at",
            "-48.95,-29.95",
            "--flip",
        ],
        "set_map_exchange",
        json!({ "name": "A", "after": 1, "at": { "x": -48.95, "y": -29.95 }, "flip": true }),
    );
    assert_eq!(added["action"], "added", "{added}");
    assert_eq!(added["code"], "XCHG1", "{added}");
    let marked = parity(
        &["course", "exchange", "{P}", "A", "--after", "1", "--flip"],
        "set_map_exchange",
        json!({ "name": "A", "after": 1, "flip": true }),
    );
    assert_eq!(marked["action"], "marked", "{marked}");
    let unmarked = parity(
        &["course", "exchange", "{P}", "A", "--after", "1", "--unmark"],
        "set_map_exchange",
        json!({ "name": "A", "after": 1, "unmark": true }),
    );
    assert_eq!(unmarked["action"], "unmarked", "{unmarked}");
}

#[test]
fn course_exchange_remove_and_the_text_output() {
    let e = event();
    let o = run(&[
        "course",
        "exchange",
        s(&e.project),
        "A",
        "--from-start",
        "--at",
        "-60,-40",
    ]);
    assert_eq!(o.status.code(), Some(0), "{}", err(&o));
    assert!(out(&o).contains("XCHG1"), "{}", out(&o));
    assert!(read(&e.project).contains("map_exchange"));
    let o = run(&[
        "course",
        "exchange",
        s(&e.project),
        "A",
        "--after",
        "2",
        "--remove",
    ]);
    assert_eq!(
        o.status.code(),
        Some(1),
        "stop 2 is a normal control: {}",
        err(&o)
    );
    assert!(err(&o).starts_with("error: "), "{}", err(&o));
    let o = run(&[
        "course",
        "exchange",
        s(&e.project),
        "A",
        "--after",
        "1",
        "--remove",
    ]);
    assert_eq!(o.status.code(), Some(0), "{}", err(&o));
    assert!(!read(&e.project).contains("map_exchange"));
}

#[test]
fn course_issue_before_the_start_and_json_equals_the_mcp_tool() {
    let added = parity(
        &[
            "course",
            "issue",
            "{P}",
            "A",
            "--before-start",
            "--at",
            "-60,-40",
        ],
        "set_map_issue",
        json!({ "name": "A", "before_start": true, "at": { "x": -60.0, "y": -40.0 } }),
    );
    assert_eq!(added["code"], "ISSUE1", "{added}");
    assert_eq!(added["place"], "before_start", "{added}");
    let removed = parity_after(
        &[&[
            "course",
            "issue",
            "{P}",
            "A",
            "--before-start",
            "--at",
            "-60,-40",
        ]],
        &["course", "issue", "{P}", "A", "--before-start", "--remove"],
        "set_map_issue",
        json!({ "name": "A", "before_start": true, "remove": true }),
    );
    assert_eq!(removed["action"], "removed", "{removed}");
    assert_eq!(removed["code"], "ISSUE1", "{removed}");
}

#[test]
fn course_issue_after_the_start_and_json_equals_the_mcp_tool() {
    let added = parity(
        &[
            "course",
            "issue",
            "{P}",
            "A",
            "--after-start",
            "--at",
            "-60,-40",
        ],
        "set_map_issue",
        json!({ "name": "A", "after_start": true, "at": { "x": -60.0, "y": -40.0 } }),
    );
    assert_eq!(added["place"], "after_start", "{added}");
    let removed = parity_after(
        &[&[
            "course",
            "issue",
            "{P}",
            "A",
            "--after-start",
            "--at",
            "-60,-40",
        ]],
        &["course", "issue", "{P}", "A", "--after-start", "--remove"],
        "set_map_issue",
        json!({ "name": "A", "after_start": true, "remove": true }),
    );
    assert_eq!(removed["action"], "removed", "{removed}");
}

#[test]
fn course_issue_text_output_listing_and_refusals() {
    let e = event();
    let issue = |args: &[&str]| {
        let mut all = vec!["course", "issue", s(&e.project), "A"];
        all.extend_from_slice(args);
        run(&all)
    };
    let o = issue(&["--before-start", "--at", "-60,-40"]);
    assert_eq!(o.status.code(), Some(0), "{}", err(&o));
    assert_eq!(out(&o).trim(), "course A: ISSUE1 added before the start");
    let listed = run(&["list", "courses", s(&e.project), "--json"]);
    let course = &json_of(&listed)["courses"][0];
    assert_eq!(course["map_issue"], json!({ "code": "ISSUE1" }), "{course}");
    let before = read(&e.project);
    for args in [
        &["--after-start", "--at", "-60,-40"][..],
        &["--after", "1", "--at", "-60,-40"],
        &["--after-start", "--remove"],
    ] {
        let o = issue(args);
        assert_eq!(o.status.code(), Some(1), "{args:?}: {}", err(&o));
        assert!(err(&o).starts_with("error: "), "{}", err(&o));
    }
    assert_eq!(read(&e.project), before);
    let o = issue(&["--before-start", "--remove"]);
    assert_eq!(out(&o).trim(), "course A: ISSUE1 removed before the start");
    assert!(!read(&e.project).contains("map_issue"));
}

#[test]
fn course_exchange_off_the_map_exits_1_and_keeps_the_file() {
    let e = event();
    let before = read(&e.project);
    let o = run(&[
        "course",
        "exchange",
        s(&e.project),
        "A",
        "--from-start",
        "--at",
        "99999,0",
    ]);
    assert_eq!(o.status.code(), Some(1), "{}", err(&o));
    assert_eq!(read(&e.project), before);
}

#[test]
fn special_order_json_equals_the_mcp_tool() {
    let setup: &[&[&str]] = &[
        &[
            "special", "add", "{P}", "--kind", "boundary", "--id", "B1", "--point", "1,1",
            "--point", "2,2",
        ],
        &[
            "special", "add", "{P}", "--kind", "boundary", "--id", "B2", "--point", "1,1",
            "--point", "2,2",
        ],
        &[
            "special", "add", "{P}", "--kind", "boundary", "--id", "B3", "--point", "1,1",
            "--point", "2,2",
        ],
    ];
    let front = parity_after(
        setup,
        &["special", "order", "{P}", "B1", "--front"],
        "order_special",
        json!({ "id": "B1", "front": true }),
    );
    assert_eq!(
        (front["position"].clone(), front["count"].clone()),
        (json!(3), json!(3))
    );
    let back = parity_after(
        setup,
        &["special", "order", "{P}", "B3", "--back"],
        "order_special",
        json!({ "id": "B3", "back": true }),
    );
    assert_eq!(back["position"], 1);
    let to = parity_after(
        setup,
        &["special", "order", "{P}", "B3", "--to", "2"],
        "order_special",
        json!({ "id": "B3", "to": 2 }),
    );
    assert_eq!(to["position"], 2);
}

#[test]
fn special_order_without_a_choice_or_with_two_is_a_usage_error() {
    for args in [
        &["special", "order", "{P}", "S1"][..],
        &["special", "order", "{P}", "S1", "--front", "--back"][..],
        &["special", "order", "{P}", "S1", "--front", "--to", "1"][..],
    ] {
        let (code, _, _) = text_of(args);
        assert_eq!(code, 2, "{args:?}");
    }
}

#[test]
fn special_order_refusals_exit_1_and_keep_the_file() {
    refused(
        &["special", "order", "{P}", "S1", "--front"],
        1,
        "error: special object S1 is a start or finish and has no layer",
    );
    refused(
        &["special", "order", "{P}", "nope", "--back"],
        1,
        "error: there is no special object nope",
    );
}

#[test]
fn description_text_commands_json_are_the_mcp_answers() {
    parity(
        &[
            "control",
            "text",
            "{P}",
            "34",
            "--text",
            "Gate|post",
            "--line-before",
            "Above",
        ],
        "set_control_text",
        json!({ "code": "34", "text": "Gate|post", "line_before": "Above" }),
    );
    parity(
        &["control", "text", "{P}", "34", "--clear"],
        "set_control_text",
        json!({ "code": "34", "clear": true }),
    );
    parity(
        &["special", "text-lines", "{P}", "S1", "--line-after", "Go"],
        "set_special_text_lines",
        json!({ "id": "S1", "line_after": "Go" }),
    );
    parity(
        &[
            "course",
            "text",
            "{P}",
            "A",
            "--after",
            "1",
            "--line-before",
            "Take care",
        ],
        "set_visit_text",
        json!({ "name": "A", "after": 1, "line_before": "Take care" }),
    );
    parity(
        &[
            "event",
            "descriptions",
            "{P}",
            "--standard",
            "2004",
            "--language",
            "de",
        ],
        "set_description_settings",
        json!({ "standard": "2004", "language": "de" }),
    );
    parity(
        &[
            "event",
            "symbol-text",
            "{P}",
            "6.2",
            "--lang",
            "en",
            "--text",
            "garden flamingo",
            "--plural",
            "--key",
        ],
        "set_symbol_text",
        json!({
            "symbol": "6.2", "lang": "en", "text": "garden flamingo", "plural": true,
            "show_key": true
        }),
    );
    parity_after(
        &[&[
            "event",
            "symbol-text",
            "{P}",
            "6.2",
            "--lang",
            "en",
            "--text",
            "x",
        ]],
        &["event", "symbol-text", "{P}", "6.2", "--remove"],
        "set_symbol_text",
        json!({ "symbol": "6.2", "remove": true }),
    );
}

#[test]
fn punch_commands_json_are_the_mcp_answers() {
    parity(
        &["control", "punch", "{P}", "34", "--rows", "100,010,001"],
        "set_punch_pattern",
        json!({ "code": "34", "rows": ["100", "010", "001"] }),
    );
    parity_after(
        &[&["control", "punch", "{P}", "34", "--rows", "1"]],
        &["control", "punch", "{P}", "34", "--clear"],
        "set_punch_pattern",
        json!({ "code": "34", "clear": true }),
    );
    parity(
        &[
            "event",
            "punch-card",
            "{P}",
            "--rows",
            "4",
            "--left-to-right",
            "false",
        ],
        "set_punch_card",
        json!({ "rows": 4, "left_to_right": false }),
    );
    parity_after(
        &[&["event", "punch-card", "{P}", "--columns", "6"]],
        &["event", "punch-card", "{P}", "--none"],
        "set_punch_card",
        json!({ "none": true }),
    );
}

#[test]
fn appearance_commands_json_are_the_mcp_answers() {
    parity(
        &[
            "event",
            "appearance",
            "{P}",
            "--circle-size",
            "1.5",
            "--blend",
            "layer",
            "--layer",
            "3",
            "--purple",
            "0.1,0.2,0.3,0.4",
            "--scale-sizes",
            "relative_to_map",
            "--number-bold",
            "true",
        ],
        "set_appearance",
        json!({
            "circle_size_ratio": 1.5,
            "blend": "layer",
            "layer": 3,
            "purple_cmyk": [0.1, 0.2, 0.3, 0.4],
            "scale_sizes": "relative_to_map",
            "number_bold": true
        }),
    );
    parity_after(
        &[&[
            "event",
            "appearance",
            "{P}",
            "--number-font",
            "Arial",
            "--purple",
            "0,1,0,0",
        ]],
        &["event", "appearance", "{P}", "--default-purple"],
        "set_appearance",
        json!({ "default_purple": true }),
    );
    parity_after(
        &[&["event", "appearance", "{P}", "--number-bold", "true"]],
        &[
            "event",
            "appearance",
            "{P}",
            "--unset",
            "number_bold",
            "--unset",
            "blend",
        ],
        "set_appearance",
        json!({ "unset": ["number_bold", "blend"] }),
    );
    parity_after(
        &[&[
            "event",
            "appearance",
            "{P}",
            "--center-dot",
            "0.5",
            "--leg-gap",
            "4",
        ]],
        &["event", "appearance", "{P}", "--reset"],
        "set_appearance",
        json!({ "reset": true }),
    );
    parity(
        &[
            "event",
            "appearance",
            "{P}",
            "--line-width",
            "2",
            "--number-size",
            "1.2",
            "--number-outline",
            "0.3",
            "--descriptions-purple",
            "false",
            "--ocad-overprint",
            "true",
        ],
        "set_appearance",
        json!({
            "line_width_ratio": 2.0,
            "number_size_ratio": 1.2,
            "number_outline_mm": 0.3,
            "descriptions_purple": false,
            "ocad_overprint": true
        }),
    );
}

const FORK: &[&str] = &[
    "course", "fork", "add", "{P}", "A", "--after", "1", "--branch", "32", "--branch", "33",
];

#[test]
fn course_fork_add_set_remove_json_are_the_mcp_answers() {
    let added = parity(
        FORK,
        "add_fork",
        json!({ "name": "A", "after": 1, "branches": [["32"], ["33"]] }),
    );
    assert_eq!(added["kind"], "forked", "{added}");
    assert_eq!(added["variations"], 2, "{added}");
    assert_eq!(added["splits"], 1, "{added}");
    // The sample course has number placements, which a forked course does not keep.
    assert_eq!(added["stop_data_dropped"], true, "{added}");
    let set = parity_after(
        &[FORK],
        &[
            "course",
            "fork",
            "set",
            "{P}",
            "A",
            "--split",
            "1",
            "--branch",
            "2",
            "--controls",
            "34,35",
        ],
        "set_branch",
        json!({ "name": "A", "split": 1, "branch": 2, "controls": ["34", "35"] }),
    );
    assert_eq!(set["variations"], 2, "{set}");
    let removed = parity_after(
        &[FORK],
        &["course", "fork", "remove", "{P}", "A", "--split", "1"],
        "remove_split",
        json!({ "name": "A", "split": 1 }),
    );
    assert_eq!(removed["kind"], "individual", "{removed}");
    assert!(removed["variations"].is_null(), "{removed}");
}

#[test]
fn course_loop_add_and_the_forks_in_list_courses() {
    let added = parity(
        &[
            "course", "loop", "add", "{P}", "A", "--after", "2", "--body", "35,36",
        ],
        "add_loop",
        json!({ "name": "A", "after": 2, "body": ["35", "36"] }),
    );
    assert_eq!(added["kind"], "forked", "{added}");
    let e = event();
    let mut args: Vec<String> = FORK
        .iter()
        .map(|x| x.replace("{P}", s(&e.project)))
        .collect();
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    assert_eq!(run(&refs).status.code(), Some(0));
    args = vec![
        "list".into(),
        "courses".into(),
        s(&e.project).into(),
        "--json".into(),
    ];
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    let listed = json_of(&run(&refs));
    let course = listed["courses"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["name"] == "A")
        .unwrap();
    assert_eq!(course["kind"], "forked", "{course}");
    assert_eq!(
        course["forks"],
        json!([{ "split": 1, "kind": "fork", "branches": [["32"], ["33"]] }]),
        "{course}"
    );
}

#[test]
fn course_fork_says_what_it_made_and_refuses_with_one_line() {
    let (code, out, _) = text_of(FORK);
    assert_eq!(code, 0);
    assert!(out.contains("2 variations, 1 forks and loops"), "{out}");
    refused(
        &[
            "course", "fork", "add", "{P}", "A", "--after", "1", "--branch", "32",
        ],
        1,
        "error: a fork needs at least two branches",
    );
    refused(
        &["course", "fork", "remove", "{P}", "A", "--split", "1"],
        1,
        "error: course A has no forks or loops",
    );
    refused(
        &[
            "course", "fork", "add", "{P}", "A", "--after", "40", "--branch", "32", "--branch",
            "33",
        ],
        1,
        "error: course A has no control at position 40",
    );
}
