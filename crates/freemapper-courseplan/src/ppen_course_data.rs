// SPDX-License-Identifier: AGPL-3.0-or-later

//! Course data and partial flagging of a project linked to a `.ppen` before it could hold them.
//!
//! Such a project has the defaults where the file has values, and writing it would delete them. The
//! marker `sources.ppen_course_data` says that the project holds what the linked file has, so a default
//! is the user's removal. Without the marker, export and sync first adopt the file's values. The marker
//! is written only once the file has such values.

use std::collections::HashMap;

use freemapper_courseplan_model::{Course, CourseControl, CourseKind, Event, FlagPart, MapPoint};

use crate::map::MapKind;
use crate::omap::MapDocument;
use crate::ppen_import::{PpenImport, PpenImportError, import_ppen_as};

/// A value the project took over from the Purple Pen file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Adopted {
    pub course: String,
    /// "secondary title", "length", "load", "hide from reports", "first control number" or
    /// "partial flagging".
    pub field: &'static str,
}

/// Whether an individual course holds course data other than the defaults, or a flag part.
pub fn holds_course_data(courses: &[Course]) -> bool {
    courses.iter().any(|c| {
        let CourseKind::Individual { controls } = &c.kind else {
            return false;
        };
        c.secondary_title.is_some()
            || c.length_override_m.is_some()
            || c.load.is_some()
            || c.hide_from_reports
            || c.first_control_number != 1
            || c.start_flag_part.is_some()
            || controls.iter().any(|cc| cc.flag_part.is_some())
    })
}

/// [`adopt`] with the file `base`, the one the project is linked to.
///
/// # Errors
/// When `base` cannot be imported; a project that has the marker does not read it.
pub fn adopt_course_data(
    event: &mut Event,
    map: &MapDocument,
    kind: MapKind,
    base: &[u8],
) -> Result<Vec<Adopted>, PpenImportError> {
    if event.sources.ppen_course_data {
        return Ok(Vec::new());
    }
    Ok(adopt(event, &import_ppen_as(base, map, kind)?))
}

/// Gives every individual course of a project without the marker the values `file` has where the project
/// holds the default, and sets the marker when the file has any.
pub fn adopt(event: &mut Event, file: &PpenImport) -> Vec<Adopted> {
    if event.sources.ppen_course_data || !holds_course_data(&file.courses) {
        return Vec::new();
    }
    event.sources.ppen_course_data = true;
    // The file's names of the controls, as the project's.
    let by_id: HashMap<u32, &str> = event
        .controls
        .iter()
        .filter_map(|c| Some((c.ppen_id?, c.code.0.as_str())))
        .collect();
    let codes: HashMap<String, String> = file
        .controls
        .iter()
        .map(|c| {
            let mine = c.ppen_id.and_then(|id| by_id.get(&id));
            (
                c.code.0.clone(),
                mine.map_or_else(|| c.code.0.clone(), |m| (*m).to_owned()),
            )
        })
        .collect();
    let mut out = Vec::new();
    for course in &mut event.courses {
        let theirs = file
            .courses
            .iter()
            .find(|c| c.ppen_id.is_some() && c.ppen_id == course.ppen_id)
            .or_else(|| file.courses.iter().find(|c| c.name == course.name));
        if let Some(theirs) = theirs {
            adopt_course(course, theirs, &codes, &mut out);
        }
    }
    out
}

fn adopt_course(
    p: &mut Course,
    file: &Course,
    codes: &HashMap<String, String>,
    out: &mut Vec<Adopted>,
) {
    let CourseKind::Individual { controls } = &p.kind else {
        return;
    };
    // The controls of the chain; `None` stands for the start and the finish.
    let mine = chain(controls, |code| code.to_owned());
    let CourseKind::Individual {
        controls: file_controls,
    } = &file.kind
    else {
        return;
    };
    let theirs = chain(file_controls, |code| {
        codes.get(code).cloned().unwrap_or_else(|| code.to_owned())
    });

    let mut taken = |field| {
        out.push(Adopted {
            course: p.name.clone(),
            field,
        });
    };
    if p.secondary_title.is_none() && file.secondary_title.is_some() {
        p.secondary_title.clone_from(&file.secondary_title);
        taken("secondary title");
    }
    if p.length_override_m.is_none() && file.length_override_m.is_some() {
        p.length_override_m = file.length_override_m;
        taken("length");
    }
    if p.load.is_none() && file.load.is_some() {
        p.load = file.load;
        taken("load");
    }
    if !p.hide_from_reports && file.hide_from_reports {
        p.hide_from_reports = true;
        taken("hide from reports");
    }
    if p.first_control_number == 1 && file.first_control_number != 1 {
        p.first_control_number = file.first_control_number;
        taken("first control number");
    }

    let mut flagged = false;
    for k in 0..mine.len().saturating_sub(1) {
        // The same visit of the pair if the file has it there, else its first one.
        let pair = &mine[k..k + 2];
        let found = if theirs.get(k..k + 2) == Some(pair) {
            Some(k)
        } else {
            theirs.windows(2).position(|w| w == pair)
        };
        let Some(j) = found else {
            continue;
        };
        let (bends, part) = match j.checked_sub(1) {
            None => (&file.start_bends, file.start_flag_part),
            Some(i) => (&file_controls[i].bends, file_controls[i].flag_part),
        };
        let Some(part) = part else {
            continue;
        };
        let CourseKind::Individual { controls } = &mut p.kind else {
            return;
        };
        let (own, taped, slot) = match k.checked_sub(1) {
            None => (&p.start_bends, p.start_taped, &mut p.start_flag_part),
            Some(i) => {
                let cc = &mut controls[i];
                (&cc.bends, cc.taped, &mut cc.flag_part)
            }
        };
        if taped || slot.is_some() {
            continue;
        }
        if let Some(bend) = same_bend(own, bends, part) {
            *slot = Some(FlagPart { bend, ..part });
            flagged = true;
        }
    }
    if flagged {
        out.push(Adopted {
            course: p.name.clone(),
            field: "partial flagging",
        });
    }
}

fn chain(controls: &[CourseControl], name: impl Fn(&str) -> String) -> Vec<Option<String>> {
    std::iter::once(None)
        .chain(controls.iter().map(|c| Some(name(&c.code.0))))
        .chain(std::iter::once(None))
        .collect()
}

/// The bend of `own` that is the file's flagged one: the one at its point, else the one with its index
/// when both legs have as many bends.
fn same_bend(own: &[MapPoint], file: &[MapPoint], part: FlagPart) -> Option<u16> {
    let at = file.get(usize::from(part.bend))?;
    own.iter()
        .position(|b| (b.x - at.x).abs() < 0.0005 && (b.y - at.y).abs() < 0.0005)
        .and_then(|i| u16::try_from(i).ok())
        .or_else(|| (own.len() == file.len()).then_some(part.bend))
}
