// SPDX-License-Identifier: AGPL-3.0-or-later

//! Reports on the courses of an event: course summary, control cross-reference, leg lengths and
//! control and leg load. Courses hidden from reports are left out, as are team and relay courses,
//! which are not built yet. Terms follow `docs/glossary.md`.

use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

use freemapper_courseplan_model::{ControlCode, ControlKind, Course, CourseKind, Event};

use crate::course::{
    LegGeometry, control_numbers, course_legs, course_length_m, course_reported_length_m,
};
use crate::score::sheet::by_code;

/// One line of the course summary.
#[derive(Debug, Clone, PartialEq)]
pub struct CourseRow {
    pub name: String,
    pub score: bool,
    /// Control visits, crossing points not counted.
    pub controls: usize,
    /// The announced length (the override wins); `None` for a score course and for a course that
    /// cannot be built.
    pub length_m: Option<f64>,
    pub climb_m: Option<u32>,
    pub load: Option<u32>,
    pub classes: Vec<String>,
}

/// Which course visits which control, and at which numbers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrossReference {
    /// Course names, one column each.
    pub courses: Vec<String>,
    /// One row per control of the event, in code order, crossing points left out.
    pub rows: Vec<CrossRow>,
}

/// One control of the cross-reference.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrossRow {
    pub code: String,
    /// Per course of [`CrossReference::courses`]: the numbers printed at the visits of this
    /// control; `[0]` when a score course lists it; empty when the course does not visit it.
    pub visits: Vec<Vec<u32>>,
}

/// The measured leg lengths of one individual course.
#[derive(Debug, Clone, PartialEq)]
pub struct CourseLegRows {
    pub course: String,
    /// In running order, start and finish legs included; a crossing point does not end a leg.
    pub legs: Vec<LegRow>,
    pub min_m: Option<f64>,
    pub max_m: Option<f64>,
    pub mean_m: Option<f64>,
}

/// One leg with its measured length.
#[derive(Debug, Clone, PartialEq)]
pub struct LegRow {
    pub from: String,
    pub to: String,
    pub length_m: f64,
}

/// Expected runners per control and per leg; only those that at least one course uses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadReport {
    /// In code order, crossing points left out.
    pub controls: Vec<ControlLoad>,
    /// Directed legs of the individual courses, sorted by `from`, then `to`.
    pub legs: Vec<LegLoad>,
}

/// The load of one control.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ControlLoad {
    pub code: String,
    /// The courses that visit the control, each once.
    pub courses: Vec<String>,
    /// Sum of the known loads of these courses.
    pub load: u32,
    pub courses_without_load: usize,
}

/// The load of one leg from `from` to `to`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LegLoad {
    pub from: String,
    pub to: String,
    /// The courses that run the leg in this direction, each once.
    pub courses: Vec<String>,
    /// Sum of the known loads of these courses.
    pub load: u32,
    pub courses_without_load: usize,
}

/// The courses the reports cover: individual and score courses that are not hidden.
fn listed(event: &Event) -> impl Iterator<Item = &Course> {
    event.courses.iter().filter(|c| {
        !c.hide_from_reports
            && matches!(
                c.kind,
                CourseKind::Individual { .. } | CourseKind::Score { .. }
            )
    })
}

/// The codes the course names, once per visit.
fn visited(course: &Course) -> Vec<&ControlCode> {
    match &course.kind {
        CourseKind::Individual { controls } => controls.iter().map(|c| &c.code).collect(),
        CourseKind::Score { controls, .. } => controls.iter().map(|c| &c.code).collect(),
        CourseKind::Team { .. } | CourseKind::Relay { .. } => Vec::new(),
    }
}

fn crossing_points(event: &Event) -> HashSet<&ControlCode> {
    event
        .controls
        .iter()
        .filter(|c| c.kind == ControlKind::CrossingPoint)
        .map(|c| &c.code)
        .collect()
}

/// The controls of the event without crossing points, in code order.
fn numbered_codes(event: &Event) -> Vec<&ControlCode> {
    let mut codes: Vec<&ControlCode> = event
        .controls
        .iter()
        .filter(|c| c.kind != ControlKind::CrossingPoint)
        .map(|c| &c.code)
        .collect();
    codes.sort_by(|a, b| by_code(&a.0, &b.0));
    codes
}

/// The legs of the course; `None` for a score course and for a course that cannot be built. Unlike
/// [`course_legs`], a crossing point does not end a leg: it is a compulsory passage inside the leg
/// from the start or a control to the next control or the finish.
fn legs_of(event: &Event, course: &Course) -> Option<Vec<LegGeometry>> {
    let crossing = crossing_points(event);
    let mut legs: Vec<LegGeometry> = Vec::new();
    // Whether the last leg so far stops at a crossing point and so goes on.
    let mut open = false;
    for leg in course_legs(event, course).ok()? {
        let ends_at_crossing = crossing.iter().any(|code| code.0 == leg.to);
        match legs.last_mut() {
            Some(last) if open => {
                last.to = leg.to;
                last.length_mm += leg.length_mm;
                last.points.extend(leg.points.into_iter().skip(1));
            }
            _ => legs.push(leg),
        }
        open = ends_at_crossing;
    }
    Some(legs)
}

/// One row per listed course, in the order of the event.
#[must_use]
pub fn course_summary(event: &Event, map_scale: u32) -> Vec<CourseRow> {
    let crossing = crossing_points(event);
    listed(event)
        .map(|course| CourseRow {
            name: course.name.clone(),
            score: matches!(course.kind, CourseKind::Score { .. }),
            controls: visited(course)
                .into_iter()
                .filter(|code| !crossing.contains(code))
                .count(),
            // The override alone does not make a broken course measurable.
            length_m: course_length_m(event, course, map_scale)
                .and_then(|_| course_reported_length_m(event, course, map_scale))
                .ok(),
            climb_m: course.climb_m,
            load: course.load,
            classes: course.classes.clone(),
        })
        .collect()
}

/// The visits of `code` as the cross-reference shows them. `numbers` are the control numbers of
/// the course, one per visit; a score course has none.
fn visits(course: &Course, numbers: &[Option<u32>], code: &ControlCode) -> Vec<u32> {
    let codes = visited(course);
    if matches!(course.kind, CourseKind::Score { .. }) {
        return if codes.contains(&code) {
            vec![0]
        } else {
            Vec::new()
        };
    }
    codes
        .iter()
        .zip(numbers)
        .filter(|(c, _)| **c == code)
        .filter_map(|(_, number)| *number)
        .collect()
}

/// Every control of the event against every listed course.
#[must_use]
pub fn cross_reference(event: &Event) -> CrossReference {
    let courses: Vec<(&Course, Vec<Option<u32>>)> = listed(event)
        .map(|c| (c, control_numbers(event, c)))
        .collect();
    CrossReference {
        courses: courses.iter().map(|(c, _)| c.name.clone()).collect(),
        rows: numbered_codes(event)
            .into_iter()
            .map(|code| CrossRow {
                code: code.0.clone(),
                visits: courses
                    .iter()
                    .map(|(course, numbers)| visits(course, numbers, code))
                    .collect(),
            })
            .collect(),
    }
}

fn leg_rows(course: &Course, legs: &[LegGeometry], map_scale: u32) -> CourseLegRows {
    let rows: Vec<LegRow> = legs
        .iter()
        .map(|leg| LegRow {
            from: leg.from.clone(),
            to: leg.to.clone(),
            length_m: leg.length_mm * f64::from(map_scale) / 1000.0,
        })
        .collect();
    let lengths = || rows.iter().map(|r| r.length_m);
    let count = u32::try_from(rows.len()).unwrap_or(u32::MAX);
    CourseLegRows {
        course: course.name.clone(),
        min_m: lengths().reduce(f64::min),
        max_m: lengths().reduce(f64::max),
        mean_m: (count > 0).then(|| lengths().sum::<f64>() / f64::from(count)),
        legs: rows,
    }
}

/// The measured leg lengths of every listed individual course that can be built.
#[must_use]
pub fn leg_lengths(event: &Event, map_scale: u32) -> Vec<CourseLegRows> {
    listed(event)
        .filter_map(|c| legs_of(event, c).map(|legs| leg_rows(c, &legs, map_scale)))
        .collect()
}

/// The names of the courses, the sum of their known loads and how many have none.
fn tally(courses: &[&Course]) -> (Vec<String>, u32, usize) {
    (
        courses.iter().map(|c| c.name.clone()).collect(),
        courses
            .iter()
            .filter_map(|c| c.load)
            .fold(0, u32::saturating_add),
        courses.iter().filter(|c| c.load.is_none()).count(),
    )
}

fn control_loads(event: &Event) -> Vec<ControlLoad> {
    numbered_codes(event)
        .into_iter()
        .filter_map(|code| {
            let users: Vec<&Course> = listed(event)
                .filter(|c| visited(c).contains(&code))
                .collect();
            let (courses, load, courses_without_load) = tally(&users);
            (!users.is_empty()).then(|| ControlLoad {
                code: code.0.clone(),
                courses,
                load,
                courses_without_load,
            })
        })
        .collect()
}

fn by_ends(a: &(String, String), b: &(String, String)) -> Ordering {
    by_code(&a.0, &b.0).then_with(|| by_code(&a.1, &b.1))
}

fn leg_loads(event: &Event) -> Vec<LegLoad> {
    let mut users: HashMap<(String, String), Vec<&Course>> = HashMap::new();
    for course in listed(event) {
        let ends: HashSet<(String, String)> = legs_of(event, course)
            .unwrap_or_default()
            .into_iter()
            .map(|leg| (leg.from, leg.to))
            .collect();
        for key in ends {
            users.entry(key).or_default().push(course);
        }
    }
    let mut users: Vec<_> = users.into_iter().collect();
    users.sort_by(|a, b| by_ends(&a.0, &b.0));
    users
        .into_iter()
        .map(|((from, to), users)| {
            let (courses, load, courses_without_load) = tally(&users);
            LegLoad {
                from,
                to,
                courses,
                load,
                courses_without_load,
            }
        })
        .collect()
}

/// The load of every control and leg that a listed course uses.
#[must_use]
pub fn load_report(event: &Event) -> LoadReport {
    LoadReport {
        controls: control_loads(event),
        legs: leg_loads(event),
    }
}

#[cfg(test)]
mod tests;
