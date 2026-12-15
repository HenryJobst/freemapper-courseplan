// SPDX-License-Identifier: AGPL-3.0-or-later

//! The loss audit of M2 (ADR 0117): which fields of core's `CourseEvent` survive the way from the project to
//! the `.ppen`. `diff_events` names the fields that differ; the fixtures go through import and export and the
//! re-read event is compared with the original.

mod common;

use common::event_diff::{diff_events, diff_styles};
use common::{bytes, frame_map, valid_event};
use freemapper_course::{RawEvent, read_ppen, read_ppen_styled};
use freemapper_courseplan::omap::MapDocument;
use freemapper_courseplan::ppen_export::{Deletions, ExportNote, PpenExport, Target, export_ppen};
use freemapper_courseplan::ppen_import::import_ppen;
use freemapper_courseplan_model::{
    ControlCode, Course, CourseControl, CourseKind, Event, RelayPart, ScoreControl,
};

const AUDITED: [&str; 7] = [
    "sampleevent8.ppen",
    "specials.ppen",
    "course-data.ppen",
    "s3b-all.ppen",
    "s3b-kinds.ppen",
    "lincoln-park.ppen",
    "overlapper.ppen",
];

fn sample() -> RawEvent {
    read_ppen(&bytes("sampleevent8.ppen")).unwrap()
}

/// The fixture through import and export, onto its own bytes (`with_base`) or as a new file.
fn round_trip(name: &str, with_base: bool) -> (RawEvent, RawEvent) {
    let file = bytes(name);
    let map = frame_map(&file);
    let event = valid_event(&import_ppen(&file, &map).unwrap());
    let out = export_ppen(
        &event,
        &map,
        Target {
            base: with_base.then_some(file.as_slice()),
            linked: with_base,
            map_path: "map.omap".to_owned(),
            lang: "en",
            delete: Deletions::default(),
        },
    )
    .unwrap();
    (
        read_ppen(&file).unwrap(),
        read_ppen(out.text.as_bytes()).unwrap(),
    )
}

#[test]
fn an_event_equals_itself() {
    let e = sample();
    assert_eq!(diff_events(&e, &e), Vec::<String>::new());
}

#[test]
fn an_empty_event_equals_itself() {
    let mut e = sample();
    e.courses.clear();
    e.specials.clear();
    e.controls.clear();
    assert_eq!(diff_events(&e, &e), Vec::<String>::new());
}

#[test]
fn a_changed_field_is_named() {
    let a = sample();
    let mut b = a.clone();
    b.courses[0].first_control_number += 1;
    let name = a.courses[0].name.clone();
    assert_eq!(
        diff_events(&a, &b),
        vec![format!("course {name}.first_control_number")]
    );
}

#[test]
fn a_moved_control_beyond_tolerance_is_named() {
    let a = sample();
    let i = a
        .controls
        .iter()
        .position(|c| c.position.is_some())
        .unwrap();
    let code = a.controls[i].code.clone();
    let mut b = a.clone();
    b.controls[i].position.as_mut().unwrap().x_mm += 0.01;
    assert_eq!(
        diff_events(&a, &b),
        vec![format!("control {code}.position")]
    );
    let mut c = a.clone();
    c.controls[i].position.as_mut().unwrap().x_mm += 0.0001;
    assert_eq!(diff_events(&a, &c), Vec::<String>::new());
}

#[test]
fn a_missing_course_is_named_once() {
    let a = sample();
    let mut b = a.clone();
    let gone = b.courses.remove(0).name;
    assert_eq!(diff_events(&a, &b), vec![format!("course {gone} missing")]);
    assert_eq!(diff_events(&b, &a), vec![format!("course {gone} extra")]);
}

#[test]
fn a_changed_leg_names_the_course_field_once() {
    let a = sample();
    let i = a.courses.iter().position(|c| c.legs.len() > 1).unwrap();
    let mut b = a.clone();
    for leg in &mut b.courses[i].legs {
        leg.marked_route = !leg.marked_route;
    }
    assert_eq!(
        diff_events(&a, &b),
        vec![format!("course {}.legs", a.courses[i].name)]
    );
}

#[test]
fn fixtures_survive_import_and_export_onto_their_own_file() {
    for name in AUDITED {
        let (a, b) = round_trip(name, true);
        assert_eq!(diff_events(&a, &b), Vec::<String>::new(), "{name}");
    }
}

/// The gaps the audit knows, each with its owner. The same ids are the rows of the gap table in ADR 0117,
/// and `the_known_gap_list_is_the_adr_table` keeps both equal. The first six are found by the tests of this
/// file, the last four are what freemapper-print does with a field (its AGENTS.md) and are only listed.
const KNOWN_GAPS: [(&str, &str); 10] = [
    ("gap-score-course", "courseplan"),
    ("gap-team-relay-course", "courseplan"),
    ("gap-import-skipped-courses", "courseplan"),
    ("gap-map-exchange", "courseplan"),
    ("gap-description-standard", "courseplan"),
    ("gap-circle-gap-precision", "courseplan"),
    ("gap-print-first-number", "print"),
    ("gap-print-flag-part", "print"),
    ("gap-print-score", "print"),
    ("gap-print-forks", "print"),
];

fn lincoln() -> (MapDocument, Event) {
    let file = bytes("lincoln-park.ppen");
    let map = frame_map(&file);
    let event = valid_event(&import_ppen(&file, &map).unwrap());
    (map, event)
}

fn export_new(event: &Event, map: &MapDocument) -> PpenExport {
    export_ppen(
        event,
        map,
        Target {
            base: None,
            linked: false,
            map_path: "map.omap".to_owned(),
            lang: "en",
            delete: Deletions::default(),
        },
    )
    .unwrap()
}

fn codes(names: &[&str]) -> Vec<CourseControl> {
    let mut proto = lincoln().1.courses[0].clone();
    let CourseKind::Individual { controls } = &mut proto.kind else {
        unreachable!()
    };
    controls.retain(|c| names.contains(&c.code.0.as_str()));
    controls.clone()
}

/// A project with the course `Short` and a second course `Extra` of the given kind. Returns the event as
/// the `.ppen` would hold it if it could (`Extra` an individual course), the event as the export gives it,
/// and the export.
fn with_extra(kind: CourseKind) -> (RawEvent, RawEvent, PpenExport) {
    let (map, mut event) = lincoln();
    let mut extra: Course = event.courses[0].clone();
    extra.name = "Extra".to_owned();
    extra.ppen_id = None;
    extra.kind = CourseKind::Individual {
        controls: codes(&["31", "32"]),
    };
    event.courses.push(extra);
    let wanted = read_ppen(export_new(&event, &map).text.as_bytes()).unwrap();
    event.courses[1].kind = kind;
    let out = export_new(&event, &map);
    let got = read_ppen(out.text.as_bytes()).unwrap();
    (wanted, got, out)
}

fn skipped(out: &PpenExport, kind: &str) -> bool {
    out.notes.iter().any(|n| {
        matches!(n, ExportNote::CourseSkipped { course, kind: k } if course == "Extra" && *k == kind)
    })
}

#[test]
fn a_score_course_is_skipped_by_the_ppen_export_and_named() {
    let (wanted, got, out) = with_extra(CourseKind::Score {
        time_limit_min: 45,
        penalty_per_min: None,
        controls: vec![ScoreControl {
            code: ControlCode("31".into()),
            value: 3,
        }],
        links: vec![],
    });
    assert_eq!(diff_events(&wanted, &got), vec!["course Extra missing"]);
    assert!(skipped(&out, "score"), "{:?}", out.notes);
}

#[test]
fn team_and_relay_courses_are_skipped_the_same_way() {
    let (wanted, got, out) = with_extra(CourseKind::Team {
        team_size: 2,
        mandatory: codes(&["31"]),
        free: vec![ControlCode("32".into())],
    });
    assert_eq!(diff_events(&wanted, &got), vec!["course Extra missing"]);
    assert!(skipped(&out, "team"), "{:?}", out.notes);
    let (wanted, got, out) = with_extra(CourseKind::Relay {
        legs: 2,
        parts: vec![RelayPart::Common {
            controls: codes(&["31", "32"]),
        }],
    });
    assert_eq!(diff_events(&wanted, &got), vec!["course Extra missing"]);
    assert!(skipped(&out, "relay"), "{:?}", out.notes);
}

/// Whether the stops of the course differ only in circle gap angles, by less than 0.01 degrees.
fn only_gap_angles_differ(a: &RawEvent, b: &RawEvent, course: &str) -> bool {
    let stops = |e: &RawEvent| {
        e.courses
            .iter()
            .find(|c| c.name == course)
            .unwrap()
            .stops
            .clone()
    };
    let (sa, sb) = (stops(a), stops(b));
    sa.len() == sb.len()
        && sa.iter().zip(&sb).all(|(x, y)| {
            x.control == y.control
                && x.kind == y.kind
                && x.circle_gaps.len() == y.circle_gaps.len()
                && x.circle_gaps
                    .iter()
                    .zip(&y.circle_gaps)
                    .all(|(p, q)| (p.0 - q.0).abs() <= 0.0051 && (p.1 - q.1).abs() <= 0.0051)
        })
}

/// The ids of the gaps a fixture shows when its project is exported as a new file, from the entries of
/// `diff_events`. An entry no gap explains stops the test.
fn gap_ids(name: &str) -> Vec<&'static str> {
    let (mut a, mut b) = round_trip(name, false);
    // The title of the new file is the project's, not a field of the event.
    b.source.event_name = a.source.event_name.clone();
    // The frame map of the test is the box of the controls; the descriptions box of this fixture lies outside
    // it and is not imported.
    if name == "sampleevent8.ppen" {
        a.specials
            .retain(|s| !matches!(s, freemapper_course::Special::Descriptions { .. }));
    }
    let mut ids: Vec<&'static str> = Vec::new();
    for entry in diff_events(&a, &b) {
        let id = if entry.ends_with(".description") {
            "gap-description-standard"
        } else if entry.contains("XCHG") || entry.starts_with("course Exchanges.") {
            "gap-map-exchange"
        } else if entry.ends_with(" missing") && entry.starts_with("course ") {
            "gap-import-skipped-courses"
        } else if let Some(course) = entry
            .strip_prefix("course ")
            .and_then(|e| e.strip_suffix(".stops"))
        {
            assert!(only_gap_angles_differ(&a, &b, course), "{name}: {entry}");
            "gap-circle-gap-precision"
        } else {
            panic!("{name}: no gap explains {entry}");
        };
        if !ids.contains(&id) {
            ids.push(id);
        }
    }
    ids.sort_unstable();
    ids
}

#[test]
fn a_new_ppen_file_shows_exactly_the_known_gaps() {
    let expected: [(&str, &[&str]); 7] = [
        (
            "sampleevent8.ppen",
            &["gap-description-standard", "gap-map-exchange"],
        ),
        (
            "specials.ppen",
            &["gap-circle-gap-precision", "gap-description-standard"],
        ),
        (
            "course-data.ppen",
            &["gap-description-standard", "gap-import-skipped-courses"],
        ),
        (
            "s3b-all.ppen",
            &["gap-circle-gap-precision", "gap-description-standard"],
        ),
        (
            "s3b-kinds.ppen",
            &["gap-circle-gap-precision", "gap-description-standard"],
        ),
        (
            "lincoln-park.ppen",
            &["gap-circle-gap-precision", "gap-description-standard"],
        ),
        (
            "overlapper.ppen",
            &[
                "gap-circle-gap-precision",
                "gap-description-standard",
                "gap-import-skipped-courses",
            ],
        ),
    ];
    for (name, ids) in expected {
        assert_eq!(gap_ids(name), ids, "{name}");
    }
}

#[test]
fn the_known_gap_list_is_the_adr_table() {
    let dir = format!("{}/../../docs/adr", env!("CARGO_MANIFEST_DIR"));
    let adr = std::fs::read_dir(&dir)
        .unwrap()
        .filter_map(Result::ok)
        .find(|e| e.file_name().to_string_lossy().starts_with("0117-"))
        .expect("docs/adr/0117-*.md");
    let text = std::fs::read_to_string(adr.path()).unwrap();
    let rows: Vec<(String, String)> = text
        .lines()
        .filter(|l| l.starts_with("| gap-"))
        .map(|l| {
            let cells: Vec<&str> = l.split('|').map(str::trim).collect();
            (cells[1].to_owned(), cells[3].to_owned())
        })
        .collect();
    let known: Vec<(String, String)> = KNOWN_GAPS
        .iter()
        .map(|(id, owner)| ((*id).to_owned(), (*owner).to_owned()))
        .collect();
    assert_eq!(rows, known);
}

#[test]
fn the_looks_of_texts_and_lines_survive_a_new_file() {
    for name in ["specials.ppen", "s3b-all.ppen", "s3b-kinds.ppen"] {
        let file = bytes(name);
        let map = frame_map(&file);
        let event = valid_event(&import_ppen(&file, &map).unwrap());
        let out = export_new(&event, &map);
        let a = read_ppen_styled(&file).unwrap();
        let b = read_ppen_styled(out.text.as_bytes()).unwrap();
        assert!(!a.1.is_empty(), "{name} has a look to lose");
        assert_eq!(
            diff_styles((&a.0, &a.1), (&b.0, &b.1)),
            Vec::<String>::new(),
            "{name}"
        );
    }
}
