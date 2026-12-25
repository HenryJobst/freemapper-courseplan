// SPDX-License-Identifier: AGPL-3.0-or-later

//! Courses with forks and loops on their way to a `.ppen` (ADR 0138, 0139).
//!
//! The project keeps the graph of a [`CourseKind::Forked`] course as indices into its nodes. Core writes it
//! from a [`VariationCourse`], which only core can make: [`VariationCourse::from_graph`] for a file made from
//! scratch, [`VariationCourse::with_graph`] on the course of the linked file, so that legs, circle gaps and
//! the data of the stops that stay are kept. Core walks the graph before anything is written, so a graph it
//! refuses never reaches a file.

use std::collections::HashMap;

use freemapper_course::variation::{Node, Split, SplitKind, VariationCourse, VariationError};
use freemapper_course::{RawEvent, Stop, read_ppen_with_variations};
use freemapper_courseplan_model::{Course, CourseKind, Event, ForkKind, ForkNode, ForkSplit};

use crate::ppen_import::PpenImport;

/// Course-control ids and control ids that no file holds start here.
const FRESH: i64 = 1_000_000;

/// The graph of a project course as core's nodes and splits. A node whose course-control id `base` holds
/// keeps the stop data and control id of that node; `control_ids` gives the control id of every code.
pub(crate) fn core_graph(
    nodes: &[ForkNode],
    splits: &[ForkSplit],
    base: Option<&VariationCourse>,
    control_ids: &mut dyn FnMut(&str) -> i64,
) -> (Vec<Node>, Vec<Split>) {
    let known: HashMap<i64, &Node> = base
        .map(|b| b.nodes().iter().map(|n| (n.cc, n)).collect())
        .unwrap_or_default();
    let core_nodes = nodes
        .iter()
        .map(|n| {
            let code = n.control.0.as_str();
            match known.get(&n.cc) {
                Some(old) => {
                    let mut stop = old.stop.clone();
                    stop.control = code.to_owned();
                    Node::new(n.cc, old.control_id, stop, n.next)
                }
                None => Node::new(
                    n.cc,
                    control_ids(code),
                    Stop {
                        control: code.to_owned(),
                        ..Stop::default()
                    },
                    n.next,
                ),
            }
        })
        .collect();
    let core_splits = splits
        .iter()
        .map(|s| {
            Split::new(
                match s.kind {
                    ForkKind::Loop => SplitKind::Loop,
                    ForkKind::Fork => SplitKind::Fork,
                },
                s.end,
                s.members.clone(),
            )
        })
        .collect();
    (core_nodes, core_splits)
}

/// The graph core accepted, back as the project's nodes and splits, and the number of variations.
pub(crate) fn model_graph(course: &VariationCourse) -> (Vec<ForkNode>, Vec<ForkSplit>, u64) {
    let nodes = course
        .nodes()
        .iter()
        .map(|n| ForkNode {
            cc: n.cc,
            control: freemapper_courseplan_model::ControlCode(n.stop.control.clone()),
            next: n.next,
            split: n.split,
        })
        .collect();
    let splits = course
        .splits()
        .iter()
        .map(|s| ForkSplit {
            kind: match s.kind {
                SplitKind::Loop => ForkKind::Loop,
                _ => ForkKind::Fork,
            },
            end: s.end,
            members: s.members.clone(),
        })
        .collect();
    (nodes, splits, course.count())
}

/// Why the graph of a course was refused.
#[derive(Debug)]
pub struct ForkRefused {
    pub course: String,
    pub source: VariationError,
}

/// The variation courses of the project for a file. `raw` is the event the plain courses go in (its controls
/// give the control ids), `base` the file to patch with its import, when the export is a patch; `linked`
/// says the course-control ids of the project are the file's.
pub(crate) fn variation_courses(
    event: &Event,
    raw: &RawEvent,
    map_scale: u32,
    base: Option<(&[u8], &PpenImport)>,
    linked: bool,
) -> Result<Vec<VariationCourse>, ForkRefused> {
    let from_file = base.map(|(bytes, _)| {
        read_ppen_with_variations(bytes)
            .map(|(_, v)| v.courses)
            .unwrap_or_default()
    });
    let mut out = Vec::new();
    for (position, course) in event.courses.iter().enumerate() {
        let CourseKind::Forked { nodes, splits, .. } = &course.kind else {
            continue;
        };
        let before = event.courses[..position]
            .iter()
            .filter(|c| {
                matches!(
                    c.kind,
                    CourseKind::Individual { .. } | CourseKind::Score { .. }
                )
            })
            .count();
        let in_file = from_file
            .as_ref()
            .and_then(|all| all.iter().find(|v| v.name == course.name))
            .filter(|_| linked);
        let imported = base.and_then(|(_, imp)| imp.courses.iter().find(|c| c.name == course.name));
        let mut fresh = FRESH;
        let mut ids: HashMap<String, i64> = HashMap::new();
        if let Some(v) = in_file {
            for n in v.nodes() {
                ids.entry(n.stop.control.clone()).or_insert(n.control_id);
            }
        }
        let mut control_ids = |code: &str| -> i64 {
            *ids.entry(code.to_owned()).or_insert_with(|| {
                raw.controls
                    .iter()
                    .find(|c| c.code == code)
                    .and_then(|c| c.id)
                    .map_or_else(
                        || {
                            fresh += 1;
                            fresh
                        },
                        i64::from,
                    )
            })
        };
        let refused = |source| ForkRefused {
            course: course.name.clone(),
            source,
        };
        let (core_nodes, core_splits);
        if linked {
            (core_nodes, core_splits) = core_graph(nodes, splits, in_file, &mut control_ids);
        } else {
            // The ids of the project belong to another file: none of them may capture a course-control
            // of this one.
            let mut shifted = nodes.clone();
            for (i, n) in shifted.iter_mut().enumerate() {
                n.cc = FRESH + i as i64;
            }
            (core_nodes, core_splits) = core_graph(&shifted, splits, None, &mut control_ids);
        }
        let mut v = match in_file {
            Some(old) => old.with_graph(core_nodes, core_splits),
            None => VariationCourse::from_graph(course.name.clone(), core_nodes, core_splits),
        }
        .map_err(refused)?;
        v = course_data(v, course, imported, in_file.is_some());
        if in_file.is_none() {
            v.index = before;
            v.print_scale_hint = course.planned_print_scale.or(Some(map_scale));
            v.id = course.ppen_id.filter(|_| linked);
        }
        out.push(v);
    }
    Ok(out)
}

/// The course data of the project onto `v`. A value the project still has as the import made it from the
/// file stays the file's, so that an export without a change gives the file back.
fn course_data(
    mut v: VariationCourse,
    c: &Course,
    imported: Option<&Course>,
    patch: bool,
) -> VariationCourse {
    let changed = |same: bool| !patch || imported.is_none() || !same;
    let imp = imported;
    if changed(imp.is_some_and(|i| i.climb_m == c.climb_m)) {
        v = v.with_climb_m(c.climb_m.map(f64::from));
    }
    if changed(imp.is_some_and(|i| i.secondary_title == c.secondary_title)) {
        v = v.with_secondary_title(c.secondary_title.clone());
    }
    if changed(imp.is_some_and(|i| i.load == c.load)) {
        v = v.with_load(c.load);
    }
    if changed(imp.is_some_and(|i| i.hide_from_reports == c.hide_from_reports)) {
        v = v.with_hide_from_reports(c.hide_from_reports);
    }
    if changed(imp.is_some_and(|i| i.first_control_number == c.first_control_number)) {
        v = v.with_first_control_number(c.first_control_number);
    }
    if changed(imp.is_some_and(|i| i.length_override_m == c.length_override_m)) {
        v = v.with_length_m(c.length_override_m);
    }
    v
}
