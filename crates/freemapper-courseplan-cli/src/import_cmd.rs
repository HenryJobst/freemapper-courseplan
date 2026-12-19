// SPDX-License-Identifier: AGPL-3.0-or-later

//! `import --ppen` and `init --ppen`: take over a Purple Pen event. The same functions serve the
//! CLI and the MCP tool.

use std::path::{Path, PathBuf};

use freemapper_courseplan::init::{InitError, create_project, link_from_project, new_event};
use freemapper_courseplan::map::{MapKind, map_kind_for_file};
use freemapper_courseplan::omap::OmapError;
use freemapper_courseplan::omap::model::MapDocument;
use freemapper_courseplan::omap::read::read_map_file;
use freemapper_courseplan::ppen_course_data::{holds_course_data, levels_held};
use freemapper_courseplan::ppen_import::{
    ImportNote, MAX_COURSE_FILE_BYTES, PpenImportError, import_ppen_as,
};
use freemapper_courseplan::text::{FluentValue, Lang, Localize, text};
use freemapper_courseplan_model::{Event, ProjectError, ProjectFile};

use crate::edit_cmd::{Failure, map_load_error};

/// What an import brought in, with the notes on what it left out or changed.
#[derive(Debug)]
pub(crate) struct ImportReport {
    pub(crate) controls: usize,
    pub(crate) courses: usize,
    pub(crate) notes: Vec<ImportNote>,
}

/// Why an import failed. The caller turns it into text, because the MCP server words project and
/// map errors differently from the CLI.
#[derive(Debug)]
pub(crate) enum ImportError {
    /// The project file cannot be read, or written, or the result is not valid.
    Project(ProjectError),
    /// The project's map is not an OOM file.
    NotMap(PathBuf),
    Map(PathBuf, OmapError),
    /// The Purple Pen file cannot be read from disk.
    ReadPpen(PathBuf, ReadFileError),
    Ppen(PpenImportError),
    /// The project has content and `replace` was not given.
    NeedsReplace(PathBuf),
    Init(InitError),
}

impl ImportError {
    /// The text of the error; `project` and `map` word the errors of the project file and the map.
    pub(crate) fn message(
        self,
        lang: &Lang,
        project: impl FnOnce(ProjectError) -> String,
        map: impl FnOnce(&Path, OmapError) -> String,
    ) -> String {
        let path_arg = |p: &Path| FluentValue::from(p.display().to_string());
        match self {
            ImportError::Project(e) => project(e),
            ImportError::NotMap(path) => {
                text(lang, "error-import-not-map", &[("path", path_arg(&path))])
            }
            ImportError::Map(path, e) => map(&path, e),
            ImportError::ReadPpen(path, e) => e.message(lang, &path),
            ImportError::Ppen(e) => e.localize(lang),
            ImportError::NeedsReplace(path) => text(
                lang,
                "import-ppen-needs-replace",
                &[("path", path_arg(&path))],
            ),
            ImportError::Init(e) => e.localize(lang),
        }
    }
}

/// The `sources.ppen` link: `ppen` relative to the project's folder. The fallback, `ppen` as given (relative
/// to the working folder), is reached only when `ppen` cannot be resolved; the caller has just read it, so
/// this is a safeguard.
fn link_for(project: &Path, ppen: &Path) -> PathBuf {
    link_from_project(project, ppen).unwrap_or_else(|| ppen.to_path_buf())
}

fn read_oom(map_path: &Path) -> Result<MapDocument, ImportError> {
    let is_oom = map_path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| ["omap", "xmap"].iter().any(|x| e.eq_ignore_ascii_case(x)));
    if !is_oom {
        return Err(ImportError::NotMap(map_path.to_path_buf()));
    }
    read_map_file(map_path).map_err(|e| ImportError::Map(map_path.to_path_buf(), e))
}

fn read_ppen_file(ppen: &Path) -> Result<Vec<u8>, ImportError> {
    read_course_file(ppen).map_err(|e| ImportError::ReadPpen(ppen.to_path_buf(), e))
}

/// Why a Purple Pen file was not read from disk.
#[derive(Debug)]
pub(crate) enum ReadFileError {
    Io(std::io::Error),
    /// A directory, a device or a FIFO.
    NotAFile,
    /// Larger than `MAX_COURSE_FILE_BYTES`, which the reader refuses anyway.
    TooLarge,
}

impl ReadFileError {
    /// The text of the error for the file `path`.
    pub(crate) fn message(&self, lang: &Lang, path: &Path) -> String {
        let path = FluentValue::from(path.display().to_string());
        match self {
            ReadFileError::Io(e) => text(
                lang,
                "error-import-ppen-read",
                &[("path", path), ("source", FluentValue::from(e.to_string()))],
            ),
            ReadFileError::NotAFile => text(lang, "error-ppen-not-a-file", &[("path", path)]),
            ReadFileError::TooLarge => text(
                lang,
                "error-ppen-too-large",
                &[
                    ("path", path),
                    (
                        "limit",
                        FluentValue::from(MAX_COURSE_FILE_BYTES / (1024 * 1024)),
                    ),
                ],
            ),
        }
    }
}

/// Reads a Purple Pen file: a regular file of at most `MAX_COURSE_FILE_BYTES`. The checks come before
/// the read, so that a FIFO does not block and a device or a file of several GB is not read whole; the
/// read itself stops one byte past the limit, in case the file grows in between.
pub(crate) fn read_course_file(path: &Path) -> Result<Vec<u8>, ReadFileError> {
    use std::io::Read;
    let limit = MAX_COURSE_FILE_BYTES as u64;
    let meta = std::fs::metadata(path).map_err(ReadFileError::Io)?;
    if !meta.is_file() {
        return Err(ReadFileError::NotAFile);
    }
    if meta.len() > limit {
        return Err(ReadFileError::TooLarge);
    }
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .and_then(|f| f.take(limit + 1).read_to_end(&mut bytes))
        .map_err(ReadFileError::Io)?;
    if bytes.len() as u64 > limit {
        return Err(ReadFileError::TooLarge);
    }
    Ok(bytes)
}

/// Puts the content of the Purple Pen event `bytes` into `event`: controls, special objects and courses,
/// and the link `sources.ppen`. Classes and accepted findings stay. The caller validates the event.
fn bring_in(
    event: &mut Event,
    doc: &MapDocument,
    kind: MapKind,
    bytes: &[u8],
    link: Option<PathBuf>,
    replace: bool,
    project: &Path,
) -> Result<ImportReport, ImportError> {
    let has_content =
        !event.controls.is_empty() || !event.courses.is_empty() || !event.specials.is_empty();
    if has_content && !replace {
        return Err(ImportError::NeedsReplace(project.to_path_buf()));
    }
    let import = import_ppen_as(bytes, doc, kind).map_err(ImportError::Ppen)?;
    let report = ImportReport {
        controls: import.controls.len(),
        courses: import.courses.len(),
        notes: import.notes,
    };
    event.controls = import.controls;
    event.specials = import.specials;
    event.courses = import.courses;
    event.descriptions = import.descriptions;
    event.punch_card = import.punch_card;
    event.appearance = import.appearance;
    // The marker describes the linked file: a new link starts from this one. An upload has no link
    // and says nothing about the linked file.
    if link.is_some() {
        event.sources.ppen_course_data =
            holds_course_data(&event.controls, &event.specials, &event.courses);
        event.sources.ppen_extras = levels_held(
            &event.controls,
            &event.specials,
            &event.courses,
            event.descriptions.as_ref(),
            event.punch_card.as_ref(),
            event.appearance.as_ref(),
        );
        event.sources.ppen = link;
    }
    Ok(report)
}

/// Takes over the Purple Pen event `ppen` into the event of `project` and saves the project file.
/// The file is saved only when the result passes the model's validation; otherwise it stays as it was.
pub(crate) fn import_ppen_file(
    project: &Path,
    ppen: &Path,
    replace: bool,
) -> Result<ImportReport, ImportError> {
    let mut file = ProjectFile::load(project).map_err(ImportError::Project)?;
    let doc = read_oom(&file.map_path())?;
    let bytes = read_ppen_file(ppen)?;
    let link = link_for(project, ppen);
    let kind = map_kind_for_file(&doc, &file.map_path());
    let report = bring_in(
        &mut file.event,
        &doc,
        kind,
        &bytes,
        Some(link),
        replace,
        project,
    )?;
    file.save().map_err(ImportError::Project)?;
    Ok(report)
}

/// Takes over the Purple Pen event in `bytes` (an upload) into the event of `project` and saves the project
/// file. As [`import_ppen_file`], except that `sources.ppen` stays as it is: the bytes have no path.
pub(crate) fn import_ppen_bytes(
    project: &Path,
    bytes: &[u8],
    replace: bool,
) -> Result<ImportReport, ImportError> {
    let mut file = ProjectFile::load(project).map_err(ImportError::Project)?;
    let doc = read_oom(&file.map_path())?;
    let kind = map_kind_for_file(&doc, &file.map_path());
    let report = bring_in(&mut file.event, &doc, kind, bytes, None, replace, project)?;
    file.save().map_err(ImportError::Project)?;
    Ok(report)
}

/// Starts an event from `map` and the Purple Pen event `ppen`, and writes the project file. Nothing is
/// written when a step fails or the result is invalid.
pub(crate) fn init_from_ppen(
    map: &Path,
    project: &Path,
    title: Option<String>,
    ppen: &Path,
) -> Result<(ProjectFile, ImportReport), ImportError> {
    let mut event = new_event(map, project, title).map_err(ImportError::Init)?;
    let doc = read_oom(map)?;
    let bytes = read_ppen_file(ppen)?;
    let link = link_for(project, ppen);
    let report = bring_in(
        &mut event,
        &doc,
        map_kind_for_file(&doc, map),
        &bytes,
        Some(link),
        false,
        project,
    )?;
    let file = create_project(project, event).map_err(ImportError::Init)?;
    Ok((file, report))
}

/// Prints the done line and the notes of an import.
pub(crate) fn print_report(lang: &Lang, report: &ImportReport, ppen: &Path) {
    println!(
        "{}",
        text(
            lang,
            "import-ppen-done",
            &[
                ("controls", FluentValue::from(report.controls)),
                ("courses", FluentValue::from(report.courses)),
                ("path", FluentValue::from(ppen.display().to_string())),
            ],
        )
    );
    for note in &report.notes {
        println!(
            "{}",
            text(
                lang,
                "import-ppen-note-line",
                &[("note", FluentValue::from(note.localize(lang)))],
            )
        );
    }
}

/// The error of an import as the CLI words it.
pub(crate) fn failure(lang: &Lang, error: ImportError) -> Failure {
    Failure::Error(error.message(
        lang,
        |e| e.localize(lang),
        |p, e| map_load_error(lang, p, e),
    ))
}

/// The `import` command.
pub(crate) fn import(
    lang: &Lang,
    project: &Path,
    ppen: &Path,
    replace: bool,
    json: bool,
) -> Result<(), Failure> {
    let report = import_ppen_file(project, ppen, replace).map_err(|e| failure(lang, e))?;
    if json {
        return crate::query_cmd::print_answer(crate::mcp::import_json(&report, lang));
    }
    print_report(lang, &report, ppen);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The Lübeck fixture project linked to its Purple Pen file, with the marker as given, then an
    /// upload of that file with a load on its course.
    fn marker_after_upload(marker: bool) -> bool {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures");
        let dir = tempfile::tempdir().unwrap();
        let project = dir.path().join("luebeck-sprint.courseplan.toml");
        let fixture = root.join("luebeck-sprint");
        std::fs::copy(fixture.join("luebeck-sprint.courseplan.toml"), &project).unwrap();
        let mut file = ProjectFile::load(&project).unwrap();
        file.event.sources.map = root.join("maps/luebeck.omap").canonicalize().unwrap();
        file.event.sources.ppen = Some("linked.ppen".into());
        file.event.sources.ppen_course_data = marker;
        file.save().unwrap();
        let ppen = std::fs::read_to_string(fixture.join("luebeck-sprint.ppen")).unwrap();
        let upload = ppen.replacen("<options ", r#"<options load="40" "#, 1);
        assert_ne!(upload, ppen);
        import_ppen_bytes(&project, upload.as_bytes(), true)
            .map_err(|_| "the upload failed")
            .unwrap();
        ProjectFile::load(&project)
            .unwrap()
            .event
            .sources
            .ppen_course_data
    }

    #[test]
    fn an_upload_leaves_the_marker_of_the_linked_file_alone() {
        assert!(!marker_after_upload(false));
        assert!(marker_after_upload(true));
    }
}
