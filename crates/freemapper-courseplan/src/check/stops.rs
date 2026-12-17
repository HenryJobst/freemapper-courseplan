// SPDX-License-Identifier: AGPL-3.0-or-later

//! The stops of a course as the checks see them: start, controls, crossing points and finish,
//! with their position and kind, from the legs of `CourseContext`.

use std::collections::HashSet;

use freemapper_courseplan_model::{ControlCode, ControlKind, Course, MapPoint};

use super::{CheckContext, CourseContext};

/// What a stop of a course is; the selector of the finding texts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum StopKind {
    Start,
    Control,
    CrossingPoint,
    MapExchange,
    MapIssue,
    Finish,
}

impl StopKind {
    pub(super) fn word(self) -> &'static str {
        match self {
            StopKind::Start => "start",
            StopKind::Control => "control",
            StopKind::CrossingPoint => "crossing",
            StopKind::MapExchange => "exchange",
            StopKind::MapIssue => "issue",
            StopKind::Finish => "finish",
        }
    }
}

/// A start, control, crossing point or finish of a course.
#[derive(Debug, Clone)]
pub(super) struct Stop {
    /// Control code or special-object id; they share one namespace (`CodeClashesWithSpecial`).
    pub(super) id: String,
    pub(super) kind: StopKind,
    pub(super) at: MapPoint,
}

/// The stops of a course in running order, from its legs: each leg leaves one stop, and the
/// last leg reaches the finish.
pub(super) fn course_stops(ctx: &CheckContext<'_>, course: &CourseContext<'_>) -> Vec<Stop> {
    let mut stops = Vec::with_capacity(course.legs.len() + 1);
    for (i, leg) in course.legs.iter().enumerate() {
        let kind = if i == 0 {
            StopKind::Start
        } else {
            match ctx.control(&ControlCode(leg.from.clone())).map(|c| &c.kind) {
                Some(ControlKind::CrossingPoint) => StopKind::CrossingPoint,
                Some(ControlKind::MapExchange) => StopKind::MapExchange,
                Some(ControlKind::MapIssue) => StopKind::MapIssue,
                _ => StopKind::Control,
            }
        };
        stops.push(Stop {
            id: leg.from.clone(),
            kind,
            at: leg.points[0].clone(),
        });
    }
    if let Some(last) = course.legs.last() {
        stops.push(Stop {
            id: last.to.clone(),
            kind: StopKind::Finish,
            at: last.points[last.points.len() - 1].clone(),
        });
    }
    stops
}

/// The map issue point before the start of a course (ADR 0131). It is no part of the running order, so
/// `course_stops` leaves it out; the rules on where a stop lies add it.
pub(super) fn lead_stop(ctx: &CheckContext<'_>, course: &Course) -> Option<Stop> {
    let code = &course.map_issue.as_ref()?.code;
    Some(Stop {
        id: code.0.clone(),
        kind: StopKind::MapIssue,
        at: ctx.control(code)?.map_mm.clone(),
    })
}

/// Adds the map issue points before the start of these courses that `stops` does not hold yet.
pub(super) fn add_lead_stops<'c>(
    ctx: &CheckContext<'_>,
    courses: impl IntoIterator<Item = &'c Course>,
    stops: &mut Vec<Stop>,
) {
    for lead in courses.into_iter().filter_map(|c| lead_stop(ctx, c)) {
        if !stops.iter().any(|s| s.id == lead.id) {
            stops.push(lead);
        }
    }
}

/// The stops of these courses whose kind `keep` selects, each once, in order of first use.
pub(super) fn stops_of<'c>(
    ctx: &CheckContext<'_>,
    courses: impl IntoIterator<Item = &'c CourseContext<'c>>,
    keep: impl Fn(StopKind) -> bool,
) -> Vec<Stop> {
    let mut seen = HashSet::new();
    let mut stops = Vec::new();
    for course in courses {
        for stop in course_stops(ctx, course) {
            if keep(stop.kind) && seen.insert(stop.id.clone()) {
                stops.push(stop);
            }
        }
    }
    stops
}
