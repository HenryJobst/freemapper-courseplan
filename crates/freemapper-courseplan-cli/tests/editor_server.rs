// SPDX-License-Identifier: AGPL-3.0-or-later

//! The `edit` command end to end: the binary is spawned with `--no-browser` and spoken to over raw HTTP.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::time::{Duration, Instant};

const BIN: &str = env!("CARGO_BIN_EXE_freemapper-courseplan");

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn command(lang: &str) -> Command {
    let mut command = Command::new(BIN);
    command
        .env_remove("FREEMAPPER_LANG")
        .env_remove("LC_ALL")
        .env_remove("LC_MESSAGES")
        .env("LANG", "C")
        .arg("--lang")
        .arg(lang);
    command
}

/// A temp dir with the example project and its map; `extra` is appended to the project text.
fn example(extra: &str) -> (tempfile::TempDir, PathBuf) {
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
    std::fs::write(&project, format!("{text}\n{extra}")).unwrap();
    (dir, project)
}

/// A running `edit` process and the address it printed.
struct Editor {
    child: Child,
    url: String,
    port: u16,
    path: String,
    _dir: tempfile::TempDir,
}

impl Editor {
    fn start() -> Editor {
        Self::start_with(None)
    }

    /// Starts the editor with `FREEMAPPER_PRINT` set to `print`.
    fn start_with(print: Option<&dyn Fn(&Path) -> PathBuf>) -> Editor {
        let (dir, project) = example("");
        let mut command = command("en");
        if let Some(make) = print {
            let bin = dir.path().join("bin");
            std::fs::create_dir_all(&bin).unwrap();
            command.env("FREEMAPPER_PRINT", make(&bin));
        }
        let mut child = command
            .arg("edit")
            .arg(&project)
            .arg("--no-browser")
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let mut line = String::new();
        BufReader::new(child.stdout.as_mut().unwrap())
            .read_line(&mut line)
            .unwrap();
        let url = line.trim().to_owned();
        let rest = url.strip_prefix("http://127.0.0.1:").expect(&url);
        let (port, path) = rest.split_once('/').expect(&url);
        let (port, path) = (port.parse().unwrap(), format!("/{path}"));
        Editor {
            child,
            url,
            port,
            path,
            _dir: dir,
        }
    }

    /// One request; the answer's status line, headers and body as text.
    fn request(&self, method: &str, path: &str, headers: &[(&str, &str)]) -> (u16, String, String) {
        self.request_at(&format!("{}{path}", self.path), method, headers)
    }

    /// Like `request`, with the whole request path. A `Host` header in `headers` replaces the default.
    fn request_at(
        &self,
        path: &str,
        method: &str,
        headers: &[(&str, &str)],
    ) -> (u16, String, String) {
        let mut stream = TcpStream::connect(("127.0.0.1", self.port)).unwrap();
        let mut head = format!("{method} {path} HTTP/1.1\r\nConnection: close\r\n");
        if !headers
            .iter()
            .any(|(name, _)| name.eq_ignore_ascii_case("host"))
        {
            head.push_str(&format!("Host: 127.0.0.1:{}\r\n", self.port));
        }
        for (name, value) in headers {
            head.push_str(&format!("{name}: {value}\r\n"));
        }
        if method == "POST" {
            head.push_str("Content-Length: 2\r\n");
        }
        head.push_str("\r\n");
        if method == "POST" {
            head.push_str("{}");
        }
        stream.write_all(head.as_bytes()).unwrap();
        let answer = read_answer(&mut stream);
        let (head, body) = answer.split_once("\r\n\r\n").unwrap();
        let status = head.split(' ').nth(1).unwrap().parse().unwrap();
        (status, head.to_owned(), body.to_owned())
    }

    /// A POST with a JSON body and the revision the caller saw; the status and the parsed JSON answer.
    fn post_json(
        &self,
        path: &str,
        revision: &str,
        body: &serde_json::Value,
    ) -> (u16, serde_json::Value) {
        let body = body.to_string();
        let mut stream = TcpStream::connect(("127.0.0.1", self.port)).unwrap();
        write!(
            stream,
            "POST {}{path} HTTP/1.1\r\nConnection: close\r\nHost: 127.0.0.1:{port}\r\n\
             Origin: http://127.0.0.1:{port}\r\nContent-Type: application/json\r\n\
             X-Courseplan-Revision: {revision}\r\nContent-Length: {}\r\n\r\n{body}",
            self.path,
            body.len(),
            port = self.port
        )
        .unwrap();
        let answer = read_answer(&mut stream);
        let (head, body) = answer.split_once("\r\n\r\n").unwrap();
        let status = head.split(' ').nth(1).unwrap().parse().unwrap();
        (status, serde_json::from_str(body).unwrap_or_default())
    }

    #[cfg(unix)]
    fn stub_dir(&self) -> PathBuf {
        self._dir.path().join("bin")
    }

    fn project_file(&self) -> PathBuf {
        self._dir.path().join("event.courseplan.toml")
    }

    fn wait_exit(&mut self) -> std::process::ExitStatus {
        let start = Instant::now();
        loop {
            if let Some(status) = self.child.try_wait().unwrap() {
                return status;
            }
            assert!(
                start.elapsed() < Duration::from_secs(10),
                "the editor did not stop"
            );
            std::thread::sleep(Duration::from_millis(20));
        }
    }
}

impl Drop for Editor {
    /// Ends the editor as a person does, with "Close editor", so that it exits normally and writes its
    /// coverage data; a kill would lose what the tests ran in the server. One that does not follow within
    /// five seconds is killed.
    fn drop(&mut self) {
        if let Ok(mut stream) = TcpStream::connect(("127.0.0.1", self.port)) {
            let _ = write!(
                stream,
                "POST {}api/quit HTTP/1.1\r\nConnection: close\r\nHost: 127.0.0.1:{port}\r\n\
                 Origin: http://127.0.0.1:{port}\r\nContent-Type: application/json\r\nContent-Length: 2\r\n\r\n{{}}",
                self.path,
                port = self.port
            );
            let mut sink = Vec::new();
            let _ = stream.read_to_end(&mut sink);
        }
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

/// Reads the answer to a request sent with `Connection: close` up to the end of the stream.
///
/// The server may close with request bytes it never read (the handlers of `api/undo`, `api/redo` and
/// `api/quit` ignore the body they get). The kernel then answers those bytes with a reset, and the next read
/// fails with "Connection reset by peer" where it would have returned the end of the stream, on macOS now and
/// then. A reset that arrives after the complete response (the head and as many body bytes as `Content-Length`
/// says, or the final chunk) loses nothing, so it counts as the end. A reset before that is a real failure.
fn read_answer(stream: &mut TcpStream) -> String {
    let mut bytes = Vec::new();
    let mut chunk = [0u8; 8192];
    loop {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => bytes.extend_from_slice(&chunk[..n]),
            Err(e)
                if e.kind() == std::io::ErrorKind::ConnectionReset && response_complete(&bytes) =>
            {
                break;
            }
            Err(e) => panic!(
                "reading the answer failed: {e} (after {} bytes)",
                bytes.len()
            ),
        }
    }
    String::from_utf8(bytes).unwrap()
}

fn response_complete(bytes: &[u8]) -> bool {
    let text = String::from_utf8_lossy(bytes);
    let Some((head, body)) = text.split_once("\r\n\r\n") else {
        return false;
    };
    let head = head.to_ascii_lowercase();
    if let Some(length) = head
        .lines()
        .find_map(|l| l.strip_prefix("content-length:"))
        .and_then(|v| v.trim().parse::<usize>().ok())
    {
        return body.len() >= length;
    }
    head.contains("transfer-encoding: chunked") && body.ends_with("0\r\n\r\n")
}

fn stderr(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

#[test]
fn edit_prints_one_url_line_and_serves_the_page() {
    let editor = Editor::start();
    let ok = editor.url.len()
        == "http://127.0.0.1:".len() + editor.port.to_string().len() + 1 + 32 + 1
        && editor.url.ends_with('/')
        && editor
            .path
            .trim_matches('/')
            .chars()
            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase());
    assert!(ok, "{}", editor.url);
    let (status, head, body) = editor.request("GET", "", &[]);
    assert_eq!(status, 200);
    assert!(
        head.to_ascii_lowercase()
            .contains("content-type: text/html"),
        "{head}"
    );
    assert!(body.contains(r#"<script type="module" src="assets/js/main.js">"#));
}

#[test]
fn edit_refuses_a_broken_project_with_exit_1() {
    let (dir, project) = example("");
    let text =
        std::fs::read_to_string(&project)
            .unwrap()
            .replacen("format = 1", "format = \"x\"", 1);
    std::fs::write(&project, text).unwrap();
    let out = command("en")
        .arg("edit")
        .arg(&project)
        .arg("--no-browser")
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert!(out.stdout.is_empty());
    assert!(
        stderr(&out).contains("event.courseplan.toml"),
        "{}",
        stderr(&out)
    );
    drop(dir);
}

#[test]
fn quit_ends_the_process_with_0() {
    let mut editor = Editor::start();
    let (status, _, _) = editor.request(
        "POST",
        "api/quit",
        &[
            ("Origin", &format!("http://127.0.0.1:{}", editor.port)),
            ("Content-Type", "application/json"),
        ],
    );
    assert_eq!(status, 200);
    assert_eq!(editor.wait_exit().code(), Some(0));
}

#[test]
fn editor_routes_inherit_the_guard() {
    let mut editor = Editor::start();
    let own = format!("http://127.0.0.1:{}", editor.port);
    let json = ("Content-Type", "application/json");
    let gets = [
        "api/state",
        "api/overlay",
        "api/map.svg?x0=0&y0=0&x1=9&y1=9",
        "api/revision",
    ];
    for route in gets {
        let (status, _, _) = editor.request("GET", route, &[("Origin", "http://evil.example")]);
        assert_eq!(status, 403, "{route}: foreign origin");
        let (status, _, _) = editor.request("GET", route, &[("Host", "evil.example")]);
        assert_eq!(status, 403, "{route}: foreign host");
    }
    let (status, _, _) = editor.request_at(&format!("/{}/api/state", "0".repeat(32)), "GET", &[]);
    assert_eq!(status, 404, "wrong token");
    let posts: [&[(&str, &str)]; 4] = [
        &[json],
        &[("Origin", "http://evil.example"), json],
        &[
            ("Origin", &own),
            ("Content-Type", "application/x-www-form-urlencoded"),
        ],
        &[("Origin", &own), ("Content-Type", "text/plain")],
    ];
    for headers in posts {
        let (status, _, _) = editor.request("POST", "api/quit", headers);
        assert!(
            (400..500).contains(&status) && status != 404,
            "{headers:?}: {status}"
        );
    }
    std::thread::sleep(Duration::from_millis(200));
    assert!(
        editor.child.try_wait().unwrap().is_none(),
        "the editor stopped"
    );
    let (status, _, _) = editor.request("GET", "api/texts", &[]);
    assert_eq!(status, 200);
}

/// Half a request on an open socket must not keep the editor alive (review I1).
fn stalled_socket(editor: &Editor) -> TcpStream {
    let mut stalled = TcpStream::connect(("127.0.0.1", editor.port)).unwrap();
    write!(
        stalled,
        "GET {}api/state HTTP/1.1\r\nHost: 127.0.0.1:{}\r\n",
        editor.path, editor.port
    )
    .unwrap();
    stalled.flush().unwrap();
    std::thread::sleep(Duration::from_millis(100));
    stalled
}

#[test]
fn quit_ends_the_process_with_0_despite_a_stalled_connection() {
    let mut editor = Editor::start();
    let _stalled = stalled_socket(&editor);
    let (status, _, _) = editor.request(
        "POST",
        "api/quit",
        &[
            ("Origin", &format!("http://127.0.0.1:{}", editor.port)),
            ("Content-Type", "application/json"),
        ],
    );
    assert_eq!(status, 200);
    assert_eq!(editor.wait_exit().code(), Some(0));
}

#[cfg(unix)]
#[test]
fn ctrl_c_ends_the_process_with_0_despite_a_stalled_connection() {
    let mut editor = Editor::start();
    let _stalled = stalled_socket(&editor);
    let status = Command::new("kill")
        .args(["-INT", &editor.child.id().to_string()])
        .status()
        .unwrap();
    assert!(status.success());
    assert_eq!(editor.wait_exit().code(), Some(0));
}

#[test]
fn port_in_use_is_a_clear_error() {
    let (_dir, project) = example("");
    let held = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let port = held.local_addr().unwrap().port();
    let out = command("en")
        .arg("edit")
        .arg(&project)
        .arg("--no-browser")
        .arg("--port")
        .arg(port.to_string())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert!(out.stdout.is_empty());
    assert!(stderr(&out).contains(&port.to_string()), "{}", stderr(&out));
}

#[test]
fn place_move_undo_over_http() {
    let editor = Editor::start();
    let state = |editor: &Editor| -> serde_json::Value {
        serde_json::from_str(&editor.request("GET", "api/state", &[]).2).unwrap()
    };
    let first = state(&editor);
    let revision = first["revision"].as_str().unwrap().to_owned();
    let (status, added) = editor.post_json(
        "api/op/add_control",
        &revision,
        &serde_json::json!({ "at": { "x": 100.0, "y": -50.0 } }),
    );
    assert_eq!(status, 200, "{added}");
    let revision = added["revision"].as_str().unwrap().to_owned();
    let code = added["result"]["code"].clone();
    let after_add = std::fs::read_to_string(editor.project_file()).unwrap();

    let (status, moved) = editor.post_json(
        "api/op/move_control",
        &revision,
        &serde_json::json!({ "code": code, "at": { "x": 110.0, "y": -40.0 } }),
    );
    assert_eq!(status, 200, "{moved}");
    let revision = moved["revision"].as_str().unwrap().to_owned();
    assert_ne!(
        std::fs::read_to_string(editor.project_file()).unwrap(),
        after_add
    );
    assert_eq!(state(&editor)["undo"]["undo"], "Move control");

    let (status, undone) = editor.post_json("api/undo", &revision, &serde_json::json!({}));
    assert_eq!(status, 200, "{undone}");
    assert_eq!(
        std::fs::read_to_string(editor.project_file()).unwrap(),
        after_add
    );
    assert_eq!(undone["revision"], state(&editor)["revision"]);

    // An old revision is refused with the current one, and nothing is written.
    let (status, stale) = editor.post_json(
        "api/op/move_control",
        &revision,
        &serde_json::json!({ "code": code, "at": { "x": 1.0, "y": 1.0 } }),
    );
    assert_eq!(status, 409, "{stale}");
    assert_eq!(
        std::fs::read_to_string(editor.project_file()).unwrap(),
        after_add
    );
}

#[test]
fn change_code_over_http() {
    let editor = Editor::start();
    let state = |editor: &Editor| -> serde_json::Value {
        serde_json::from_str(&editor.request("GET", "api/state", &[]).2).unwrap()
    };
    let codes = |state: &serde_json::Value| -> Vec<String> {
        state["event"]["controls"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| c["code"].to_string().trim_matches('"').to_owned())
            .collect()
    };
    let first = state(&editor);
    let revision = first["revision"].as_str().unwrap().to_owned();
    let original = std::fs::read_to_string(editor.project_file()).unwrap();
    assert!(codes(&first).contains(&"31".to_owned()));

    // A taken code is refused and nothing is written.
    let (status, refused) = editor.post_json(
        "api/op/set_control_code",
        &revision,
        &serde_json::json!({ "from": "31", "to": "32" }),
    );
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        std::fs::read_to_string(editor.project_file()).unwrap(),
        original
    );

    let (status, changed) = editor.post_json(
        "api/op/set_control_code",
        &revision,
        &serde_json::json!({ "from": "31", "to": "K7" }),
    );
    assert_eq!(status, 200, "{changed}");
    let revision = changed["revision"].as_str().unwrap().to_owned();
    let now = state(&editor);
    assert!(codes(&now).contains(&"K7".to_owned()) && !codes(&now).contains(&"31".to_owned()));
    assert_eq!(now["undo"]["undo"], "Change control code");
    assert!(
        std::fs::read_to_string(editor.project_file())
            .unwrap()
            .contains("K7")
    );

    let (status, undone) = editor.post_json("api/undo", &revision, &serde_json::json!({}));
    assert_eq!(status, 200, "{undone}");
    assert_eq!(
        std::fs::read_to_string(editor.project_file()).unwrap(),
        original
    );
    assert!(codes(&state(&editor)).contains(&"31".to_owned()));
}

/// A POST with the given headers and body; the status of the answer.
fn post_raw(editor: &Editor, path: &str, headers: &[(&str, &str)], body: &[u8]) -> u16 {
    let mut stream = TcpStream::connect(("127.0.0.1", editor.port)).unwrap();
    let mut head = format!(
        "POST {}{path} HTTP/1.1\r\nConnection: close\r\nHost: 127.0.0.1:{}\r\nContent-Length: {}\r\n",
        editor.path,
        editor.port,
        body.len()
    );
    for (name, value) in headers {
        head.push_str(&format!("{name}: {value}\r\n"));
    }
    head.push_str("\r\n");
    stream.write_all(head.as_bytes()).unwrap();
    // The server may answer before it has read a large body; a reset on the write is fine then.
    let _ = stream.write_all(body);
    let mut answer = String::new();
    let _ = stream.read_to_string(&mut answer);
    answer
        .split(' ')
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(0)
}

#[test]
fn sync_route_inherits_the_guard() {
    let editor = Editor::start();
    let own = format!("http://127.0.0.1:{}", editor.port);
    let project = editor._dir.path().join("event.courseplan.toml");
    let before = std::fs::read(&project).unwrap();
    let body = br#"{"dry_run":false,"take":"ours"}"#;
    let json = ("Content-Type", "application/json");
    assert_eq!(
        post_raw(
            &editor,
            "api/sync",
            &[("Origin", "http://evil.example"), json],
            body
        ),
        403,
        "foreign origin"
    );
    assert_eq!(
        post_raw(&editor, "api/sync", &[json], body),
        403,
        "no origin"
    );
    for content_type in ["text/plain", "application/x-www-form-urlencoded"] {
        let status = post_raw(
            &editor,
            "api/sync",
            &[("Origin", &own), ("Content-Type", content_type)],
            body,
        );
        assert!(
            (400..500).contains(&status) && status != 404,
            "{content_type}: {status}"
        );
    }
    let big = vec![b' '; 2 * 1024 * 1024];
    let status = post_raw(&editor, "api/sync", &[("Origin", &own), json], &big);
    assert_eq!(status, 413, "oversized body");
    // The project has no link: a well-formed call is refused with 422 and writes nothing.
    let status = post_raw(
        &editor,
        "api/sync",
        &[("Origin", &own), json, ("X-Courseplan-Revision", "x")],
        br#"{"dry_run":true,"take":null}"#,
    );
    assert_eq!(status, 422);
    assert_eq!(std::fs::read(&project).unwrap(), before);
}

#[cfg(unix)]
#[path = "support/print_stub.rs"]
mod print_stub;

#[cfg(unix)]
mod print {
    use super::print_stub::{self, StubScript};
    use super::*;

    fn with_stub(script: StubScript) -> Editor {
        Editor::start_with(Some(&move |bin: &Path| print_stub::write(bin, &script)))
    }

    fn json(body: &str) -> serde_json::Value {
        serde_json::from_str(body).unwrap_or_default()
    }

    #[test]
    fn status_reports_missing_print_with_reason() {
        let editor = Editor::start_with(Some(&|bin: &Path| bin.join("no-such-program")));
        let (status, _, body) = editor.request("GET", "api/print/status", &[]);
        assert_eq!(status, 200);
        let body = json(&body);
        assert_eq!(body["available"], false, "{body}");
        assert!(
            body["reason"].as_str().unwrap().contains("no-such-program"),
            "{body}"
        );
    }

    #[test]
    fn status_is_available_with_the_stub() {
        let editor = with_stub(StubScript::default());
        let (_, _, body) = editor.request("GET", "api/print/status", &[]);
        assert_eq!(json(&body)["available"], true, "{body}");
    }

    #[test]
    fn print_endpoint_runs_stub_and_returns_pdfs() {
        let editor = with_stub(StubScript::default());
        let (status, answer) =
            editor.post_json("api/print", "x", &serde_json::json!({ "course": null }));
        assert_eq!(status, 200, "{answer}");
        assert_eq!(answer["exit"], 0);
        assert_eq!(answer["notes"], "stub export done");
        assert_eq!(answer["pdfs"].as_array().unwrap().len(), 1, "{answer}");
    }

    #[test]
    fn print_endpoint_answers_424_when_print_is_missing() {
        let editor = Editor::start_with(Some(&|bin: &Path| bin.join("no-such-program")));
        let (status, answer) = editor.post_json("api/print", "x", &serde_json::json!({}));
        assert_eq!(status, 424, "{answer}");
        assert!(
            answer["error"]
                .as_str()
                .unwrap()
                .contains("no-such-program")
        );
    }

    #[test]
    fn second_print_request_during_a_run_gets_409() {
        let script = StubScript {
            export_sleep: 3,
            ..StubScript::default()
        };
        let editor = std::sync::Arc::new(with_stub(script));
        let running = {
            let editor = editor.clone();
            std::thread::spawn(move || editor.post_json("api/print", "x", &serde_json::json!({})))
        };
        let start = Instant::now();
        while print_stub::calls(&editor.stub_dir())
            .iter()
            .all(|c| c[0] != "export")
        {
            assert!(
                start.elapsed() < Duration::from_secs(10),
                "the run did not start"
            );
            std::thread::sleep(Duration::from_millis(50));
        }
        let (status, answer) = editor.post_json("api/print", "x", &serde_json::json!({}));
        assert_eq!(status, 409, "{answer}");
        let (status, first) = running.join().unwrap();
        assert_eq!(status, 200, "{first}");
        // After the run, printing works again.
        let (status, _) = editor.post_json("api/print", "x", &serde_json::json!({}));
        assert_eq!(status, 200);
    }

    #[test]
    fn print_endpoint_needs_the_token_and_the_origin() {
        let editor = with_stub(StubScript::default());
        let own = format!("http://127.0.0.1:{}", editor.port);
        let (status, _, _) = editor.request_at(
            &format!("/{}/api/print", "0".repeat(32)),
            "POST",
            &[("Origin", &own), ("Content-Type", "application/json")],
        );
        assert_eq!(status, 404);
        let (status, _, _) = editor.request(
            "POST",
            "api/print",
            &[
                ("Origin", "http://evil.example"),
                ("Content-Type", "application/json"),
            ],
        );
        assert_eq!(status, 403);
        assert!(print_stub::calls(&editor.stub_dir()).is_empty());
    }

    #[test]
    fn layout_editor_starts_child_once_and_returns_same_url() {
        let editor = with_stub(StubScript::default());
        let (status, first) =
            editor.post_json("api/print/layout-editor", "x", &serde_json::json!({}));
        assert_eq!(status, 200, "{first}");
        assert_eq!(first["url"], "http://127.0.0.1:43111/tok3n/");
        let (_, second) = editor.post_json("api/print/layout-editor", "x", &serde_json::json!({}));
        assert_eq!(second["url"], first["url"]);
        let edits = print_stub::calls(&editor.stub_dir())
            .iter()
            .filter(|c| c[0] == "edit")
            .count();
        assert_eq!(edits, 1);
        let call = print_stub::calls(&editor.stub_dir())
            .into_iter()
            .find(|c| c[0] == "edit")
            .unwrap();
        assert!(call.iter().any(|a| a == "--no-browser"), "{call:?}");
        let at = call.iter().position(|a| a == "--port").unwrap();
        assert_eq!(call[at + 1], "0");
    }

    fn pid_alive(pid: u32) -> bool {
        Command::new("kill")
            .args(["-0", &pid.to_string()])
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|s| s.success())
    }

    #[test]
    fn layout_editor_child_is_killed_on_quit() {
        let mut editor = with_stub(StubScript::default());
        editor.post_json("api/print/layout-editor", "x", &serde_json::json!({}));
        let pid: u32 = std::fs::read_to_string(editor.stub_dir().join("edit.pid"))
            .unwrap()
            .trim()
            .parse()
            .unwrap();
        assert!(pid_alive(pid));
        let (status, _, _) = editor.request(
            "POST",
            "api/quit",
            &[
                ("Origin", &format!("http://127.0.0.1:{}", editor.port)),
                ("Content-Type", "application/json"),
            ],
        );
        assert_eq!(status, 200);
        editor.wait_exit();
        let start = Instant::now();
        while pid_alive(pid) {
            assert!(
                start.elapsed() < Duration::from_secs(5),
                "the layout editor still runs"
            );
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    #[test]
    fn layout_editor_child_is_killed_when_the_editor_is_terminated() {
        let mut editor = with_stub(StubScript::default());
        editor.post_json("api/print/layout-editor", "x", &serde_json::json!({}));
        let pid: u32 = std::fs::read_to_string(editor.stub_dir().join("edit.pid"))
            .unwrap()
            .trim()
            .parse()
            .unwrap();
        assert!(pid_alive(pid));
        // SIGTERM is what a closing terminal or a service manager sends.
        Command::new("kill")
            .args(["-TERM", &editor.child.id().to_string()])
            .status()
            .unwrap();
        editor.wait_exit();
        let start = Instant::now();
        while pid_alive(pid) {
            assert!(
                start.elapsed() < Duration::from_secs(5),
                "the layout editor still runs"
            );
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}
