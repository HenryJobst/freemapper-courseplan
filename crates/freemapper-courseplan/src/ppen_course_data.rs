// SPDX-License-Identifier: AGPL-3.0-or-later

//! Course data, partial flagging, gaps and descriptions of a project linked to a `.ppen` before it could
//! hold them.
//!
//! Such a project has the defaults where the file has values, and writing it would delete them. The
//! marker `sources.ppen_course_data` says that the project holds what the linked file has, so a default
//! is the user's removal. Without the marker, export and sync first adopt the file's values. The marker
//! is written only once the file has such values.
//!
//! Gaps in circles and legs are older than the marker: a version that had them left none. So a project
//! without the marker that holds any gap keeps its own, removals included, and a note names the file's
//! gaps it does not have; one that holds none takes the file's.
//!
//! The text of column F and the descriptions of starts and finishes are older than the marker too, and
//! follow the same rule, apart from the gaps: a project that holds any of them keeps its own.
//!
//! The texts of the description sheet and the description settings (ADR 0134) have a marker of their own,
//! `sources.ppen_extras`, level 1. Below it a project takes over what the file has and the project lacks,
//! value by value, and the level is raised once the file or the project holds any of it. The punch patterns
//! and the punch card (ADR 0135) are level 2. The levels are bits of the marker (1 texts, 2 punch, 3 both), so
//! that taking over the punch of a file that has no texts does not claim the texts: a text added in Purple Pen
//! later is still taken over before a write can delete it. The appearance (ADR 0136) is bit 4 of the marker,
//! and a file that only has Purple Pen's empty `course-appearance` does not raise it.

use std::collections::{HashMap, HashSet};

use freemapper_courseplan_model::{Appearance, AppearanceField};
use freemapper_courseplan_model::{
    CircleGap, Control, ControlDescription, ControlKind, Course, CourseControl, CourseKind,
    DescriptionSettings, Event, FlagPart, MapPoint, NumberPlacement, PunchCard, SheetText,
    SpecialObject,
};

use crate::map::MapKind;
use crate::omap::MapDocument;
use crate::ppen_export::ExportNote;
use crate::ppen_import::{PpenImport, PpenImportError, Widths, import_ppen_as, import_with};

/// Whether there is a text of column F, a description of a start or finish, or an individual course
/// with course data other than the defaults, a flag part or a gap.
pub fn holds_course_data(
    controls: &[Control],
    specials: &[SpecialObject],
    courses: &[Course],
) -> bool {
    holds_descriptions(controls, specials)
        || holds_gaps(courses)
        || courses.iter().any(|c| {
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

/// Gives every individual course of a project without the marker the values the file `base`, the one the
/// project is linked to, has where the project holds the default, and sets the marker when the file has
/// any. Returns the notes: what was taken over and what could not be.
///
/// # Errors
/// When `base` cannot be imported; a project that has the marker does not read it.
pub fn adopt_course_data(
    event: &mut Event,
    map: &MapDocument,
    kind: MapKind,
    base: &[u8],
) -> Result<Vec<ExportNote>, PpenImportError> {
    let wants_course_data = !event.sources.ppen_course_data;
    let wants_texts = event.sources.ppen_extras & SHEET_TEXT_LEVEL == 0;
    let wants_punch = event.sources.ppen_extras & PUNCH_LEVEL == 0;
    let wants_appearance = event.sources.ppen_extras & APPEARANCE_LEVEL == 0;
    if !wants_course_data && !wants_texts && !wants_punch && !wants_appearance {
        return Ok(Vec::new());
    }
    let file = import_ppen_as(base, map, kind)?;
    let mut notes = Vec::new();
    if wants_course_data {
        let old = import_with(base, map, kind, Widths::Sequence)?;
        notes = adopt(event, &file, &old);
    }
    if wants_texts {
        notes.extend(adopt_texts(event, &file));
    }
    if wants_punch {
        notes.extend(adopt_punch(event, &file));
    }
    if wants_appearance {
        notes.extend(adopt_appearance(event, &file));
    }
    Ok(notes)
}

/// The level of `sources.ppen_extras` that stands for the texts of the description sheet and the description
/// settings.
pub const SHEET_TEXT_LEVEL: u32 = 1;

/// The level of `sources.ppen_extras` that stands for the punch patterns and the punch card (ADR 0135).
pub const PUNCH_LEVEL: u32 = 2;

/// The level of `sources.ppen_extras` that stands for the appearance (ADR 0136).
pub const APPEARANCE_LEVEL: u32 = 4;

/// Whether there is an appearance value.
pub fn holds_appearance(appearance: Option<&Appearance>) -> bool {
    appearance.is_some_and(|a| !a.is_empty())
}

/// Whether there is a punch pattern or a punch card.
pub fn holds_punch(controls: &[Control], card: Option<&PunchCard>) -> bool {
    card.is_some() || controls.iter().any(|c| c.punch.is_some())
}

/// The levels of `sources.ppen_extras` for what an event holds: [`SHEET_TEXT_LEVEL`] for texts and
/// description settings, [`PUNCH_LEVEL`] for punch patterns and the punch card.
pub fn levels_held(
    controls: &[Control],
    specials: &[SpecialObject],
    courses: &[Course],
    descriptions: Option<&DescriptionSettings>,
    card: Option<&PunchCard>,
    appearance: Option<&Appearance>,
) -> u32 {
    let texts = holds_sheet_texts(controls, specials, courses, descriptions);
    let punch = holds_punch(controls, card);
    (if texts { SHEET_TEXT_LEVEL } else { 0 })
        | (if punch { PUNCH_LEVEL } else { 0 })
        | (if holds_appearance(appearance) {
            APPEARANCE_LEVEL
        } else {
            0
        })
}

/// Gives the project the appearance values the file has where the project has none, value by value, and raises
/// the level when the file or the project holds any. The project's own value always wins.
fn adopt_appearance(event: &mut Event, file: &PpenImport) -> Vec<ExportNote> {
    if !holds_appearance(file.appearance.as_ref()) && !holds_appearance(event.appearance.as_ref()) {
        return Vec::new();
    }
    event.sources.ppen_extras |= APPEARANCE_LEVEL;
    let Some(theirs) = &file.appearance else {
        return Vec::new();
    };
    let before = event.appearance.clone();
    let mine = event.appearance.get_or_insert_with(Appearance::default);
    for field in AppearanceField::ALL {
        if mine.text(field).is_none() {
            mine.set_text(field, theirs.text(field).as_deref());
        }
    }
    if *mine == Appearance::default() {
        event.appearance = None;
    }
    if event.appearance != before {
        vec![ExportNote::SheetTextAdopted {
            owner: String::new(),
            what: "appearance",
        }]
    } else {
        Vec::new()
    }
}

/// Gives the project the punch patterns and the punch card the file has where the project has none, and
/// raises the level when the file or the project holds any. The project's own value always wins.
fn adopt_punch(event: &mut Event, file: &PpenImport) -> Vec<ExportNote> {
    let file_holds = holds_punch(&file.controls, file.punch_card.as_ref());
    let project_holds = holds_punch(&event.controls, event.punch_card.as_ref());
    if !file_holds && !project_holds {
        return Vec::new();
    }
    event.sources.ppen_extras |= PUNCH_LEVEL;
    let mut out = Vec::new();
    let codes = project_codes(event, file);
    for theirs in &file.controls {
        let code = codes.get(&theirs.code.0).unwrap_or(&theirs.code.0);
        if let Some(mine) = event.controls.iter_mut().find(|c| &c.code.0 == code)
            && mine.punch.is_none()
            && theirs.punch.is_some()
        {
            mine.punch.clone_from(&theirs.punch);
            out.push(ExportNote::SheetTextAdopted {
                owner: mine.code.0.clone(),
                what: "punch pattern",
            });
        }
    }
    if let Some(theirs) = &file.punch_card {
        let before = event.punch_card.clone();
        let mine = event.punch_card.get_or_insert_with(PunchCard::default);
        mine.rows = mine.rows.or(theirs.rows);
        mine.columns = mine.columns.or(theirs.columns);
        mine.left_to_right = mine.left_to_right.or(theirs.left_to_right);
        mine.top_to_bottom = mine.top_to_bottom.or(theirs.top_to_bottom);
        if event.punch_card != before {
            out.push(ExportNote::SheetTextAdopted {
                owner: String::new(),
                what: "punch card",
            });
        }
    }
    out
}

/// Whether there is a text of the description sheet or a custom symbol text. The standard and the language of
/// the descriptions do not count: a `None` leaves what the file has, so nothing of them can be deleted.
pub fn holds_sheet_texts(
    controls: &[Control],
    specials: &[SpecialObject],
    courses: &[Course],
    descriptions: Option<&DescriptionSettings>,
) -> bool {
    controls.iter().any(|c| !c.sheet.is_empty())
        || specials.iter().any(|s| match s {
            SpecialObject::Start { sheet, .. } | SpecialObject::Finish { sheet, .. } => {
                !sheet.is_empty()
            }
            _ => false,
        })
        || courses.iter().any(|c| match &c.kind {
            CourseKind::Individual { controls } => controls
                .iter()
                .any(|cc| cc.sheet_before.is_some() || cc.sheet_after.is_some()),
            _ => false,
        })
        || descriptions.is_some_and(|d| !d.symbols.is_empty())
}

/// Gives the project the texts and settings the file has where the project has none, and raises the level
/// when the file or the project holds any. The project's own value always wins.
fn adopt_texts(event: &mut Event, file: &PpenImport) -> Vec<ExportNote> {
    let file_holds = holds_sheet_texts(
        &file.controls,
        &file.specials,
        &file.courses,
        file.descriptions.as_ref(),
    );
    let project_holds = holds_sheet_texts(
        &event.controls,
        &event.specials,
        &event.courses,
        event.descriptions.as_ref(),
    );
    if !file_holds && !project_holds {
        return Vec::new();
    }
    event.sources.ppen_extras |= SHEET_TEXT_LEVEL;
    let mut out = Vec::new();
    let codes = project_codes(event, file);
    for theirs in &file.controls {
        let code = codes.get(&theirs.code.0).unwrap_or(&theirs.code.0);
        if let Some(mine) = event.controls.iter_mut().find(|c| &c.code.0 == code) {
            let owner = mine.code.0.clone();
            adopt_sheet(&mut mine.sheet, &theirs.sheet, &owner, &mut out);
        }
    }
    for theirs in &file.specials {
        let (SpecialObject::Start {
            sheet: file_sheet, ..
        }
        | SpecialObject::Finish {
            sheet: file_sheet, ..
        }) = theirs
        else {
            continue;
        };
        let kind = std::mem::discriminant(theirs);
        let found = event
            .specials
            .iter()
            .position(|s| {
                std::mem::discriminant(s) == kind
                    && s.ppen_id().is_some()
                    && s.ppen_id() == theirs.ppen_id()
            })
            .or_else(|| {
                event
                    .specials
                    .iter()
                    .position(|s| std::mem::discriminant(s) == kind && s.id() == theirs.id())
            });
        if let Some(i) = found
            && let SpecialObject::Start { sheet, id, .. } | SpecialObject::Finish { sheet, id, .. } =
                &mut event.specials[i]
        {
            let owner = id.clone();
            adopt_sheet(sheet, file_sheet, &owner, &mut out);
        }
    }
    for p in &mut event.courses {
        let found = file
            .courses
            .iter()
            .find(|c| c.ppen_id.is_some() && c.ppen_id == p.ppen_id)
            .or_else(|| file.courses.iter().find(|c| c.name == p.name));
        let (Some(theirs), CourseKind::Individual { controls }) = (found, &mut p.kind) else {
            continue;
        };
        let CourseKind::Individual { controls: theirs } = &theirs.kind else {
            continue;
        };
        // A visit is the n-th visit of its control, as in sync, so a control put in or taken out of the
        // course does not move the lines of the others.
        let mut file_visits: HashMap<(String, usize), &CourseControl> = HashMap::new();
        let mut seen: HashMap<String, usize> = HashMap::new();
        for file in theirs {
            let code = codes.get(&file.code.0).unwrap_or(&file.code.0).clone();
            let n = seen.entry(code.clone()).or_insert(0);
            *n += 1;
            file_visits.insert((code, *n), file);
        }
        let mut mine_seen: HashMap<String, usize> = HashMap::new();
        for mine in controls.iter_mut() {
            let n = mine_seen.entry(mine.code.0.clone()).or_insert(0);
            *n += 1;
            let Some(file) = file_visits.get(&(mine.code.0.clone(), *n)) else {
                continue;
            };
            for (own, theirs, what) in [
                (&mut mine.sheet_before, &file.sheet_before, "line before"),
                (&mut mine.sheet_after, &file.sheet_after, "line after"),
            ] {
                if own.is_none() && theirs.is_some() {
                    own.clone_from(theirs);
                    out.push(ExportNote::SheetTextAdopted {
                        owner: p.name.clone(),
                        what,
                    });
                }
            }
        }
    }
    if let Some(theirs) = &file.descriptions {
        let mine = event
            .descriptions
            .get_or_insert_with(DescriptionSettings::default);
        if mine.standard.is_none() && theirs.standard.is_some() {
            mine.standard = theirs.standard;
            out.push(ExportNote::SheetTextAdopted {
                owner: String::new(),
                what: "standard",
            });
        }
        if mine.language.is_none() && theirs.language.is_some() {
            mine.language.clone_from(&theirs.language);
            out.push(ExportNote::SheetTextAdopted {
                owner: String::new(),
                what: "language",
            });
        }
        for symbol in &theirs.symbols {
            if !mine.symbols.iter().any(|s| s.symbol == symbol.symbol) {
                mine.symbols.push(symbol.clone());
                out.push(ExportNote::SheetTextAdopted {
                    owner: symbol.symbol.clone(),
                    what: "symbol text",
                });
            }
        }
        if mine.is_empty() {
            event.descriptions = None;
        }
    }
    out
}

/// Takes the texts of `file` where `own` has none.
fn adopt_sheet(own: &mut SheetText, file: &SheetText, owner: &str, out: &mut Vec<ExportNote>) {
    for (mine, theirs, what) in [
        (&mut own.text, &file.text, "text"),
        (&mut own.before, &file.before, "line before"),
        (&mut own.after, &file.after, "line after"),
    ] {
        if mine.is_none() && theirs.is_some() {
            mine.clone_from(theirs);
            out.push(ExportNote::SheetTextAdopted {
                owner: owner.to_owned(),
                what,
            });
        }
    }
}

/// Whether an individual course holds a gap in a circle or a leg.
fn holds_gaps(courses: &[Course]) -> bool {
    courses.iter().any(|c| {
        let CourseKind::Individual { controls } = &c.kind else {
            return false;
        };
        !c.start_leg_gaps.is_empty()
            || !c.finish_circle_gaps.is_empty()
            || controls
                .iter()
                .any(|cc| !cc.circle_gaps.is_empty() || !cc.leg_gaps.is_empty())
    })
}

/// The description of a start or finish, if it says anything: Purple Pen needs a symbol for every finish
/// and the writer gives one without a description the default 14.3 (IOF 16.3), which every file therefore
/// has and no project can lose.
fn described(special: &SpecialObject) -> Option<&ControlDescription> {
    let default_finish = ControlDescription {
        c: Some("16.3".to_owned()),
        ..ControlDescription::default()
    };
    let finish = matches!(special, SpecialObject::Finish { .. });
    special
        .description()
        .filter(|d| !d.is_empty() && !(finish && **d == default_finish))
}

/// Whether a control has a text of column F, or a start or finish a description.
fn holds_descriptions(controls: &[Control], specials: &[SpecialObject]) -> bool {
    controls.iter().any(|c| c.description.f_text.is_some())
        || specials.iter().any(|s| described(s).is_some())
}

/// [`adopt_course_data`] with the file as this version reads it (`file`) and with the number widths of a
/// version before first control numbers (`old`).
fn adopt(event: &mut Event, file: &PpenImport, old: &PpenImport) -> Vec<ExportNote> {
    if !holds_course_data(&file.controls, &file.specials, &file.courses) {
        return Vec::new();
    }
    event.sources.ppen_course_data = true;
    // Evaluated before anything is taken over: see the module on gaps and descriptions.
    let take_gaps = !holds_gaps(&event.courses);
    let take_descriptions = !holds_descriptions(&event.controls, &event.specials);
    let codes = project_codes(event, file);
    let mut out = Vec::new();
    // Courses that took over a first number, by project and file index.
    let mut renumbered = Vec::new();
    for (i, course) in event.courses.iter_mut().enumerate() {
        let found = file
            .courses
            .iter()
            .position(|c| c.ppen_id.is_some() && c.ppen_id == course.ppen_id)
            .or_else(|| file.courses.iter().position(|c| c.name == course.name));
        if let Some(j) = found {
            let first = course.first_control_number;
            adopt_course(course, &file.courses[j], &codes, &mut out);
            if take_gaps {
                adopt_gaps(course, &file.courses[j], &codes, &mut out);
            } else {
                removed_gaps(course, &file.courses[j], &codes, &mut out);
            }
            if course.first_control_number != first {
                renumbered.push((i, j));
            }
        }
    }
    keep_placements(event, file, old, &codes, &renumbered);
    adopt_descriptions(event, file, &codes, take_descriptions, &mut out);
    out
}

/// With `take`, gives the project the file's texts of column F and descriptions of starts and finishes;
/// otherwise names those of the file it lacks.
fn adopt_descriptions(
    event: &mut Event,
    file: &PpenImport,
    codes: &HashMap<String, String>,
    take: bool,
    out: &mut Vec<ExportNote>,
) {
    let mut note = |control: &str, field| {
        let control = control.to_owned();
        out.push(if take {
            ExportNote::DescriptionAdopted { control, field }
        } else {
            ExportNote::DescriptionRemoved { control, field }
        });
    };
    for theirs in &file.controls {
        let Some(text) = &theirs.description.f_text else {
            continue;
        };
        let code = codes.get(&theirs.code.0).unwrap_or(&theirs.code.0);
        // A crossing point takes no text.
        let Some(mine) = event
            .controls
            .iter_mut()
            .find(|c| &c.code.0 == code && c.kind == ControlKind::Control)
        else {
            continue;
        };
        if mine.description.f_text.is_none() {
            if take {
                mine.description.f_text = Some(text.clone());
            }
            note(&mine.code.0, "column text");
        }
    }
    for theirs in &file.specials {
        let Some(description) = described(theirs) else {
            continue;
        };
        // By Purple Pen id, else by the special object's id, and a start only with a start.
        let kind = std::mem::discriminant(theirs);
        let same_kind = |s: &&SpecialObject| std::mem::discriminant(*s) == kind;
        let found = event
            .specials
            .iter()
            .filter(same_kind)
            .position(|s| s.ppen_id().is_some() && s.ppen_id() == theirs.ppen_id())
            .or_else(|| {
                event
                    .specials
                    .iter()
                    .filter(same_kind)
                    .position(|s| s.id() == theirs.id())
            });
        let Some(mine) = found.and_then(|i| {
            event
                .specials
                .iter_mut()
                .filter(|s| std::mem::discriminant(&**s) == kind)
                .nth(i)
        }) else {
            continue;
        };
        let id = mine.id().to_owned();
        let Some(own) = mine.description_mut() else {
            continue;
        };
        if lacks_column(own, description) {
            if take {
                own.clone_from(description);
            }
            note(&id, "description");
        }
    }
}

/// Whether `file` fills a column, or has a text, where `own` has none.
fn lacks_column(own: &ControlDescription, file: &ControlDescription) -> bool {
    let columns = |d: &ControlDescription| {
        [&d.c, &d.d, &d.e, &d.f, &d.g, &d.h, &d.f_text].map(Option::is_some)
    };
    columns(own)
        .into_iter()
        .zip(columns(file))
        .any(|(mine, theirs)| theirs && !mine)
}

/// The file's names of the controls, as the project's.
fn project_codes(event: &Event, file: &PpenImport) -> HashMap<String, String> {
    let by_id: HashMap<u32, &str> = event
        .controls
        .iter()
        .filter_map(|c| Some((c.ppen_id?, c.code.0.as_str())))
        .collect();
    file.controls
        .iter()
        .map(|c| {
            let mine = c.ppen_id.and_then(|id| by_id.get(&id));
            (
                c.code.0.clone(),
                mine.map_or_else(|| c.code.0.clone(), |m| (*m).to_owned()),
            )
        })
        .collect()
}

/// A number's offset in the file is read as a placement with the width of the number printed. A version
/// without first control numbers read it with the width of the sequence number: where the project still
/// has that placement, it takes the file's, so that the number stays where the file has it.
fn keep_placements(
    event: &mut Event,
    file: &PpenImport,
    old: &PpenImport,
    codes: &HashMap<String, String>,
    renumbered: &[(usize, usize)],
) {
    let central: HashMap<String, Option<NumberPlacement>> = event
        .controls
        .iter()
        .map(|c| (c.code.0.clone(), c.number.clone()))
        .collect();
    let shown_in = |import: &PpenImport, course: usize, stop: usize| {
        let CourseKind::Individual { controls } = &import.courses[course].kind else {
            return None;
        };
        let cc = &controls[stop];
        let control = import.controls.iter().find(|c| c.code == cc.code);
        cc.number
            .clone()
            .or_else(|| control.and_then(|c| c.number.clone()))
    };
    let mut changed = HashSet::new();
    for &(i, j) in renumbered {
        let CourseKind::Individual {
            controls: file_controls,
        } = &file.courses[j].kind
        else {
            continue;
        };
        let CourseKind::Individual { controls } = &mut event.courses[i].kind else {
            continue;
        };
        let mut visits: HashMap<String, usize> = HashMap::new();
        for cc in controls {
            let visit = visits.entry(cc.code.0.clone()).or_insert(0);
            let stop = file_controls
                .iter()
                .enumerate()
                .filter(|(_, f)| codes.get(&f.code.0) == Some(&cc.code.0))
                .nth(*visit)
                .map(|(k, _)| k);
            *visit += 1;
            let Some(k) = stop else {
                continue;
            };
            let mine = cc
                .number
                .clone()
                .or_else(|| central.get(&cc.code.0).cloned().flatten());
            let (was, is) = (shown_in(old, j, k), shown_in(file, j, k));
            if mine == was && was != is {
                cc.number = is;
                changed.insert(cc.code.0.clone());
            }
        }
    }
    // One placement for every stop of a control is the control's own.
    for control in &mut event.controls {
        if !changed.contains(&control.code.0) {
            continue;
        }
        let mut shown = event.courses.iter().filter_map(|c| match &c.kind {
            CourseKind::Individual { controls } => Some(controls),
            _ => None,
        });
        let all: Vec<Option<NumberPlacement>> = shown
            .by_ref()
            .flatten()
            .filter(|cc| cc.code == control.code)
            .map(|cc| cc.number.clone().or_else(|| control.number.clone()))
            .collect();
        let Some(first) = all.first().cloned().flatten() else {
            continue;
        };
        if all.iter().any(|p| p.as_ref() != Some(&first)) {
            continue;
        }
        control.number = Some(first);
        for course in &mut event.courses {
            if let CourseKind::Individual { controls } = &mut course.kind {
                for cc in controls.iter_mut().filter(|cc| cc.code == control.code) {
                    cc.number = None;
                }
            }
        }
    }
}

fn adopt_course(
    p: &mut Course,
    file: &Course,
    codes: &HashMap<String, String>,
    out: &mut Vec<ExportNote>,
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
        out.push(ExportNote::CourseDataAdopted {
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
        let Some(j) = same_leg(&mine, &theirs, k) else {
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
        } else {
            let name = |stop: &Option<String>, end: &str| stop.clone().unwrap_or(end.to_owned());
            out.push(ExportNote::PartialFlaggingDropped {
                course: p.name.clone(),
                from: name(&mine[k], &p.start),
                to: name(&mine[k + 1], &p.finish),
            });
        }
    }
    if flagged {
        out.push(ExportNote::CourseDataAdopted {
            course: p.name.clone(),
            field: "partial flagging",
        });
    }
}

/// Takes the file's circle and leg gaps over into a project course that has none.
fn adopt_gaps(
    p: &mut Course,
    file: &Course,
    codes: &HashMap<String, String>,
    out: &mut Vec<ExportNote>,
) {
    let CourseKind::Individual {
        controls: file_controls,
    } = &file.kind
    else {
        return;
    };
    let theirs = chain(file_controls, |code| {
        codes.get(code).cloned().unwrap_or_else(|| code.to_owned())
    });
    let CourseKind::Individual { controls } = &mut p.kind else {
        return;
    };
    let mine = chain(controls, |code| code.to_owned());
    let mut circles = false;
    let mut legs = false;
    let mut dropped = Vec::new();

    // Circle gaps go by the visit of a control.
    let mut visits: HashMap<String, usize> = HashMap::new();
    for cc in controls.iter_mut() {
        let visit = visits.entry(cc.code.0.clone()).or_insert(0);
        let found = file_controls
            .iter()
            .filter(|f| codes.get(&f.code.0) == Some(&cc.code.0))
            .nth(*visit);
        *visit += 1;
        if let Some(f) = found
            && !f.circle_gaps.is_empty()
        {
            cc.circle_gaps.clone_from(&f.circle_gaps);
            circles = true;
        }
    }
    if !file.finish_circle_gaps.is_empty() {
        p.finish_circle_gaps.clone_from(&file.finish_circle_gaps);
        circles = true;
    }

    // Leg gaps lie along the leg, so they need the file's bends.
    for k in 0..mine.len().saturating_sub(1) {
        let Some(j) = same_leg(&mine, &theirs, k) else {
            continue;
        };
        let (bends, gaps) = match j.checked_sub(1) {
            None => (&file.start_bends, &file.start_leg_gaps),
            Some(i) => (&file_controls[i].bends, &file_controls[i].leg_gaps),
        };
        if gaps.is_empty() {
            continue;
        }
        let (own, slot) = match k.checked_sub(1) {
            None => (&p.start_bends, &mut p.start_leg_gaps),
            Some(i) => {
                let cc = &mut controls[i];
                (&cc.bends, &mut cc.leg_gaps)
            }
        };
        if own.len() == bends.len() && own.iter().zip(bends).all(|(a, b)| same_point(a, b)) {
            slot.clone_from(gaps);
            legs = true;
        } else {
            let name = |stop: &Option<String>, end: &str| stop.clone().unwrap_or(end.to_owned());
            dropped.push(ExportNote::LegGapsDropped {
                course: p.name.clone(),
                from: name(&mine[k], &p.start),
                to: name(&mine[k + 1], &p.finish),
            });
        }
    }
    for (taken, field) in [(circles, "circle gaps"), (legs, "leg gaps")] {
        if taken {
            out.push(ExportNote::CourseDataAdopted {
                course: p.name.clone(),
                field,
            });
        }
    }
    out.append(&mut dropped);
}

/// Names the gaps of the file that a project course keeping its own does not have: writing the course
/// removes them.
fn removed_gaps(
    p: &Course,
    file: &Course,
    codes: &HashMap<String, String>,
    out: &mut Vec<ExportNote>,
) {
    let (
        CourseKind::Individual { controls },
        CourseKind::Individual {
            controls: file_controls,
        },
    ) = (&p.kind, &file.kind)
    else {
        return;
    };
    let mine = chain(controls, |code| code.to_owned());
    let theirs = chain(file_controls, |code| {
        codes.get(code).cloned().unwrap_or_else(|| code.to_owned())
    });
    let close = |a: f64, b: f64| (a - b).abs() < 0.01;
    let lacks_circle = |own: &[CircleGap], file: &[CircleGap]| {
        file.iter().any(|f| {
            !own.iter()
                .any(|o| close(o.start, f.start) && close(o.end, f.end))
        })
    };
    let mut named = HashSet::new();
    let mut circle = |control: &str, out: &mut Vec<ExportNote>| {
        if named.insert(control.to_owned()) {
            out.push(ExportNote::CircleGapsRemoved {
                course: p.name.clone(),
                control: control.to_owned(),
            });
        }
    };
    let mut visits: HashMap<&str, usize> = HashMap::new();
    for cc in controls {
        let visit = visits.entry(cc.code.0.as_str()).or_insert(0);
        let found = file_controls
            .iter()
            .filter(|f| codes.get(&f.code.0) == Some(&cc.code.0))
            .nth(*visit);
        *visit += 1;
        if found.is_some_and(|f| lacks_circle(&cc.circle_gaps, &f.circle_gaps)) {
            circle(&cc.code.0, out);
        }
    }
    if lacks_circle(&p.finish_circle_gaps, &file.finish_circle_gaps) {
        circle(&p.finish, out);
    }
    for k in 0..mine.len().saturating_sub(1) {
        let Some(j) = same_leg(&mine, &theirs, k) else {
            continue;
        };
        let theirs = match j.checked_sub(1) {
            None => &file.start_leg_gaps,
            Some(i) => &file_controls[i].leg_gaps,
        };
        let own = match k.checked_sub(1) {
            None => &p.start_leg_gaps,
            Some(i) => &controls[i].leg_gaps,
        };
        let lacks = theirs.iter().any(|f| {
            !own.iter()
                .any(|o| close(o.from, f.from) && close(o.to, f.to))
        });
        if lacks {
            let name = |stop: &Option<String>, end: &str| stop.clone().unwrap_or(end.to_owned());
            out.push(ExportNote::LegGapsRemoved {
                course: p.name.clone(),
                from: name(&mine[k], &p.start),
                to: name(&mine[k + 1], &p.finish),
            });
        }
    }
}

/// The leg of the file's chain `theirs` that is leg `k` of `mine`: the same visit of the pair of stops if
/// the file has it there, else its first one.
fn same_leg(mine: &[Option<String>], theirs: &[Option<String>], k: usize) -> Option<usize> {
    let pair = &mine[k..k + 2];
    if theirs.get(k..k + 2) == Some(pair) {
        Some(k)
    } else {
        theirs.windows(2).position(|w| w == pair)
    }
}

fn same_point(a: &MapPoint, b: &MapPoint) -> bool {
    (a.x - b.x).abs() < 0.0005 && (a.y - b.y).abs() < 0.0005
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
        .position(|b| same_point(b, at))
        .and_then(|i| u16::try_from(i).ok())
        .or_else(|| (own.len() == file.len()).then_some(part.bend))
}

/// A flag part a course took over from another course on the same leg: course name, leg (0 is the one
/// from the start) and the part.
pub(crate) type Inherited = (String, usize, FlagPart);

/// A leg by the names of its stops, with its bends.
struct LegRef<'a> {
    from: &'a str,
    to: &'a str,
    bends: &'a [MapPoint],
    taped: bool,
    part: Option<FlagPart>,
}

fn legs(course: &Course) -> Vec<LegRef<'_>> {
    let CourseKind::Individual { controls } = &course.kind else {
        return Vec::new();
    };
    (0..=controls.len())
        .map(|k| {
            let before = k.checked_sub(1).map(|i| &controls[i]);
            LegRef {
                from: before.map_or(course.start.as_str(), |c| c.code.0.as_str()),
                to: controls
                    .get(k)
                    .map_or(course.finish.as_str(), |c| c.code.0.as_str()),
                bends: before.map_or(&course.start_bends, |c| &c.bends),
                taped: before.map_or(course.start_taped, |c| c.taped),
                part: before.map_or(course.start_flag_part, |c| c.flag_part),
            }
        })
        .collect()
}

/// Purple Pen keeps one leg per pair of controls, so a course that is not in the file yet gets the flag
/// part of a leg it shares: that of a course of the file, else of another course of the project, else of
/// a course only the file holds. Returns the parts it set; `file` is `None` for a new file.
pub(crate) fn inherit_flag_parts(
    event: &mut Event,
    file: Option<&PpenImport>,
    linked: bool,
) -> Vec<Inherited> {
    let counterpart = |course: &Course, other: &Course| {
        (linked && other.ppen_id.is_some() && other.ppen_id == course.ppen_id)
            || other.name == course.name
    };
    let in_file: Vec<bool> = event
        .courses
        .iter()
        .map(|c| file.is_some_and(|f| f.courses.iter().any(|o| counterpart(c, o))))
        .collect();
    // The file's courses the project no longer holds, with their stops as the project names them.
    let codes = file.map(|f| project_codes(event, f)).unwrap_or_default();
    let only_file: Vec<Course> = file
        .iter()
        .flat_map(|f| &f.courses)
        .filter(|o| !event.courses.iter().any(|c| counterpart(c, o)))
        .map(|o| {
            let mut o = o.clone();
            if let CourseKind::Individual { controls } = &mut o.kind {
                for cc in controls {
                    if let Some(mine) = codes.get(&cc.code.0) {
                        cc.code.0.clone_from(mine);
                    }
                }
            }
            o
        })
        .collect();

    let mut found = Vec::new();
    for (i, course) in event.courses.iter().enumerate() {
        if in_file[i] {
            continue;
        }
        for (k, leg) in legs(course).into_iter().enumerate() {
            if leg.taped || leg.part.is_some() {
                continue;
            }
            let same = |o: &LegRef<'_>| {
                o.from == leg.from && o.to == leg.to && o.bends == leg.bends && !o.taped
            };
            let held = event
                .courses
                .iter()
                .zip(&in_file)
                .filter(|(_, held)| **held)
                .find_map(|(c, _)| legs(c).into_iter().find(same));
            let part = match held {
                Some(held) => held.part,
                None => event
                    .courses
                    .iter()
                    .chain(&only_file)
                    .flat_map(legs)
                    .filter(same)
                    .find_map(|o| o.part),
            };
            if let Some(part) = part {
                found.push((course.name.clone(), k, part));
            }
        }
    }
    set_flag_parts(event, &found);
    found
}

/// Puts the parts [`inherit_flag_parts`] found into the courses.
pub(crate) fn set_flag_parts(event: &mut Event, parts: &[Inherited]) {
    for (name, k, part) in parts {
        let Some(course) = event.courses.iter_mut().find(|c| &c.name == name) else {
            continue;
        };
        match k.checked_sub(1) {
            None => course.start_flag_part = Some(*part),
            Some(i) => {
                if let CourseKind::Individual { controls } = &mut course.kind
                    && let Some(cc) = controls.get_mut(i)
                {
                    cc.flag_part = Some(*part);
                }
            }
        }
    }
}
