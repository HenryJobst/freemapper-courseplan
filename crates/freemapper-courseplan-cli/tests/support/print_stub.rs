// SPDX-License-Identifier: AGPL-3.0-or-later

//! A stand-in for freemapper-print: a shell script that records its arguments and writes what the test
//! scripted. Unix only; the tests that use it are `#[cfg(unix)]`.

// Each test file uses a part of it.
#![allow(dead_code)]

use std::path::{Path, PathBuf};

/// What the stub answers.
#[derive(Clone)]
pub struct StubScript {
    /// The answer of `--version`, a whole line.
    pub version: String,
    /// The text `init` writes into `freemapper-print.toml`.
    pub init_toml: String,
    pub init_exit: i32,
    /// File names `export` writes into `<dir>/out`.
    pub pdfs: Vec<String>,
    pub export_exit: i32,
    pub export_stdout: String,
    pub export_stderr: String,
    /// Seconds `export` waits before it writes.
    pub export_sleep: u32,
    /// What `edit` prints, then it sleeps for a minute.
    pub edit_line: String,
}

impl Default for StubScript {
    fn default() -> Self {
        StubScript {
            version: "freemapper-print 0.15.0".into(),
            init_toml: "format = 1\n\n[[layouts]]\nid = \"a4-4000\"\nprint_scale = 4000\n".into(),
            init_exit: 0,
            pdfs: vec!["A.pdf".into()],
            export_exit: 0,
            export_stdout: "stub export done".into(),
            export_stderr: String::new(),
            export_sleep: 0,
            edit_line: "Editor: http://127.0.0.1:43111/tok3n/".into(),
        }
    }
}

/// `'text'` for a POSIX shell.
fn quoted(text: &str) -> String {
    format!("'{}'", text.replace('\'', "'\\''"))
}

/// Writes the stub into `dir` as `freemapper-print` and returns its path. Every call appends its
/// arguments, one per line and closed by a `---` line, to `<dir>/args.log`.
#[cfg(unix)]
pub fn write(dir: &Path, script: &StubScript) -> PathBuf {
    use std::os::unix::fs::PermissionsExt;
    let path = dir.join("freemapper-print");
    let pdfs: String = script
        .pdfs
        .iter()
        .map(|p| format!("  printf pdf > \"$out/\"{}\n", quoted(p)))
        .collect();
    let body = format!(
        r#"#!/bin/sh
here=$(dirname "$0")
case "$1" in
  --version) echo {version}; exit 0;;
esac
for a in "$@"; do printf '%s\n' "$a" >> "$here/args.log"; done
printf '%s\n' '---' >> "$here/args.log"
case "$1" in
  init)
    mkdir -p "$2"
    printf '%s' {init_toml} > "$2/freemapper-print.toml"
    echo init-output
    exit {init_exit};;
  export)
    out="$2/out"
    mkdir -p "$out"
    sleep {sleep}
{pdfs}    printf '%s\n' {stdout}
    printf '%s\n' {stderr} >&2
    exit {export_exit};;
  edit)
    echo $$ > "$here/edit.pid"
    printf '%s\n' {edit_line}
    exec sleep 60;;
esac
exit 2
"#,
        version = quoted(&script.version),
        init_toml = quoted(&script.init_toml),
        init_exit = script.init_exit,
        sleep = script.export_sleep,
        pdfs = pdfs,
        stdout = quoted(&script.export_stdout),
        stderr = quoted(&script.export_stderr),
        export_exit = script.export_exit,
        edit_line = quoted(&script.edit_line),
    );
    std::fs::write(&path, body).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    path
}

/// The calls the stub recorded, each as its list of arguments.
pub fn calls(dir: &Path) -> Vec<Vec<String>> {
    let text = std::fs::read_to_string(dir.join("args.log")).unwrap_or_default();
    let mut calls = Vec::new();
    let mut current = Vec::new();
    for line in text.lines() {
        if line == "---" {
            calls.push(std::mem::take(&mut current));
        } else {
            current.push(line.to_string());
        }
    }
    calls
}
