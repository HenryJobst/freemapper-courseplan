// SPDX-License-Identifier: AGPL-3.0-or-later

//! The start page end to end over HTTP: the binary runs `start --no-browser` and is spoken to like a browser would.

use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

const BIN: &str = env!("CARGO_BIN_EXE_freemapper-courseplan");

/// `path` as a query value: every byte that is not a letter or a digit becomes `%XX`, so Windows paths survive too.
fn encoded(path: &Path) -> String {
    path.to_string_lossy()
        .bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() {
                char::from(b).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

struct Start {
    child: Child,
    url: String,
    origin: String,
    work: tempfile::TempDir,
}

impl Start {
    fn new() -> Start {
        let work = tempfile::tempdir().unwrap();
        std::fs::create_dir(work.path().join("maps")).unwrap();
        std::fs::copy(
            repo_root().join("tests/fixtures/maps/luebeck.omap"),
            work.path().join("maps/luebeck.omap"),
        )
        .unwrap();
        std::fs::create_dir(work.path().join("config")).unwrap();
        let mut child = Command::new(BIN)
            .args(["--lang", "en", "start", "--no-browser"])
            .env(
                "FREEMAPPER_COURSEPLAN_CONFIG_DIR",
                work.path().join("config"),
            )
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let mut line = String::new();
        BufReader::new(child.stdout.as_mut().unwrap())
            .read_line(&mut line)
            .unwrap();
        let url = line.trim().to_owned();
        let origin = url
            .trim_end_matches('/')
            .rsplit_once('/')
            .unwrap()
            .0
            .to_owned();
        Start {
            child,
            url,
            origin,
            work,
        }
    }

    fn maps(&self) -> PathBuf {
        self.work.path().join("maps")
    }

    fn agent() -> ureq::Agent {
        ureq::Agent::config_builder()
            .http_status_as_error(false)
            .build()
            .into()
    }

    fn get(&self, path: &str) -> (u16, String) {
        let mut response = Self::agent()
            .get(format!("{}{path}", self.url))
            .call()
            .unwrap();
        (
            response.status().as_u16(),
            response.body_mut().read_to_string().unwrap(),
        )
    }

    fn post_to(&self, base: &str, origin: &str, path: &str, body: &Value) -> (u16, Value) {
        let mut response = Self::agent()
            .post(format!("{base}{path}"))
            .header("Origin", origin)
            .header("Content-Type", "application/json")
            .send(body.to_string())
            .unwrap();
        let text = response.body_mut().read_to_string().unwrap();
        (
            response.status().as_u16(),
            serde_json::from_str(&text).unwrap_or_default(),
        )
    }

    fn post(&self, path: &str, body: &Value) -> (u16, Value) {
        self.post_to(&self.url, &self.origin, path, body)
    }

    fn wait_exit(&mut self) -> std::process::ExitStatus {
        let start = Instant::now();
        loop {
            if let Some(status) = self.child.try_wait().unwrap() {
                return status;
            }
            assert!(
                start.elapsed() < Duration::from_secs(10),
                "the program did not stop"
            );
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}

impl Drop for Start {
    /// Ends the program with "Quit", so that it exits normally and writes its coverage data; a program that does
    /// not follow within five seconds is killed.
    fn drop(&mut self) {
        let _ = Start::agent()
            .post(format!("{}api/quit", self.url))
            .header("Origin", &self.origin)
            .header("Content-Type", "application/json")
            .send("{}");
        for _ in 0..100 {
            if matches!(self.child.try_wait(), Ok(Some(_))) {
                return;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[test]
fn the_start_page_and_its_texts_are_served() {
    let start = Start::new();
    let (status, page) = start.get("");
    assert_eq!(status, 200);
    assert!(page.contains("start.js"), "{page}");
    let (_, texts) = start.get("api/texts");
    let texts: Value = serde_json::from_str(&texts).unwrap();
    assert!(texts["texts"]["editor-start-title"].is_string(), "{texts}");
}

#[test]
fn browse_lists_the_folder_and_refuses_what_it_cannot_read() {
    let start = Start::new();
    let dir = start.maps();
    let (status, body) = start.get(&format!("api/start/browse?dir={}", encoded(&dir)));
    assert_eq!(status, 200, "{body}");
    let listing: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(listing["entries"][0]["kind"], "map", "{listing}");
    assert_eq!(listing["entries"][0]["name"], "luebeck.omap");
    let gone = start.work.path().join("not-here");
    let (status, body) = start.get(&format!("api/start/browse?dir={}", encoded(&gone)));
    assert_eq!(status, 422, "{body}");
    assert!(body.contains("cannot be read"), "{body}");
    let (status, _) = start.get("api/start/browse?dir=relative");
    assert_eq!(status, 400);
}

#[test]
fn opening_a_map_starts_its_editor_once_and_remembers_the_project() {
    let start = Start::new();
    let map = start.maps().join("luebeck.omap");
    let (status, first) = start.post("api/start/open", &json!({ "path": map }));
    assert_eq!(status, 200, "{first}");
    let url = first["url"].as_str().unwrap().to_owned();
    assert!(start.maps().join("luebeck.courseplan.toml").is_file());
    // The editor answers at that address.
    let (status, state) = {
        let mut response = Start::agent()
            .get(format!("{url}api/state"))
            .call()
            .unwrap();
        (
            response.status().as_u16(),
            response.body_mut().read_to_string().unwrap(),
        )
    };
    assert_eq!(status, 200, "{state}");
    // A second click does not start a second editor.
    let (_, second) = start.post("api/start/open", &json!({ "path": map }));
    assert_eq!(second["url"], first["url"]);
    // The project is on the list for the next start.
    let (_, state) = start.get("api/start/state");
    let state: Value = serde_json::from_str(&state).unwrap();
    assert_eq!(
        state["recent"][0]["name"], "luebeck.courseplan.toml",
        "{state}"
    );
}

#[test]
fn a_path_that_is_no_map_or_project_is_refused_with_a_sentence() {
    let start = Start::new();
    let notes = start.maps().join("notes.txt");
    std::fs::write(&notes, "").unwrap();
    let (status, body) = start.post("api/start/open", &json!({ "path": notes }));
    assert_eq!(status, 422, "{body}");
    assert!(
        body["error"].as_str().unwrap().contains("neither a map"),
        "{body}"
    );
    let (status, _) = start.post("api/start/open", &json!({ "nope": 1 }));
    assert_eq!(status, 400);
}

#[test]
fn foreign_origins_are_refused() {
    let start = Start::new();
    let (status, _) = start.post_to(
        &start.url,
        "http://evil.example",
        "api/start/open",
        &json!({ "path": start.maps().join("luebeck.omap") }),
    );
    assert_eq!(status, 403);
    assert!(!start.maps().join("luebeck.courseplan.toml").exists());
}

#[test]
fn quit_ends_the_program_with_0_and_the_editors_it_opened() {
    let mut start = Start::new();
    let (_, opened) = start.post(
        "api/start/open",
        &json!({ "path": start.maps().join("luebeck.omap") }),
    );
    let editor = opened["url"].as_str().unwrap().to_owned();
    let (status, _) = start.post("api/quit", &json!({}));
    assert_eq!(status, 200);
    assert!(start.wait_exit().success());
    assert!(
        Start::agent()
            .get(format!("{editor}api/state"))
            .call()
            .is_err(),
        "the editor is gone"
    );
}

#[test]
fn a_bare_call_without_a_console_keeps_the_help() {
    let out = Command::new(BIN)
        .env("LANG", "C")
        .args(["--lang", "en"])
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(!String::from_utf8_lossy(&out.stderr).is_empty());
}
