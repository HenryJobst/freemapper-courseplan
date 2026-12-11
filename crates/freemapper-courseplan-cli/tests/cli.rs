// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const BIN: &str = env!("CARGO_BIN_EXE_freemapper-courseplan");

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A temp dir holding a copy of the named fixture map.
fn with_map(name: &str) -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let map = dir.path().join(name);
    std::fs::copy(repo_root().join("tests/fixtures/maps").join(name), &map).unwrap();
    (dir, map)
}

/// Runs the program in English, whatever the machine's locale.
fn run(cwd: &Path, args: &[&str]) -> Output {
    Command::new(BIN)
        .current_dir(cwd)
        .env_remove("FREEMAPPER_LANG")
        .env_remove("LC_ALL")
        .env_remove("LC_MESSAGES")
        .env("LANG", "C")
        .arg("--lang")
        .arg("en")
        .args(args)
        .output()
        .unwrap()
}

/// Runs the program with the given extra environment and no `--lang` of its own.
fn run_env(cwd: &Path, env: &[(&str, &str)], args: &[&str]) -> Output {
    let mut command = Command::new(BIN);
    command
        .current_dir(cwd)
        .env_remove("FREEMAPPER_LANG")
        .env_remove("LC_ALL")
        .env_remove("LC_MESSAGES")
        .env("LANG", "C");
    for (name, value) in env {
        command.env(name, value);
    }
    command.args(args).output().unwrap()
}

fn stdout(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

fn stderr(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

#[test]
fn init_creates_project_next_to_map() {
    let (dir, map) = with_map("luebeck.omap");
    let out = run(dir.path(), &["init", map.to_str().unwrap()]);
    assert!(out.status.success(), "{}", stderr(&out));
    let project = dir.path().join("luebeck.courseplan.toml");
    assert!(project.exists());
    assert!(stdout(&out).contains("luebeck.courseplan.toml"));
    let info = run(dir.path(), &["info", project.to_str().unwrap()]);
    assert!(info.status.success(), "{}", stderr(&info));
    assert_eq!(
        stdout(&info),
        "title: luebeck\nmap: luebeck.omap\nmap kind: sprint\nrule profile: wkb-2026\ncontrols: 0, crossing points: 0\n\
         courses: 0 (individual 0, team 0, relay 0, score 0)\nclasses: 0\n"
    );
}

#[test]
fn init_from_other_folder() {
    let (dir, map) = with_map("luebeck.omap");
    let elsewhere = tempfile::tempdir().unwrap();
    let out = run(
        elsewhere.path(),
        &["init", map.to_str().unwrap(), "--project", "ev/x.toml"],
    );
    assert!(out.status.success(), "{}", stderr(&out));
    let project = elsewhere.path().join("ev/x.toml");
    let text = std::fs::read_to_string(&project).unwrap();
    // Relative to ev/ inside the other temp folder, the map is not a sibling, so the
    // path climbs; it must not be absolute.
    let line = text.lines().find(|l| l.starts_with("map")).unwrap();
    assert!(
        line.contains("../") && line.contains("luebeck.omap"),
        "{line}"
    );
    assert!(!line.contains('\\'));
    let third = tempfile::tempdir().unwrap();
    let info = run(third.path(), &["info", project.to_str().unwrap()]);
    assert!(info.status.success(), "{}", stderr(&info));
    assert!(stdout(&info).contains("map kind: sprint"));
    drop(dir);
}

#[test]
fn init_writes_map_relative_to_project_folder() {
    let (dir, map) = with_map("luebeck.omap");
    let project = dir.path().join("ev/x.toml");
    let out = run(
        dir.path(),
        &[
            "init",
            map.to_str().unwrap(),
            "--project",
            project.to_str().unwrap(),
        ],
    );
    assert!(out.status.success(), "{}", stderr(&out));
    let text = std::fs::read_to_string(&project).unwrap();
    assert!(text.contains("map = \"../luebeck.omap\""), "{text}");
}

#[test]
fn init_takes_title_from_freemapper_toml() {
    let (dir, map) = with_map("luebeck.omap");
    std::fs::write(
        dir.path().join("freemapper.toml"),
        "title = \"Altstadt Lübeck\"\n",
    )
    .unwrap();
    let out = run(dir.path(), &["init", map.to_str().unwrap()]);
    assert!(out.status.success(), "{}", stderr(&out));
    let text = std::fs::read_to_string(dir.path().join("luebeck.courseplan.toml")).unwrap();
    assert!(text.contains("title = \"Altstadt Lübeck\""), "{text}");
}

#[test]
fn init_title_option_wins() {
    let (dir, map) = with_map("luebeck.omap");
    std::fs::write(dir.path().join("freemapper.toml"), "title = \"Altstadt\"\n").unwrap();
    let out = run(
        dir.path(),
        &["init", map.to_str().unwrap(), "--title", "Training"],
    );
    assert!(out.status.success(), "{}", stderr(&out));
    let text = std::fs::read_to_string(dir.path().join("luebeck.courseplan.toml")).unwrap();
    assert!(text.contains("title = \"Training\""), "{text}");
}

#[test]
fn init_refuses_forest_map() {
    let (dir, map) = with_map("forest-sample.omap");
    let out = run(dir.path(), &["init", map.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).starts_with("error: "), "{}", stderr(&out));
    assert!(stderr(&out).contains("ISOM2000"), "{}", stderr(&out));
    assert!(stderr(&out).contains("ISOM 2017-2"), "{}", stderr(&out));
    assert!(!dir.path().join("forest-sample.courseplan.toml").exists());
}

#[test]
fn init_refuses_binary_omap() {
    let dir = tempfile::tempdir().unwrap();
    // The magic of OOM's old binary format, as in the reader's `rejects_binary_omap`.
    std::fs::write(dir.path().join("old.omap"), b"OMAP\0\0\0\x01rest").unwrap();
    let out = run(dir.path(), &["init", "old.omap"]);
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    assert!(
        err.starts_with("error: cannot read map old.omap: "),
        "{err}"
    );
    assert!(err.contains("old binary format"), "{err}");
    assert!(err.contains("save it again"), "{err}");
    assert!(stdout(&out).is_empty());
    assert!(!dir.path().join("old.courseplan.toml").exists());
}

#[test]
fn init_reports_missing_map() {
    let dir = tempfile::tempdir().unwrap();
    let out = run(dir.path(), &["init", "nowhere.omap"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains("nowhere.omap"), "{}", stderr(&out));
    assert!(!dir.path().join("nowhere.courseplan.toml").exists());
}

#[test]
fn init_refuses_existing_project() {
    let (dir, map) = with_map("luebeck.omap");
    let first = run(dir.path(), &["init", map.to_str().unwrap()]);
    assert!(first.status.success());
    let project = dir.path().join("luebeck.courseplan.toml");
    let before = std::fs::read_to_string(&project).unwrap();
    let second = run(
        dir.path(),
        &["init", map.to_str().unwrap(), "--title", "Other"],
    );
    assert_eq!(second.status.code(), Some(1));
    assert_eq!(
        stderr(&second),
        format!(
            "error: {} already exists; choose another project file or remove it\n",
            project.display()
        )
    );
    assert_eq!(std::fs::read_to_string(&project).unwrap(), before);
}

#[test]
fn info_reports_invalid_project() {
    let (dir, _map) = with_map("luebeck.omap");
    let broken = dir.path().join("broken.toml");
    std::fs::copy(
        repo_root().join("crates/freemapper-courseplan-model/tests/fixtures/broken.toml"),
        &broken,
    )
    .unwrap();
    let out = run(dir.path(), &["info", broken.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains("44"), "{}", stderr(&out));
    assert!(stdout(&out).is_empty());
}

#[test]
fn init_refuses_forest_map_in_german() {
    let (dir, map) = with_map("forest-sample.omap");
    let out = run_env(
        dir.path(),
        &[],
        &["--lang", "de", "init", map.to_str().unwrap()],
    );
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    assert!(err.starts_with("Fehler: "), "{err}");
    assert!(err.contains("Waldkarte"), "{err}");
    assert!(err.contains("ISOM2000"), "{err}");
}

#[test]
fn info_prints_german_labels() {
    let (dir, map) = with_map("luebeck.omap");
    assert!(
        run(dir.path(), &["init", map.to_str().unwrap()])
            .status
            .success()
    );
    let project = dir.path().join("luebeck.courseplan.toml");
    let out = run_env(
        dir.path(),
        &[("LANG", "de_DE.UTF-8")],
        &["info", project.to_str().unwrap()],
    );
    assert!(out.status.success(), "{}", stderr(&out));
    assert_eq!(
        stdout(&out),
        "Titel: luebeck\nKarte: luebeck.omap\nKartenart: Sprintkarte\nRegelprofil: wkb-2026\nPosten: 0, Querungsstellen: 0\n\
         Bahnen: 0 (einzeln 0, Mannschaft 0, Staffel 0, Score 0)\nKategorien: 0\n"
    );
}

#[test]
fn help_in_german() {
    let dir = tempfile::tempdir().unwrap();
    let out = run_env(dir.path(), &[], &["--lang", "de", "init", "--help"]);
    assert!(out.status.success(), "{}", stderr(&out));
    let help = stdout(&out);
    assert!(help.contains("Projektdatei"), "{help}");
    assert!(help.contains("Hilfe anzeigen"), "{help}");
    assert!(!help.contains("Where to write"), "{help}");
}

#[test]
fn help_in_english_and_language_from_environment() {
    let dir = tempfile::tempdir().unwrap();
    let out = run(dir.path(), &["init", "--help"]);
    assert!(stdout(&out).contains("Where to write the project file"));
    let out = run_env(
        dir.path(),
        &[("FREEMAPPER_LANG", "de")],
        &["info", "--help"],
    );
    assert!(
        stdout(&out).contains("Die Projektdatei"),
        "{}",
        stdout(&out)
    );
}

#[test]
fn unknown_language_is_a_usage_error() {
    let dir = tempfile::tempdir().unwrap();
    let out = run_env(dir.path(), &[], &["--lang", "fr", "info", "x.toml"]);
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(
        stderr(&out),
        "error: unknown language fr; available: en, de\n"
    );
}

#[test]
fn help_in_german_has_no_english_headings() {
    let dir = tempfile::tempdir().unwrap();
    for args in [
        &["--lang", "de", "--help"][..],
        &["--lang", "de", "init", "--help"][..],
    ] {
        let out = run_env(dir.path(), &[], args);
        assert!(out.status.success(), "{}", stderr(&out));
        let help = stdout(&out);
        for english in [
            "Usage:",
            "Options:",
            "Commands:",
            "Arguments:",
            "Print this message",
        ] {
            assert!(!help.contains(english), "{english} in {help}");
        }
        assert!(
            help.contains("Aufruf:") && help.contains("Optionen:"),
            "{help}"
        );
    }
}

#[test]
fn unknown_argument_in_german() {
    let dir = tempfile::tempdir().unwrap();
    let out = run_env(dir.path(), &[], &["--lang", "de", "init", "--bogus"]);
    assert_eq!(out.status.code(), Some(2));
    let err = stderr(&out);
    assert!(
        err.starts_with("Fehler: Unbekanntes Argument --bogus"),
        "{err}"
    );
    assert!(!err.contains("unexpected"), "{err}");
}

#[test]
fn missing_command_in_german_and_help_subcommand() {
    let dir = tempfile::tempdir().unwrap();
    let out = run_env(dir.path(), &[], &["--lang", "de"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(
        stderr(&out).starts_with("Fehler: Ein Befehl ist nötig"),
        "{}",
        stderr(&out)
    );
    let out = run_env(dir.path(), &[], &["--lang", "de", "help", "info"]);
    assert!(out.status.success());
    assert!(
        stdout(&out).contains("Die Projektdatei"),
        "{}",
        stdout(&out)
    );
}

#[test]
fn unknown_command_in_german_names_it() {
    let dir = tempfile::tempdir().unwrap();
    let out = run_env(dir.path(), &[], &["--lang", "de", "frob"]);
    assert_eq!(out.status.code(), Some(2));
    let err = stderr(&out);
    assert!(err.starts_with("Fehler: Unbekannter Befehl frob"), "{err}");
}

#[test]
fn info_lines_from_m1_unchanged() {
    let (dir, map) = with_map("luebeck.omap");
    assert!(
        run(dir.path(), &["init", map.to_str().unwrap()])
            .status
            .success()
    );
    let project = dir.path().join("luebeck.courseplan.toml");
    let out = run(dir.path(), &["info", project.to_str().unwrap()]);
    assert_eq!(
        stdout(&out),
        "title: luebeck\nmap: luebeck.omap\nmap kind: sprint\nrule profile: wkb-2026\ncontrols: 0, crossing points: 0\n\
         courses: 0 (individual 0, team 0, relay 0, score 0)\nclasses: 0\n"
    );
}

#[test]
fn info_lists_courses_in_german_and_skips_length_of_team_courses() {
    let (dir, map) = with_map("luebeck.omap");
    assert!(
        run(dir.path(), &["init", map.to_str().unwrap()])
            .status
            .success()
    );
    let project = dir.path().join("luebeck.courseplan.toml");
    let mut toml = std::fs::read_to_string(&project).unwrap();
    toml.push_str(
        "\n[[specials]]\nkind = \"start\"\nid = \"S1\"\nmap_mm = [0.0, 0.0]\n\
         \n[[specials]]\nkind = \"finish\"\nid = \"F1\"\nmap_mm = [60.0, 0.0]\n\
         \n[[courses]]\nname = \"T\"\nkind = \"team\"\nstart = \"S1\"\nfinish = \"F1\"\n\
         team_size = 2\nmandatory = []\nfree = []\n",
    );
    std::fs::write(&project, toml).unwrap();
    let out = run_env(
        dir.path(),
        &[("LANG", "de_DE.UTF-8")],
        &["info", project.to_str().unwrap()],
    );
    assert!(out.status.success(), "{}", stderr(&out));
    assert!(
        stdout(&out).ends_with("Bahn T: Mannschaftsbahn, Länge noch nicht unterstützt\n"),
        "{}",
        stdout(&out)
    );
    let out = run(dir.path(), &["info", project.to_str().unwrap()]);
    assert!(
        stdout(&out).ends_with("course T: team, length not supported yet\n"),
        "{}",
        stdout(&out)
    );
}

#[test]
fn help_takes_a_path_of_commands() {
    let dir = tempfile::tempdir().unwrap();
    let out = run_env(dir.path(), &[], &["--lang", "de", "help", "control", "add"]);
    assert!(out.status.success(), "{}", stderr(&out));
    let help = stdout(&out);
    assert!(help.starts_with("Einen Posten anlegen"), "{help}");
    assert!(help.contains("--crossing-point"), "{help}");
    let out = run(dir.path(), &["help", "course", "number"]);
    assert!(out.status.success(), "{}", stderr(&out));
    assert!(stdout(&out).contains("--after <N>"), "{}", stdout(&out));
    let out = run(dir.path(), &["help", "control", "frob"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(stderr(&out).contains("frob"), "{}", stderr(&out));
}

#[test]
fn help_lists_arguments_in_declaration_order() {
    let dir = tempfile::tempdir().unwrap();
    let out = run(dir.path(), &["course", "controls", "--help"]);
    let help = stdout(&out);
    let at = |name: &str| {
        help.find(&format!("  <{name}>"))
            .unwrap_or_else(|| panic!("{name} in {help}"))
    };
    assert!(
        at("PROJECT") < at("NAME") && at("NAME") < at("CODES"),
        "{help}"
    );
    let out = run(dir.path(), &["special", "add", "--help"]);
    let help = stdout(&out);
    let at = |name: &str| {
        help.find(name)
            .unwrap_or_else(|| panic!("{name} in {help}"))
    };
    assert!(
        at("--kind") < at("--id") && at("--id") < at("--at"),
        "{help}"
    );
    assert!(
        at("--courses") < at("--lang") && at("--lang") < at("--help"),
        "{help}"
    );
}

#[test]
fn possible_values_are_shown_and_listed_in_german() {
    let dir = tempfile::tempdir().unwrap();
    let out = run_env(
        dir.path(),
        &[],
        &["--lang", "de", "special", "add", "--help"],
    );
    let help = stdout(&out);
    assert!(
        help.contains("[mögliche Werte: start, finish, marked-route,"),
        "{help}"
    );
    assert!(!help.contains("possible values"), "{help}");
    let out = run_env(
        dir.path(),
        &[],
        &[
            "--lang", "de", "special", "add", "x.toml", "--kind", "wasser", "--id", "a",
        ],
    );
    assert_eq!(out.status.code(), Some(2));
    let err = stderr(&out);
    assert!(
        err.starts_with("Fehler: Ungültiger Wert wasser für --kind <KIND>"),
        "{err}"
    );
    assert!(err.contains("Mögliche Werte: start, finish, marked-route, out-of-bounds, forbidden-route, dangerous-area, first-aid, water"), "{err}");
    let out = run(
        dir.path(),
        &["special", "add", "x.toml", "--kind", "wasser", "--id", "a"],
    );
    assert!(
        stderr(&out).contains("possible values: start, finish,"),
        "{}",
        stderr(&out)
    );
}

/// A temp dir with the Luebeck example project (individual course "A") and its map.
fn luebeck_event() -> (tempfile::TempDir, PathBuf) {
    let (dir, _map) = with_map("luebeck.omap");
    let text = std::fs::read_to_string(
        repo_root().join("tests/fixtures/luebeck-sprint/luebeck-sprint.courseplan.toml"),
    )
    .unwrap()
    .replace("../maps/luebeck.omap", "luebeck.omap");
    let project = dir.path().join("event.courseplan.toml");
    std::fs::write(&project, text).unwrap();
    (dir, project)
}

/// `course <verb> <project> <name> <args…>` on the example.
fn course_cmd(project: &Path, verb: &str, name: &str, args: &[&str]) -> Output {
    let mut all = vec!["course", verb, project.to_str().unwrap(), name];
    all.extend_from_slice(args);
    run(project.parent().unwrap(), &all)
}

/// Course `name` as `list courses --json` shows it.
fn listed(project: &Path, name: &str) -> serde_json::Value {
    let out = run(
        project.parent().unwrap(),
        &["list", "courses", project.to_str().unwrap(), "--json"],
    );
    assert!(out.status.success(), "{}", stderr(&out));
    let value: serde_json::Value = serde_json::from_str(&stdout(&out)).unwrap();
    value["courses"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["name"] == name)
        .unwrap()
        .clone()
}

fn info(project: &Path) -> String {
    let out = run(
        project.parent().unwrap(),
        &["info", project.to_str().unwrap()],
    );
    assert!(out.status.success(), "{}", stderr(&out));
    stdout(&out)
}

#[track_caller]
fn assert_ok(out: &Output) {
    assert_eq!(out.status.code(), Some(0), "{}", stderr(out));
}

/// Exit code 1, one `error:` line, and the project file as it was.
#[track_caller]
fn refused_course(project: &Path, verb: &str, name: &str, args: &[&str]) -> String {
    let before = std::fs::read_to_string(project).unwrap();
    let out = course_cmd(project, verb, name, args);
    let err = stderr(&out);
    assert_eq!(out.status.code(), Some(1), "{err}");
    assert_eq!(err.lines().count(), 1, "{err}");
    assert!(err.starts_with("error: "), "{err}");
    assert_eq!(std::fs::read_to_string(project).unwrap(), before);
    err
}

#[test]
fn cli_course_set_secondary_title_and_length() {
    let (_dir, project) = luebeck_event();
    assert_ok(&course_cmd(
        &project,
        "set",
        "A",
        &["--secondary-title", " Night|Sprint ", "--length", "4100"],
    ));
    let a = listed(&project, "A");
    assert_eq!(a["secondary_title"], "Night|Sprint");
    assert_eq!(a["length_override_m"], 4100.0);
    assert_eq!(a["length_m"], 4100.0);
    assert_eq!(a["length_km"], 4.1);
    assert!(a["measured_length_m"].as_f64().unwrap() < 4000.0, "{a}");
    assert_ok(&course_cmd(&project, "set", "A", &["--no-secondary-title"]));
    assert_eq!(
        listed(&project, "A")["secondary_title"],
        serde_json::Value::Null
    );
    for bad in ["0", "-1", "NaN", "inf", "1e12"] {
        let err = refused_course(&project, "set", "A", &["--length", bad]);
        assert!(
            err.contains("course A") && err.contains("200000"),
            "{bad}: {err}"
        );
    }
    let out = course_cmd(&project, "set", "A", &["--length", "far"]);
    assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
}

#[test]
fn cli_course_set_first_number_zero_is_one_error_line() {
    let (_dir, project) = luebeck_event();
    for bad in ["0", "10000", "4294967295"] {
        let err = refused_course(&project, "set", "A", &["--first-number", bad]);
        assert!(err.contains("course A") && err.contains("9999"), "{err}");
    }
    assert_ok(&course_cmd(&project, "set", "A", &["--first-number", "5"]));
    assert_eq!(listed(&project, "A")["first_control_number"], 5);
}

#[test]
fn cli_course_set_first_number_negative_is_one_error_line() {
    let (_dir, project) = luebeck_event();
    for bad in ["-1", "4294967296"] {
        let err = refused_course(&project, "set", "A", &["--first-number", bad]);
        assert!(err.contains("course A") && err.contains("9999"), "{err}");
    }
}

#[test]
fn cli_course_set_load_float_is_a_usage_error() {
    let (_dir, project) = luebeck_event();
    for bad in ["1.5", "-1"] {
        let out = course_cmd(&project, "set", "A", &["--load", bad]);
        assert_eq!(out.status.code(), Some(2), "{bad}: {}", stderr(&out));
    }
    let err = refused_course(&project, "set", "A", &["--load", "100001"]);
    assert!(err.contains("course A"), "{err}");
    assert_ok(&course_cmd(&project, "set", "A", &["--load", "0"]));
    assert_eq!(listed(&project, "A")["load"], 0);
    assert_ok(&course_cmd(&project, "set", "A", &["--no-load"]));
    assert_eq!(listed(&project, "A")["load"], serde_json::Value::Null);
}

#[test]
fn cli_course_set_no_length_clears() {
    let (_dir, project) = luebeck_event();
    assert_ok(&course_cmd(&project, "set", "A", &["--length", "4100"]));
    assert_ok(&course_cmd(&project, "set", "A", &["--no-length"]));
    let a = listed(&project, "A");
    assert_eq!(a["length_override_m"], serde_json::Value::Null);
    assert_eq!(a["length_m"], a["measured_length_m"]);
    let text = std::fs::read_to_string(&project).unwrap();
    assert!(!text.contains("length_override_m"), "{text}");
    let out = course_cmd(&project, "set", "A", &["--length", "4100", "--no-length"]);
    assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
}

#[test]
fn cli_course_set_hide_and_show() {
    let (_dir, project) = luebeck_event();
    assert_ok(&course_cmd(&project, "set", "A", &["--hide-from-reports"]));
    assert_eq!(listed(&project, "A")["hide_from_reports"], true);
    assert_ok(&course_cmd(&project, "set", "A", &["--show-in-reports"]));
    assert_eq!(listed(&project, "A")["hide_from_reports"], false);
    let text = std::fs::read_to_string(&project).unwrap();
    assert!(!text.contains("hide_from_reports"), "{text}");
    let out = course_cmd(
        &project,
        "set",
        "A",
        &["--hide-from-reports", "--show-in-reports"],
    );
    assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
}

#[test]
fn cli_course_set_on_a_score_course_refuses_length() {
    let (_dir, project) = luebeck_event();
    assert_ok(&course_cmd(
        &project,
        "add",
        "Sc",
        &[
            "--kind",
            "score",
            "--start",
            "S1",
            "--finish",
            "F1",
            "--time-limit",
            "30",
        ],
    ));
    for args in [["--length", "4000"], ["--first-number", "5"]] {
        let err = refused_course(&project, "set", "Sc", &args);
        assert!(err.contains("course Sc is a score course"), "{err}");
    }
    assert_ok(&course_cmd(
        &project,
        "set",
        "Sc",
        &["--load", "12", "--hide-from-reports"],
    ));
    let sc = listed(&project, "Sc");
    assert_eq!(sc["load"], 12);
    assert_eq!(sc["first_control_number"], 1);
    assert_eq!(sc["length_m"], serde_json::Value::Null);
    assert!(info(&project).contains("  load: 12\n  hidden from reports\n"));
}

#[test]
fn cli_course_leg_flag_beginning_needs_a_bend() {
    let (_dir, project) = luebeck_event();
    let err = refused_course(
        &project,
        "leg",
        "A",
        &["--after", "1", "--flag", "beginning", "--flag-bend", "1"],
    );
    assert!(err.contains("course A") && err.contains("bend 1"), "{err}");
    for bend in ["0", "2"] {
        let err = refused_course(
            &project,
            "leg",
            "A",
            &[
                "--after",
                "1",
                "--bend",
                "-49,-30",
                "--flag",
                "end",
                "--flag-bend",
                bend,
            ],
        );
        assert!(err.contains(&format!("bend {bend}")), "{err}");
    }
    // The two switches only go together.
    for args in [
        ["--after", "1", "--flag", "end"],
        ["--after", "1", "--flag-bend", "1"],
    ] {
        let out = course_cmd(&project, "leg", "A", &args);
        assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
    }
}

#[test]
fn cli_course_leg_flag_and_taped_together_is_a_usage_error() {
    let (_dir, project) = luebeck_event();
    let out = course_cmd(
        &project,
        "leg",
        "A",
        &[
            "--after",
            "1",
            "--bend",
            "-49,-30",
            "--taped",
            "--flag",
            "end",
            "--flag-bend",
            "1",
        ],
    );
    assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
}

#[test]
fn cli_course_leg_keeps_the_partial_flag_while_its_bend_stays() {
    let (_dir, project) = luebeck_event();
    let leg = |args: &[&str]| {
        let mut all = vec!["--after", "1"];
        all.extend_from_slice(args);
        let out = course_cmd(&project, "leg", "A", &all);
        assert_ok(&out);
        stdout(&out)
    };
    let said = leg(&["--bend", "-49,-30", "--flag", "end", "--flag-bend", "1"]);
    assert!(said.contains("from bend 1 to the end"), "{said}");
    // A new bend in front: the flag follows its point.
    let said = leg(&["--bend", "-48,-20", "--bend", "-49,-30"]);
    assert!(said.contains("from bend 2 to the end"), "{said}");
    let a = listed(&project, "A");
    assert_eq!(a["legs"][1]["flag"], "end");
    assert_eq!(a["legs"][1]["flag_bend"], 2);
    // The flagged bend is gone: the flag goes and the answer says so.
    let said = leg(&["--bend", "-48,-20"]);
    assert!(said.contains("not taped"), "{said}");
    assert!(said.contains("removed the partial flagging"), "{said}");
    assert_eq!(
        listed(&project, "A")["legs"][1]["flag"],
        serde_json::Value::Null
    );
    // --taped marks the whole leg and replaces a partial flag without a word.
    leg(&["--bend", "-49,-30", "--flag", "middle", "--flag-bend", "1"]);
    let said = leg(&["--bend", "-49,-30", "--taped"]);
    assert!(!said.contains("removed"), "{said}");
    assert_eq!(listed(&project, "A")["legs"][1]["taped"], true);
    // Without --taped the whole-leg marking goes, as before.
    let said = leg(&["--bend", "-49,-30"]);
    assert!(
        said.contains("not taped") && !said.contains("removed"),
        "{said}"
    );
}

#[test]
fn cli_info_shows_override_and_measured_length() {
    let (_dir, project) = luebeck_event();
    let measured = listed(&project, "A")["measured_length_m"].as_f64().unwrap();
    assert_ok(&course_cmd(
        &project,
        "set",
        "A",
        &[
            "--length",
            "4100",
            "--secondary-title",
            "Night",
            "--load",
            "30",
        ],
    ));
    let text = info(&project);
    let want = format!("4.1 km (measured {:.1} km)", measured / 1000.0);
    assert!(text.contains(&want), "{text}");
    assert!(
        text.contains("  secondary title: Night\n  load: 30\n"),
        "{text}"
    );
}

#[test]
fn cli_info_marks_a_hidden_course() {
    let (_dir, project) = luebeck_event();
    assert!(!info(&project).contains("hidden"));
    assert_ok(&course_cmd(&project, "set", "A", &["--hide-from-reports"]));
    assert!(info(&project).contains("  hidden from reports\n"));
}

#[test]
fn cli_list_courses_json_shows_every_new_value() {
    let (_dir, project) = luebeck_event();
    let a = listed(&project, "A");
    for key in ["secondary_title", "length_override_m", "load"] {
        assert_eq!(a.get(key), Some(&serde_json::Value::Null), "{key}");
    }
    assert_eq!(a["hide_from_reports"], false);
    assert_eq!(a["first_control_number"], 1);
    assert_eq!(a["length_m"], a["measured_length_m"]);
    assert_eq!(
        a["legs"][0],
        serde_json::json!({ "after": 0, "taped": false, "flag": null, "flag_bend": null })
    );
    assert_eq!(
        a["legs"].as_array().unwrap().len(),
        a["control_count"].as_u64().unwrap() as usize + 1
    );
    assert_ok(&course_cmd(
        &project,
        "set",
        "A",
        &[
            "--secondary-title",
            "Night",
            "--load",
            "30",
            "--hide-from-reports",
        ],
    ));
    let table = stdout(&run(
        project.parent().unwrap(),
        &["list", "courses", project.to_str().unwrap()],
    ));
    for word in ["secondary title", "load", "hidden", "Night", "30", "yes"] {
        assert!(table.contains(word), "{word}: {table}");
    }
}

#[test]
fn cli_course_leg_no_flag_removes_the_partial_flag_and_keeps_the_bend() {
    let (_dir, project) = luebeck_event();
    let flagged = [
        "--after",
        "1",
        "--bend",
        "-49,-30",
        "--flag",
        "end",
        "--flag-bend",
        "1",
    ];
    assert_ok(&course_cmd(&project, "leg", "A", &flagged));
    let out = course_cmd(
        &project,
        "leg",
        "A",
        &["--after", "1", "--bend", "-49,-30", "--no-flag"],
    );
    assert_ok(&out);
    let said = stdout(&out);
    assert!(
        said.contains("bends 1, not taped") && !said.contains("removed"),
        "{said}"
    );
    assert_eq!(
        listed(&project, "A")["legs"][1]["flag"],
        serde_json::Value::Null
    );
    for other in [&["--taped"][..], &["--flag", "end", "--flag-bend", "1"][..]] {
        let mut args = vec!["--after", "1", "--bend", "-49,-30", "--no-flag"];
        args.extend_from_slice(other);
        let out = course_cmd(&project, "leg", "A", &args);
        assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
    }
}

#[cfg(unix)]
#[test]
fn cli_course_set_write_failure_names_the_file() {
    use std::os::unix::fs::PermissionsExt;
    let (dir, project) = luebeck_event();
    std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o555)).unwrap();
    let out = course_cmd(&project, "set", "A", &["--load", "3"]);
    std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o755)).unwrap();
    let err = stderr(&out);
    assert_eq!(out.status.code(), Some(1), "{err}");
    assert!(
        err.starts_with("error: cannot write ") && err.contains("event.courseplan.toml"),
        "{err}"
    );
}

#[test]
fn cli_info_and_list_show_a_first_control_number_other_than_one() {
    let (_dir, project) = luebeck_event();
    let table = || {
        stdout(&run(
            project.parent().unwrap(),
            &["list", "courses", project.to_str().unwrap()],
        ))
    };
    assert!(!info(&project).contains("first control number"));
    assert!(table().contains("first number"));
    assert!(!table().contains("101"));
    assert_ok(&course_cmd(
        &project,
        "set",
        "A",
        &["--first-number", "101"],
    ));
    assert!(info(&project).contains("  first control number: 101\n"));
    assert!(table().contains("101"), "{}", table());
}

#[test]
fn cli_course_set_non_finite_length_gives_the_real_reason() {
    let (_dir, project) = luebeck_event();
    assert_ok(&course_cmd(
        &project,
        "add",
        "Sc",
        &[
            "--kind",
            "score",
            "--start",
            "S1",
            "--finish",
            "F1",
            "--time-limit",
            "30",
        ],
    ));
    for bad in ["NaN", "inf", "-inf"] {
        let err = refused_course(&project, "set", "Sc", &["--length", bad]);
        assert!(err.contains("course Sc is a score course"), "{err}");
        let err = refused_course(&project, "set", "Nope", &["--length", bad]);
        assert!(err.contains("there is no course Nope"), "{err}");
    }
    let err = refused_course(&project, "set", "Sc", &["--first-number", "-1"]);
    assert!(err.contains("course Sc is a score course"), "{err}");
}
