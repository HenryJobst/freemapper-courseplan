// SPDX-License-Identifier: AGPL-3.0-or-later

//! The layout editor of freemapper-print, started as a child of the courseplan editor and ended with it.

use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

use super::PrintError;

/// How long `print edit` has to name its address.
const ADDRESS_WAIT: Duration = Duration::from_secs(10);

/// A running `freemapper-print edit`. Dropping it ends the process.
pub struct EditorChild {
    child: Child,
    url: String,
}

/// The address `http://127.0.0.1:<port>/<token>/` in `line`, if there is one.
pub fn parse_address(line: &str) -> Option<String> {
    const START: &str = "http://127.0.0.1:";
    let from = line.find(START)?;
    let rest = &line[from + START.len()..];
    let digits = rest.chars().take_while(char::is_ascii_digit).count();
    let after_port = rest[digits..].strip_prefix('/')?;
    if digits == 0 {
        return None;
    }
    let token = after_port
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
        .count();
    if token == 0 || !after_port[token..].starts_with('/') {
        return None;
    }
    Some(line[from..from + START.len() + digits + 1 + token + 1].to_owned())
}

impl EditorChild {
    /// Starts `program edit <dir> --no-browser --port 0 --lang <lang>` and waits for its address.
    pub fn start(program: &Path, dir: &Path, lang: &str) -> Result<EditorChild, PrintError> {
        let mut child = Command::new(program)
            .arg("edit")
            .arg(dir)
            .arg("--no-browser")
            .arg("--port")
            .arg("0")
            .arg("--lang")
            .arg(lang)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| PrintError::Io(format!("{}: {e}", program.display())))?;
        let Some(stdout) = child.stdout.take() else {
            let _ = child.kill();
            let _ = child.wait();
            return Err(PrintError::EditorNoAddress);
        };
        let (sender, receiver) = mpsc::channel();
        // The thread reads on to the end, so the child never blocks on a full pipe.
        std::thread::spawn(move || {
            let mut sent = false;
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                if !sent && let Some(url) = parse_address(&line) {
                    sent = true;
                    let _ = sender.send(url);
                }
            }
        });
        match receiver.recv_timeout(ADDRESS_WAIT) {
            Ok(url) => Ok(EditorChild { child, url }),
            Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                Err(PrintError::EditorNoAddress)
            }
        }
    }

    pub fn url(&self) -> &str {
        &self.url
    }

    /// Whether the process still runs.
    pub fn is_running(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }

    /// Ends the process and waits for it.
    pub fn kill(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Drop for EditorChild {
    fn drop(&mut self) {
        self.kill();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_address_finds_the_url_in_english_and_german_lines() {
        assert_eq!(
            parse_address("Editor: http://127.0.0.1:43111/tok3n/").as_deref(),
            Some("http://127.0.0.1:43111/tok3n/")
        );
        assert_eq!(
            parse_address("Der Editor läuft unter http://127.0.0.1:8080/ab-C_9/ (Strg+C beendet)")
                .as_deref(),
            Some("http://127.0.0.1:8080/ab-C_9/")
        );
        assert_eq!(
            parse_address("http://127.0.0.1:8080/ab-C_9/").as_deref(),
            Some("http://127.0.0.1:8080/ab-C_9/")
        );
    }

    #[test]
    fn parse_address_refuses_lines_without_a_full_address() {
        assert_eq!(parse_address("no address here"), None);
        assert_eq!(parse_address("http://127.0.0.1:/tok/"), None);
        assert_eq!(parse_address("http://127.0.0.1:80/tok"), None);
        assert_eq!(parse_address("http://example.org:80/tok/"), None);
        assert_eq!(parse_address("http://127.0.0.1:80//"), None);
    }
}
