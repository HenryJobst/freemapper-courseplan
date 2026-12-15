// SPDX-License-Identifier: AGPL-3.0-or-later

//! `export`: writes the courses for other programs, as IOF XML 3.0 or as a Purple Pen event (`.ppen`).
//! The same functions serve the CLI and the MCP tool.

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use freemapper_courseplan::init::link_from_project;
use freemapper_courseplan::iof_xml::{IofXmlError, MapGrid, SkippedCourse, export_iof_xml};
use freemapper_courseplan::map::map_kind_for_file;
use freemapper_courseplan::omap::OmapError;
use freemapper_courseplan::omap::model::MapDocument;
use freemapper_courseplan::omap::read::read_map_file;
use freemapper_courseplan::ppen_course_data::{adopt_course_data, holds_course_data};
use freemapper_courseplan::ppen_export::{
    Deletions, ExportNote, PpenExportError, Target, export_ppen_as, store_ids,
};
use freemapper_courseplan::ppen_import::import_ppen_as;
use freemapper_courseplan::score::{ScoreError, evaluation_sheet, score_csv};
use freemapper_courseplan::text::{FluentValue, Lang, Localize, ppen_export_error, text};
use freemapper_courseplan_model::{CourseKind, ProjectError, ProjectFile, write_atomic};

use crate::edit_cmd::{Failure, map_load_error};
use crate::import_cmd::{ReadFileError, read_course_file};

/// What an export wrote.
#[derive(Debug)]
pub(crate) struct ExportReport {
    pub(crate) courses: usize,
    pub(crate) skipped: Vec<SkippedCourse>,
    /// The controls carry a geographic `Position`; false when the map has no usable georeferencing.
    pub(crate) geo_positions: bool,
}

/// Why an export failed. The caller turns it into text, because the MCP server words project and
/// map errors differently from the CLI.
#[derive(Debug)]
pub(crate) enum ExportError {
    /// The project file cannot be read, or the target cannot be written.
    Project(ProjectError),
    /// The project's map is not an OOM file.
    NotMap(PathBuf),
    Map(PathBuf, OmapError),
    Course(IofXmlError),
    /// The score course for the CSV or the sheet is missing or is no score course.
    Score(ScoreError),
    /// The export to the `.ppen` at the path failed; nothing was written.
    Ppen(PathBuf, Box<PpenExportError>),
    /// The existing Purple Pen event to patch cannot be read.
    ReadTarget(PathBuf, ReadFileError),
    /// The target is the project file or the map, which the export would overwrite.
    Overwrites(PathBuf),
    /// The `.ppen` at the path was written, but the project file with its Purple Pen ids (and the
    /// link to it) could not be saved.
    IdsNotStored(PathBuf, ProjectError),
}

impl ExportError {
    /// The text of the error; `project` and `map` word the errors of the project file and the map.
    pub(crate) fn message(
        self,
        lang: &Lang,
        project: impl FnOnce(ProjectError) -> String,
        map: impl FnOnce(&Path, OmapError) -> String,
    ) -> String {
        match self {
            ExportError::Project(e) => project(e),
            ExportError::NotMap(path) => text(
                lang,
                "mcp-error-not-map",
                &[("path", FluentValue::from(path.display().to_string()))],
            ),
            ExportError::Map(path, e) => map(&path, e),
            ExportError::Overwrites(path) => text(
                lang,
                "error-export-overwrites-input",
                &[("path", FluentValue::from(path.display().to_string()))],
            ),
            ExportError::Ppen(path, e) => ppen_export_error(&e, lang, &path.display().to_string()),
            ExportError::ReadTarget(path, e) => e.message(lang, &path),
            ExportError::IdsNotStored(path, e) => text(
                lang,
                "error-export-ppen-ids-not-stored",
                &[
                    ("path", FluentValue::from(path.display().to_string())),
                    ("source", FluentValue::from(project(e))),
                ],
            ),
            ExportError::Score(e) => e.localize(lang),
            ExportError::Course(IofXmlError::InvalidCharacter { point }) => text(
                lang,
                "error-export-iof-xml-character",
                &[("point", FluentValue::from(point))],
            ),
            ExportError::Course(IofXmlError::Course { course, source }) => text(
                lang,
                "error-export-iof-xml-course",
                &[
                    ("course", FluentValue::from(course)),
                    ("source", FluentValue::from(source.localize(lang))),
                ],
            ),
        }
    }
}

/// The project, loaded, and its map, read, for an export to `target`. Refuses a target that is the
/// project file or the map, which the export would overwrite.
pub(crate) fn open_inputs(
    project: &Path,
    target: &Path,
) -> Result<(ProjectFile, MapDocument), ExportError> {
    let file = ProjectFile::load(project).map_err(ExportError::Project)?;
    let map_path = file.map_path();
    if same_file(target, project) || same_file(target, &map_path) {
        return Err(ExportError::Overwrites(target.to_path_buf()));
    }
    let doc = read_oom(&file)?;
    Ok((file, doc))
}

/// The map of `file`, which must be an OOM file.
pub(crate) fn read_oom(file: &ProjectFile) -> Result<MapDocument, ExportError> {
    let map_path = file.map_path();
    let is_oom = map_path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| ["omap", "xmap"].iter().any(|x| e.eq_ignore_ascii_case(x)));
    if !is_oom {
        return Err(ExportError::NotMap(map_path));
    }
    read_map_file(&map_path).map_err(|e| ExportError::Map(map_path.clone(), e))
}

/// What a score list export writes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ScoreFile {
    /// Code, value and position of every control.
    Csv,
    /// The printable evaluation sheet.
    Sheet,
}

/// Writes the CSV list or the evaluation sheet of the score course `course` to `target`, replacing an
/// existing file atomically. Returns the number of controls. Nothing is written when the course is
/// missing or is no score course. The CLI and the MCP tools share this function (ADR 0070).
pub(crate) fn export_score_file(
    project: &Path,
    target: &Path,
    course: &str,
    kind: ScoreFile,
    lang: &Lang,
) -> Result<usize, ExportError> {
    let file = ProjectFile::load(project).map_err(ExportError::Project)?;
    if same_file(target, project) || same_file(target, &file.map_path()) {
        return Err(ExportError::Overwrites(target.to_path_buf()));
    }
    // The CSV rules decide whether the course exists, is a score course and names known controls.
    let csv = score_csv(&file.event, course).map_err(ExportError::Score)?;
    let controls = file
        .event
        .courses
        .iter()
        .find(|c| c.name == course)
        .map_or(0, |c| match &c.kind {
            CourseKind::Score { controls, .. } => controls.len(),
            _ => 0,
        });
    let body = match kind {
        ScoreFile::Csv => csv,
        ScoreFile::Sheet => {
            evaluation_sheet(&file.event, course, lang).map_err(ExportError::Score)?
        }
    };
    write_atomic(target, &body).map_err(ExportError::Project)?;
    Ok(controls)
}

/// The IOF XML text of `project`, made in memory: nothing is written and no target can be overwritten.
pub(crate) fn iof_xml_text(
    project: &Path,
    created: &str,
) -> Result<(String, ExportReport), ExportError> {
    let file = ProjectFile::load(project).map_err(ExportError::Project)?;
    let doc = read_oom(&file)?;
    iof_xml_of(&file, &doc, created)
}

fn iof_xml_of(
    file: &ProjectFile,
    doc: &MapDocument,
    created: &str,
) -> Result<(String, ExportReport), ExportError> {
    let grid = MapGrid::of(&doc.georef).ok();
    let exported = export_iof_xml(
        &file.event,
        doc.georef.scale_denominator,
        map_kind_for_file(doc, &file.map_path()),
        grid.as_ref(),
        created,
    )
    .map_err(ExportError::Course)?;
    let report = ExportReport {
        courses: file.event.courses.len() - exported.skipped.len(),
        skipped: exported.skipped,
        geo_positions: exported.geo_positions,
    };
    Ok((exported.xml, report))
}

/// Writes the individual courses of `project` to `target` as IOF XML 3.0. Nothing is written when
/// a course cannot be measured; an existing `target` is replaced atomically.
pub(crate) fn export_iof_xml_file(
    project: &Path,
    target: &Path,
    created: &str,
) -> Result<ExportReport, ExportError> {
    let (file, doc) = open_inputs(project, target)?;
    let (xml, report) = iof_xml_of(&file, &doc, created)?;
    write_atomic(target, &xml).map_err(ExportError::Project)?;
    Ok(report)
}

/// A new Purple Pen event for `project`, made in memory: no ids of the project are used, nothing is
/// written and the project and its link stay as they are. The map is named by its absolute path, so the
/// file works wherever it is saved on this computer.
///
/// With `for_print` the score courses stay out of the file and are named as skipped: freemapper-print does
/// not print them yet, and its input must not change before it does.
pub(crate) fn ppen_download_text(
    project: &Path,
    lang: &Lang,
    name: &str,
    for_print: bool,
) -> Result<(String, PpenReport), ExportError> {
    let mut file = ProjectFile::load(project).map_err(ExportError::Project)?;
    let mut left_out = Vec::new();
    if for_print {
        file.event.courses.retain(|c| {
            let score = matches!(c.kind, CourseKind::Score { .. });
            if score {
                left_out.push(ExportNote::CourseSkipped {
                    course: c.name.clone(),
                    kind: "score",
                });
            }
            !score
        });
    }
    let doc = read_oom(&file)?;
    let lang_code = lang.code();
    let exported = export_ppen_as(
        &file.event,
        &doc,
        map_kind_for_file(&doc, &file.map_path()),
        Target {
            base: None,
            linked: false,
            map_path: file.map_path().display().to_string().replace('\\', "/"),
            lang: &lang_code,
            delete: Deletions::default(),
        },
    )
    .map_err(|e| ExportError::Ppen(PathBuf::from(name), Box::new(e)))?;
    let mut notes = exported.notes;
    notes.extend(left_out);
    let report = PpenReport {
        courses: exported.courses,
        notes,
        patched: false,
        ids_stored: 0,
        linked_now: false,
    };
    Ok((exported.text, report))
}

/// What a `.ppen` export wrote.
#[derive(Debug)]
pub(crate) struct PpenReport {
    pub(crate) courses: usize,
    /// What the export left out, changed or kept.
    pub(crate) notes: Vec<ExportNote>,
    /// The target was an existing file, patched in place.
    pub(crate) patched: bool,
    /// The number of objects of the project that got a Purple Pen id for the first time. Only the
    /// linked file gives them.
    pub(crate) ids_stored: usize,
    /// The export made the target the project's linked file (`sources.ppen`).
    pub(crate) linked_now: bool,
}

impl PpenReport {
    /// The team, relay and score courses the export left out, as name and kind.
    pub(crate) fn skipped(&self) -> Vec<(&str, &str)> {
        self.notes
            .iter()
            .filter_map(|n| match n {
                ExportNote::CourseSkipped { course, kind } => Some((course.as_str(), *kind)),
                _ => None,
            })
            .collect()
    }
}

/// Writes the individual courses of `project` to the Purple Pen event `target`.
///
/// An existing `target` is the base: the export changes what the project changed and leaves the rest of
/// the file as it is, unless `new` asks for a file from scratch. A missing `target` is created.
///
/// The project's Purple Pen ids count only for its linked file, the one `sources.ppen` names. For a
/// project without `sources.ppen`, a new file (`target` did not exist, or `new` was given) becomes the
/// linked file *(controller's ruling)*: `sources.ppen` names it, relative to the project file. For the
/// linked file the ids the export assigned are stored in the project. Any other target, an existing file
/// or a new one while the project is linked elsewhere, gets no ids, and nothing is written back: the link
/// stays as it is.
///
/// The `.ppen` is written first, atomically, then the project (also atomically, and only when something
/// changed). Nothing is written when the export fails; when only the project save fails, the error says
/// that the `.ppen` was written.
pub(crate) fn export_ppen_file(
    project: &Path,
    target: &Path,
    new: bool,
    lang: &Lang,
) -> Result<PpenReport, ExportError> {
    let (mut file, doc) = open_inputs(project, target)?;
    let folder = project.parent().unwrap_or_else(|| Path::new(""));
    let linked_file = file
        .event
        .sources
        .ppen
        .as_ref()
        .is_some_and(|link| same_file(target, &folder.join(link)));
    let fresh = new || !target.exists();
    let base = if fresh {
        None
    } else {
        Some(
            read_course_file(target)
                .map_err(|e| ExportError::ReadTarget(target.to_path_buf(), e))?,
        )
    };
    // A new file links a project that has no link yet; one linked elsewhere keeps its link, and the
    // new file is treated like any other foreign target.
    let has_link = file.event.sources.ppen.is_some();
    let linked = linked_file || (fresh && !has_link);
    let map_path = link_from_project(target, &file.map_path())
        .map_or_else(
            || file.map_path().display().to_string(),
            |p| p.display().to_string(),
        )
        .replace('\\', "/");
    let lang_code = lang.code();
    let kind = map_kind_for_file(&doc, &file.map_path());
    let mut event = file.event.clone();
    // A project linked before it could hold course data and flag parts takes them over from its
    // linked file, so that writing it does not delete them. With `--new` the file is read for this
    // alone, and one that cannot be read is simply replaced.
    let adopted = match &base {
        Some(bytes) if linked_file => {
            adopt_course_data(&mut event, &doc, kind, bytes).map_err(|e| {
                ExportError::Ppen(target.to_path_buf(), Box::new(PpenExportError::Base(e)))
            })?
        }
        None if linked_file && target.exists() && !event.sources.ppen_course_data => {
            read_course_file(target)
                .ok()
                .filter(|bytes| import_ppen_as(bytes, &doc, kind).is_ok())
                .and_then(|bytes| adopt_course_data(&mut event, &doc, kind, &bytes).ok())
                .unwrap_or_else(|| vec![ExportNote::LinkedFileNotRead])
        }
        _ => Vec::new(),
    };
    let mut exported = export_ppen_as(
        &event,
        &doc,
        kind,
        Target {
            base: base.as_deref(),
            linked,
            map_path,
            lang: &lang_code,
            delete: Deletions::default(),
        },
    )
    .map_err(|e| ExportError::Ppen(target.to_path_buf(), Box::new(e)))?;
    write_atomic(target, &exported.text).map_err(ExportError::Project)?;
    let mut ids_stored = 0;
    let linked_now = linked && !linked_file;
    if linked {
        // The marker is set once the linked file has course data. A new link starts from this file.
        let holds = holds_course_data(&event.controls, &event.specials, &event.courses);
        event.sources.ppen_course_data = holds || (!linked_now && event.sources.ppen_course_data);
        ids_stored = store_ids(&mut event, &exported.ids);
        if linked_now {
            event.sources.ppen =
                Some(link_from_project(project, target).unwrap_or_else(|| target.to_path_buf()));
        }
        if event != file.event {
            file.event = event;
            file.save()
                .map_err(|e| ExportError::IdsNotStored(target.to_path_buf(), e))?;
        }
    }
    exported.notes.extend(adopted);
    Ok(PpenReport {
        courses: exported.courses,
        notes: exported.notes,
        patched: base.is_some(),
        ids_stored,
        linked_now,
    })
}

/// Whether two paths name the same file. A path that does not exist yet is resolved through its
/// parent directory; paths that cannot be resolved at all count as different.
fn same_file(a: &Path, b: &Path) -> bool {
    fn resolve(path: &Path) -> Option<PathBuf> {
        if let Ok(p) = path.canonicalize() {
            return Some(p);
        }
        let name = path.file_name()?;
        let parent = path.parent().filter(|p| !p.as_os_str().is_empty());
        let parent = parent.unwrap_or_else(|| Path::new("."));
        Some(parent.canonicalize().ok()?.join(name))
    }
    matches!((resolve(a), resolve(b)), (Some(x), Some(y)) if x == y)
}

/// The targets and the course of the score list exports.
pub(crate) struct ScoreTargets {
    pub(crate) csv: Option<PathBuf>,
    pub(crate) sheet: Option<PathBuf>,
    pub(crate) course: Option<String>,
}

/// The error of an export as the CLI words it.
fn failure(lang: &Lang, e: ExportError) -> Failure {
    Failure::Error(e.message(
        lang,
        |e| e.localize(lang),
        |p, e| map_load_error(lang, p, e),
    ))
}

/// `export --json`: the answer of the MCP tool of the one target, with the path made absolute as the
/// tool has it. One target at a time; several are a usage error and write nothing.
fn export_json(
    lang: &Lang,
    project: &Path,
    iof_xml: Option<PathBuf>,
    ppen: Option<PathBuf>,
    new: bool,
    score: ScoreTargets,
) -> Result<(), Failure> {
    let targets = [&iof_xml, &ppen, &score.csv, &score.sheet];
    if targets.iter().filter(|t| t.is_some()).count() > 1 {
        return Err(Failure::Usage(text(lang, "export-json-one-target", &[])));
    }
    let absolute = |p: &Path| {
        std::path::absolute(p).map_err(|e| Failure::Error(format!("{}: {e}", p.display())))
    };
    let failed = |e: ExportError| failure(lang, e);
    let answer = if let Some(target) = iof_xml {
        let target = absolute(&target)?;
        let report = export_iof_xml_file(project, &target, &now_iso()).map_err(failed)?;
        crate::mcp::export_iof_xml_json(&target, &report)
    } else if let Some(target) = ppen {
        let target = absolute(&target)?;
        let report = export_ppen_file(project, &target, new, lang).map_err(failed)?;
        crate::mcp::export_ppen_json(&target, &report, lang)
    } else {
        let course = score.course.unwrap_or_default();
        let (target, kind) = match (score.csv, score.sheet) {
            (Some(csv), _) => (absolute(&csv)?, ScoreFile::Csv),
            (None, Some(sheet)) => (absolute(&sheet)?, ScoreFile::Sheet),
            (None, None) => return Err(Failure::Usage(text(lang, "export-nothing-to-do", &[]))),
        };
        let controls = export_score_file(project, &target, &course, kind, lang).map_err(failed)?;
        crate::mcp::export_score_json(&target, &course, controls)
    };
    crate::query_cmd::print_answer(answer)
}

/// The `export` command. The files come in this order: CSV, sheet, IOF XML, Purple Pen. A later failure
/// leaves the files written before it.
pub(crate) fn export(
    lang: &Lang,
    project: &Path,
    iof_xml: Option<PathBuf>,
    ppen: Option<PathBuf>,
    new: bool,
    score: ScoreTargets,
    json: bool,
) -> Result<(), Failure> {
    if iof_xml.is_none() && ppen.is_none() && score.csv.is_none() && score.sheet.is_none() {
        return Err(Failure::Usage(text(lang, "export-nothing-to-do", &[])));
    }
    let wants_score = score.csv.is_some() || score.sheet.is_some();
    if wants_score && score.course.is_none() {
        return Err(Failure::Usage(text(lang, "export-needs-course", &[])));
    }
    if !wants_score && score.course.is_some() {
        return Err(Failure::Usage(text(lang, "export-course-unused", &[])));
    }
    if json {
        return export_json(lang, project, iof_xml, ppen, new, score);
    }
    let failed = |e: ExportError| failure(lang, e);
    let path_arg = |p: &Path| FluentValue::from(p.display().to_string());
    // The IOF XML is written first and would replace the Purple Pen file the second step reads.
    if let (Some(xml), Some(ppen)) = (&iof_xml, &ppen)
        && same_file(xml, ppen)
    {
        return Err(Failure::Error(text(
            lang,
            "error-export-same-target",
            &[("path", path_arg(ppen))],
        )));
    }
    if let Some(course) = &score.course {
        for (target, kind, id) in [
            (&score.csv, ScoreFile::Csv, "export-csv-written"),
            (&score.sheet, ScoreFile::Sheet, "export-sheet-written"),
        ] {
            if let Some(target) = target {
                export_score_file(project, target, course, kind, lang).map_err(failed)?;
                println!(
                    "{}",
                    text(
                        lang,
                        id,
                        &[
                            ("course", FluentValue::from(course.clone())),
                            ("path", path_arg(target)),
                        ],
                    )
                );
            }
        }
    }
    if let Some(target) = iof_xml {
        let report = export_iof_xml_file(project, &target, &now_iso()).map_err(failed)?;
        for skipped in &report.skipped {
            println!(
                "{}",
                text(
                    lang,
                    "export-iof-xml-skipped",
                    &[
                        ("course", FluentValue::from(skipped.name.clone())),
                        (
                            "kind",
                            FluentValue::from(text(
                                lang,
                                &format!("word-kind-{}", skipped.kind),
                                &[]
                            )),
                        ),
                    ],
                )
            );
        }
        if !report.geo_positions {
            println!("{}", text(lang, "export-iof-xml-no-geo", &[]));
        }
        println!(
            "{}",
            text(
                lang,
                "export-iof-xml-written",
                &[
                    ("count", FluentValue::from(report.courses)),
                    ("path", path_arg(&target)),
                ],
            )
        );
    }
    if let Some(target) = ppen {
        let report = export_ppen_file(project, &target, new, lang).map_err(failed)?;
        let id = if report.patched {
            "export-ppen-patched"
        } else {
            "export-ppen-written"
        };
        println!(
            "{}",
            text(
                lang,
                id,
                &[
                    ("count", FluentValue::from(report.courses)),
                    ("path", path_arg(&target)),
                ],
            )
        );
        for note in &report.notes {
            println!(
                "{}",
                text(
                    lang,
                    "export-ppen-note-line",
                    &[("note", FluentValue::from(note.localize(lang)))],
                )
            );
        }
        if report.linked_now {
            println!(
                "{}",
                text(lang, "export-ppen-linked", &[("path", path_arg(&target))])
            );
        }
        if report.ids_stored > 0 {
            println!(
                "{}",
                text(
                    lang,
                    "export-ppen-ids-stored",
                    &[("count", FluentValue::from(report.ids_stored))],
                )
            );
        }
    }
    Ok(())
}

/// The current UTC date and time as `YYYY-MM-DDTHH:MM:SSZ`, for `createTime`. The standard library
/// has no time zones, so this is UTC and the `Z` says so.
pub(crate) fn now_iso() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    iso_from_unix(secs)
}

/// `YYYY-MM-DDTHH:MM:SSZ` for seconds since 1970-01-01 00:00:00 UTC.
fn iso_from_unix(secs: u64) -> String {
    let days = i64::try_from(secs / 86_400).unwrap_or(0);
    let rest = secs % 86_400;
    // Civil date from days since 1970-01-01 (proleptic Gregorian calendar).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let day_of_era = z.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 {
        shifted_month + 3
    } else {
        shifted_month - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        rest / 3600,
        rest % 3600 / 60,
        rest % 60
    )
}

#[cfg(test)]
mod tests {
    use super::iso_from_unix;

    #[test]
    fn formats_known_instants() {
        assert_eq!(iso_from_unix(0), "1970-01-01T00:00:00Z");
        assert_eq!(iso_from_unix(951_782_400), "2000-02-29T00:00:00Z");
        assert_eq!(iso_from_unix(1_000_000_000), "2001-09-09T01:46:40Z");
        assert_eq!(iso_from_unix(1_762_689_045), "2025-11-09T11:50:45Z");
        assert_eq!(iso_from_unix(4_102_444_799), "2099-12-31T23:59:59Z");
    }
}
