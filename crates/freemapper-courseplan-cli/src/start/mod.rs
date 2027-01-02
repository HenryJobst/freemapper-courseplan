// SPDX-License-Identifier: AGPL-3.0-or-later

//! The start page: what `freemapper-courseplan` without a command opens (ADR 0106). A local server with
//! the editor's guards (127.0.0.1, token, origin check) serves a page with the projects opened lately and a
//! browser for folders, maps and projects. A project opens in the editor; a map first gets its project file
//! next to it.

use std::collections::HashMap;
use std::ffi::OsString;
use std::path::{Path as FsPath, PathBuf};
use std::sync::{Arc, Mutex as StdMutex};

use axum::Router;
use axum::body::Bytes;
use axum::extract::{Path, RawQuery, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use freemapper_courseplan::init::init_project;
use freemapper_courseplan::text::{FluentValue, Lang, Localize, text};
use freemapper_web::{LocalServer, ServeOptions, WebError, embedded, open_browser, serve};
use serde_json::json;
use tokio::sync::{Mutex, Notify};

use crate::editor::{Assets, CSP, new_runtime, serve_editor, texts_response, wait_for_end};

pub mod browse;
pub mod recent;

/// How a call without a command starts the page.
#[derive(Debug, PartialEq, Eq)]
pub struct BareStart {
    /// Open the browser (`--no-browser` turns it off).
    pub open: bool,
    /// Port on 127.0.0.1; 0 takes a free one (`--port`).
    pub port: u16,
}

/// What a call without a command asks for, or `None` for every other call. Only `--lang` (with its value),
/// `--no-browser` and `--port N` may stand there; `--help`, `--version` and everything else go to the normal
/// parser. It counts only on a console (`interactive`: stdin and stdout are terminals), so a script or an
/// assistant that calls the program bare gets the help and no server (ADR 0106).
pub fn bare_start(args: &[OsString], interactive: bool) -> Option<BareStart> {
    if !interactive {
        return None;
    }
    let mut start = BareStart {
        open: true,
        port: 0,
    };
    let mut rest = args.iter().skip(1);
    while let Some(arg) = rest.next() {
        match arg.to_str()? {
            "--no-browser" => start.open = false,
            "--lang" => {
                rest.next()?;
            }
            "--port" => start.port = rest.next()?.to_str()?.parse().ok()?,
            other if other.starts_with("--lang=") => {}
            other if other.starts_with("--port=") => start.port = other[7..].parse().ok()?,
            _ => return None,
        }
    }
    Some(start)
}

/// The project file a map or project path stands for. A project is itself; a map gets
/// `<stem>.courseplan.toml` next to it, which is created unless it exists (an existing file is opened, never
/// overwritten).
pub fn project_for(path: &FsPath, lang: &Lang) -> Result<PathBuf, String> {
    let bad = |id: &str| {
        text(
            lang,
            id,
            &[("path", FluentValue::from(path.display().to_string()))],
        )
    };
    if !path.is_absolute() {
        return Err(bad("error-start-path"));
    }
    if !path.is_file() {
        return Err(bad("error-start-missing"));
    }
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    match browse::kind_of_file(&name) {
        Some(browse::Kind::Project) => Ok(path.to_path_buf()),
        Some(browse::Kind::Map) => {
            let stem = path.file_stem().unwrap_or_default().to_string_lossy();
            let project = path.with_file_name(format!("{stem}.courseplan.toml"));
            if !project.exists() {
                init_project(path, &project, None).map_err(|e| e.localize(lang))?;
            }
            Ok(project)
        }
        _ => Err(bad("error-start-kind")),
    }
}

/// What the routes share. The editors a click opened live here until the process ends.
struct StartState {
    lang: Lang,
    stop: Arc<Notify>,
    /// The shutdown signals of the editors that were opened.
    others: Arc<StdMutex<Vec<Arc<Notify>>>>,
    /// Their layout editor children, ended on the way out.
    prints: StdMutex<Vec<Arc<crate::editor::PrintState>>>,
    /// Project file -> address of its editor, so a second click does not start a second editor.
    opened: Mutex<HashMap<PathBuf, String>>,
    /// Kept so the editors' servers keep running.
    servers: Mutex<Vec<LocalServer>>,
}

fn router(prefix: &str, state: Arc<StartState>) -> Router {
    Router::new()
        .route(
            &format!("{prefix}/"),
            get(|| async { embedded::<Assets>("start.html") }),
        )
        .route(
            &format!("{prefix}/assets/{{*path}}"),
            get(|Path(path): Path<String>| async move { embedded::<Assets>(&path) }),
        )
        .route(&format!("{prefix}/api/texts"), get(api_texts))
        .route(&format!("{prefix}/api/start/state"), get(api_state))
        .route(&format!("{prefix}/api/start/browse"), get(api_browse))
        .route(&format!("{prefix}/api/start/open"), post(api_open))
        .route(&format!("{prefix}/api/quit"), post(api_quit))
        .with_state(state)
}

fn error(status: StatusCode, message: String) -> Response {
    (status, axum::Json(json!({ "error": message }))).into_response()
}

async fn api_texts(State(st): State<Arc<StartState>>) -> Response {
    texts_response(&st.lang)
}

/// `GET api/start/state`: the recent projects and the folder the browser starts in.
async fn api_state() -> Response {
    let answer = tokio::task::spawn_blocking(|| {
        let recent: Vec<_> = recent::load()
            .iter()
            .map(|p| {
                json!({
                    "path": p.display().to_string(),
                    "name": p.file_name().map(|n| n.to_string_lossy().into_owned()),
                })
            })
            .collect();
        json!({ "recent": recent, "home": browse::default_dir().display().to_string() })
    })
    .await
    .unwrap_or_default();
    axum::Json(answer).into_response()
}

/// `GET api/start/browse?dir=<absolute folder>`: one folder's listing; without `dir`, the start folder.
async fn api_browse(State(st): State<Arc<StartState>>, RawQuery(query): RawQuery) -> Response {
    let dir = query
        .as_deref()
        .and_then(browse::dir_param)
        .map(PathBuf::from)
        .unwrap_or_else(browse::default_dir);
    let lang = st.lang.clone();
    if !dir.is_absolute() {
        let path = FluentValue::from(dir.display().to_string());
        return error(
            StatusCode::BAD_REQUEST,
            text(&lang, "error-start-path", &[("path", path)]),
        );
    }
    let listed =
        tokio::task::spawn_blocking(move || browse::list(&dir).map_err(|e| (dir, e))).await;
    match listed {
        Ok(Ok(listing)) => axum::Json(listing).into_response(),
        Ok(Err((dir, e))) => error(
            StatusCode::UNPROCESSABLE_ENTITY,
            text(
                &lang,
                "error-start-folder",
                &[
                    ("path", FluentValue::from(dir.display().to_string())),
                    ("reason", FluentValue::from(e.to_string())),
                ],
            ),
        ),
        Err(_) => error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "internal error".to_owned(),
        ),
    }
}

/// `POST api/start/open`, body `{ "path": "<absolute map or project>" }`: answers `{ "url": "<editor address>" }`.
async fn api_open(State(st): State<Arc<StartState>>, body: Bytes) -> Response {
    let lang = st.lang.clone();
    let path = serde_json::from_slice::<serde_json::Value>(&body)
        .ok()
        .and_then(|v| v["path"].as_str().map(PathBuf::from));
    let Some(path) = path else {
        return error(
            StatusCode::BAD_REQUEST,
            text(&lang, "editor-op-bad-body", &[]),
        );
    };
    let prepared = {
        let lang = lang.clone();
        tokio::task::spawn_blocking(move || {
            let project = project_for(&path, &lang)?;
            freemapper_courseplan_model::ProjectFile::load(&project)
                .map_err(|e| e.localize(&lang))?;
            std::fs::canonicalize(&project).map_err(|e| e.to_string())
        })
        .await
    };
    let project = match prepared {
        Ok(Ok(project)) => project,
        Ok(Err(message)) => return error(StatusCode::UNPROCESSABLE_ENTITY, message),
        Err(_) => {
            return error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "internal error".to_owned(),
            );
        }
    };
    let mut opened = st.opened.lock().await;
    if let Some(url) = opened.get(&project) {
        return axum::Json(json!({ "url": url })).into_response();
    }
    let print = Arc::new(crate::editor::PrintState::default());
    match serve_editor(&lang, project.clone(), 0, st.stop.clone(), print.clone()).await {
        Ok(server) => {
            let url = server.url.clone();
            if let Ok(mut others) = st.others.lock() {
                others.push(server.shutdown());
            }
            if let Ok(mut prints) = st.prints.lock() {
                prints.push(print);
            }
            st.servers.lock().await.push(server);
            opened.insert(project.clone(), url.clone());
            recent::record(&project);
            axum::Json(json!({ "url": url })).into_response()
        }
        Err(message) => error(StatusCode::INTERNAL_SERVER_ERROR, message),
    }
}

async fn api_quit(State(st): State<Arc<StartState>>, _body: Bytes) -> Response {
    st.stop.notify_one();
    axum::Json(json!({ "ok": true })).into_response()
}

/// Serves the start page until Ctrl+C or `POST api/quit` (the editors it opened share the stop signal), and prints
/// its address as the only line on stdout.
pub fn run(lang: Lang, start: BareStart) -> Result<(), String> {
    let BareStart { open, port } = start;
    let runtime = new_runtime(&lang)?;
    let prints = Arc::new(StdMutex::new(Vec::new()));
    let kill = prints.clone();
    let outcome = runtime.block_on(async {
        let stop = Arc::new(Notify::new());
        let others: Arc<StdMutex<Vec<Arc<Notify>>>> = Arc::default();
        let state = Arc::new(StartState {
            lang: lang.clone(),
            stop: stop.clone(),
            others: others.clone(),
            prints: StdMutex::new(Vec::new()),
            opened: Mutex::default(),
            servers: Mutex::default(),
        });
        let for_router = state.clone();
        let server = serve(
            move |prefix, _shutdown| router(prefix, for_router),
            ServeOptions {
                port,
                strict_post: true,
                ..ServeOptions::new(CSP)
            },
        )
        .await
        .map_err(|e| match e {
            WebError::Bind { port, source, .. } => text(
                &lang,
                "cli-edit-bind-failed",
                &[
                    ("port", FluentValue::from(port)),
                    ("reason", FluentValue::from(source.to_string())),
                ],
            ),
            other => text(
                &lang,
                "cli-edit-runtime-failed",
                &[("reason", FluentValue::from(other.to_string()))],
            ),
        })?;
        let _ = writeln!(std::io::stdout(), "{}", server.url);
        if open && let Err(e) = open_browser(&server.url) {
            eprintln!(
                "{}",
                text(
                    &lang,
                    "cli-edit-browser-failed",
                    &[("reason", FluentValue::from(e.to_string()))]
                )
            );
        }
        eprintln!("{}", text(&lang, "cli-start-stop-hint", &[]));
        let result = wait_for_end(&lang, server, stop, others).await;
        if let Ok(from_state) = state.prints.lock()
            && let Ok(mut all) = kill.lock()
        {
            all.extend(from_state.iter().cloned());
        }
        result
    });
    if let Ok(all) = prints.lock() {
        for print in all.iter() {
            print.kill_child();
        }
    }
    runtime.shutdown_timeout(std::time::Duration::from_millis(200));
    outcome
}

use std::io::Write as _;

#[cfg(test)]
mod tests;
