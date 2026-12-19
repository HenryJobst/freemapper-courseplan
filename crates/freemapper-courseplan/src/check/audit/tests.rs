// SPDX-License-Identifier: AGPL-3.0-or-later

//! Tests of the event audit checks. Maps are 1:4000 sprint maps, so one map mm is 4 m.

use freemapper_courseplan_model::{
    AcceptedFinding, ControlKind, Course, CourseKind, Event, IssueLead, LegRef, RelayPart,
    ScoreControl,
};

use super::super::testing::*;
use super::super::*;
use crate::rules::load_rule_set;
use crate::text::Lang;

fn audit(event: &Event, key: &'static str) -> Vec<Finding> {
    let mut r = rule("t.audit", key, Severity::Hint);
    if key == "audit_closeness" {
        r = with_values(r, "metres = 100.5");
    }
    report(event, &map(4000, vec![]), vec![r]).findings
}

fn controls_of(location: &Location) -> Vec<&str> {
    match location {
        Location::Controls { codes } => codes.iter().map(|c| c.0.as_str()).collect(),
        Location::Control { code } => vec![code.0.as_str()],
        other => panic!("not at controls: {other:?}"),
    }
}

const THREE: &[(&str, f64, f64)] = &[("31", 10.0, 10.0), ("32", 50.0, 10.0), ("33", 90.0, 10.0)];

fn score_course(name: &str, codes: &[&str]) -> Course {
    Course {
        kind: CourseKind::Score {
            time_limit_min: 30,
            penalty_per_min: None,
            controls: codes
                .iter()
                .map(|c| ScoreControl {
                    code: code(c),
                    value: 1,
                })
                .collect(),
            links: vec![],
        },
        ..course(name, &[])
    }
}

fn describe(event: &mut Event, which: &str, columns: [Option<&str>; 3]) {
    let control = event
        .controls
        .iter_mut()
        .find(|c| c.code.0 == which)
        .unwrap();
    let [d, f, g] = columns.map(|c| c.map(str::to_owned));
    control.description.d = d;
    control.description.f = f;
    control.description.g = g;
}

#[test]
fn repeated_control_fires_for_consecutive_visits_only() {
    let e = event(THREE, vec![course("A", &["31", "31"])]);
    let findings = audit(&e, "repeated_control");
    assert_eq!(findings.len(), 1, "{findings:?}");
    assert_eq!(findings[0].location.place(), Place::Leg);
    assert_eq!(findings[0].location, leg("A", 1));
    assert_eq!(
        en(&findings[0]),
        "course A visits control 31 twice in a row"
    );
    let butterfly = event(THREE, vec![course("A", &["31", "32", "31"])]);
    assert_eq!(audit(&butterfly, "repeated_control"), []);
}

#[test]
fn score_course_repeating_a_code_is_reported() {
    let e = event(
        THREE,
        vec![
            course("A", &["31", "31"]),
            score_course("S", &["31", "32", "31", "32", "31", "33"]),
        ],
    );
    let findings = audit(&e, "score_repeated_control");
    assert_eq!(findings.len(), 1, "{findings:?}");
    assert_eq!(findings[0].location, Location::Course("S".to_owned()));
    assert_eq!(
        en(&findings[0]),
        "score course S lists these codes more than once: 31, 32"
    );
    let once = event(THREE, vec![score_course("S", &["31", "32"])]);
    assert_eq!(audit(&once, "score_repeated_control"), []);
}

#[test]
fn reversed_leg_across_two_courses_is_one_finding() {
    let e = event(
        THREE,
        vec![
            course("A", &["31", "32"]),
            course("B", &["32", "31"]),
            course("C", &["32", "31"]),
        ],
    );
    let findings = audit(&e, "reversed_leg");
    assert_eq!(findings.len(), 1, "{findings:?}");
    assert_eq!(controls_of(&findings[0].location), ["31", "32"]);
    assert_eq!(
        en(&findings[0]),
        "course A runs from control 31 to control 32, and course B runs the other way"
    );
}

#[test]
fn reversed_leg_within_one_course_is_left_to_opposing_legs() {
    let e = event(
        THREE,
        vec![course("A", &["31", "32", "31"]), course("B", &["33", "32"])],
    );
    assert_eq!(audit(&e, "reversed_leg"), []);
    // The legs from the start and to the finish are not legs between controls.
    let e = event(
        THREE,
        vec![course("A", &["31", "31"]), course("B", &["31"])],
    );
    assert_eq!(audit(&e, "reversed_leg"), []);
}

#[test]
fn unused_control_is_reported_and_relay_use_counts() {
    let relay = Course {
        kind: CourseKind::Relay {
            legs: 2,
            parts: vec![RelayPart::Common {
                controls: vec![course_control("32")],
            }],
        },
        ..course("R", &[])
    };
    let e = event(THREE, vec![course("A", &["31"]), relay]);
    let findings = audit(&e, "unused_control");
    assert_eq!(findings.len(), 1, "{findings:?}");
    assert_eq!(controls_of(&findings[0].location), ["33"]);
    assert_eq!(en(&findings[0]), "control 33 is on no course");

    let mut e = event(THREE, vec![score_course("S", &["31", "32"])]);
    crossing(&mut e, "33");
    let findings = audit(&e, "unused_control");
    assert_eq!(en(&findings[0]), "crossing point 33 is on no course");
}

#[test]
fn empty_box_names_column_d_or_e() {
    let mut e = event(
        &[
            ("31", 10.0, 10.0),
            ("32", 20.0, 10.0),
            ("33", 30.0, 10.0),
            ("34", 40.0, 10.0),
            ("35", 50.0, 10.0),
            ("36", 60.0, 10.0),
            ("37", 70.0, 10.0),
        ],
        vec![
            course("A", &["31", "32", "33", "35", "36"]),
            score_course("S", &["34"]),
        ],
    );
    describe(&mut e, "32", [Some("5.2"), Some("10.2"), None]);
    describe(&mut e, "33", [Some("5.2"), None, Some("12.14")]);
    describe(&mut e, "34", [Some("1.1"), None, None]);
    describe(&mut e, "35", [Some("5.2"), Some("10.1"), None]);
    e.controls[4].description.e = Some("5.2".to_owned());
    crossing(&mut e, "36");
    // 37 is on no course.
    let findings = audit(&e, "empty_description");
    let shown: Vec<(Vec<&str>, String)> = findings
        .iter()
        .map(|f| (controls_of(&f.location), en(f)))
        .collect();
    assert_eq!(
        shown,
        [
            (
                vec!["31"],
                "column D of the description of control 31 is empty".to_owned()
            ),
            (
                vec!["32"],
                "column E of the description of control 32 is empty, but column F or G needs a \
                 second feature"
                    .to_owned()
            ),
            (
                vec!["33"],
                "column E of the description of control 33 is empty, but column F or G needs a \
                 second feature"
                    .to_owned()
            ),
        ]
    );
}

#[test]
fn missing_punch_patterns_are_reported_only_when_another_control_has_one() {
    let mut e = event(
        &[
            ("31", 10.0, 10.0),
            ("32", 50.0, 10.0),
            ("33", 90.0, 10.0),
            ("36", 90.0, 50.0),
        ],
        vec![course("A", &["31", "32", "36"])],
    );
    assert!(audit(&e, "missing_punch_pattern").is_empty());
    e.controls[0].punch = freemapper_courseplan_model::Punch::parse_list("10,01").ok();
    crossing(&mut e, "36");
    let findings = audit(&e, "missing_punch_pattern");
    let shown: Vec<(Vec<&str>, String)> = findings
        .iter()
        .map(|f| (controls_of(&f.location), en(f)))
        .collect();
    // 31 has one, 32 lacks it; 33 is on no course and the crossing point takes none.
    assert_eq!(
        shown,
        [(vec!["32"], "control 32 has no punch pattern".to_owned())]
    );
    assert_eq!(findings[0].severity, freemapper_rules::Severity::Hint);
}

#[test]
fn missing_climb_is_a_hint() {
    let mut with_climb = course("B", &["31"]);
    with_climb.climb_m = Some(0);
    let e = event(
        THREE,
        vec![course("A", &["31"]), with_climb, score_course("S", &["31"])],
    );
    let findings = audit(&e, "missing_climb");
    assert_eq!(findings.len(), 1, "{findings:?}");
    assert_eq!(findings[0].location, Location::Course("A".to_owned()));
    assert_eq!(en(&findings[0]), "course A has no climb");
}

#[test]
fn closeness_needs_same_column_d() {
    let at = |distance_mm: f64, second: &str| {
        let mut e = event(
            &[("31", 10.0, 10.0), ("32", 10.0 + distance_mm, 10.0)],
            vec![],
        );
        describe(&mut e, "31", [Some("5.2"), None, None]);
        describe(&mut e, "32", [Some(second), None, None]);
        audit(&e, "audit_closeness")
    };
    let findings = at(25.0, "5.2");
    assert_eq!(findings.len(), 1, "{findings:?}");
    assert_eq!(controls_of(&findings[0].location), ["31", "32"]);
    assert_eq!(
        en(&findings[0]),
        "controls 31 and 32 have the same feature in column D (5.2) and are 100 m apart, within \
         100.5 m"
    );
    assert_eq!(at(25.0, "5.3"), []);
    assert_eq!(at(25.25, "5.2"), []);
    // No column D, and crossing points, are left out.
    let mut e = event(&[("31", 10.0, 10.0), ("32", 11.0, 10.0)], vec![]);
    assert_eq!(audit(&e, "audit_closeness"), []);
    describe(&mut e, "31", [Some("5.2"), None, None]);
    describe(&mut e, "32", [Some("5.2"), None, None]);
    crossing(&mut e, "32");
    assert_eq!(audit(&e, "audit_closeness"), []);
}

#[test]
fn accepted_audit_finding_stays_accepted() {
    let mut e = event(
        THREE,
        vec![course("A", &["31", "32"]), course("B", &["32", "31"])],
    );
    e.accepted_findings.push(AcceptedFinding {
        rule: "wkb2026.audit.reversed_leg".to_owned(),
        controls: vec![code("32"), code("31")],
        course: None,
        legs: vec![],
        note: "on purpose".to_owned(),
    });
    let rules = load_rule_set("wkb-2026", &[]).unwrap();
    let r = check_event(&e, &map(4000, vec![]), &rules);
    assert!(
        r.accepted
            .iter()
            .any(|(f, note)| f.rule == "wkb2026.audit.reversed_leg" && note == "on purpose")
    );
    assert!(
        !r.findings
            .iter()
            .any(|f| f.rule == "wkb2026.audit.reversed_leg")
    );
    assert!(r.unmatched.is_empty());
}

/// [`THREE`] with the crossing point "X" between them.
fn with_crossing(courses: Vec<Course>) -> Event {
    let mut e = event(
        &[("31", 10.0, 10.0), ("32", 50.0, 10.0), ("X", 30.0, 30.0)],
        courses,
    );
    e.controls[2].kind = ControlKind::CrossingPoint;
    e
}

#[test]
fn a_crossing_point_does_not_hide_a_reversed_leg() {
    let e = with_crossing(vec![
        course("A", &["31", "X", "32"]),
        course("B", &["32", "31"]),
    ]);
    let findings = audit(&e, "reversed_leg");
    assert_eq!(findings.len(), 1, "{findings:?}");
    assert_eq!(controls_of(&findings[0].location), ["31", "32"]);

    // Two courses through one crossing point run no leg back and forth because of it.
    let e = with_crossing(vec![
        course("A", &["31", "X", "32"]),
        course("B", &["32", "X", "31"]),
    ]);
    let findings = audit(&e, "reversed_leg");
    assert_eq!(findings.len(), 1, "{findings:?}");
    assert_eq!(controls_of(&findings[0].location), ["31", "32"]);
}

#[test]
fn a_control_repeated_through_a_crossing_point_is_reported_and_can_be_accepted() {
    let courses = vec![course("A", &["31", "X", "31"])];
    let e = with_crossing(courses);
    let findings = audit(&e, "repeated_control");
    assert_eq!(findings.len(), 1, "{findings:?}");
    assert_eq!(findings[0].location, leg("A", 1));
    assert_eq!(
        en(&findings[0]),
        "course A visits control 31 twice in a row"
    );
    assert_eq!(
        findings[0].location.text(&Lang::english()),
        "course A, leg 31–31"
    );

    // Either half of the leg names it, and the acceptance can be removed the same way.
    let rules = load_rule_set("wkb-2026", &[]).unwrap();
    for after in [1, 2] {
        let mut e = e.clone();
        let accepted = AcceptedFinding {
            rule: "wkb2026.audit.repeated_control".to_owned(),
            controls: vec![],
            course: None,
            legs: vec![LegRef::at("A".to_owned(), after)],
            note: "on purpose".to_owned(),
        };
        crate::edit::accept_finding(&mut e, &rules, accepted.clone()).unwrap();
        let report = report(
            &e,
            &map(4000, vec![]),
            vec![rule(
                "wkb2026.audit.repeated_control",
                "repeated_control",
                Severity::Warning,
            )],
        );
        assert_eq!(report.findings, [], "{after}");
        assert_eq!(report.accepted.len(), 1, "{after}");
        crate::edit::remove_accepted_finding(&mut e, &accepted.key()).unwrap();
        assert_eq!(e.accepted_findings, [], "{after}");
    }
}

#[test]
fn a_map_issue_point_before_the_start_is_a_used_control() {
    let mut e = event(
        &[("31", 10.0, 10.0), ("ISSUE1", 50.0, 10.0)],
        vec![course("A", &["31"])],
    );
    e.controls[1].kind = ControlKind::MapIssue;
    e.courses[0].map_issue = Some(IssueLead::new(code("ISSUE1")));
    assert_eq!(audit(&e, "unused_control"), []);
}
