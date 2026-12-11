// SPDX-License-Identifier: AGPL-3.0-or-later

use freemapper_courseplan_model::{ControlKind, Course, CourseKind, Event, ScoreControl};

use super::*;
use crate::check::testing::{code, course, event};

const SCALE: u32 = 4000;

fn score(name: &str, codes: &[&str]) -> Course {
    let mut c = course(name, &[]);
    c.kind = CourseKind::Score {
        time_limit_min: 30,
        penalty_per_min: None,
        controls: codes
            .iter()
            .map(|c| ScoreControl {
                code: code(c),
                value: 1,
            })
            .collect(),
        links: Vec::new(),
    };
    c
}

fn team(name: &str) -> Course {
    let mut c = course(name, &[]);
    c.kind = CourseKind::Team {
        team_size: 3,
        mandatory: vec![],
        free: vec![],
    };
    c
}

fn hidden(mut c: Course) -> Course {
    c.hide_from_reports = true;
    c
}

/// Controls on one line with start S1 (0, 0) and finish F1 (100, 0), and a crossing point 50.
fn sample(courses: Vec<Course>) -> Event {
    let mut e = event(
        &[
            ("31", -25.0, 0.0),
            ("32", 25.0, 0.0),
            ("100", 25.0, 25.0),
            ("50", 50.0, 0.0),
        ],
        courses,
    );
    e.controls[3].kind = ControlKind::CrossingPoint;
    e
}

fn names(rows: &[CourseRow]) -> Vec<&str> {
    rows.iter().map(|r| r.name.as_str()).collect()
}

#[test]
fn summary_uses_length_override_and_skips_hidden() {
    let mut long = course("Long", &["31", "50", "32"]);
    long.length_override_m = Some(4100.0);
    long.climb_m = Some(55);
    long.load = Some(40);
    long.classes = vec!["H21".to_owned()];
    let measured = course("Short", &["31", "32"]);
    let e = sample(vec![
        long,
        hidden(course("Secret", &["31"])),
        team("Team"),
        measured,
    ]);
    let rows = course_summary(&e, SCALE);
    assert_eq!(names(&rows), ["Long", "Short"]);
    assert_eq!(
        rows[0],
        CourseRow {
            name: "Long".to_owned(),
            score: false,
            controls: 2,
            length_m: Some(4100.0),
            climb_m: Some(55),
            load: Some(40),
            classes: vec!["H21".to_owned()],
        }
    );
    // S1 -> 31 -> 32 -> F1 in map mm: 25 + 50 + 75, times 4.
    assert_eq!(rows[1].length_m, Some(600.0));
}

#[test]
fn summary_lists_score_course_without_length() {
    let mut s = score("Score", &["31", "32", "50"]);
    s.length_override_m = Some(4100.0);
    let e = sample(vec![s]);
    let rows = course_summary(&e, SCALE);
    assert_eq!(rows.len(), 1);
    assert!(rows[0].score);
    assert_eq!(rows[0].controls, 2);
    assert_eq!(rows[0].length_m, None);
    assert!(leg_lengths(&e, SCALE).is_empty());
}

#[test]
fn cross_reference_gives_both_numbers_of_a_butterfly_control() {
    let e = sample(vec![
        course("A", &["31", "50", "32", "31", "100"]),
        score("S", &["32"]),
        hidden(course("Secret", &["32"])),
        team("Team"),
    ]);
    let got = cross_reference(&e);
    assert_eq!(got.courses, ["A", "S"]);
    // Number order, not text order; the crossing point has no row.
    let codes: Vec<&str> = got.rows.iter().map(|r| r.code.as_str()).collect();
    assert_eq!(codes, ["31", "32", "100"]);
    assert_eq!(got.rows[0].visits, [vec![1, 3], vec![]]);
    assert_eq!(got.rows[1].visits, [vec![2], vec![0]]);
    assert_eq!(got.rows[2].visits, [vec![4], vec![]]);
}

#[test]
fn leg_lengths_give_min_max_mean() {
    let mut a = course("A", &["31", "32"]);
    a.length_override_m = Some(4100.0);
    let e = sample(vec![
        a,
        hidden(course("Secret", &["31"])),
        score("S", &["31"]),
    ]);
    let got = leg_lengths(&e, SCALE);
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].course, "A");
    let legs: Vec<(&str, &str, f64)> = got[0]
        .legs
        .iter()
        .map(|l| (l.from.as_str(), l.to.as_str(), l.length_m))
        .collect();
    assert_eq!(
        legs,
        [
            ("S1", "31", 100.0),
            ("31", "32", 200.0),
            ("32", "F1", 300.0)
        ]
    );
    assert_eq!(got[0].min_m, Some(100.0));
    assert_eq!(got[0].max_m, Some(300.0));
    assert_eq!(got[0].mean_m, Some(200.0));
}

#[test]
fn load_counts_a_course_once_and_marks_missing_load() {
    // A runs the leg 31 -> 32 twice; B has no load; C runs the leg the other way round.
    let mut a = course("A", &["31", "32", "31", "32"]);
    a.load = Some(30);
    let b = course("B", &["31", "32", "50"]);
    let mut c = course("C", &["32", "31"]);
    c.load = Some(5);
    let mut s = score("S", &["100", "31"]);
    s.load = Some(7);
    let mut secret = hidden(course("Secret", &["31", "32"]));
    secret.load = Some(1000);
    let got = load_report(&sample(vec![a, b, c, s, secret]));

    let controls: Vec<(&str, &[String], u32, usize)> = got
        .controls
        .iter()
        .map(|r| {
            (
                r.code.as_str(),
                &r.courses[..],
                r.load,
                r.courses_without_load,
            )
        })
        .collect();
    let all = ["A", "B", "C", "S"].map(str::to_owned);
    let abc = ["A", "B", "C"].map(str::to_owned);
    let only_s = ["S"].map(str::to_owned);
    assert_eq!(
        controls,
        [
            ("31", &all[..], 42, 1),
            ("32", &abc[..], 35, 1),
            ("100", &only_s[..], 7, 0),
        ]
    );

    let legs: Vec<(&str, &str, usize, u32, usize)> = got
        .legs
        .iter()
        .map(|l| {
            (
                l.from.as_str(),
                l.to.as_str(),
                l.courses.len(),
                l.load,
                l.courses_without_load,
            )
        })
        .collect();
    // Sorted by from, then to; numbers before other labels. Score courses have no legs.
    assert_eq!(
        legs,
        [
            ("31", "32", 2, 30, 1),
            ("31", "F1", 1, 5, 0),
            ("32", "31", 2, 35, 0),
            ("32", "F1", 2, 30, 1),
            ("S1", "31", 2, 30, 1),
            ("S1", "32", 1, 5, 0),
        ]
    );
}

#[test]
fn unbuildable_course_does_not_hide_the_others() {
    let mut broken = course("Broken", &["31", "99"]);
    broken.length_override_m = Some(4100.0);
    broken.load = Some(10);
    let mut no_finish = course("NoFinish", &["31"]);
    no_finish.finish = "F9".to_owned();
    let e = sample(vec![broken, no_finish, course("A", &["31", "32"])]);

    let rows = course_summary(&e, SCALE);
    assert_eq!(names(&rows), ["Broken", "NoFinish", "A"]);
    assert_eq!(
        rows.iter().map(|r| r.length_m).collect::<Vec<_>>(),
        [None, None, Some(600.0)]
    );
    assert_eq!(rows[0].controls, 2);

    let legs = leg_lengths(&e, SCALE);
    assert_eq!(legs.len(), 1);
    assert_eq!(legs[0].course, "A");

    let cross = cross_reference(&e);
    assert_eq!(cross.courses, ["Broken", "NoFinish", "A"]);
    assert_eq!(cross.rows[0].visits, [vec![1], vec![1], vec![1]]);

    let load = load_report(&e);
    assert_eq!(load.controls[0].courses, ["Broken", "NoFinish", "A"]);
    assert!(load.legs.iter().all(|l| l.courses == ["A"]));
}

#[test]
fn empty_event_gives_empty_reports() {
    let e = event(&[], vec![]);
    assert!(course_summary(&e, SCALE).is_empty());
    assert_eq!(
        cross_reference(&e),
        CrossReference {
            courses: vec![],
            rows: vec![]
        }
    );
    assert!(leg_lengths(&e, SCALE).is_empty());
    assert_eq!(
        load_report(&e),
        LoadReport {
            controls: vec![],
            legs: vec![]
        }
    );
}

#[test]
fn crossing_point_does_not_split_a_leg() {
    // 50 and 51 are crossing points: right after the start, twice in a row between 31 and 32, and
    // before the finish. Course B runs 31 -> 32 directly.
    let mut a = course("A", &["50", "31", "50", "51", "32", "51"]);
    a.load = Some(30);
    let mut b = course("B", &["31", "32"]);
    b.load = Some(5);
    let mut e = sample(vec![a, b]);
    let mut second = e.controls[3].clone();
    second.code = code("51");
    second.map_mm.x = 75.0;
    e.controls.push(second);

    // A in map mm: S1 -> 50 -> 31 (50 + 75), 31 -> 50 -> 51 -> 32 (75 + 25 + 50),
    // 32 -> 51 -> F1 (50 + 25), times 4.
    let got = leg_lengths(&e, SCALE);
    let legs: Vec<(&str, &str, f64)> = got[0]
        .legs
        .iter()
        .map(|l| (l.from.as_str(), l.to.as_str(), l.length_m))
        .collect();
    assert_eq!(
        legs,
        [
            ("S1", "31", 500.0),
            ("31", "32", 600.0),
            ("32", "F1", 300.0)
        ]
    );
    assert_eq!(got[0].min_m, Some(300.0));
    assert_eq!(got[0].max_m, Some(600.0));
    assert_eq!(got[0].mean_m, Some(1400.0 / 3.0));

    let load = load_report(&e);
    let legs: Vec<(&str, &str, &[String], u32)> = load
        .legs
        .iter()
        .map(|l| (l.from.as_str(), l.to.as_str(), &l.courses[..], l.load))
        .collect();
    let both = ["A", "B"].map(str::to_owned);
    assert_eq!(
        legs,
        [
            ("31", "32", &both[..], 35),
            ("32", "F1", &both[..], 35),
            ("S1", "31", &both[..], 35),
        ]
    );
}
