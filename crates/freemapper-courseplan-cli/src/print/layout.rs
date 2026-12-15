// SPDX-License-Identifier: AGPL-3.0-or-later

//! The print folder of an event and the read-only look at print's `freemapper-print.toml`. The file is
//! print's and the person's; courseplan never writes it.

use std::io;
use std::path::{Path, PathBuf};

use freemapper_courseplan::rules::print_scale_of;
use freemapper_courseplan_model::{CourseKind, ProjectFile};

/// The file name of print's project file in the print folder.
pub const LAYOUT_FILE: &str = "freemapper-print.toml";

/// `<project dir>/<name>.print` where `<name>` is the project file name without `.courseplan.toml`.
pub fn print_dir(project: &Path) -> PathBuf {
    let file = project
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let stem = file
        .strip_suffix(".courseplan.toml")
        .or_else(|| file.strip_suffix(".toml"))
        .unwrap_or(&file);
    project
        .parent()
        .unwrap_or_else(|| Path::new(""))
        .join(format!("{stem}.print"))
}

/// The print scales of `project_scales` that no `[[layouts]]` entry of `toml_text` has, sorted and
/// without repeats; `None` when all are there or when the file has a shape this function does not
/// know (it says nothing then rather than guess).
pub fn scale_mismatch(project_scales: &[u32], toml_text: &str) -> Option<Vec<u32>> {
    let table: toml::Table = toml_text.parse().ok()?;
    let layouts = table.get("layouts")?.as_array()?;
    let mut have = Vec::new();
    for layout in layouts {
        let scale = layout.as_table()?.get("print_scale")?.as_integer()?;
        have.push(u32::try_from(scale).ok()?);
    }
    let mut missing: Vec<u32> = project_scales
        .iter()
        .copied()
        .filter(|s| !have.contains(s))
        .collect();
    missing.sort_unstable();
    missing.dedup();
    (!missing.is_empty()).then_some(missing)
}

/// A course whose print scale the layout of freemapper-print has no sheet for (`check`, ADR 0123).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayoutNote {
    pub course: String,
    pub scale: u32,
}

/// Where `LayoutNote` comes from, named in the report like the source of a rule.
pub const LAYOUT_NOTE_SOURCE: &str = "freemapper-courseplan ADR 0104";

/// The printable courses of `file` whose print scale the layout file of the event has no `[[layouts]]`
/// entry for. Nothing when print has not been run yet (no layout file) or the file has a shape
/// `scale_mismatch` does not know.
pub fn layout_notes(file: &ProjectFile, map_scale: u32) -> Vec<LayoutNote> {
    let Ok(toml_text) = std::fs::read_to_string(print_dir(&file.path).join(LAYOUT_FILE)) else {
        return Vec::new();
    };
    let courses: Vec<(String, u32)> = file
        .event
        .courses
        .iter()
        .filter(|c| {
            matches!(
                c.kind,
                CourseKind::Individual { .. } | CourseKind::Score { .. }
            )
        })
        .map(|c| (c.name.clone(), print_scale_of(c, map_scale)))
        .collect();
    let scales: Vec<u32> = courses.iter().map(|(_, s)| *s).collect();
    let Some(missing) = scale_mismatch(&scales, &toml_text) else {
        return Vec::new();
    };
    courses
        .into_iter()
        .filter(|(_, s)| missing.contains(s))
        .map(|(course, scale)| LayoutNote { course, scale })
        .collect()
}

/// Moves `freemapper-print.toml` in `print_dir` to `freemapper-print.toml.old`, replacing an older
/// `.old`. A missing file is not an error.
pub fn reset(print_dir: &Path) -> io::Result<()> {
    let file = print_dir.join(LAYOUT_FILE);
    if !file.exists() {
        return Ok(());
    }
    let old = print_dir.join(format!("{LAYOUT_FILE}.old"));
    if old.exists() {
        std::fs::remove_file(&old)?;
    }
    std::fs::rename(&file, &old)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn print_dir_drops_the_courseplan_suffix() {
        assert_eq!(
            print_dir(Path::new("/x/event.courseplan.toml")),
            Path::new("/x/event.print")
        );
        assert_eq!(
            print_dir(Path::new("/x/Sprint 2026.courseplan.toml")),
            Path::new("/x/Sprint 2026.print")
        );
    }

    const TOML: &str = "format = 1\n[[layouts]]\nid = \"a\"\nprint_scale = 4000\n[[layouts]]\nid = \"b\"\nprint_scale = 5000\n";

    #[test]
    fn scale_mismatch_names_the_missing_scales() {
        assert_eq!(scale_mismatch(&[4000, 5000], TOML), None);
        assert_eq!(
            scale_mismatch(&[4000, 7500, 7500, 10000], TOML),
            Some(vec![7500, 10000])
        );
        assert_eq!(
            scale_mismatch(&[5000], "format = 1\n[[layouts]]\nprint_scale = 4000\n"),
            Some(vec![5000])
        );
    }

    #[test]
    fn scale_mismatch_says_nothing_about_shapes_it_does_not_know() {
        assert_eq!(scale_mismatch(&[5000], "not toml ["), None);
        assert_eq!(scale_mismatch(&[5000], "format = 1\n"), None);
        assert_eq!(scale_mismatch(&[5000], "[[layouts]]\nid = \"a\"\n"), None);
        assert_eq!(scale_mismatch(&[5000], "layouts = 3\n"), None);
    }

    #[test]
    fn reset_moves_the_file_and_replaces_an_older_old() {
        let tmp = tempfile::tempdir().unwrap();
        std::fs::write(tmp.path().join(LAYOUT_FILE), "new").unwrap();
        std::fs::write(tmp.path().join("freemapper-print.toml.old"), "older").unwrap();
        reset(tmp.path()).unwrap();
        assert!(!tmp.path().join(LAYOUT_FILE).exists());
        assert_eq!(
            std::fs::read_to_string(tmp.path().join("freemapper-print.toml.old")).unwrap(),
            "new"
        );
        reset(tmp.path()).unwrap();
    }
}
