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
        text = text.replace(&form.display().to_string(), "<DIR>");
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
