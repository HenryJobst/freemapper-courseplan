// SPDX-License-Identifier: AGPL-3.0-or-later

//! The loss audit of M2 (ADR 0117): which fields of core's `CourseEvent` survive the way from the project to
//! the `.ppen`. `diff_events` names the fields that differ; the fixtures go through import and export and the
//! re-read event is compared with the original.

mod common;

use common::event_diff::{diff_events, diff_styles};
use common::{bytes, frame_map, valid_event};
use freemapper_course::{ControlKind, Description, RawEvent, Stop, read_ppen, read_ppen_styled};
use freemapper_courseplan::omap::MapDocument;
use freemapper_courseplan::ppen_export::{Deletions, ExportNote, PpenExport, Target, export_ppen};
use freemapper_courseplan::ppen_import::{ImportNote, import_ppen};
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

/// The gaps the audit knows, each with its owner. The same ids are the rows of the gap tables in ADR 0117,
/// and `the_known_gap_list_is_the_adr_table` keeps both equal. The first six are found by the tests of this
/// file. The last three are what freemapper-print does with a field (its ADRs 0033 and 0037 and its
/// changelog) and are only listed.
const KNOWN_GAPS: [(&str, &str); 10] = [
    ("gap-score-course", "courseplan"),
    ("gap-score-points-from-code", "courseplan"),
    ("gap-team-relay-course", "courseplan"),
    ("gap-import-skipped-courses", "courseplan"),
    ("gap-map-exchange", "courseplan"),
    ("gap-description-standard", "courseplan"),
    ("gap-circle-gap-precision", "courseplan"),
    ("gap-print-first-number", "print"),
    ("gap-print-flag-part", "print"),
    ("gap-print-forks", "print"),
];

/// An id of `KNOWN_GAPS`; a test that names a gap goes through this, so an id the ADR lacks fails.
fn gap(id: &'static str) -> &'static str {
    assert!(KNOWN_GAPS.iter().any(|(k, _)| *k == id), "{id}");
    id
}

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
fn a_score_course_arrives_but_its_limits_do_not() {
    let (_, got, out) = with_extra(CourseKind::Score {
        time_limit_min: 45,
        penalty_per_min: None,
        controls: vec![ScoreControl {
            code: ControlCode("31".into()),
            value: 3,
        }],
        links: vec![],
    });
    let extra = course_of(&got, "Extra");
    assert_eq!(extra.kind, freemapper_course::CourseKind::Score);
    let points: Vec<Option<u32>> = extra.stops.iter().map(|s| s.points).collect();
    assert!(points.contains(&Some(3)), "{points:?}");
    assert!(!skipped(&out, "score"), "{:?}", out.notes);
    assert!(
        out.notes.iter().any(|n| matches!(
            n,
            ExportNote::ScoreDetailsNotStored { course } if course == "Extra"
        )),
        "{}: {:?}",
        gap("gap-score-course"),
        out.notes
    );
}

#[test]
fn team_and_relay_courses_are_skipped_the_same_way() {
    let (wanted, got, out) = with_extra(CourseKind::Team {
        team_size: 2,
        mandatory: codes(&["31"]),
        free: vec![ControlCode("32".into())],
    });
    assert_eq!(diff_events(&wanted, &got), vec!["course Extra missing"]);
    assert!(
        skipped(&out, "team"),
        "{}: {:?}",
        gap("gap-team-relay-course"),
        out.notes
    );
    let (wanted, got, out) = with_extra(CourseKind::Relay {
        legs: 2,
        parts: vec![RelayPart::Common {
            controls: codes(&["31", "32"]),
        }],
    });
    assert_eq!(diff_events(&wanted, &got), vec!["course Extra missing"]);
    assert!(
        skipped(&out, "relay"),
        "{}: {:?}",
        gap("gap-team-relay-course"),
        out.notes
    );
}

/// Largest difference of a circle gap angle that the project's two decimals explain, in degrees.
const ANGLE_TOLERANCE: f64 = 0.0051;

/// Whether two stops are equal in every field, circle gap angles within `ANGLE_TOLERANCE`.
fn stop_equal(x: &Stop, y: &Stop) -> bool {
    let mut x = x.clone();
    let near = x.circle_gaps.len() == y.circle_gaps.len()
        && x.circle_gaps.iter().zip(&y.circle_gaps).all(|(p, q)| {
            (p.0 - q.0).abs() <= ANGLE_TOLERANCE && (p.1 - q.1).abs() <= ANGLE_TOLERANCE
        });
    if near {
        x.circle_gaps = y.circle_gaps.clone();
    }
    x == *y
}

fn course_of<'a>(
    e: &'a RawEvent,
    name: &str,
) -> &'a freemapper_course::Course<freemapper_course::RawPoint> {
    e.courses.iter().find(|c| c.name == name).unwrap()
}

/// The spelling the new file gives a description: the 2018 standard, `10.2` as `10.2single`, a symbol its
/// column lacks left out. Everything else must be equal.
fn description_differs_as_known(a: &Description, b: &Description) -> bool {
    b.standard == "2018"
        && a.column_f_text == b.column_f_text
        && a.columns.iter().zip(&b.columns).all(|(x, y)| {
            x == y
                || y.is_none()
                || x.as_deref() == Some("10.2") && y.as_deref() == Some("10.2single")
        })
}

/// The ids of the gaps a fixture shows when its project is exported as a new file, from the entries of
/// `diff_events`. Each kind of entry is checked against exactly the difference its gap names; any other
/// difference stops the test.
fn gap_ids(name: &str) -> Vec<&'static str> {
    let file = bytes(name);
    let notes = import_ppen(&file, &frame_map(&file)).unwrap().notes;
    let (mut a, mut b) = round_trip(name, false);
    // Harness limit 1: the title of the new file is the project's, not a field of the event.
    b.source.event_name = a.source.event_name.clone();
    // Harness limit 2: the frame map is the box of the controls; the descriptions box of this fixture lies
    // outside it and is not imported.
    if name == "sampleevent8.ppen" {
        a.specials
            .retain(|s| !matches!(s, freemapper_course::Special::Descriptions { .. }));
    }
    let mut ids: Vec<&'static str> = Vec::new();
    for entry in diff_events(&a, &b) {
        let id = if let Some(code) = entry
            .strip_prefix("control ")
            .and_then(|e| e.strip_suffix(".description"))
        {
            let find = |e: &RawEvent| {
                e.controls
                    .iter()
                    .find(|c| c.code == code)
                    .unwrap()
                    .description
                    .clone()
            };
            let (da, db) = (find(&a).unwrap(), find(&b).unwrap());
            assert!(
                description_differs_as_known(&da, &db),
                "{name}: {entry}: {da:?} {db:?}"
            );
            gap("gap-description-standard")
        } else if let Some(code) = entry
            .strip_prefix("control ")
            .and_then(|e| e.strip_suffix(" missing"))
        {
            let control = a.controls.iter().find(|c| c.code == code).unwrap();
            assert_eq!(control.kind, ControlKind::MapExchange, "{name}: {entry}");
            gap("gap-map-exchange")
        } else if let Some(course) = entry
            .strip_prefix("course ")
            .and_then(|e| e.strip_suffix(" missing"))
        {
            assert!(
                notes
                    .iter()
                    .any(|n| matches!(n, ImportNote::Skipped { course: c, .. } if c == course)),
                "{name}: {entry}: the import did not skip it"
            );
            gap("gap-import-skipped-courses")
        } else if let Some((course, field)) = entry
            .strip_prefix("course ")
            .and_then(|e| e.rsplit_once('.'))
        {
            let (ca, cb) = (course_of(&a, course), course_of(&b, course));
            let exchange = |code: &str| {
                a.controls
                    .iter()
                    .any(|c| c.code == code && c.kind == ControlKind::MapExchange)
            };
            if ca
                .stops
                .iter()
                .any(|s| s.kind == Some(ControlKind::MapExchange) || exchange(&s.control))
            {
                // Map exchange: the stops of exchange controls go, and the exchange kind and map flip of a stop.
                let wanted: Vec<Stop> = ca
                    .stops
                    .iter()
                    .filter(|s| !exchange(&s.control))
                    .map(|s| Stop {
                        kind: s.kind.filter(|k| *k != ControlKind::MapExchange),
                        map_flip: s.map_flip && s.kind != Some(ControlKind::MapExchange),
                        ..s.clone()
                    })
                    .collect();
                assert!(
                    wanted.len() == cb.stops.len()
                        && wanted.iter().zip(&cb.stops).all(|(x, y)| stop_equal(x, y)),
                    "{name}: {entry}"
                );
                assert_eq!(cb.legs.len() + 1, cb.stops.len(), "{name}: {entry}");
                assert!(["stops", "legs"].contains(&field), "{name}: {entry}");
                gap("gap-map-exchange")
            } else if ca.kind == freemapper_course::CourseKind::Score
                && ca.stops.len() == cb.stops.len()
                && ca.stops.iter().zip(&cb.stops).all(|(x, y)| {
                    stop_equal(
                        &Stop {
                            points: y.points,
                            ..x.clone()
                        },
                        y,
                    )
                })
            {
                // The model takes the value from the code, so a file without `points` gains them.
                assert_eq!(field, "stops", "{name}: {entry}");
                gap("gap-score-points-from-code")
            } else {
                assert_eq!(field, "stops", "{name}: {entry}");
                assert!(
                    ca.stops.len() == cb.stops.len()
                        && ca
                            .stops
                            .iter()
                            .zip(&cb.stops)
                            .all(|(x, y)| stop_equal(x, y)),
                    "{name}: {entry}"
                );
                gap("gap-circle-gap-precision")
            }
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
            &["gap-description-standard", "gap-score-points-from-code"],
        ),
    ];
    for (name, ids) in expected {
        assert_eq!(gap_ids(name), ids, "{name}");
        for id in ids {
            gap(id);
        }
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
    for name in ["specials.ppen", "s3b-all.ppen"] {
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

#[test]
fn a_description_spelling_is_pinned() {
    // `10.2` is written as `10.2single` and the standard becomes 2018; column E of this control (5.2) is
    // left out because Purple Pen's column lacks it.
    let (a, b) = round_trip("lincoln-park.ppen", false);
    let columns = |e: &RawEvent| {
        e.controls
            .iter()
            .find(|c| c.code == "32")
            .unwrap()
            .description
            .clone()
            .unwrap()
    };
    let (da, db) = (columns(&a), columns(&b));
    assert_eq!(
        (da.standard.as_str(), db.standard.as_str()),
        ("2004", "2018")
    );
    assert_eq!(da.columns[3].as_deref(), Some("10.2"));
    assert_eq!(db.columns[3].as_deref(), Some("10.2single"));
    assert_eq!(da.columns[2].as_deref(), Some("5.2"));
    assert_eq!(db.columns[2], None);
}

#[test]
fn an_edited_project_reaches_the_file_it_is_linked_to() {
    // The no-op export onto the base keeps the base. An edit must still arrive, and only the edit.
    let file = bytes("lincoln-park.ppen");
    let map = frame_map(&file);
    let mut event = valid_event(&import_ppen(&file, &map).unwrap());
    event
        .controls
        .iter_mut()
        .find(|c| c.code.0 == "31")
        .unwrap()
        .map_mm
        .x += 1.0;
    event.courses[0].first_control_number = 5;
    let out = export_ppen(
        &event,
        &map,
        Target {
            base: Some(&file),
            linked: true,
            map_path: "map.omap".to_owned(),
            lang: "en",
            delete: Deletions::default(),
        },
    )
    .unwrap();
    let (a, b) = (
        read_ppen(&file).unwrap(),
        read_ppen(out.text.as_bytes()).unwrap(),
    );
    assert_eq!(
        diff_events(&a, &b),
        vec!["control 31.position", "course Short.first_control_number"]
    );
}
