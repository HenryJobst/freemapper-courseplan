// SPDX-License-Identifier: AGPL-3.0-or-later

//! The event audit of Purple Pen (ADR 0112): visits that repeat, legs run both ways, controls on no course,
//! descriptions and climbs that are missing, and controls with the same feature close together.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use freemapper_courseplan_model::{
    AcceptedFinding, Control, ControlCode, ControlKind, CourseControl, CourseKind, Event, RelayPart,
};

use super::geometry::distance;
use super::{ArgValue, Args, CheckContext, Finding, Location, RuleRun, Skipped, above, number};

/// The IOF 2024 symbols of column F (crossing, junction) that join the features of columns D and E.
const COMBINATIONS_F: [&str; 2] = ["10.1", "10.2"];
/// The IOF 2024 symbol of column G "between", which takes the features of columns D and E.
const BETWEEN_G: &str = "12.14";

fn text(s: &str) -> ArgValue {
    ArgValue::Text(s.to_owned())
}

/// The codes in the order of the finding key, which is also the order the location shows.
fn in_key_order(codes: Vec<ControlCode>) -> Vec<ControlCode> {
    AcceptedFinding {
        rule: String::new(),
        controls: codes,
        course: None,
        legs: Vec::new(),
        note: String::new(),
    }
    .key()
    .controls
}

/// A finding at two controls, named `first` and `second` in the order of the key.
fn pair_finding(
    run: &RuleRun<'_>,
    codes: [&ControlCode; 2],
    message_id: &'static str,
    mut args: Args,
) -> Finding {
    let codes = in_key_order(codes.into_iter().cloned().collect());
    args.push(("first", text(&codes[0].0)));
    args.push(("second", text(&codes[1].0)));
    run.finding(Location::Controls { codes }, message_id, args)
}

fn control_finding(
    run: &RuleRun<'_>,
    control: &Control,
    message_id: &'static str,
    args: Args,
) -> Finding {
    let location = Location::Control {
        code: control.code.clone(),
    };
    let mut all: Args = vec![("code", text(&control.code.0))];
    all.extend(args);
    run.finding(location, message_id, all)
}

/// The codes the courses of any kind visit.
fn used_codes(event: &Event) -> HashSet<&ControlCode> {
    fn add<'a>(used: &mut HashSet<&'a ControlCode>, controls: &'a [CourseControl]) {
        used.extend(controls.iter().map(|c| &c.code));
    }
    let mut used = HashSet::new();
    for course in &event.courses {
        match &course.kind {
            CourseKind::Individual { controls } => add(&mut used, controls),
            CourseKind::Team {
                mandatory, free, ..
            } => {
                add(&mut used, mandatory);
                used.extend(free);
            }
            CourseKind::Relay { parts, .. } => {
                for part in parts {
                    match part {
                        RelayPart::Common { controls } => add(&mut used, controls),
                        RelayPart::Fork { variants } => {
                            for variant in variants {
                                add(&mut used, variant);
                            }
                        }
                    }
                }
            }
            CourseKind::Score { controls, .. } => used.extend(controls.iter().map(|c| &c.code)),
        }
    }
    used
}

/// `repeated_control`: an individual course visits one code twice in a row.
pub(super) fn repeated_control(
    _ctx: &CheckContext<'_>,
    run: &RuleRun<'_>,
    findings: &mut Vec<Finding>,
    _skipped: &mut Vec<Skipped>,
) {
    for course in &run.courses {
        // The first leg leaves the start and the last one reaches the finish.
        for i in 1..course.legs.len().saturating_sub(1) {
            let leg = &course.legs[i];
            if leg.from == leg.to {
                findings.push(run.finding(
                    course.leg_location(i),
                    "check-audit-repeated-control",
                    vec![
                        ("course", text(&course.course.name)),
                        ("code", text(&leg.from)),
                    ],
                ));
            }
        }
    }
}

/// `score_repeated_control`: a score course lists a code more than once.
pub(super) fn score_repeated_control(
    ctx: &CheckContext<'_>,
    run: &RuleRun<'_>,
    findings: &mut Vec<Finding>,
    _skipped: &mut Vec<Skipped>,
) {
    for score in &ctx.score_courses {
        let mut seen = HashSet::new();
        let mut repeated: Vec<&str> = Vec::new();
        for control in &score.controls {
            let code = control.code.0.as_str();
            if !seen.insert(code) && !repeated.contains(&code) {
                repeated.push(code);
            }
        }
        if !repeated.is_empty() {
            findings.push(run.finding(
                score.location(),
                "check-audit-score-repeated-control",
                vec![
                    ("course", text(&score.course.name)),
                    ("codes", text(&repeated.join(", "))),
                ],
            ));
        }
    }
}

/// `reversed_leg`: one course runs from a control to another and a second course runs back. Both
/// directions within one course are for `opposing_legs`.
pub(super) fn reversed_leg(
    _ctx: &CheckContext<'_>,
    run: &RuleRun<'_>,
    findings: &mut Vec<Finding>,
    _skipped: &mut Vec<Skipped>,
) {
    // The legs between controls with the courses that run them, in file order.
    let mut legs: Vec<(&str, &str, &str)> = Vec::new();
    let mut runners: BTreeMap<(&str, &str), Vec<&str>> = BTreeMap::new();
    for course in &run.courses {
        let name = course.course.name.as_str();
        for leg in course
            .legs
            .iter()
            .take(course.legs.len().saturating_sub(1))
            .skip(1)
        {
            let (from, to) = (leg.from.as_str(), leg.to.as_str());
            if from != to {
                legs.push((from, to, name));
                runners.entry((from, to)).or_default().push(name);
            }
        }
    }
    let mut reported = BTreeSet::new();
    for (from, to, there) in legs {
        let pair = (from.min(to), from.max(to));
        let back = runners
            .get(&(to, from))
            .and_then(|names| names.iter().find(|name| **name != there));
        if let Some(back) = back
            && reported.insert(pair)
        {
            let codes = vec![ControlCode(from.to_owned()), ControlCode(to.to_owned())];
            findings.push(run.finding(
                Location::Controls {
                    codes: in_key_order(codes),
                },
                "check-audit-reversed-leg",
                vec![
                    ("first", text(from)),
                    ("second", text(to)),
                    ("there", text(there)),
                    ("back", text(back)),
                ],
            ));
        }
    }
}

/// `unused_control`: a control or crossing point that no course of any kind visits.
pub(super) fn unused_control(
    ctx: &CheckContext<'_>,
    run: &RuleRun<'_>,
    findings: &mut Vec<Finding>,
    _skipped: &mut Vec<Skipped>,
) {
    let used = used_codes(ctx.event);
    for control in &ctx.event.controls {
        if !used.contains(&control.code) {
            let kind = match control.kind {
                ControlKind::Control => "control",
                ControlKind::CrossingPoint => "crossing",
            };
            findings.push(control_finding(
                run,
                control,
                "check-audit-unused-control",
                vec![("kind", text(kind))],
            ));
        }
    }
}

/// `empty_description`: a control on a course without a feature in column D, or without the second
/// feature in column E that column F or G asks for.
pub(super) fn empty_description(
    ctx: &CheckContext<'_>,
    run: &RuleRun<'_>,
    findings: &mut Vec<Finding>,
    _skipped: &mut Vec<Skipped>,
) {
    let used = used_codes(ctx.event);
    for control in &ctx.event.controls {
        if control.kind != ControlKind::Control || !used.contains(&control.code) {
            continue;
        }
        let description = &control.description;
        let two_features = description
            .f
            .as_deref()
            .is_some_and(|f| COMBINATIONS_F.contains(&f))
            || description.g.as_deref() == Some(BETWEEN_G);
        let message_id = if description.d.is_none() {
            "check-audit-empty-column-d"
        } else if description.e.is_none() && two_features {
            "check-audit-empty-column-e"
        } else {
            continue;
        };
        findings.push(control_finding(run, control, message_id, Vec::new()));
    }
}

/// `missing_climb`: an individual course without a climb.
pub(super) fn missing_climb(
    _ctx: &CheckContext<'_>,
    run: &RuleRun<'_>,
    findings: &mut Vec<Finding>,
    _skipped: &mut Vec<Skipped>,
) {
    for course in &run.courses {
        if course.course.climb_m.is_none() {
            findings.push(run.finding(
                Location::Course(course.course.name.clone()),
                "check-audit-missing-climb",
                vec![("course", text(&course.course.name))],
            ));
        }
    }
}

/// `audit_closeness`: two controls with the same feature in column D at most `metres` apart.
pub(super) fn audit_closeness(
    ctx: &CheckContext<'_>,
    run: &RuleRun<'_>,
    findings: &mut Vec<Finding>,
    skipped: &mut Vec<Skipped>,
) {
    let Some(limit) = number(run, "metres", skipped) else {
        return;
    };
    let described: Vec<(&Control, &str)> = ctx
        .event
        .controls
        .iter()
        .filter(|c| c.kind == ControlKind::Control)
        .filter_map(|c| Some((c, c.description.d.as_deref()?)))
        .filter(|(_, d)| !d.is_empty())
        .collect();
    for (i, (a, feature)) in described.iter().enumerate() {
        for (b, other) in &described[i + 1..] {
            let metres = ctx.metres(distance(&a.map_mm, &b.map_mm));
            if feature == other && !above(metres, limit) {
                findings.push(pair_finding(
                    run,
                    [&a.code, &b.code],
                    "check-audit-closeness",
                    vec![
                        ("symbol", text(feature)),
                        ("metres", ArgValue::Number(metres)),
                        ("limit", ArgValue::Number(limit)),
                    ],
                ));
            }
        }
    }
}

#[cfg(test)]
mod tests;
