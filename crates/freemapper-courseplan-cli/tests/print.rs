// SPDX-License-Identifier: AGPL-3.0-or-later

//! `print` on the command line, with a stub in place of freemapper-print (`tests/support/print_stub.rs`).

#![cfg(unix)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

#[path = "support/print_stub.rs"]
mod print_stub;
use print_stub::{StubScript, calls};

const BIN: &str = env!("CARGO_BIN_EXE_freemapper-courseplan");

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

struct Event {
    _tmp: tempfile::TempDir,
    dir: PathBuf,
    project: PathBuf,
    stub_dir: PathBuf,
    config: PathBuf,
}

/// The Luebeck example, an empty config folder and a stub print in a folder of its own.
fn event(script: &StubScript) -> Event {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("event");
    let stub_dir = tmp.path().join("bin");
    let config = tmp.path().join("config");
    for d in [&dir, &stub_dir, &config] {
        std::fs::create_dir_all(d).unwrap();
    }
    std::fs::copy(
        repo_root().join("tests/fixtures/maps/luebeck.omap"),
        dir.join("luebeck.omap"),
    )
    .unwrap();
    let text = std::fs::read_to_string(
        repo_root().join("tests/fixtures/luebeck-sprint/luebeck-sprint.courseplan.toml"),
    )
    .unwrap()
    .replace("../maps/luebeck.omap", "luebeck.omap");
    let project = dir.join("event.courseplan.toml");
    std::fs::write(&project, text).unwrap();
    print_stub::write(&stub_dir, script);
    Event {
        _tmp: tmp,
        dir,
        project,
        stub_dir,
        config,
    }
}

fn courseplan(e: &Event, lang: &str, args: &[&str], print: Option<&Path>) -> Output {
    let mut cmd = Command::new(BIN);
    cmd.current_dir(&e.dir)
        .env_remove("FREEMAPPER_LANG")
        .env_remove("LC_ALL")
        .env_remove("LC_MESSAGES")
        .env("LANG", "C")
        // The stub is a shell script and needs the system tools, but no freemapper-print.
        .env("PATH", "/usr/bin:/bin")
        .env("FREEMAPPER_COURSEPLAN_CONFIG_DIR", &e.config)
        .env_remove("FREEMAPPER_PRINT")
        .arg("--lang")
        .arg(lang)
        .args(args);
    if let Some(p) = print {
        cmd.env("FREEMAPPER_PRINT", p);
    }
    cmd.output().unwrap()
}

fn stdout(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

fn stderr(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

fn stub(e: &Event) -> PathBuf {
    e.stub_dir.join("freemapper-print")
}

#[test]
fn print_command_lists_pdfs_and_exits_0() {
    let e = event(&StubScript::default());
    let out = courseplan(
        &e,
        "en",
        &["print", e.project.to_str().unwrap()],
        Some(&stub(&e)),
    );
    assert!(out.status.success(), "{}", stderr(&out));
    let text = stdout(&out);
    assert!(text.contains("stub export done"), "{text}");
    assert!(text.contains("wrote 1 PDF"), "{text}");
    assert!(text.contains("event.print/out/A.pdf"), "{text}");
}

#[test]
fn print_exit_1_of_the_stub_gives_exit_1_and_lists_pdfs() {
    let script = StubScript {
        export_exit: 1,
        ..StubScript::default()
    };
    let e = event(&script);
    let out = courseplan(
        &e,
        "en",
        &["print", e.project.to_str().unwrap()],
        Some(&stub(&e)),
    );
    assert_eq!(out.status.code(), Some(1));
    assert!(stdout(&out).contains("A.pdf"));
    assert!(stderr(&out).contains("exit code 1"), "{}", stderr(&out));
}

#[test]
fn print_exit_2_of_the_stub_gives_exit_1() {
    let script = StubScript {
        export_exit: 2,
        ..StubScript::default()
    };
    let e = event(&script);
    let out = courseplan(
        &e,
        "en",
        &["print", e.project.to_str().unwrap()],
        Some(&stub(&e)),
    );
    assert_eq!(out.status.code(), Some(1));
}

#[test]
fn missing_print_names_how_to_get_it() {
    let e = event(&StubScript::default());
    let out = courseplan(&e, "en", &["print", e.project.to_str().unwrap()], None);
    assert_eq!(out.status.code(), Some(1));
    assert!(stdout(&out).is_empty());
    let err = stderr(&out);
    assert!(err.starts_with("error: "), "{err}");
    assert!(
        err.contains("https://github.com/HenryJobst/freemapper-print/releases/latest"),
        "{err}"
    );
    assert!(!e.dir.join("event.print").exists());
}

#[test]
fn too_old_names_both_versions() {
    let script = StubScript {
        version: "freemapper-print 0.14.2".into(),
        ..StubScript::default()
    };
    let e = event(&script);
    let out = courseplan(
        &e,
        "en",
        &["print", e.project.to_str().unwrap()],
        Some(&stub(&e)),
    );
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    assert!(err.contains("0.14.2") && err.contains("0.15.0"), "{err}");
}

#[test]
fn print_bin_option_beats_env() {
    let e = event(&StubScript::default());
    let out = courseplan(
        &e,
        "en",
        &[
            "print",
            e.project.to_str().unwrap(),
            "--print-bin",
            stub(&e).to_str().unwrap(),
        ],
        Some(&e.dir.join("no-such-program")),
    );
    assert!(out.status.success(), "{}", stderr(&out));
    assert_eq!(calls(&e.stub_dir).len(), 2);
}

#[test]
fn german_texts_with_lang_de() {
    let e = event(&StubScript::default());
    let out = courseplan(
        &e,
        "de",
        &["print", e.project.to_str().unwrap()],
        Some(&stub(&e)),
    );
    assert!(out.status.success(), "{}", stderr(&out));
    assert!(stdout(&out).contains("PDF nach"), "{}", stdout(&out));
    let none = courseplan(&e, "de", &["print", e.project.to_str().unwrap()], None);
    assert!(stderr(&none).contains("Fehler: "), "{}", stderr(&none));
    assert!(stderr(&none).contains("nicht gefunden"));
}

#[test]
fn help_lists_print() {
    let e = event(&StubScript::default());
    let out = courseplan(&e, "en", &["--help"], None);
    assert!(stdout(&out).contains("print"), "{}", stdout(&out));
    let help = courseplan(&e, "en", &["print", "--help"], None);
    let text = stdout(&help);
    assert!(
        text.contains("--reset-layout") && text.contains("--print-bin"),
        "{text}"
    );
}

#[test]
fn reset_layout_needs_yes_exits_2() {
    let e = event(&StubScript::default());
    let out = courseplan(
        &e,
        "en",
        &["print", e.project.to_str().unwrap(), "--reset-layout"],
        Some(&stub(&e)),
    );
    assert_eq!(out.status.code(), Some(2));
    assert!(calls(&e.stub_dir).is_empty());
}

#[test]
fn skipped_and_scale_warning_reach_the_person() {
    let script = StubScript {
        init_toml: "format = 1\n[[layouts]]\nid = \"x\"\nprint_scale = 99999\n".into(),
        ..StubScript::default()
    };
    let e = event(&script);
    let extra = "[[courses]]\nname = \"P\"\nkind = \"team\"\nstart = \"S1\"\nfinish = \"F1\"\nteam_size = 2\nmandatory = []\nfree = [31]\n";
    let text = std::fs::read_to_string(&e.project).unwrap();
    std::fs::write(&e.project, format!("{text}\n{extra}")).unwrap();
    let out = courseplan(
        &e,
        "en",
        &["print", e.project.to_str().unwrap()],
        Some(&stub(&e)),
    );
    assert!(out.status.success(), "{}", stderr(&out));
    assert!(
        stdout(&out).contains("left out P: team courses"),
        "{}",
        stdout(&out)
    );
    assert!(stderr(&out).contains("--reset-layout"), "{}", stderr(&out));
}

/// Writes a layout file as print would have left it, so `check` has one to look at.
fn put_layout(e: &Event, toml: &str) {
    let dir = e.dir.join("event.print");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("freemapper-print.toml"), toml).unwrap();
}

fn check_json(e: &Event) -> serde_json::Value {
    let out = courseplan(
        e,
        "en",
        &["check", e.project.to_str().unwrap(), "--json"],
        None,
    );
    serde_json::from_str(&stdout(&out)).unwrap_or_else(|err| panic!("{err}: {}", stdout(&out)))
}

#[test]
fn check_names_courses_whose_scale_the_layout_lacks() {
    let e = event(&StubScript::default());
    put_layout(
        &e,
        "format = 1\n[[layouts]]\nid = \"x\"\nprint_scale = 99999\n",
    );
    let answer = check_json(&e);
    let notes = answer["print"].as_array().expect("print section");
    assert!(!notes.is_empty(), "{answer}");
    assert!(notes[0]["course"].is_string() && notes[0]["scale"].is_u64());
    assert!(
        notes[0]["text"]
            .as_str()
            .unwrap()
            .contains("--reset-layout")
    );
    assert!(notes[0]["source"].as_str().unwrap().contains("0104"));
    let text = courseplan(&e, "en", &["check", e.project.to_str().unwrap()], None);
    assert!(stdout(&text).contains("print:"), "{}", stdout(&text));
    assert!(
        stdout(&text).contains("--reset-layout"),
        "{}",
        stdout(&text)
    );
}

#[test]
fn check_says_nothing_about_print_without_a_layout_or_with_a_fitting_one() {
    let e = event(&StubScript::default());
    assert_eq!(check_json(&e)["print"], serde_json::json!([]));
    let scales = "format = 1\n[[layouts]]\nprint_scale = 4000\n[[layouts]]\nprint_scale = 5000\n[[layouts]]\nprint_scale = 7500\n[[layouts]]\nprint_scale = 10000\n[[layouts]]\nprint_scale = 15000\n";
    put_layout(&e, scales);
    assert_eq!(check_json(&e)["print"], serde_json::json!([]));
}

/// A fresh folder with the Luebeck map only, so `init` has no project to find.
fn fresh(script: &StubScript) -> Event {
    let e = event(script);
    std::fs::remove_file(&e.project).unwrap();
    std::fs::copy(
        repo_root().join("tests/fixtures/luebeck-sprint/luebeck-sprint.ppen"),
        e.dir.join("event.ppen"),
    )
    .unwrap();
    e
}

#[test]
fn init_with_ppen_and_print_writes_the_pdfs() {
    let e = fresh(&StubScript::default());
    let out = courseplan(
        &e,
        "en",
        &["init", "luebeck.omap", "--ppen", "event.ppen", "--print"],
        Some(&stub(&e)),
    );
    assert!(out.status.success(), "{}", stderr(&out));
    assert!(e.dir.join("luebeck.courseplan.toml").exists());
    let text = stdout(&out);
    assert!(text.contains("wrote 1 PDF"), "{text}");
    assert!(text.contains("A.pdf"), "{text}");
}

#[test]
fn init_print_on_an_empty_event_says_nothing_to_print_yet() {
    let e = fresh(&StubScript::default());
    let out = courseplan(
        &e,
        "en",
        &["init", "luebeck.omap", "--print"],
        Some(&stub(&e)),
    );
    assert!(out.status.success(), "{}", stderr(&out));
    assert!(e.dir.join("luebeck.courseplan.toml").exists());
    assert!(
        stdout(&out).contains("nothing to print yet"),
        "{}",
        stdout(&out)
    );
}

#[test]
fn init_print_without_freemapper_print_keeps_the_project() {
    let e = fresh(&StubScript::default());
    let out = courseplan(
        &e,
        "en",
        &["init", "luebeck.omap", "--ppen", "event.ppen", "--print"],
        None,
    );
    assert_eq!(out.status.code(), Some(1));
    assert!(e.dir.join("luebeck.courseplan.toml").exists());
}
