// SPDX-License-Identifier: AGPL-3.0-or-later

//! The `print` command: the courses as PDF through the installed freemapper-print (ADR 0104).

use std::path::Path;
use std::process::Command;

use freemapper_courseplan::text::{FluentValue, Lang, text};

use crate::edit_cmd::Failure;
use crate::print::locate::find_program;
use crate::print::{PrintError, PrintOptions, run};

/// The switches of the `print` command.
pub(crate) struct Switches {
    pub(crate) open: bool,
    pub(crate) reset_layout: bool,
    pub(crate) yes: bool,
    pub(crate) json: bool,
}

/// Prints `project`: print's own text first, unchanged, then the PDFs, the courses that were left
/// out and the warnings. Exit 1 when print cannot be used or exits with 1 or 2.
pub(crate) fn print(
    lang: &Lang,
    project: &Path,
    course: Option<&str>,
    print_bin: Option<&Path>,
    switches: Switches,
) -> Result<(), Failure> {
    let Switches {
        open,
        reset_layout,
        yes,
        json,
    } = switches;
    let failed = |e: PrintError| {
        if e == PrintError::ResetNeedsYes {
            Failure::Usage(e.message(lang))
        } else {
            Failure::Error(e.message(lang))
        }
    };
    if reset_layout && !yes {
        return Err(failed(PrintError::ResetNeedsYes));
    }
    let program = find_program(print_bin).map_err(failed)?;
    let report = run(&PrintOptions {
        project: project.to_path_buf(),
        course: course.map(str::to_owned),
        program,
        lang: lang.clone(),
        reset_layout,
        yes,
    })
    .map_err(failed)?;

    if json {
        // The text of freemapper-print is in the answer (`notes`); stdout holds the JSON only.
        if open && !report.pdfs.is_empty() {
            open_folder(&report.print_dir.join("out"));
        }
        let answer = crate::mcp::print_answer(lang, &report).map_err(Failure::Error)?;
        return crate::query_cmd::print_answer(answer);
    }
    print!("{}", report.stdout);
    eprint!("{}", report.stderr);
    let count = i64::try_from(report.pdfs.len()).unwrap_or(i64::MAX);
    println!(
        "{}",
        text(
            lang,
            "print-done",
            &[
                ("count", FluentValue::from(count)),
                (
                    "dir",
                    FluentValue::from(report.print_dir.join("out").display().to_string())
                ),
            ],
        )
    );
    for pdf in &report.pdfs {
        println!(
            "{}",
            text(
                lang,
                "print-pdf-line",
                &[("path", FluentValue::from(pdf.display().to_string()))],
            )
        );
    }
    for (name, kind) in &report.skipped {
        println!(
            "{}",
            text(
                lang,
                "print-skipped",
                &[
                    ("course", FluentValue::from(name.clone())),
                    ("kind", FluentValue::from(kind.clone())),
                ],
            )
        );
    }
    for warning in &report.warnings {
        eprintln!("{warning}");
    }
    if open && !report.pdfs.is_empty() {
        open_folder(&report.print_dir.join("out"));
    }
    if report.exit != 0 {
        return Err(Failure::Error(text(
            lang,
            "print-failed",
            &[("exit", FluentValue::from(i64::from(report.exit)))],
        )));
    }
    Ok(())
}

/// Whether the project at `path` has a course that `print` can hand to freemapper-print: an individual or a
/// score course. A project that cannot be read has none; `print` then names the reason itself.
pub(crate) fn has_printable_course(path: &Path) -> bool {
    freemapper_courseplan_model::ProjectFile::load(path).is_ok_and(|f| {
        f.event.courses.iter().any(|c| {
            matches!(
                c.kind,
                freemapper_courseplan_model::CourseKind::Individual { .. }
                    | freemapper_courseplan_model::CourseKind::Score { .. }
            )
        })
    })
}

/// Opens `folder` with the system's file manager; a failure is not worth an error.
pub(crate) fn open_folder(folder: &Path) {
    let program = if cfg!(target_os = "macos") {
        "open"
    } else if cfg!(windows) {
        "explorer"
    } else {
        "xdg-open"
    };
    let _ = Command::new(program).arg(folder).spawn();
}
