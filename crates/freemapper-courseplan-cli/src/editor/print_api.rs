// SPDX-License-Identifier: AGPL-3.0-or-later

//! The editor's routes for printing through freemapper-print (ADR 0104): one print run at a time, and the
//! layout editor of freemapper-print as a child that ends with the courseplan editor.

use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use axum::body::Bytes;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use freemapper_courseplan::text::{Lang, text};
use serde_json::json;

use super::{Shared, blocking_response};
use crate::print::editor_child::EditorChild;
use crate::print::locate::find_program;
use crate::print::{PrintError, PrintOptions, prepare, run};

/// What the print routes share. It lives outside the editor's lock: a print run takes minutes, and the
/// editor must answer meanwhile.
#[derive(Default)]
pub(crate) struct PrintState {
    running: AtomicBool,
    child: Mutex<Option<EditorChild>>,
}

impl PrintState {
    /// Ends the layout editor, if one runs. The editor calls it on every way out.
    pub(crate) fn kill_child(&self) {
        if let Ok(mut child) = self.child.lock()
            && let Some(mut child) = child.take()
        {
            child.kill();
        }
    }
}

/// Clears the "a run is going" flag when the run ends, however it ends.
struct RunGuard<'a>(&'a AtomicBool);

impl Drop for RunGuard<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

fn error_response(error: PrintError, lang: &Lang) -> Response {
    let status = match &error {
        PrintError::NotFound
        | PrintError::Missing(_)
        | PrintError::RelativePath(_)
        | PrintError::NotExecutable(_)
        | PrintError::VersionUnreadable(_)
        | PrintError::TooOld { .. } => StatusCode::FAILED_DEPENDENCY,
        PrintError::NothingToPrint | PrintError::UnknownCourse(_) | PrintError::ResetNeedsYes => {
            StatusCode::UNPROCESSABLE_ENTITY
        }
        _ => StatusCode::INTERNAL_SERVER_ERROR,
    };
    (status, axum::Json(json!({ "error": error.message(lang) }))).into_response()
}

/// The project, the language and the print state, without holding the editor's lock afterwards.
async fn parts(state: &Shared) -> (PathBuf, Lang, std::sync::Arc<PrintState>) {
    let guard = state.lock().await;
    (
        guard.project.clone(),
        guard.lang.clone(),
        guard.print.clone(),
    )
}

/// `GET api/print/status`: whether freemapper-print can be used, and why not.
pub(super) async fn api_print_status(State(state): State<Shared>) -> Response {
    let (_, lang, _) = parts(&state).await;
    blocking_response(move || match find_program(None) {
        Ok(_) => axum::Json(json!({ "available": true, "reason": null })).into_response(),
        Err(e) => {
            axum::Json(json!({ "available": false, "reason": e.message(&lang) })).into_response()
        }
    })
    .await
}

/// `POST api/print`: body `{ "course": null | "<name>" }`. Answers 409 while a run goes on and 424 when
/// freemapper-print cannot be used. Print's own text comes back as `notes`, to be shown as text.
pub(super) async fn api_print(State(state): State<Shared>, body: Bytes) -> Response {
    let (project, lang, print) = parts(&state).await;
    let course = serde_json::from_slice::<serde_json::Value>(&body)
        .ok()
        .and_then(|v| v.get("course").and_then(|c| c.as_str().map(str::to_owned)));
    blocking_response(move || {
        if print
            .running
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_err()
        {
            return (
                StatusCode::CONFLICT,
                axum::Json(json!({ "error": text(&lang, "editor-print-busy", &[]) })),
            )
                .into_response();
        }
        let _guard = RunGuard(&print.running);
        let program = match find_program(None) {
            Ok(program) => program,
            Err(e) => return error_response(e, &lang),
        };
        let report = match run(&PrintOptions {
            project,
            course,
            program,
            lang: lang.clone(),
            reset_layout: false,
            yes: false,
        }) {
            Ok(report) => report,
            Err(e) => return error_response(e, &lang),
        };
        let mut notes = report.stdout.clone();
        if !report.stderr.trim().is_empty() {
            notes.push('\n');
            notes.push_str(&report.stderr);
        }
        axum::Json(json!({
            "pdfs": report.pdfs.iter().map(|p| p.display().to_string()).collect::<Vec<_>>(),
            "notes": notes.trim(),
            "exit": report.exit,
            "warnings": report.warnings,
            "skipped": report
                .skipped
                .iter()
                .map(|(course, kind)| json!({ "course": course, "kind": kind }))
                .collect::<Vec<_>>(),
        }))
        .into_response()
    })
    .await
}

/// `POST api/print/layout-editor`: starts `freemapper-print edit` once and answers its address; a second
/// request gets the same address while the process runs.
pub(super) async fn api_print_layout_editor(State(state): State<Shared>) -> Response {
    let (project, lang, print) = parts(&state).await;
    blocking_response(move || {
        let Ok(mut slot) = print.child.lock() else {
            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        };
        if let Some(child) = slot.as_mut() {
            if child.is_running() {
                return axum::Json(json!({ "url": child.url() })).into_response();
            }
            *slot = None;
        }
        let program = match find_program(None) {
            Ok(program) => program,
            Err(e) => return error_response(e, &lang),
        };
        let prepared = match prepare(&PrintOptions {
            project,
            course: None,
            program: program.clone(),
            lang: lang.clone(),
            reset_layout: false,
            yes: false,
        }) {
            Ok(prepared) => prepared,
            Err(e) => return error_response(e, &lang),
        };
        match EditorChild::start(&program.path, &prepared.dir, &lang.code().to_string()) {
            Ok(child) => {
                let url = child.url().to_owned();
                *slot = Some(child);
                axum::Json(json!({ "url": url })).into_response()
            }
            Err(e) => error_response(e, &lang),
        }
    })
    .await
}
