// SPDX-License-Identifier: AGPL-3.0-or-later

//! Printing through the installed freemapper-print (ADR 0104, design
//! `docs/superpowers/specs/2026-11-30-print-integration-design.md`). courseplan writes the event file,
//! print owns the layout and the PDFs.

pub mod editor_child;
pub mod layout;
pub mod locate;

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, SystemTime};

use freemapper_courseplan::map::map_kind_for_file;
use freemapper_courseplan::omap::OmapError;
use freemapper_courseplan::rules::print_scale_of;
use freemapper_courseplan::text::{FluentValue, Lang, Localize, text};
use freemapper_courseplan_model::{CourseKind, ProjectError, ProjectFile, write_atomic};

use crate::edit_cmd::map_load_error;
use crate::export_cmd::{ExportError, ppen_download_text, read_oom};
use layout::{LAYOUT_FILE, print_dir, scale_mismatch};
use locate::{PrintProgram, Version};

/// Why printing did not happen.
#[derive(Debug, PartialEq, Eq)]
pub enum PrintError {
    /// No freemapper-print in any of the places that are searched.
    NotFound,
    /// A path given by `--print-bin` or `FREEMAPPER_PRINT` that does not exist.
    Missing(PathBuf),
    /// A path given by `--print-bin` or `FREEMAPPER_PRINT` that is not absolute.
    RelativePath(PathBuf),
    /// A file named freemapper-print that cannot be run.
    NotExecutable(PathBuf),
    /// `--version` of the program gave no version.
    VersionUnreadable(PathBuf),
    /// The program is older than the first version that prints.
    TooOld { found: Version, needed: Version },
    /// The event has no individual course that can be printed.
    NothingToPrint,
    /// `--course` names no course of the event.
    UnknownCourse(String),
    /// `--reset-layout` without `--yes`.
    ResetNeedsYes,
    /// The project or the map could not be read. The caller words it, so a server can keep the file's
    /// text out of its answer (see `PrintError::message_with`).
    Load(Load),
    /// A file or folder of the print folder could not be written, or print could not be started.
    Io(String),
    /// `freemapper-print edit` printed no address within the time allowed.
    EditorNoAddress,
    /// `freemapper-print init` failed.
    Init {
        exit: i32,
        stdout: String,
        stderr: String,
    },
}

/// The error of reading the project or its map, kept raw until a caller words it. Two of them are never
/// equal, so tests compare the other variants and match this one.
#[derive(Debug)]
pub enum Load {
    Project(ProjectError),
    Export(ExportError),
}

impl PartialEq for Load {
    fn eq(&self, _: &Self) -> bool {
        false
    }
}

impl Eq for Load {}

impl PrintError {
    /// The text for the person, one sentence (print's own text of a failed `init` follows it).
    pub fn message(self, lang: &Lang) -> String {
        self.message_with(
            lang,
            |e| e.localize(lang),
            |path, e| map_load_error(lang, path, e),
        )
    }

    /// Like `message`, with the wording of project and map errors in the caller's hands.
    pub fn message_with(
        self,
        lang: &Lang,
        project: impl FnOnce(ProjectError) -> String,
        map: impl FnOnce(&Path, OmapError) -> String,
    ) -> String {
        let path = |p: &Path| FluentValue::from(p.display().to_string());
        match &self {
            PrintError::Load(_) => {
                let PrintError::Load(load) = self else {
                    unreachable!()
                };
                match load {
                    Load::Project(e) => project(e),
                    Load::Export(e) => e.message(lang, project, map),
                }
            }
            PrintError::NotFound => text(
                lang,
                "print-not-found",
                &[("needed", FluentValue::from(locate::MIN_VERSION.to_string()))],
            ),
            PrintError::Missing(p) => text(lang, "print-missing", &[("path", path(p))]),
            PrintError::RelativePath(p) => text(lang, "print-relative-path", &[("path", path(p))]),
            PrintError::NotExecutable(p) => {
                text(lang, "print-not-executable", &[("path", path(p))])
            }
            PrintError::VersionUnreadable(p) => {
                text(lang, "print-version-unreadable", &[("path", path(p))])
            }
            PrintError::TooOld { found, needed } => text(
                lang,
                "print-too-old",
                &[
                    ("found", FluentValue::from(found.to_string())),
                    ("needed", FluentValue::from(needed.to_string())),
                ],
            ),
            PrintError::NothingToPrint => text(lang, "print-nothing-to-print", &[]),
            PrintError::UnknownCourse(name) => text(
                lang,
                "print-unknown-course",
                &[("course", FluentValue::from(name.clone()))],
            ),
            PrintError::ResetNeedsYes => text(lang, "print-reset-needs-yes", &[]),
            PrintError::EditorNoAddress => text(lang, "print-editor-no-address", &[]),
            PrintError::Io(message) => message.clone(),
            PrintError::Init {
                exit,
                stdout,
                stderr,
            } => {
                let head = text(
                    lang,
                    "print-init-failed",
                    &[("exit", FluentValue::from(i64::from(*exit)))],
                );
                let tail = format!("{}\n{}", stdout.trim(), stderr.trim());
                format!("{head}\n{}", tail.trim())
            }
        }
    }
}

/// What to print.
pub struct PrintOptions {
    pub project: PathBuf,
    /// Only this course; all individual courses when `None`.
    pub course: Option<String>,
    pub program: PrintProgram,
    pub lang: Lang,
    /// Move `freemapper-print.toml` aside and run `init` again; needs `yes`.
    pub reset_layout: bool,
    pub yes: bool,
}

/// What a run did. A run that ended with a nonzero `exit` of print is still a report: the PDFs that were
/// written stay listed.
#[derive(Debug)]
pub struct RunReport {
    pub print_dir: PathBuf,
    /// The `.pdf` files in `out/` written since the run began.
    pub pdfs: Vec<PathBuf>,
    /// The exit code of `freemapper-print export`.
    pub exit: i32,
    pub stdout: String,
    pub stderr: String,
    /// Courses left out of the event file, as name and kind.
    pub skipped: Vec<(String, String)>,
    pub warnings: Vec<String>,
}

fn io_error(what: &Path, error: impl std::fmt::Display) -> PrintError {
    PrintError::Io(format!("{}: {error}", what.display()))
}

/// First freemapper-print version that draws a feature of a course; the id names the text
/// `print-warning-needs-<id>` (ADR 0124). freemapper-print does not report the core version it was built
/// with, so the versions of its own releases are all courseplan can compare.
const NEEDS: [(&str, Version); 4] = [
    (
        "first-number",
        Version {
            major: 0,
            minor: 19,
            patch: 0,
        },
    ),
    (
        "score",
        Version {
            major: 0,
            minor: 20,
            patch: 0,
        },
    ),
    (
        "flag-part",
        Version {
            major: 0,
            minor: 20,
            patch: 0,
        },
    ),
    // Rectangles and ellipses (ADR 0133) are drawn by the overprint of freemapper-core 0.47. freemapper-print
    // 0.20.0 and older are built on 0.46 and cannot draw them. 0.21.0 is only the lowest release that could; freemapper-print
    // has not confirmed a version, so the warning names none and a newer print gets no warning.
    (
        "shapes",
        Version {
            major: 0,
            minor: 21,
            patch: 0,
        },
    ),
];

fn uses(
    feature: &str,
    course: &freemapper_courseplan_model::Course,
    specials: &[freemapper_courseplan_model::SpecialObject],
) -> bool {
    use freemapper_courseplan_model::SpecialObject;
    match feature {
        "first-number" => course.first_control_number > 1,
        "score" => matches!(course.kind, CourseKind::Score { .. }),
        // A shape without a course list belongs to every course.
        "shapes" => specials.iter().any(|s| {
            matches!(
                s,
                SpecialObject::Rectangle { .. } | SpecialObject::Ellipse { .. }
            ) && (s.courses().is_empty() || s.courses().contains(&course.name))
        }),
        _ => {
            course.start_flag_part.is_some()
                || match &course.kind {
                    CourseKind::Individual { controls, .. } => {
                        controls.iter().any(|c| c.flag_part.is_some())
                    }
                    _ => false,
                }
        }
    }
}

/// The features the `courses` use that a print of `version` does not draw.
pub fn unmet_needs(
    courses: &[&freemapper_courseplan_model::Course],
    specials: &[freemapper_courseplan_model::SpecialObject],
    version: &Version,
) -> Vec<(&'static str, Version)> {
    NEEDS
        .iter()
        .filter(|(feature, since)| {
            version < since && courses.iter().any(|c| uses(feature, c, specials))
        })
        .map(|(feature, since)| (*feature, *since))
        .collect()
}

/// What `prepare` leaves behind for the run or for the layout editor.
pub struct Prepared {
    pub dir: PathBuf,
    pub layout_file: PathBuf,
    /// The print scales of the courses that will be printed.
    pub scales: Vec<u32>,
    /// Courses left out of the event file, as name and kind.
    pub skipped: Vec<(String, String)>,
    /// Ids of stops outside the map ([`freemapper_courseplan::check::stops_off_map`]).
    pub off_map: Vec<String>,
    /// What the printed courses use that this freemapper-print does not draw yet, as the id of the
    /// feature and the first version that does (ADR 0124).
    pub needs: Vec<(&'static str, Version)>,
}

/// Writes `<name>.print/event.ppen` and runs `init` when `freemapper-print.toml` is missing (or was
/// moved aside by `reset_layout`). Blocks until print's `init` is done.
pub fn prepare(opts: &PrintOptions) -> Result<Prepared, PrintError> {
    let lang = &opts.lang;
    let lang_code = lang.code().to_string();
    if opts.reset_layout && !opts.yes {
        return Err(PrintError::ResetNeedsYes);
    }
    let project = std::path::absolute(&opts.project).map_err(|e| io_error(&opts.project, e))?;
    let load_error = |e: ExportError| PrintError::Load(Load::Export(e));
    let file = ProjectFile::load(&project).map_err(|e| PrintError::Load(Load::Project(e)))?;
    let doc = read_oom(&file).map_err(load_error)?;
    let kind = map_kind_for_file(&doc, &file.map_path());
    let map_scale = doc.georef.scale_denominator;

    let printable: Vec<_> = file
        .event
        .courses
        .iter()
        .filter(|c| {
            matches!(
                c.kind,
                CourseKind::Individual { .. } | CourseKind::Score { .. }
            )
        })
        .filter(|c| opts.course.as_deref().is_none_or(|n| c.name == n))
        .collect();
    if printable.is_empty() {
        let known = file
            .event
            .courses
            .iter()
            .any(|c| opts.course.as_deref().is_none_or(|n| c.name == n));
        return Err(match &opts.course {
            Some(name) if !known => PrintError::UnknownCourse(name.clone()),
            _ => PrintError::NothingToPrint,
        });
    }
    let off_map = {
        let index = freemapper_courseplan::map::MapIndex::from_document(&doc);
        freemapper_courseplan::check::stops_off_map(&file.event, &printable, &index)
    };
    let scales: Vec<u32> = printable
        .iter()
        .map(|c| print_scale_of(c, map_scale))
        .collect();

    let dir = print_dir(&project);
    std::fs::create_dir_all(&dir).map_err(|e| io_error(&dir, e))?;
    let ppen = dir.join("event.ppen");
    let (ppen_text, ppen_report) =
        ppen_download_text(&project, lang, "event.ppen").map_err(load_error)?;
    write_atomic(&ppen, &ppen_text).map_err(|e| io_error(&ppen, e))?;
    let skipped: Vec<(String, String)> = ppen_report
        .skipped()
        .into_iter()
        .map(|(c, k)| (c.to_owned(), k.to_owned()))
        .collect();

    if opts.reset_layout {
        layout::reset(&dir).map_err(|e| io_error(&dir, e))?;
    }
    let layout_file = dir.join(LAYOUT_FILE);
    if !layout_file.exists() {
        let map = std::path::absolute(file.map_path()).map_err(|e| io_error(&dir, e))?;
        let init = Command::new(&opts.program.path)
            .arg("init")
            .arg(&dir)
            .arg("--map")
            .arg(&map)
            .arg("--kind")
            .arg(kind.name())
            .arg("--courses")
            .arg(&ppen)
            .arg("--lang")
            .arg(&lang_code)
            .output()
            .map_err(|e| io_error(&opts.program.path, e))?;
        if !init.status.success() {
            return Err(PrintError::Init {
                exit: init.status.code().unwrap_or(1),
                stdout: String::from_utf8_lossy(&init.stdout).into_owned(),
                stderr: String::from_utf8_lossy(&init.stderr).into_owned(),
            });
        }
    }
    let needs = unmet_needs(&printable, &file.event.specials, &opts.program.version);
    Ok(Prepared {
        dir,
        layout_file,
        scales,
        skipped,
        off_map,
        needs,
    })
}

/// Writes `<name>.print/event.ppen`, runs `init` when `freemapper-print.toml` is missing and then
/// `export`. Blocks until print is done.
pub fn run(opts: &PrintOptions) -> Result<RunReport, PrintError> {
    let lang = &opts.lang;
    let lang_code = lang.code().to_string();
    let Prepared {
        dir,
        layout_file,
        scales,
        skipped,
        off_map,
        needs,
    } = prepare(opts)?;

    // Some file systems keep whole seconds, so a PDF written in the first second would look older.
    let began = SystemTime::now();
    let began = began
        - Duration::from_nanos(
            began
                .duration_since(SystemTime::UNIX_EPOCH)
                .map_or(0, |d| u64::from(d.subsec_nanos())),
        );
    let mut export = Command::new(&opts.program.path);
    export.arg("export").arg(&dir);
    if let Some(name) = &opts.course {
        export.arg("--course").arg(name);
    }
    export.arg("--lang").arg(&lang_code);
    let output = export
        .output()
        .map_err(|e| io_error(&opts.program.path, e))?;

    let mut pdfs: Vec<PathBuf> = std::fs::read_dir(dir.join("out"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("pdf")))
        .filter(|p| {
            p.metadata()
                .and_then(|m| m.modified())
                .is_ok_and(|m| m >= began)
        })
        .collect();
    pdfs.sort();

    let mut warnings = Vec::new();
    for (feature, since) in &needs {
        warnings.push(text(
            lang,
            &format!("print-warning-needs-{feature}"),
            &[
                ("found", FluentValue::from(opts.program.version.to_string())),
                ("needed", FluentValue::from(since.to_string())),
            ],
        ));
    }
    if !off_map.is_empty() {
        warnings.push(text(
            lang,
            "print-warning-off-map",
            &[("codes", FluentValue::from(off_map.join(", ")))],
        ));
    }
    if let Ok(toml_text) = std::fs::read_to_string(&layout_file)
        && let Some(missing) = scale_mismatch(&scales, &toml_text)
    {
        let list = missing
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join(", 1:");
        warnings.push(text(
            lang,
            "print-warning-scale",
            &[("scales", FluentValue::from(list))],
        ));
    }

    Ok(RunReport {
        print_dir: dir,
        pdfs,
        exit: output.status.code().unwrap_or(1),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        skipped,
        warnings,
    })
}

#[cfg(all(test, unix))]
#[path = "../../tests/support/print_stub.rs"]
mod print_stub;

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use freemapper_courseplan::text::parse_lang_arg;

    use super::print_stub::{self, StubScript, calls};

    fn repo_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    struct Setup {
        _tmp: tempfile::TempDir,
        dir: PathBuf,
        project: PathBuf,
        stub_dir: PathBuf,
        program: PrintProgram,
    }

    /// The Luebeck example in a temp dir with `extra` appended to the project, and a stub print.
    fn setup(extra: &str, script: &StubScript) -> Setup {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("event");
        let stub_dir = tmp.path().join("bin");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::create_dir_all(&stub_dir).unwrap();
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
        std::fs::write(&project, format!("{text}\n{extra}")).unwrap();
        let path = print_stub::write(&stub_dir, script);
        Setup {
            _tmp: tmp,
            dir,
            project,
            stub_dir,
            program: PrintProgram {
                path,
                version: Version {
                    major: 0,
                    minor: 15,
                    patch: 0,
                },
            },
        }
    }

    fn options(s: &Setup) -> PrintOptions {
        PrintOptions {
            project: s.project.clone(),
            course: None,
            program: s.program.clone(),
            lang: Lang::english(),
            reset_layout: false,
            yes: false,
        }
    }

    #[test]
    fn run_writes_event_ppen_and_runs_init_then_export() {
        let s = setup("", &StubScript::default());
        let report = run(&options(&s)).unwrap();
        let print = s.dir.join("event.print");
        assert_eq!(report.print_dir, print);
        assert!(print.join("event.ppen").is_file());
        let c = calls(&s.stub_dir);
        assert_eq!(c.len(), 2);
        let print_arg = print.display().to_string();
        let map = s.dir.join("luebeck.omap").display().to_string();
        let ppen = print.join("event.ppen").display().to_string();
        assert_eq!(
            c[0],
            [
                "init",
                &print_arg,
                "--map",
                &map,
                "--kind",
                "sprint",
                "--courses",
                &ppen,
                "--lang",
                "en"
            ]
        );
        assert_eq!(c[1], ["export", &print_arg, "--lang", "en"]);
        assert_eq!(report.exit, 0);
        assert!(report.stdout.contains("stub export done"));
        assert_eq!(report.pdfs, [print.join("out/A.pdf")]);
    }

    #[test]
    fn event_ppen_has_the_map_issue_point() {
        let extra = "[[controls]]\ncode = \"ISSUE1\"\nkind = \"map_issue\"\nmap_mm = [-100.0, -10.0]\n\n[[courses]]\nname = \"Issue\"\nstart = \"S1\"\nfinish = \"F1\"\nkind = \"individual\"\nmap_issue = { code = \"ISSUE1\" }\n\n[[courses.controls]]\ncode = 31\n";
        let s = setup(extra, &StubScript::default());
        run(&options(&s)).unwrap();
        let ppen = std::fs::read_to_string(s.dir.join("event.print/event.ppen")).unwrap();
        assert!(ppen.contains("kind=\"map-issue\""), "{ppen}");
        assert!(ppen.contains("map-issue-location=\"beginning\""), "{ppen}");
    }

    #[test]
    fn second_run_skips_init_and_keeps_edited_toml() {
        let s = setup("", &StubScript::default());
        run(&options(&s)).unwrap();
        let toml = s.dir.join("event.print/freemapper-print.toml");
        let edited = format!("{}# my change\n", std::fs::read_to_string(&toml).unwrap());
        std::fs::write(&toml, &edited).unwrap();
        run(&options(&s)).unwrap();
        assert_eq!(std::fs::read_to_string(&toml).unwrap(), edited);
        let c = calls(&s.stub_dir);
        assert_eq!(c.iter().filter(|c| c[0] == "init").count(), 1);
        assert_eq!(c.iter().filter(|c| c[0] == "export").count(), 2);
    }

    #[test]
    fn course_name_with_slash_and_accent_is_one_argument() {
        let extra = "[[courses]]\nname = \"Schüler A/B\"\nstart = \"S1\"\nfinish = \"F1\"\nkind = \"individual\"\n\n[[courses.controls]]\ncode = 31\n";
        let s = setup(extra, &StubScript::default());
        let mut opts = options(&s);
        opts.course = Some("Schüler A/B".into());
        run(&opts).unwrap();
        let export = calls(&s.stub_dir).pop().unwrap();
        let at = export.iter().position(|a| a == "--course").unwrap();
        assert_eq!(export[at + 1], "Schüler A/B");
        assert_eq!(export.iter().filter(|a| *a == "--course").count(), 1);
    }

    #[test]
    fn unknown_course_is_named() {
        let s = setup("", &StubScript::default());
        let mut opts = options(&s);
        opts.course = Some("Nope".into());
        assert_eq!(
            run(&opts).unwrap_err(),
            PrintError::UnknownCourse("Nope".into())
        );
        assert!(calls(&s.stub_dir).is_empty());
    }

    #[test]
    fn pdfs_are_those_newer_than_the_run_start() {
        let s = setup("", &StubScript::default());
        let out = s.dir.join("event.print/out");
        std::fs::create_dir_all(&out).unwrap();
        let stale = out.join("stale.pdf");
        std::fs::write(&stale, "old").unwrap();
        let hour_ago = SystemTime::now() - Duration::from_secs(3600);
        std::fs::File::options()
            .write(true)
            .open(&stale)
            .unwrap()
            .set_modified(hour_ago)
            .unwrap();
        std::fs::write(out.join("notes.txt"), "x").unwrap();
        let report = run(&options(&s)).unwrap();
        assert_eq!(report.pdfs, [out.join("A.pdf")]);
        assert!(stale.exists());
    }

    #[test]
    fn exit_1_still_lists_pdfs_written_before() {
        let script = StubScript {
            export_exit: 1,
            export_stderr: "one sheet failed".into(),
            ..StubScript::default()
        };
        let s = setup("", &script);
        let report = run(&options(&s)).unwrap();
        assert_eq!(report.exit, 1);
        assert_eq!(report.pdfs.len(), 1);
        assert!(report.stderr.contains("one sheet failed"));
    }

    #[test]
    fn exit_0_with_notes_is_success() {
        let script = StubScript {
            export_stdout: "note: something was left out".into(),
            ..StubScript::default()
        };
        let s = setup("", &script);
        let report = run(&options(&s)).unwrap();
        assert_eq!(report.exit, 0);
        assert!(report.stdout.contains("left out"));
    }

    #[test]
    fn output_that_is_not_utf8_does_not_panic() {
        let script = StubScript {
            export_stdout: "caf\u{e9}".into(),
            ..StubScript::default()
        };
        let s = setup("", &script);
        // Replace the UTF-8 bytes of the accent by a lone Latin-1 byte.
        let body = std::fs::read(&s.program.path).unwrap();
        let body: Vec<u8> = String::from_utf8(body)
            .unwrap()
            .replace("caf\u{e9}", "caf@@")
            .into_bytes();
        let mut patched = Vec::new();
        let mut rest = &body[..];
        while let Some(at) = rest.windows(5).position(|w| w == b"caf@@") {
            patched.extend_from_slice(&rest[..at]);
            patched.extend_from_slice(&[b'c', b'a', b'f', 0xE9]);
            rest = &rest[at + 5..];
        }
        patched.extend_from_slice(rest);
        std::fs::write(&s.program.path, patched).unwrap();
        let report = run(&options(&s)).unwrap();
        assert!(report.stdout.contains("caf"));
    }

    fn score_only(s: &Setup) {
        let text = std::fs::read_to_string(&s.project).unwrap();
        let head = text.split("[[courses]]").next().unwrap();
        std::fs::write(
            &s.project,
            format!("{head}[[courses]]\nname = \"P\"\nkind = \"score\"\nstart = \"S1\"\nfinish = \"F1\"\ntime_limit_min = 60\ncontrols = [{{ code = 31, value = 1 }}]\n"),
        )
        .unwrap();
    }

    #[test]
    fn only_score_courses_are_handed_to_print() {
        let s = setup("", &StubScript::default());
        score_only(&s);
        let report = run(&options(&s)).unwrap();
        assert!(report.skipped.is_empty(), "{:?}", report.skipped);
        let event = std::fs::read_to_string(s.dir.join("event.print/event.ppen")).unwrap();
        assert!(event.contains("kind=\"score\""), "{event}");
        assert!(!calls(&s.stub_dir).is_empty());
    }

    #[test]
    fn a_score_course_is_written_into_the_event_for_print() {
        let extra = "[[courses]]\nname = \"P\"\nkind = \"score\"\nstart = \"S1\"\nfinish = \"F1\"\ntime_limit_min = 60\ncontrols = [{ code = 31, value = 1 }]\n";
        let s = setup(extra, &StubScript::default());
        let report = run(&options(&s)).unwrap();
        assert!(report.skipped.is_empty(), "{:?}", report.skipped);
        let event = std::fs::read_to_string(s.dir.join("event.print/event.ppen")).unwrap();
        assert!(event.contains("kind=\"score\""), "{event}");
    }

    #[test]
    fn link_to_purple_pen_file_and_own_exports_are_untouched() {
        let s = setup("", &StubScript::default());
        let own = s.dir.join("event.ppen");
        std::fs::write(&own, "mine").unwrap();
        let before = std::fs::read(&s.project).unwrap();
        run(&options(&s)).unwrap();
        assert_eq!(std::fs::read(&s.project).unwrap(), before);
        assert_eq!(std::fs::read_to_string(&own).unwrap(), "mine");
    }

    #[test]
    fn scale_mismatch_warns() {
        let script = StubScript {
            init_toml: "format = 1\n[[layouts]]\nid = \"x\"\nprint_scale = 99999\n".into(),
            ..StubScript::default()
        };
        let s = setup("", &script);
        let report = run(&options(&s)).unwrap();
        assert_eq!(report.warnings.len(), 1);
        assert!(report.warnings[0].contains("--reset-layout"));
    }

    #[test]
    fn stops_off_the_map_are_named_in_a_warning() {
        // A map change in freemapper can leave a control outside the map (M2 P3).
        let s = setup("", &StubScript::default());
        let moved = std::fs::read_to_string(&s.project)
            .unwrap()
            .replace("map_mm = [-50.1, -3.6]", "map_mm = [9000.0, 9000.0]");
        std::fs::write(&s.project, moved).unwrap();
        let report = run(&options(&s)).unwrap();
        assert!(
            report
                .warnings
                .iter()
                .any(|w| w.contains("31") && w.contains("outside the map")),
            "{:?}",
            report.warnings
        );
        // The PDFs are still made: the warning is no refusal.
        assert_eq!(report.exit, 0);
    }

    #[test]
    fn an_old_print_is_named_for_what_it_cannot_draw() {
        // M2 P5: setup's program claims 0.15.0; a first number of 5 needs 0.19.0 (ADR 0124).
        let s = setup("", &StubScript::default());
        let text = std::fs::read_to_string(&s.project).unwrap();
        let at = text.find("[[courses]]").unwrap();
        let (head, tail) = text.split_at(at);
        let tail = tail.replacen(
            "[[courses]]\n",
            "[[courses]]\nfirst_control_number = 5\n",
            1,
        );
        std::fs::write(&s.project, format!("{head}{tail}")).unwrap();
        let report = run(&options(&s)).unwrap();
        assert!(
            report.warnings.iter().any(|w| w.contains("0.15.0")
                && w.contains("0.19.0")
                && w.contains("first control number")),
            "{:?}",
            report.warnings
        );
    }

    #[test]
    fn print_warns_for_a_rectangle_with_an_old_print() {
        // ADR 0133: rectangles and ellipses reach the sheet with core 0.47; freemapper-print 0.20.0 and older are built on core 0.46.
        let s = setup("", &StubScript::default());
        let mut text = std::fs::read_to_string(&s.project).unwrap();
        text.push_str(
            "\n[[specials]]\nkind = \"rectangle\"\nid = \"RECT1\"\nfrom = [-60.0, -10.0]\nto = [-40.0, 0.0]\n",
        );
        std::fs::write(&s.project, &text).unwrap();
        let report = run(&options(&s)).unwrap();
        assert!(
            report
                .warnings
                .iter()
                .any(|w| w.contains("0.15.0") && w.contains("rectangle") && !w.contains("0.21.0")),
            "{:?}",
            report.warnings
        );
        // A print of the first version that draws them gets no warning.
        let file = ProjectFile::load(&s.project).unwrap();
        let courses: Vec<_> = file.event.courses.iter().collect();
        let newer = Version {
            major: 0,
            minor: 21,
            patch: 0,
        };
        assert!(unmet_needs(&courses, &file.event.specials, &newer).is_empty());
        assert_eq!(
            unmet_needs(&courses, &file.event.specials, &opts_version(&s))
                .iter()
                .map(|(feature, _)| *feature)
                .collect::<Vec<_>>(),
            ["shapes"]
        );
    }

    fn opts_version(s: &Setup) -> Version {
        options(s).program.version
    }

    #[test]
    fn a_print_that_fits_gives_no_version_warning() {
        let s = setup("", &StubScript::default());
        let report = run(&options(&s)).unwrap();
        assert!(
            report.warnings.iter().all(|w| !w.contains("0.15.0")),
            "{:?}",
            report.warnings
        );
    }

    #[test]
    fn a_moved_control_reaches_the_next_print_run() {
        let s = setup("", &StubScript::default());
        run(&options(&s)).unwrap();
        let before = std::fs::read_to_string(s.dir.join("event.print/event.ppen")).unwrap();
        let moved = std::fs::read_to_string(&s.project)
            .unwrap()
            .replace("map_mm = [-50.1, -3.6]", "map_mm = [-48.1, -3.6]");
        std::fs::write(&s.project, moved).unwrap();
        run(&options(&s)).unwrap();
        let after = std::fs::read_to_string(s.dir.join("event.print/event.ppen")).unwrap();
        assert_ne!(before, after);
    }

    #[test]
    fn stops_on_the_map_give_no_off_map_warning() {
        let s = setup("", &StubScript::default());
        let report = run(&options(&s)).unwrap();
        assert!(report.warnings.is_empty(), "{:?}", report.warnings);
    }

    #[test]
    fn reset_layout_without_yes_is_refused() {
        let s = setup("", &StubScript::default());
        run(&options(&s)).unwrap();
        let mut opts = options(&s);
        opts.reset_layout = true;
        assert_eq!(run(&opts).unwrap_err(), PrintError::ResetNeedsYes);
        assert!(s.dir.join("event.print/freemapper-print.toml").exists());
    }

    #[test]
    fn reset_layout_with_yes_moves_toml_and_runs_init_again() {
        let s = setup("", &StubScript::default());
        run(&options(&s)).unwrap();
        let toml = s.dir.join("event.print/freemapper-print.toml");
        std::fs::write(&toml, "# mine\n").unwrap();
        let mut opts = options(&s);
        opts.reset_layout = true;
        opts.yes = true;
        run(&opts).unwrap();
        assert_eq!(
            std::fs::read_to_string(s.dir.join("event.print/freemapper-print.toml.old")).unwrap(),
            "# mine\n"
        );
        assert!(toml.exists());
        let inits = calls(&s.stub_dir).iter().filter(|c| c[0] == "init").count();
        assert_eq!(inits, 2);
    }

    #[test]
    fn init_failure_carries_the_output() {
        let script = StubScript {
            init_exit: 1,
            ..StubScript::default()
        };
        let s = setup("", &script);
        match run(&options(&s)).unwrap_err() {
            PrintError::Init { exit, stdout, .. } => {
                assert_eq!(exit, 1);
                assert!(stdout.contains("init-output"));
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn lang_is_passed_to_print() {
        let s = setup("", &StubScript::default());
        let mut opts = options(&s);
        opts.lang = parse_lang_arg("de").unwrap();
        run(&opts).unwrap();
        for call in calls(&s.stub_dir) {
            let at = call.iter().position(|a| a == "--lang").unwrap();
            assert_eq!(call[at + 1], "de");
        }
    }
}

#[cfg(test)]
mod message_tests {
    use super::*;
    use freemapper_courseplan::text::available;

    fn version(minor: u32) -> Version {
        Version {
            major: 0,
            minor,
            patch: 0,
        }
    }

    /// Every error has a sentence in every language, and the ones with a value name it.
    #[test]
    fn every_error_has_a_text_that_names_its_value() {
        type Case = (fn() -> PrintError, &'static str);
        let cases: [Case; 12] = [
            (|| PrintError::NotFound, "releases/latest"),
            (|| PrintError::Missing("/x/print".into()), "/x/print"),
            (|| PrintError::RelativePath("rel/print".into()), "rel/print"),
            (|| PrintError::NotExecutable("/x/p".into()), "/x/p"),
            (|| PrintError::VersionUnreadable("/x/q".into()), "/x/q"),
            (
                || PrintError::TooOld {
                    found: version(14),
                    needed: version(15),
                },
                "0.14.0",
            ),
            (|| PrintError::NothingToPrint, " "),
            (|| PrintError::UnknownCourse("Nope".into()), "Nope"),
            (|| PrintError::ResetNeedsYes, "--yes"),
            (|| PrintError::EditorNoAddress, " "),
            (|| PrintError::Io("/x/dir: denied".into()), "denied"),
            (
                || PrintError::Init {
                    exit: 3,
                    stdout: "out text".into(),
                    stderr: "err text".into(),
                },
                "err text",
            ),
        ];
        for lang in available() {
            for (make, needle) in &cases {
                let text = make().message(&lang);
                assert!(
                    text.contains(needle) && !text.starts_with("print-"),
                    "{}: {text}",
                    lang.code()
                );
            }
        }
    }

    #[test]
    fn a_load_error_is_worded_by_the_caller() {
        let error = PrintError::Load(Load::Project(ProjectError::Parse {
            path: "/x/event.courseplan.toml".into(),
            message: "bad".into(),
        }));
        let text = error.message_with(
            &Lang::english(),
            |_| "worded by the caller".into(),
            |_, _| String::new(),
        );
        assert_eq!(text, "worded by the caller");
        assert_ne!(
            Load::Project(ProjectError::Parse {
                path: "p".into(),
                message: String::new()
            }),
            Load::Project(ProjectError::Parse {
                path: "p".into(),
                message: String::new()
            })
        );
    }
}
