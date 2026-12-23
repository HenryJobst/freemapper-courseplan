// SPDX-License-Identifier: AGPL-3.0-or-later

//! Tests of the edit operations.

use freemapper_courseplan::check::Place;
use freemapper_courseplan::edit::*;
use freemapper_courseplan::transform::TransformError;
use freemapper_courseplan_model::{
    AcceptedFinding, CircleGap, Class, Control, ControlCode, ControlDescription, ControlKind,
    Course, CourseControl, CourseDataError, CourseKind, Event, EventMeta, FORMAT_VERSION, FlagKind,
    FlagPart, Flagging, GapError, IssueLead, LegGap, LegRef, MapPoint, ModelError, NumberPlacement,
    ScoreControl, Sources, SpecialObject,
};

fn code(s: &str) -> ControlCode {
    ControlCode(s.to_owned())
}

fn pt(x: f64, y: f64) -> MapPoint {
    MapPoint { x, y }
}

fn cc(s: &str) -> CourseControl {
    CourseControl {
        exchange: false,
        flip: false,
        circle_gaps: Vec::new(),
        leg_gaps: Vec::new(),
        code: code(s),
        number: None,
        bends: vec![],
        taped: false,
        flag_part: None,
        sheet_after: None,
        sheet_before: None,
    }
}

fn control(s: &str) -> Control {
    Control {
        issue_at: Default::default(),
        punch: None,
        ppen_id: None,
        code: code(s),
        kind: ControlKind::Control,
        map_mm: pt(10.0, 10.0),
        description: ControlDescription::default(),
        number: None,
        sheet: Default::default(),
    }
}

fn course(name: &str, kind: CourseKind) -> Course {
    Course {
        start_leg_gaps: Vec::new(),
        finish_circle_gaps: Vec::new(),
        ppen_id: None,
        name: name.to_owned(),
        classes: vec!["H21".to_owned()],
        start: "S1".to_owned(),
        finish: "F1".to_owned(),
        start_bends: vec![],
        start_taped: false,
        print_area: None,
        climb_m: None,
        planned_print_scale: None,
        kind,
        secondary_title: None,
        length_override_m: None,
        load: None,
        hide_from_reports: false,
        first_control_number: 1,
        score_column: Default::default(),
        start_flag_part: None,
        map_issue: None,
    }
}

fn individual(codes: &[&str]) -> CourseKind {
    CourseKind::Individual {
        controls: codes.iter().map(|c| cc(c)).collect(),
    }
}

fn event() -> Event {
    Event {
        punch_card: None,
        appearance: None,
        format: FORMAT_VERSION,
        event: EventMeta {
            title: "T".to_owned(),
            date: None,
            organizer: None,
            discipline: Default::default(),
            rule_profile: "wkb-2026".to_owned(),
            rule_overlays: Vec::new(),
            start_window_min: None,
        },
        sources: Sources {
            ppen_course_data: false,
            map: "a.omap".into(),
            ppen: None,
            ppen_extras: 0,
        },
        classes: vec![Class {
            name: "H21".to_owned(),
            rule_category: None,
            expected_starters: None,
        }],
        controls: vec![control("31"), control("32"), control("33")],
        specials: vec![
            SpecialObject::Start {
                id: "S1".to_owned(),
                ppen_id: None,
                map_mm: pt(0.0, 0.0),
                description: Default::default(),
                sheet: Default::default(),
            },
            SpecialObject::Finish {
                id: "F1".to_owned(),
                ppen_id: None,
                map_mm: pt(1.0, 1.0),
                description: Default::default(),
                sheet: Default::default(),
            },
        ],
        courses: vec![
            course("A", individual(&["31", "32"])),
            course("B", individual(&["33", "32"])),
        ],
        accepted_findings: vec![],
        sync: None,
        score: None,
        rejected_sites: Vec::new(),
        descriptions: None,
    }
}

fn extent() -> Option<(MapPoint, MapPoint)> {
    Some((pt(-100.0, -50.0), pt(100.0, 50.0)))
}

/// Sets the stops of an individual course without the edit's bookkeeping, as an edited file would.
fn raw_codes(event: &mut Event, name: &str, codes: &[&str]) {
    let course = event.courses.iter_mut().find(|c| c.name == name).unwrap();
    course.kind = individual(codes);
}

fn codes_of(event: &Event, name: &str) -> Vec<String> {
    match &event.courses.iter().find(|c| c.name == name).unwrap().kind {
        CourseKind::Individual { controls } => controls.iter().map(|c| c.code.0.clone()).collect(),
        _ => panic!("not individual"),
    }
}

#[test]
fn next_free_code_skips_used() {
    let mut e = event();
    e.controls = vec![control("31"), control("32"), control("34"), control("S1")];
    assert_eq!(next_free_code(&e), code("33"));
}

#[test]
fn add_control_takes_next_free_code_and_refuses_taken() {
    let mut e = event();
    let got = add_control(&mut e, extent(), pt(1.0, 2.0), None, ControlKind::Control).unwrap();
    assert_eq!(got, code("34"));
    let err = add_control(
        &mut e,
        extent(),
        pt(1.0, 2.0),
        Some(code("31")),
        ControlKind::Control,
    )
    .unwrap_err();
    assert_eq!(err, EditError::CodeTaken(code("31")));
}

#[test]
fn add_control_outside_map_is_refused() {
    let mut e = event();
    let before = e.clone();
    let err =
        add_control(&mut e, extent(), pt(100.5, 0.0), None, ControlKind::Control).unwrap_err();
    assert!(matches!(err, EditError::OutsideMap { .. }));
    let text = err.to_string();
    assert!(
        text.contains("(-100.0, -50.0)") && text.contains("(100.0, 50.0)"),
        "{text}"
    );
    assert_eq!(e, before);
    // The edge is inside, and no extent skips the check.
    add_control(
        &mut e,
        extent(),
        pt(100.0, 50.0),
        None,
        ControlKind::Control,
    )
    .unwrap();
    add_control(&mut e, None, pt(1e4, 0.0), None, ControlKind::Control).unwrap();
}

#[test]
fn move_control_checks_extent_and_existence() {
    let mut e = event();
    move_control(
        &mut e,
        extent(),
        &code("31"),
        pt(5.0, 5.0),
        MoveScope::Everywhere,
    )
    .unwrap();
    assert_eq!(e.controls[0].map_mm, pt(5.0, 5.0));
    assert!(matches!(
        move_control(
            &mut e,
            extent(),
            &code("31"),
            pt(500.0, 0.0),
            MoveScope::Everywhere
        ),
        Err(EditError::OutsideMap { .. })
    ));
    assert!(matches!(
        move_control(
            &mut e,
            extent(),
            &code("99"),
            pt(0.0, 0.0),
            MoveScope::Everywhere
        ),
        Err(EditError::NotFound {
            what: "control",
            ..
        })
    ));
}

#[test]
fn remove_control_takes_it_out_of_courses() {
    let mut e = event();
    let removed = remove_control(&mut e, &code("32")).unwrap();
    assert_eq!(removed.courses, ["A", "B"]);
    assert!(removed.cleared.is_empty());
    assert_eq!(codes_of(&e, "A"), ["31"]);
    assert_eq!(codes_of(&e, "B"), ["33"]);
    assert!(e.controls.iter().all(|c| c.code != code("32")));
}

#[test]
fn remove_control_used_by_score_course_is_refused() {
    let mut e = event();
    e.courses.push(course(
        "S",
        CourseKind::Score {
            time_limit_min: 60,
            penalty_per_min: Some(1),
            controls: vec![ScoreControl {
                code: code("32"),
                value: 10,
            }],
            links: vec![],
        },
    ));
    let before = e.clone();
    let err = remove_control(&mut e, &code("32")).unwrap_err();
    assert_eq!(
        err,
        EditError::InUse {
            id: "32".to_owned(),
            courses: vec!["S".to_owned()]
        }
    );
    assert_eq!(e, before);
}

#[test]
fn describe_and_central_number_edit_the_control() {
    let mut e = event();
    let d = ControlDescription {
        d: Some("1.8".to_owned()),
        ..Default::default()
    };
    describe_control(&mut e, &code("31"), d.clone()).unwrap();
    let n = NumberPlacement {
        direction: 90.0,
        gap_mm: 1.0,
    };
    set_central_number(&mut e, &code("31"), Some(n.clone())).unwrap();
    assert_eq!(e.controls[0].description, d);
    assert_eq!(e.controls[0].number, Some(n));
    set_central_number(&mut e, &code("31"), None).unwrap();
    assert_eq!(e.controls[0].number, None);
}

fn described(c: &str, d: &str, e: &str, f: &str, g: &str) -> ControlDescription {
    let some = |s: &str| (!s.is_empty()).then(|| s.to_owned());
    ControlDescription {
        c: some(c),
        d: some(d),
        e: some(e),
        f: some(f),
        g: some(g),
        h: None,
        f_text: None,
    }
}

#[test]
fn describe_refuses_symbols_that_do_not_fit_their_column() {
    let mut e = event();
    let before = e.clone();
    // A G symbol in D, an unknown id, a D-only column D symbol in G, a bend in D.
    for (column, d) in [
        ('D', described("", "12.1N", "", "", "")),
        ('D', described("", "zzz", "", "", "")),
        ('G', described("", "", "", "", "1.3")),
        ('D', described("", "11.1", "", "", "")),
        ('C', described("1.3", "", "", "", "")),
    ] {
        match describe_control(&mut e, &code("31"), d) {
            Err(EditError::BadSymbol { column: c, .. }) => assert_eq!(c, column),
            other => panic!("{other:?}"),
        }
        assert_eq!(e, before);
    }
}

#[test]
fn describe_accepts_what_the_export_accepts() {
    let mut e = event();
    for d in [
        described("0.1N", "5.2", "", "11.1", "12.1N"),
        // E takes D symbols and its own.
        described("", "1.3", "1.3", "10.1", ""),
        described("", "1.3", "8.1", "", "12.14"),
    ] {
        describe_control(&mut e, &code("31"), d.clone()).unwrap();
        assert_eq!(e.controls[0].description, d);
    }
}

#[test]
fn describe_leaves_untouched_ids_alone() {
    let mut e = event();
    // An id written by hand or by an older version stays, as long as the edit does not change that column.
    e.controls[0].description = described("", "zzz", "", "", "");
    let d = described("0.1N", "zzz", "", "", "");
    describe_control(&mut e, &code("31"), d.clone()).unwrap();
    assert_eq!(e.controls[0].description, d);
    let changed = described("0.1N", "yyy", "", "", "");
    assert!(matches!(
        describe_control(&mut e, &code("31"), changed),
        Err(EditError::BadSymbol { column: 'D', .. })
    ));
}

#[test]
fn set_course_controls_keeps_data_per_visit() {
    let mut e = event();
    let b1 = vec![pt(1.0, 1.0)];
    let b2 = vec![pt(2.0, 2.0)];
    let number = |direction: f64| {
        Some(NumberPlacement {
            direction,
            gap_mm: 0.5,
        })
    };
    let CourseKind::Individual { controls } = &mut e.courses[0].kind else {
        unreachable!()
    };
    *controls = vec![
        CourseControl {
            exchange: false,
            flip: false,
            bends: b1.clone(),
            number: number(10.0),
            ..cc("31")
        },
        cc("32"),
        CourseControl {
            exchange: false,
            flip: false,
            bends: b2.clone(),
            taped: true,
            number: number(20.0),
            ..cc("31")
        },
    ];
    // The first visit of 31 still runs to 32 and keeps its bends; the second ran to the finish
    // and now runs to 33, so it loses bends and taped flag. Both keep their numbers.
    let cleared = set_course_controls(
        &mut e,
        "A",
        &[code("31"), code("32"), code("31"), code("33")],
    )
    .unwrap();
    assert_eq!(cleared.cleared, [leg("A", 3)]);
    let CourseKind::Individual { controls } = &e.courses[0].kind else {
        unreachable!()
    };
    assert_eq!(controls[0].bends, b1);
    assert_eq!(controls[0].number, number(10.0));
    assert!(controls[2].bends.is_empty() && !controls[2].taped);
    assert_eq!(controls[2].number, number(20.0));
    assert_eq!(controls[3], cc("33"));
    assert!(matches!(
        set_course_controls(&mut e, "A", &[code("99")]),
        Err(EditError::NotFound {
            what: "control",
            ..
        })
    ));
}

#[test]
fn remove_used_start_is_refused() {
    let mut e = event();
    let err = remove_special(&mut e, "S1").unwrap_err();
    assert_eq!(
        err,
        EditError::InUse {
            id: "S1".to_owned(),
            courses: vec!["A".to_owned(), "B".to_owned()]
        }
    );
    e.courses.retain(|c| c.name == "A");
    let err = remove_special(&mut e, "S1").unwrap_err();
    assert_eq!(
        err,
        EditError::InUse {
            id: "S1".to_owned(),
            courses: vec!["A".to_owned()]
        }
    );
}

#[test]
fn add_special_checks_id_and_points() {
    let mut e = event();
    let water = |id: &str, x: f64| SpecialObject::Water {
        id: id.to_owned(),
        ppen_id: None,
        map_mm: pt(x, 0.0),
        courses: vec![],
    };
    add_special(&mut e, extent(), water("w1", 0.0)).unwrap();
    assert_eq!(
        add_special(&mut e, extent(), water("w1", 0.0)),
        Err(EditError::IdTaken("w1".to_owned()))
    );
    assert!(matches!(
        add_special(&mut e, extent(), water("w2", 101.0)),
        Err(EditError::OutsideMap { .. })
    ));
    let route = SpecialObject::MarkedRoute {
        id: "m".to_owned(),
        ppen_id: None,
        points: vec![pt(0.0, 0.0), pt(0.0, 99.0)],
        courses: vec![],
    };
    assert!(matches!(
        add_special(&mut e, extent(), route),
        Err(EditError::OutsideMap { .. })
    ));
    remove_special(&mut e, "w1").unwrap();
    assert!(matches!(
        remove_special(&mut e, "w1"),
        Err(EditError::NotFound { .. })
    ));
}

#[test]
fn add_and_remove_course() {
    let mut e = event();
    add_course(&mut e, course("C", individual(&["31"]))).unwrap();
    assert!(matches!(
        add_course(&mut e, course("C", individual(&["31"]))),
        Err(EditError::Invalid(_))
    ));
    let team = course(
        "T",
        CourseKind::Team {
            team_size: 2,
            mandatory: vec![],
            free: vec![],
        },
    );
    assert_eq!(
        add_course(&mut e, team),
        Err(EditError::NotSupported {
            course: "T".to_owned()
        })
    );
    remove_course(&mut e, "C").unwrap();
    assert!(matches!(
        remove_course(&mut e, "C"),
        Err(EditError::NotFound { what: "course", .. })
    ));
}

#[test]
fn set_leg_and_course_number() {
    let mut e = event();
    set_leg(
        &mut e,
        extent(),
        "A",
        LegStart::Start,
        vec![pt(3.0, 3.0)],
        Flagging::All,
    )
    .unwrap();
    assert_eq!(e.courses[0].start_bends, vec![pt(3.0, 3.0)]);
    assert!(e.courses[0].start_taped);
    // The leg after the last control runs to the finish.
    set_leg(
        &mut e,
        extent(),
        "A",
        LegStart::After(1),
        vec![pt(4.0, 4.0)],
        Flagging::None,
    )
    .unwrap();
    let CourseKind::Individual { controls } = &e.courses[0].kind else {
        unreachable!()
    };
    assert_eq!(controls[1].bends, vec![pt(4.0, 4.0)]);
    let n = NumberPlacement {
        direction: 0.0,
        gap_mm: 0.5,
    };
    set_course_number(&mut e, "A", 0, Some(n.clone())).unwrap();
    let CourseKind::Individual { controls } = &e.courses[0].kind else {
        unreachable!()
    };
    assert_eq!(controls[0].number, Some(n.clone()));
    assert!(matches!(
        set_course_number(&mut e, "A", 2, Some(n)),
        Err(EditError::BadIndex { index: 2, .. })
    ));
}

#[test]
fn failed_operation_leaves_event_unchanged() {
    let mut e = event();
    let before = e.clone();
    let err = set_leg(
        &mut e,
        extent(),
        "A",
        LegStart::After(5),
        vec![pt(1.0, 1.0)],
        Flagging::All,
    )
    .unwrap_err();
    assert_eq!(
        err,
        EditError::BadIndex {
            course: "A".to_owned(),
            index: 5
        }
    );
    assert_eq!(e, before);
}

#[test]
fn set_course_details_changes_only_given_values() {
    let mut e = event();
    set_course_details(
        &mut e,
        "A",
        CourseDetails {
            climb_m: Some(Some(40)),
            planned_print_scale: Some(Some(4000)),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(e.courses[0].climb_m, Some(40));
    assert_eq!(e.courses[0].classes, ["H21"]);
    set_course_details(
        &mut e,
        "A",
        CourseDetails {
            classes: Some(vec![]),
            climb_m: Some(None),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(e.courses[0].climb_m, None);
    assert_eq!(e.courses[0].planned_print_scale, Some(4000));
    assert!(e.courses[0].classes.is_empty());
}

#[test]
fn remove_class_also_clears_course_classes() {
    let mut e = event();
    add_class(
        &mut e,
        Class {
            name: "D21".to_owned(),
            rule_category: None,
            expected_starters: None,
        },
    )
    .unwrap();
    e.courses[0].classes.push("D21".to_owned());
    remove_class(&mut e, "H21").unwrap();
    assert_eq!(e.classes.len(), 1);
    assert_eq!(e.courses[0].classes, ["D21"]);
    assert!(e.courses[1].classes.is_empty());
    assert!(matches!(
        remove_class(&mut e, "H21"),
        Err(EditError::NotFound { what: "class", .. })
    ));
}

#[test]
fn team_course_edit_is_not_supported() {
    let mut e = event();
    e.courses.push(course(
        "T",
        CourseKind::Team {
            team_size: 2,
            mandatory: vec![cc("31")],
            free: vec![],
        },
    ));
    let not_supported = EditError::NotSupported {
        course: "T".to_owned(),
    };
    assert_eq!(
        set_course_controls(&mut e, "T", &[code("31")]),
        Err(not_supported.clone())
    );
    assert_eq!(
        set_leg(
            &mut e,
            extent(),
            "T",
            LegStart::Start,
            vec![],
            Flagging::None
        ),
        Err(not_supported.clone())
    );
    assert_eq!(
        set_course_number(&mut e, "T", 0, None),
        Err(not_supported.clone())
    );
    assert_eq!(
        set_course_details(&mut e, "T", CourseDetails::default()),
        Err(not_supported)
    );
    assert!(matches!(
        remove_control(&mut e, &code("31")),
        Err(EditError::InUse { .. })
    ));
}

fn water(courses: &[&str]) -> SpecialObject {
    SpecialObject::Water {
        id: "w1".to_owned(),
        ppen_id: None,
        map_mm: pt(0.0, 0.0),
        courses: courses.iter().map(|c| (*c).to_owned()).collect(),
    }
}

#[test]
fn remove_course_drops_it_from_specials() {
    let mut e = event();
    e.specials.push(water(&["A", "B"]));
    remove_course(&mut e, "A").unwrap();
    assert_eq!(e.specials[2].courses(), ["B"]);
    assert_eq!(e.courses.len(), 1);
}

#[test]
fn remove_course_refuses_when_a_special_would_lose_its_only_course() {
    let mut e = event();
    e.specials.push(water(&["A"]));
    let before = e.clone();
    assert_eq!(
        remove_course(&mut e, "A"),
        Err(EditError::SpecialWouldCoverAllCourses {
            course: "A".to_owned(),
            specials: vec!["w1".to_owned()]
        })
    );
    assert_eq!(e, before);
}

#[test]
fn set_special_courses_assigns_checks_and_widens() {
    let mut e = event();
    e.specials.push(water(&[]));
    set_special_courses(&mut e, "w1", vec!["B".to_owned(), "A".to_owned()]).unwrap();
    assert_eq!(e.specials[2].courses(), ["B", "A"]);
    let before = e.clone();
    assert_eq!(
        set_special_courses(&mut e, "w1", vec!["A".to_owned(), "A".to_owned()]),
        Err(EditError::Invalid(vec![
            freemapper_courseplan_model::ModelError::DuplicateCourseInSpecial {
                id: "w1".to_owned(),
                course: "A".to_owned()
            }
        ]))
    );
    assert!(matches!(
        set_special_courses(&mut e, "w1", vec!["Z".to_owned()]),
        Err(EditError::Invalid(_))
    ));
    assert_eq!(
        set_special_courses(&mut e, "S1", vec!["A".to_owned()]),
        Err(EditError::StartOrFinishHasNoCourses("S1".to_owned()))
    );
    assert!(matches!(
        set_special_courses(&mut e, "nope", vec![]),
        Err(EditError::NotFound {
            what: "special object",
            ..
        })
    ));
    assert_eq!(e, before);
    // An empty list means all courses; after that, removing a course needs nothing more.
    set_special_courses(&mut e, "w1", vec![]).unwrap();
    assert!(e.specials[2].courses().is_empty());
    remove_course(&mut e, "A").unwrap();
}

#[test]
fn move_unknown_control_outside_map_is_not_found() {
    let mut e = event();
    assert!(matches!(
        move_control(
            &mut e,
            extent(),
            &code("99"),
            pt(999.0, 0.0),
            MoveScope::Everywhere
        ),
        Err(EditError::NotFound {
            what: "control",
            ..
        })
    ));
}

#[test]
fn set_controls_on_team_course_is_not_supported_even_with_unknown_codes() {
    let mut e = event();
    e.courses.push(course(
        "T",
        CourseKind::Team {
            team_size: 2,
            mandatory: vec![cc("31")],
            free: vec![],
        },
    ));
    assert_eq!(
        set_course_controls(&mut e, "T", &[code("99")]),
        Err(EditError::NotSupported {
            course: "T".to_owned()
        })
    );
    assert!(matches!(
        set_course_controls(&mut e, "nope", &[code("99")]),
        Err(EditError::NotFound { what: "course", .. })
    ));
}

fn leg(course: &str, after: usize) -> ClearedLeg {
    ClearedLeg {
        course: course.to_owned(),
        after,
    }
}

/// Course A from S1 (0, 0) over 31 (10, 0), 32 (20, 0), 33 (30, 0) to F1 (40, 0), every leg with a
/// bend 5 mm off the line, the leg after 32 taped, and a number at 32.
fn bent_course() -> Event {
    let mut e = event();
    for (control, x) in e.controls.iter_mut().zip([10.0, 20.0, 30.0]) {
        control.map_mm = pt(x, 0.0);
    }
    e.controls.push(Control {
        map_mm: pt(25.0, 0.0),
        ..control("34")
    });
    e.specials[1] = SpecialObject::Finish {
        id: "F1".to_owned(),
        ppen_id: None,
        map_mm: pt(40.0, 0.0),
        description: Default::default(),
        sheet: Default::default(),
    };
    let course = &mut e.courses[0];
    course.start_bends = vec![pt(5.0, 5.0)];
    course.kind = CourseKind::Individual {
        controls: vec![
            CourseControl {
                exchange: false,
                flip: false,
                bends: vec![pt(15.0, 5.0)],
                ..cc("31")
            },
            CourseControl {
                exchange: false,
                flip: false,
                bends: vec![pt(25.0, 5.0)],
                taped: true,
                number: Some(NumberPlacement {
                    direction: 90.0,
                    gap_mm: 0.5,
                }),
                ..cc("32")
            },
            CourseControl {
                exchange: false,
                flip: false,
                bends: vec![pt(35.0, 5.0)],
                ..cc("33")
            },
        ],
    };
    e.courses.truncate(1);
    e
}

fn legs_of(e: &Event) -> Vec<(String, usize, bool)> {
    let CourseKind::Individual { controls } = &e.courses[0].kind else {
        unreachable!()
    };
    controls
        .iter()
        .map(|c| (c.code.0.clone(), c.bends.len(), c.taped))
        .collect()
}

#[test]
fn reorder_clears_only_the_legs_whose_next_stop_changed() {
    let mut e = bent_course();
    // 31 -> 32 stays, 32 -> 33 becomes 32 -> 34, 33 -> finish stays.
    let cleared = set_course_controls(
        &mut e,
        "A",
        &[code("31"), code("32"), code("34"), code("33")],
    )
    .unwrap();
    assert_eq!(cleared.cleared, [leg("A", 2)]);
    assert_eq!(
        legs_of(&e),
        [
            ("31".to_owned(), 1, false),
            ("32".to_owned(), 0, false),
            ("34".to_owned(), 0, false),
            ("33".to_owned(), 1, false),
        ]
    );
    assert_eq!(e.courses[0].start_bends.len(), 1);
    // The number belongs to the visit, not to the leg, and stays.
    let CourseKind::Individual { controls } = &e.courses[0].kind else {
        unreachable!()
    };
    assert!(controls[1].number.is_some());
}

#[test]
fn reorder_reports_the_start_leg_as_position_zero() {
    let mut e = bent_course();
    let cleared = set_course_controls(&mut e, "A", &[code("32"), code("31"), code("33")]).unwrap();
    // Start -> 31 becomes start -> 32; 31 -> 32 becomes 31 -> 33; 32 -> 33 becomes 32 -> 31.
    assert_eq!(cleared.cleared, [leg("A", 0), leg("A", 1), leg("A", 2)]);
    assert!(e.courses[0].start_bends.is_empty());
    assert_eq!(
        legs_of(&e),
        [
            ("32".to_owned(), 0, false),
            ("31".to_owned(), 0, false),
            ("33".to_owned(), 1, false),
        ]
    );
}

#[test]
fn removal_clears_the_previous_leg_and_the_length_is_the_straight_sum() {
    let mut e = bent_course();
    let removed = remove_control(&mut e, &code("32")).unwrap();
    assert_eq!(removed.courses, ["A"]);
    assert_eq!(removed.cleared, [leg("A", 1)]);
    assert_eq!(
        legs_of(&e),
        [("31".to_owned(), 0, false), ("33".to_owned(), 1, false)]
    );
    // Straight from 31 to 33 now: 5 + 5 (start leg via its bend), 20, and the 33 leg via its bend.
    let bend = (5.0f64 * 5.0 + 5.0 * 5.0).sqrt();
    let want_mm = 2.0 * bend + 20.0 + 2.0 * bend;
    let metres = freemapper_courseplan::course::course_length_m(&e, &e.courses[0], 1000).unwrap();
    assert!((metres - want_mm).abs() < 1e-9, "{metres} vs {want_mm}");

    // Without bends anywhere the length is the straight sum of the remaining stops.
    let mut e = bent_course();
    let removed = remove_control(&mut e, &code("31")).unwrap();
    assert_eq!(removed.cleared, [leg("A", 0)]);
    set_leg(
        &mut e,
        extent(),
        "A",
        LegStart::After(0),
        vec![],
        Flagging::None,
    )
    .unwrap();
    set_leg(
        &mut e,
        extent(),
        "A",
        LegStart::After(1),
        vec![],
        Flagging::None,
    )
    .unwrap();
    let metres = freemapper_courseplan::course::course_length_m(&e, &e.courses[0], 1000).unwrap();
    assert!((metres - 40.0).abs() < 1e-9, "{metres}");
}

// ---------------------------------------------------------------------------------------------
// Accepted findings and the rule profile

fn wkb() -> freemapper_courseplan::rules::RuleSet {
    freemapper_courseplan::rules::load_rule_set("wkb-2026", &[]).unwrap()
}

fn acceptance(rule: &str, controls: &[&str], note: &str) -> AcceptedFinding {
    AcceptedFinding {
        rule: rule.to_owned(),
        controls: controls.iter().map(|c| code(c)).collect(),
        course: None,
        legs: vec![],
        note: note.to_owned(),
    }
}

#[test]
fn accepting_a_finding_twice_replaces_its_note() {
    let mut e = event();
    let rules = wkb();
    let first = acceptance("wkb2026.distance.min", &["32", "31", "32"], "on purpose");
    assert_eq!(
        accept_finding(&mut e, &rules, first).unwrap().0,
        Accepted::Added
    );
    // Stored with the key's order, so the file reads the same way as the check output.
    assert_eq!(e.accepted_findings[0].controls, [code("31"), code("32")]);
    let again = acceptance("wkb2026.distance.min", &["31", "32"], "still on purpose");
    assert_eq!(
        accept_finding(&mut e, &rules, again).unwrap().0,
        Accepted::NoteReplaced
    );
    assert_eq!(e.accepted_findings.len(), 1);
    assert_eq!(e.accepted_findings[0].note, "still on purpose");
}

#[test]
fn accepting_needs_a_known_rule_and_a_place_that_exists() {
    let mut e = event();
    let before = e.clone();
    let rules = wkb();
    let refused = |e: &mut Event, a: AcceptedFinding| accept_finding(e, &rules, a).unwrap_err();

    let unknown = refused(&mut e, acceptance("wkb2026.no.such", &["31"], "n"));
    assert!(
        matches!(unknown, EditError::UnknownRule { .. }),
        "{unknown:?}"
    );
    let missing = refused(
        &mut e,
        acceptance("wkb2026.distance.min", &["31", "99"], "n"),
    );
    assert_eq!(
        missing,
        EditError::NotFound {
            what: "control",
            id: "99".to_owned()
        }
    );
    // A distance finding never sits at the event as a whole.
    let nowhere = refused(&mut e, acceptance("wkb2026.distance.min", &[], "n"));
    assert!(
        matches!(nowhere, EditError::FindingNeedsPlace { .. }),
        "{nowhere:?}"
    );
    // A finding has one place: a course, controls or one leg.
    let mut mixed = acceptance("wkb2026.distance.min", &["31"], "n");
    mixed.course = Some("A".to_owned());
    let mixed = refused(&mut e, mixed);
    assert!(
        matches!(mixed, EditError::FindingHasOnePlace { .. }),
        "{mixed:?}"
    );
    // Several legs are one place only inside one course, and only for a rule whose findings
    // name two legs.
    let mut two_courses = acceptance("wkb2026.leg.opposing", &[], "n");
    two_courses.legs = vec![leg_ref("A", 1), leg_ref("B", 2)];
    let two_courses = refused(&mut e, two_courses);
    assert!(
        matches!(two_courses, EditError::FindingHasOnePlace { .. }),
        "{two_courses:?}"
    );
    let mut two_legs = acceptance("wkb2026.leg.through_control", &[], "n");
    two_legs.legs = vec![leg_ref("A", 1), leg_ref("A", 2)];
    assert_eq!(
        refused(&mut e, two_legs),
        EditError::FindingWrongPlace {
            rule: "wkb2026.leg.through_control".to_owned(),
            place: Place::Legs,
            places: vec![Place::Leg],
        }
    );
    let mut one_leg = acceptance("wkb2026.leg.opposing", &[], "n");
    one_leg.legs = vec![leg_ref("A", 1)];
    assert_eq!(
        refused(&mut e, one_leg),
        EditError::FindingWrongPlace {
            rule: "wkb2026.leg.opposing".to_owned(),
            place: Place::Leg,
            places: vec![Place::Legs],
        }
    );
    let mut opposing_beyond = acceptance("wkb2026.leg.opposing", &[], "n");
    opposing_beyond.legs = vec![leg_ref("A", 0), leg_ref("A", 3)];
    assert!(matches!(
        refused(&mut e, opposing_beyond),
        EditError::BadIndex { index: 3, .. }
    ));
    let mut beyond = acceptance("wkb2026.leg.through_control", &[], "n");
    beyond.legs = vec![leg_ref("A", 3)];
    assert_eq!(
        refused(&mut e, beyond),
        EditError::BadIndex {
            course: "A".to_owned(),
            index: 3
        }
    );
    let mut no_course = acceptance("wkb2026.length.long", &[], "n");
    no_course.course = Some("Z".to_owned());
    assert!(matches!(
        refused(&mut e, no_course),
        EditError::NotFound { what: "course", .. }
    ));
    // Each key reports at its own kind of place: a distance finding at two controls, a map
    // edge finding at one, a leg finding at a leg.
    let mut at_course = acceptance("wkb2026.distance.min", &[], "n");
    at_course.course = Some("A".to_owned());
    assert_eq!(
        refused(&mut e, at_course),
        EditError::FindingWrongPlace {
            rule: "wkb2026.distance.min".to_owned(),
            place: Place::Course,
            places: vec![Place::Controls],
        }
    );
    let one = refused(&mut e, acceptance("wkb2026.distance.min", &["31"], "n"));
    assert!(
        matches!(
            one,
            EditError::FindingWrongPlace {
                place: Place::Control,
                ..
            }
        ),
        "{one:?}"
    );
    let two = refused(&mut e, acceptance("wkb2026.map.edge", &["31", "32"], "n"));
    assert!(
        matches!(two, EditError::FindingWrongPlace { .. }),
        "{two:?}"
    );
    let at_controls = refused(
        &mut e,
        acceptance("wkb2026.leg.through_control", &["31", "32"], "n"),
    );
    assert!(
        matches!(
            at_controls,
            EditError::FindingWrongPlace {
                place: Place::Controls,
                ..
            }
        ),
        "{at_controls:?}"
    );
    let blank = refused(
        &mut e,
        acceptance("wkb2026.distance.min", &["31", "32"], "  "),
    );
    assert!(matches!(blank, EditError::Invalid(_)), "{blank:?}");
    assert_eq!(e, before, "refused edits leave the event as it was");

    // The last leg (after the last control, to the finish) and the start leg exist.
    for after in [0, 2] {
        let mut ok = acceptance("wkb2026.leg.through_control", &[], "n");
        ok.legs = vec![leg_ref("A", after)];
        accept_finding(&mut e, &rules, ok).unwrap();
    }
    // A start or finish is a place of a distance or map edge finding.
    accept_finding(
        &mut e,
        &rules,
        acceptance("wkb2026.distance.min", &["31", "S1"], "n"),
    )
    .unwrap();
    accept_finding(&mut e, &rules, acceptance("wkb2026.map.edge", &["F1"], "n")).unwrap();
    // An acute angle sits at the incoming leg, opposing legs at both legs, stored in key order.
    let mut angle = acceptance("wkb2026.leg.acute_angle", &[], "n");
    angle.legs = vec![leg_ref("A", 1)];
    accept_finding(&mut e, &rules, angle).unwrap();
    let mut opposing = acceptance("wkb2026.leg.opposing", &[], "n");
    opposing.legs = vec![leg_ref("A", 2), leg_ref("A", 0)];
    accept_finding(&mut e, &rules, opposing).unwrap();
    let stored = e.accepted_findings.last().unwrap();
    let ends = |after, from: &str, to: &str| LegRef {
        from: from.to_owned(),
        to: to.to_owned(),
        ..leg_ref("A", after)
    };
    // The ends come from the course as it is now (ruling R24).
    assert_eq!(stored.legs, [ends(0, "S1", "31"), ends(2, "32", "F1")]);
    // A start-capacity finding sits at its start.
    accept_finding(
        &mut e,
        &rules,
        acceptance("wkb2026.start.capacity", &["S1"], "n"),
    )
    .unwrap();
    assert_eq!(e.accepted_findings.len(), 7);
}

fn leg_ref(course: &str, after: u32) -> LegRef {
    LegRef::at(course, after)
}

#[test]
fn removing_an_accepted_finding_needs_its_key() {
    let mut e = event();
    let rules = wkb();
    accept_finding(
        &mut e,
        &rules,
        acceptance("wkb2026.distance.min", &["31", "32"], "n"),
    )
    .unwrap();
    let key = acceptance("wkb2026.distance.min", &["32", "31"], "").key();
    let other = acceptance("wkb2026.distance.min", &["31"], "").key();
    assert_eq!(
        remove_accepted_finding(&mut e, &other).unwrap_err(),
        EditError::AcceptedNotFound {
            rule: "wkb2026.distance.min".to_owned()
        }
    );
    remove_accepted_finding(&mut e, &key).unwrap();
    assert!(e.accepted_findings.is_empty());
    assert!(remove_accepted_finding(&mut e, &key).is_err());
}

#[test]
fn a_leg_acceptance_stores_the_ends_and_is_removed_by_position() {
    let mut e = event();
    let rules = wkb();
    let mut angle = acceptance("wkb2026.leg.acute_angle", &[], "n");
    // Ends given by the caller are replaced with the ends in the course.
    angle.legs = vec![LegRef {
        from: "x".to_owned(),
        to: "y".to_owned(),
        ..leg_ref("A", 1)
    }];
    accept_finding(&mut e, &rules, angle).unwrap();
    let stored = &e.accepted_findings[0].legs[0];
    assert_eq!((stored.from.as_str(), stored.to.as_str()), ("31", "32"));
    // The leg now runs 31–33; the acceptance still names 31–32 and is removed by position.
    raw_codes(&mut e, "A", &["31", "33"]);
    assert_eq!(e.accepted_findings[0].legs[0].to, "32");
    let mut named = acceptance("wkb2026.leg.acute_angle", &[], "");
    named.legs = vec![leg_ref("A", 1)];
    let removed = remove_accepted_finding(&mut e, &named.key()).unwrap();
    assert_eq!(removed.len(), 1);
    assert_eq!(removed[0].legs[0].to, "32");
    assert!(e.accepted_findings.is_empty());
    // A leg of a course that is gone can be removed too.
    let mut gone = acceptance("wkb2026.leg.acute_angle", &[], "n");
    gone.legs = vec![LegRef {
        from: "31".to_owned(),
        to: "32".to_owned(),
        ..leg_ref("Z", 1)
    }];
    e.accepted_findings.push(gone);
    let mut named = acceptance("wkb2026.leg.acute_angle", &[], "");
    named.legs = vec![leg_ref("Z", 1)];
    remove_accepted_finding(&mut e, &named.key()).unwrap();
    assert!(e.accepted_findings.is_empty());
}

#[test]
fn an_exact_leg_acceptance_wins_over_a_stale_one_at_the_same_position() {
    let mut e = event();
    let rules = wkb();
    let angle = |note: &str| AcceptedFinding {
        legs: vec![leg_ref("A", 1)],
        ..acceptance("wkb2026.leg.acute_angle", &[], note)
    };
    accept_finding(&mut e, &rules, angle("old leg")).unwrap();
    // Leg A:1 now runs 31–33; accepting it again stores a second entry and returns that one.
    raw_codes(&mut e, "A", &["31", "33"]);
    let (done, stored) = accept_finding(&mut e, &rules, angle("new leg")).unwrap();
    assert_eq!(done, Accepted::Added);
    assert_eq!(
        (stored.legs[0].to.as_str(), stored.note.as_str()),
        ("33", "new leg")
    );
    assert_eq!(e.accepted_findings.len(), 2);
    // Removing A:1 takes only the entry whose ends match the course now.
    let named = AcceptedFinding {
        legs: vec![leg_ref("A", 1)],
        ..acceptance("wkb2026.leg.acute_angle", &[], "")
    };
    let removed = remove_accepted_finding(&mut e, &named.key()).unwrap();
    assert_eq!(removed.len(), 1);
    assert_eq!(removed[0].legs[0].to, "33");
    assert_eq!(e.accepted_findings[0].note, "old leg");
    // Without an exact match the position fallback removes every stale entry there.
    e.accepted_findings.push(AcceptedFinding {
        legs: vec![LegRef {
            from: "31".to_owned(),
            to: "39".to_owned(),
            ..leg_ref("A", 1)
        }],
        ..acceptance("wkb2026.leg.acute_angle", &[], "older leg")
    });
    let removed = remove_accepted_finding(&mut e, &named.key()).unwrap();
    assert_eq!(removed.len(), 2);
    assert!(e.accepted_findings.is_empty());
}

#[test]
fn the_start_window_is_at_least_one_minute() {
    let mut e = event();
    set_start_window(&mut e, 90).unwrap();
    assert_eq!(e.event.start_window_min, Some(90));
    let before = e.clone();
    assert_eq!(
        set_start_window(&mut e, 0).unwrap_err(),
        EditError::StartWindowZero
    );
    assert_eq!(e, before);
}

#[test]
fn the_start_window_can_be_cleared() {
    let mut e = event();
    set_start_window(&mut e, 90).unwrap();
    clear_start_window(&mut e).unwrap();
    assert_eq!(e.event.start_window_min, None);
    // Clearing what is not set is fine.
    clear_start_window(&mut e).unwrap();
}

#[test]
fn the_event_date_is_a_plain_date() {
    let mut e = event();
    set_event_date(&mut e, Some(" 2026-11-14 ")).unwrap();
    assert_eq!(e.event.date, Some("2026-11-14".parse().unwrap()));
    let before = e.clone();
    for bad in [
        "14.11.2026",
        "2026-13-45",
        "2026-11-14T10:00:00",
        "10:00:00",
        "",
    ] {
        let err = set_event_date(&mut e, Some(bad)).unwrap_err();
        assert!(
            matches!(&err, EditError::Invalid(errors)
                if matches!(&errors[..], [ModelError::DateNotADate(_)])),
            "{bad}: {err:?}"
        );
        assert_eq!(e, before);
    }
    set_event_date(&mut e, None).unwrap();
    assert_eq!(e.event.date, None);
    set_event_date(&mut e, None).unwrap();
}

#[test]
fn the_organizer_is_trimmed_and_never_empty() {
    let mut e = event();
    set_organizer(&mut e, Some("  OLV Beispiel ")).unwrap();
    assert_eq!(e.event.organizer.as_deref(), Some("OLV Beispiel"));
    let before = e.clone();
    assert_eq!(
        set_organizer(&mut e, Some("   ")).unwrap_err(),
        EditError::BlankOrganizer
    );
    assert!(matches!(
        set_organizer(&mut e, Some("OLV\u{202E}")).unwrap_err(),
        EditError::Invalid(_)
    ));
    assert!(set_organizer(&mut e, Some(&"x".repeat(201))).is_err());
    assert_eq!(e, before);
    set_organizer(&mut e, None).unwrap();
    assert_eq!(e.event.organizer, None);
}

#[test]
fn a_class_gets_and_loses_its_category_and_starters() {
    let mut e = event();
    set_class(
        &mut e,
        "H21",
        Some(Some(" H21 ".to_owned())),
        Some(Some(40)),
    )
    .unwrap();
    assert_eq!(e.classes[0].rule_category.as_deref(), Some("H21"));
    assert_eq!(e.classes[0].expected_starters, Some(40));
    // None keeps a value; Some(None) clears it.
    set_class(&mut e, "H21", None, Some(None)).unwrap();
    assert_eq!(e.classes[0].rule_category.as_deref(), Some("H21"));
    assert_eq!(e.classes[0].expected_starters, None);
    set_class(&mut e, "H21", Some(None), None).unwrap();
    assert_eq!(e.classes[0].rule_category, None);
    let before = e.clone();
    assert_eq!(
        set_class(&mut e, "H21", Some(Some("  ".to_owned())), None).unwrap_err(),
        EditError::BlankRuleCategory {
            class: "H21".to_owned()
        }
    );
    assert!(matches!(
        set_class(&mut e, "D21", None, Some(Some(3))).unwrap_err(),
        EditError::NotFound { what: "class", .. }
    ));
    assert_eq!(e, before);
}

#[test]
fn rule_profile_is_validated_before_it_is_set() {
    let mut e = event();
    let set = set_rule_profile(&mut e, "wkb-2026", &["nor-bb-2021".to_owned()]).unwrap();
    assert_eq!(set.overlays, ["nor-bb-2021"]);
    assert_eq!(e.event.rule_overlays, ["nor-bb-2021"]);
    let before = e.clone();
    let unknown = set_rule_profile(&mut e, "xyz", &[]).unwrap_err();
    assert!(unknown.to_string().contains("wkb-2026"), "{unknown}");
    assert!(set_rule_profile(&mut e, "nor-bb-2021", &[]).is_err());
    assert!(set_rule_profile(&mut e, "wkb-2026", &["wkb-2026".to_owned()]).is_err());
    assert_eq!(e, before);
    set_rule_profile(&mut e, "wkb-2026", &[]).unwrap();
    assert!(e.event.rule_overlays.is_empty());
}

// ---------------------------------------------------------------------------------------------
// Changing a code, renaming a course

#[test]
fn change_code_follows_into_courses_and_accepted_findings() {
    let mut e = event();
    let mut a = acceptance("wkb2026.distance.min", &["31", "32"], "on purpose");
    a.legs = vec![];
    e.accepted_findings.push(a);
    e.accepted_findings.push(AcceptedFinding {
        rule: "wkb2026.leg.opposing".to_owned(),
        controls: vec![],
        course: None,
        legs: vec![LegRef {
            course: "A".to_owned(),
            after: 1,
            from: "31".to_owned(),
            to: "32".to_owned(),
        }],
        note: "n".to_owned(),
    });
    change_code(&mut e, &code("32"), &code("77"), false).unwrap();
    assert_eq!(codes_of(&e, "A"), ["31", "77"]);
    assert_eq!(codes_of(&e, "B"), ["33", "77"]);
    assert!(e.controls.iter().any(|c| c.code == code("77")));
    assert!(!e.controls.iter().any(|c| c.code == code("32")));
    assert_eq!(e.accepted_findings[0].controls, [code("31"), code("77")]);
    assert_eq!(e.accepted_findings[1].legs[0].to, "77");
    assert_eq!(e.accepted_findings[1].legs[0].from, "31");
}

#[test]
fn change_code_to_a_taken_code_is_refused_and_leaves_the_event_equal() {
    let mut e = event();
    let before = e.clone();
    assert_eq!(
        change_code(&mut e, &code("31"), &code("32"), false),
        Err(EditError::CodeTakenSwap(code("32")))
    );
    assert_eq!(e, before);
    assert!(matches!(
        change_code(&mut e, &code("99"), &code("98"), false),
        Err(EditError::NotFound {
            what: "control",
            ..
        })
    ));
    for bad in ["", " 40", "40 ", &"x".repeat(65)] {
        assert!(
            matches!(
                change_code(&mut e, &code("31"), &code(bad), false),
                Err(EditError::Invalid(_))
            ),
            "{bad:?}"
        );
    }
    assert_eq!(e, before);
    // The same code is no change.
    change_code(&mut e, &code("31"), &code("31"), false).unwrap();
    assert_eq!(e, before);
}

// ---------------------------------------------------------------------------------------------
// Code rules and swap on conflict

fn warned(c: &str) -> Vec<&'static str> {
    code_warnings(&code(c))
        .iter()
        .map(|w| w.rule.as_str())
        .collect()
}

#[test]
fn code_warnings_name_the_rule_but_refuse_nothing() {
    assert_eq!(warned("6"), ["invertible"]);
    assert_eq!(warned("68"), ["invertible"]);
    assert_eq!(warned("106"), ["invertible"]);
    assert_eq!(warned("007"), ["leading_zero"]);
    assert_eq!(warned("1234"), ["too_long"]);
    assert_eq!(warned("0060"), ["too_long", "leading_zero", "invertible"]);
    for plain in ["31", "0", "8", "11", "88", "69", "K7", "123"] {
        assert!(warned(plain).is_empty(), "{plain}");
    }
    assert_eq!(code_warnings(&code("6"))[0].code, code("6"));
}

#[test]
fn white_space_inside_a_code_is_refused_for_add_and_change() {
    let mut e = event();
    let before = e.clone();
    for bad in ["1 2", "a\tb", "x\u{a0}y", "a\u{7}b", "a\nb"] {
        assert!(
            matches!(
                add_control(
                    &mut e,
                    extent(),
                    pt(1.0, 1.0),
                    Some(code(bad)),
                    ControlKind::Control
                ),
                Err(EditError::BadCode(_))
            ),
            "{bad:?}"
        );
        assert!(
            matches!(
                change_code(&mut e, &code("31"), &code(bad), false),
                Err(EditError::BadCode(_))
            ),
            "{bad:?}"
        );
    }
    assert_eq!(e, before);
    assert!(matches!(
        add_control(
            &mut e,
            extent(),
            pt(1.0, 1.0),
            Some(code("")),
            ControlKind::Control
        ),
        Err(EditError::Invalid(_))
    ));
}

#[test]
fn odd_codes_are_accepted_with_warnings() {
    let mut e = event();
    for odd in ["007", "6", "1234"] {
        let added = add_control(
            &mut e,
            extent(),
            pt(1.0, 1.0),
            Some(code(odd)),
            ControlKind::Control,
        )
        .unwrap();
        assert_eq!(added, code(odd));
        assert!(!check_code(&added).unwrap().is_empty(), "{odd}");
    }
    let change = change_code(&mut e, &code("31"), &code("981"), false).unwrap();
    assert_eq!(change.swapped_with, None);
    assert_eq!(change.warnings.len(), 1);
    assert_eq!(change.warnings[0].rule.as_str(), "invertible");
    let plain = change_code(&mut e, &code("32"), &code("40"), false).unwrap();
    assert!(plain.warnings.is_empty());
}

#[test]
fn a_project_with_an_odd_code_still_loads_and_edits() {
    let mut e = event();
    e.controls.push(control("12 3"));
    assert!(freemapper_courseplan_model::validate(&e).is_empty());
    move_control(
        &mut e,
        extent(),
        &code("12 3"),
        pt(2.0, 2.0),
        MoveScope::Everywhere,
    )
    .unwrap();
    add_control(&mut e, extent(), pt(1.0, 1.0), None, ControlKind::Control).unwrap();
    change_code(&mut e, &code("31"), &code("41"), false).unwrap();
}

#[test]
fn swap_exchanges_two_codes_everywhere() {
    let mut e = event();
    e.controls[0].map_mm = pt(5.0, 5.0);
    e.accepted_findings.push(acceptance(
        "wkb2026.distance.min",
        &["31", "32"],
        "on purpose",
    ));
    e.accepted_findings.push(AcceptedFinding {
        rule: "wkb2026.leg.opposing".to_owned(),
        controls: vec![],
        course: None,
        legs: vec![LegRef {
            course: "A".to_owned(),
            after: 1,
            from: "31".to_owned(),
            to: "32".to_owned(),
        }],
        note: "n".to_owned(),
    });
    let change = change_code(&mut e, &code("31"), &code("32"), true).unwrap();
    assert_eq!(change.swapped_with, Some(code("32")));
    assert_eq!(codes_of(&e, "A"), ["32", "31"]);
    assert_eq!(codes_of(&e, "B"), ["33", "31"]);
    let at = |c: &str| {
        e.controls
            .iter()
            .find(|x| x.code == code(c))
            .unwrap()
            .map_mm
            .clone()
    };
    assert_eq!(at("32"), pt(5.0, 5.0));
    assert_eq!(e.controls.len(), 3);
    assert_eq!(e.accepted_findings[0].controls, [code("32"), code("31")]);
    assert_eq!(e.accepted_findings[1].legs[0].from, "32");
    assert_eq!(e.accepted_findings[1].legs[0].to, "31");
}

#[test]
fn swap_without_a_conflict_is_a_plain_change() {
    let mut e = event();
    let change = change_code(&mut e, &code("31"), &code("77"), true).unwrap();
    assert_eq!(change.swapped_with, None);
    assert!(e.controls.iter().any(|c| c.code == code("77")));
    let before = e.clone();
    change_code(&mut e, &code("77"), &code("77"), true).unwrap();
    assert!(change_code(&mut e, &code("99"), &code("32"), true).is_err());
    assert_eq!(e, before);
}

#[test]
fn swap_in_a_score_course_makes_values_follow_the_codes() {
    let mut e = score_event();
    change_code(&mut e, &code("31"), &code("32"), true).unwrap();
    let (_, _, controls, _) = score_of(&e, "Sc");
    assert_eq!(
        controls,
        [
            ("32".to_owned(), 2),
            ("31".to_owned(), 1),
            ("33".to_owned(), 3)
        ]
    );
}

#[test]
fn swap_picks_a_temporary_code_nobody_uses() {
    let mut e = event();
    e.controls.push(control("~swap"));
    change_code(&mut e, &code("31"), &code("32"), true).unwrap();
    assert_eq!(codes_of(&e, "A"), ["32", "31"]);
    assert!(e.controls.iter().any(|c| c.code == code("~swap")));
}

#[test]
fn swap_rewrites_sync_decisions_of_both_controls() {
    use freemapper_courseplan_model::{Side, SyncDecision, SyncState};
    let mut e = event();
    let d = |key: &str| SyncDecision {
        key: key.to_owned(),
        take: Side::Ours,
        fingerprint: "f".to_owned(),
    };
    e.sync = Some(SyncState {
        decisions: vec![d("control/31/position"), d("control/32/position")],
        ..Default::default()
    });
    change_code(&mut e, &code("31"), &code("32"), true).unwrap();
    let keys: Vec<&str> = e
        .sync
        .as_ref()
        .unwrap()
        .decisions
        .iter()
        .map(|d| d.key.as_str())
        .collect();
    assert_eq!(keys, ["control/32/position", "control/31/position"]);
}

#[test]
fn rename_course_follows_into_specials_and_findings() {
    let mut e = event();
    e.specials.push(water(&["A", "B"]));
    e.accepted_findings.push(AcceptedFinding {
        rule: "wkb2026.leg.opposing".to_owned(),
        controls: vec![],
        course: Some("A".to_owned()),
        legs: vec![],
        note: "n".to_owned(),
    });
    e.accepted_findings.push(AcceptedFinding {
        rule: "wkb2026.leg.opposing".to_owned(),
        controls: vec![],
        course: None,
        legs: vec![LegRef::at("A", 1)],
        note: "n".to_owned(),
    });
    change_course_name(&mut e, "A", "Lang").unwrap();
    assert_eq!(e.courses[0].name, "Lang");
    assert_eq!(e.courses[0].classes, ["H21"]);
    match &e.specials[2] {
        SpecialObject::Water { courses, .. } => assert_eq!(courses, &["Lang", "B"]),
        other => panic!("{other:?}"),
    }
    assert_eq!(e.accepted_findings[0].course.as_deref(), Some("Lang"));
    assert_eq!(e.accepted_findings[1].legs[0].course, "Lang");
}

#[test]
fn rename_course_refuses_taken_missing_blank_and_long_names() {
    let mut e = event();
    let before = e.clone();
    assert_eq!(
        change_course_name(&mut e, "A", "B"),
        Err(EditError::NameTaken("B".to_owned()))
    );
    assert!(matches!(
        change_course_name(&mut e, "Z", "Y"),
        Err(EditError::NotFound { what: "course", .. })
    ));
    for bad in ["", " X", "X ", &"x".repeat(201)] {
        assert!(
            matches!(
                change_course_name(&mut e, "A", bad),
                Err(EditError::Invalid(_))
            ),
            "{bad:?}"
        );
    }
    assert_eq!(e, before);
    change_course_name(&mut e, "A", "A").unwrap();
    assert_eq!(e, before);
}

fn leg_acceptance(course: &str, after: u32, from: &str, to: &str) -> AcceptedFinding {
    AcceptedFinding {
        rule: "wkb2026.leg.acute_angle".to_owned(),
        controls: vec![],
        course: None,
        legs: vec![LegRef {
            course: course.to_owned(),
            after,
            from: from.to_owned(),
            to: to.to_owned(),
        }],
        note: "n".to_owned(),
    }
}

fn leg_after(e: &Event) -> Vec<u32> {
    e.accepted_findings
        .iter()
        .map(|f| f.legs[0].after)
        .collect()
}

#[test]
fn inserting_a_stop_moves_an_accepted_leg_with_it() {
    let mut e = event();
    // Course A runs S1 31 32 F1; the leg 31 to 32 leaves position 1.
    e.accepted_findings.push(leg_acceptance("A", 1, "31", "32"));
    e.accepted_findings.push(leg_acceptance("A", 2, "32", "F1"));
    let edit = set_course_controls(&mut e, "A", &[code("33"), code("31"), code("32")]).unwrap();
    assert!(edit.dropped.is_empty());
    assert_eq!(leg_after(&e), [2, 3]);
}

#[test]
fn removing_a_stop_moves_or_drops_accepted_legs() {
    let mut e = event();
    e.controls.push(control("34"));
    raw_codes(&mut e, "A", &["31", "32", "34"]);
    e.accepted_findings.push(leg_acceptance("A", 2, "32", "34"));
    e.accepted_findings.push(leg_acceptance("A", 3, "34", "F1"));
    e.accepted_findings.push(leg_acceptance("A", 1, "31", "32"));
    // Taking 31 away: the leg 31-32 is gone, the others move up by one.
    let removed = remove_control(&mut e, &code("31")).unwrap();
    assert_eq!(removed.dropped.len(), 1);
    assert_eq!(removed.dropped[0].from, "31");
    assert_eq!(leg_after(&e), [1, 2]);
    assert_eq!(e.accepted_findings[0].legs[0].to, "34");
}

#[test]
fn reordering_keeps_legs_that_survive_and_drops_the_rest() {
    let mut e = event();
    e.accepted_findings.push(leg_acceptance("A", 1, "31", "32"));
    e.accepted_findings.push(leg_acceptance("A", 2, "32", "F1"));
    let edit = set_course_controls(&mut e, "A", &[code("32"), code("31")]).unwrap();
    // 31 to 32 and 32 to the finish no longer exist.
    assert_eq!(edit.dropped.len(), 2);
    assert!(e.accepted_findings.is_empty());
}

#[test]
fn another_courses_accepted_legs_stay_when_one_course_changes() {
    let mut e = event();
    e.accepted_findings.push(leg_acceptance("B", 1, "33", "32"));
    set_course_controls(&mut e, "A", &[code("32")]).unwrap();
    assert_eq!(leg_after(&e), [1]);
}

#[test]
fn renaming_a_control_or_course_rewrites_sync_decisions() {
    use freemapper_courseplan_model::{Side, SyncDecision, SyncState};
    let mut e = event();
    let d = |key: &str| SyncDecision {
        key: key.to_owned(),
        take: Side::Ours,
        fingerprint: "f".to_owned(),
    };
    e.sync = Some(SyncState {
        decisions: vec![
            d("control/31/position"),
            d("control/310/position"),
            d("course/A/number/31"),
            d("course/A/number/31#2"),
            d("course/A/stops"),
            d("leg/31-32"),
            d("leg/S1-31"),
            d("course/B/stops"),
        ],
        ..Default::default()
    });
    change_code(&mut e, &code("31"), &code("41"), false).unwrap();
    change_course_name(&mut e, "A", "Lang").unwrap();
    let keys: Vec<&str> = e
        .sync
        .as_ref()
        .unwrap()
        .decisions
        .iter()
        .map(|d| d.key.as_str())
        .collect();
    assert_eq!(
        keys,
        [
            "control/41/position",
            "control/310/position",
            "course/Lang/number/41",
            "course/Lang/number/41#2",
            "course/Lang/stops",
            "leg/41-32",
            "leg/S1-41",
            "course/B/stops",
        ]
    );
}

#[test]
fn renaming_a_control_rewrites_the_sheet_text_decisions_of_its_visits() {
    use freemapper_courseplan_model::{Side, SyncDecision, SyncState};
    let mut e = event();
    let d = |key: &str| SyncDecision {
        key: key.to_owned(),
        take: Side::Ours,
        fingerprint: "f".to_owned(),
    };
    e.sync = Some(SyncState {
        decisions: vec![
            d("control/31/sheet/text"),
            d("course/A/sheet/31/before"),
            d("course/A/sheet/31#2/after"),
            d("course/A/sheet/310/before"),
            d("course/B/sheet/31/after"),
        ],
        ..Default::default()
    });
    change_code(&mut e, &code("31"), &code("41"), false).unwrap();
    change_course_name(&mut e, "A", "Lang").unwrap();
    let keys: Vec<&str> = e
        .sync
        .as_ref()
        .unwrap()
        .decisions
        .iter()
        .map(|d| d.key.as_str())
        .collect();
    assert_eq!(
        keys,
        [
            "control/41/sheet/text",
            "course/Lang/sheet/41/before",
            "course/Lang/sheet/41#2/after",
            "course/Lang/sheet/310/before",
            "course/B/sheet/41/after",
        ]
    );
}

#[test]
fn set_leg_checks_the_extent_and_caps_the_bends() {
    let mut e = event();
    let before = e.clone();
    let err = set_leg(
        &mut e,
        extent(),
        "A",
        LegStart::Start,
        vec![pt(1e9, 0.0)],
        Flagging::None,
    )
    .unwrap_err();
    assert!(matches!(err, EditError::OutsideMap { .. }));
    let many = vec![pt(1.0, 1.0); MAX_BENDS + 1];
    let err = set_leg(
        &mut e,
        extent(),
        "A",
        LegStart::After(0),
        many,
        Flagging::None,
    )
    .unwrap_err();
    assert!(matches!(
        err,
        EditError::TooManyBends {
            limit: MAX_BENDS,
            ..
        }
    ));
    assert_eq!(e, before);
    let fine = vec![pt(1.0, 1.0); MAX_BENDS];
    set_leg(
        &mut e,
        extent(),
        "A",
        LegStart::After(0),
        fine,
        Flagging::None,
    )
    .unwrap();
    // Without a known extent, the count and the coordinate limit are checked.
    set_leg(
        &mut e,
        None,
        "A",
        LegStart::Start,
        vec![pt(1e4, 0.0)],
        Flagging::None,
    )
    .unwrap();
    assert!(matches!(
        set_leg(
            &mut e,
            None,
            "A",
            LegStart::Start,
            vec![pt(1e9, 0.0)],
            Flagging::None
        ),
        Err(EditError::BadTransform(TransformError::OutOfRange))
    ));
}

// ---- score courses (ADR 0067) -------------------------------------------------------------

fn input(c: &str, value: Option<u32>) -> ScoreControlInput {
    ScoreControlInput {
        code: code(c),
        value,
    }
}

/// The event with a score course "Sc" holding 31, 32 and 33.
fn score_event() -> Event {
    let mut e = event();
    add_score_course(&mut e, "Sc", "S1", "F1", 45, None).unwrap();
    set_score_controls(
        &mut e,
        "Sc",
        &[input("31", None), input("32", None), input("33", None)],
    )
    .unwrap();
    e
}

type ScoreView = (u32, Option<u32>, Vec<(String, u32)>, Vec<(String, String)>);

fn score_of(e: &Event, name: &str) -> ScoreView {
    match &e.courses.iter().find(|c| c.name == name).unwrap().kind {
        CourseKind::Score {
            time_limit_min,
            penalty_per_min,
            controls,
            links,
        } => (
            *time_limit_min,
            *penalty_per_min,
            controls
                .iter()
                .map(|c| (c.code.0.clone(), c.value))
                .collect(),
            links
                .iter()
                .map(|l| (l.a.0.clone(), l.b.0.clone()))
                .collect(),
        ),
        _ => panic!("not a score course"),
    }
}

fn limits(time_limit_min: u32, penalty_per_min: u32, penalty_is_default: bool) -> ScoreLimits {
    ScoreLimits {
        time_limit_min,
        penalty_per_min,
        penalty_is_default,
    }
}

#[test]
fn default_penalty_is_the_highest_value() {
    let mut e = event();
    // Without a penalty nothing is stored; the default is the event's highest value (5) while the course is empty.
    assert_eq!(
        add_score_course(&mut e, "Sc", "S1", "F1", 45, None),
        Ok(limits(45, 5, true))
    );
    assert_eq!(score_of(&e, "Sc").1, None);
    // A given penalty is stored and stays, whatever the controls say.
    assert_eq!(
        add_score_course(&mut e, "Sd", "S1", "F1", 60, Some(2)),
        Ok(limits(60, 2, false))
    );
    let stored = set_score_controls(&mut e, "Sd", &[input("33", None)]).unwrap();
    assert_eq!(stored.limits, limits(60, 2, false));
    // Controls change the default on read and store nothing: values 1 and 3 stay below value_max.
    let stored = set_score_controls(&mut e, "Sc", &[input("31", None), input("33", None)]).unwrap();
    assert_eq!(stored.limits, limits(45, 5, true));
    assert_eq!(score_of(&e, "Sc").1, None);
    // A value above value_max raises the default once value_max allows it.
    set_score_settings(
        &mut e,
        &ScoreSettingsChange {
            value_max: Some(9),
            ..Default::default()
        },
    )
    .unwrap();
    let stored = set_score_controls(&mut e, "Sc", &[input("39", None)]);
    assert!(stored.is_err(), "no control 39 yet");
    e.controls.push(control("39"));
    let stored = set_score_controls(&mut e, "Sc", &[input("31", None), input("39", None)]).unwrap();
    assert_eq!(stored.limits, limits(45, 9, true));
    // The default follows value_max on read: a stored penalty would not.
    assert_eq!(
        add_score_course(&mut e, "Se", "S1", "F1", 45, None),
        Ok(limits(45, 9, true))
    );
    assert_eq!(
        freemapper_courseplan_model::default_penalty(&[], &e.score_settings()),
        9
    );
    // Setting a penalty stores it; no penalty goes back to the default.
    assert_eq!(
        set_score_course_details(&mut e, "Sc", None, PenaltyChange::Set(3), None),
        Ok(limits(45, 3, false))
    );
    assert_eq!(
        set_score_course_details(&mut e, "Sc", None, PenaltyChange::Default, None),
        Ok(limits(45, 9, true))
    );
    assert_eq!(score_of(&e, "Sc").1, None);
}

#[test]
fn score_course_without_time_limit_or_with_unknown_stop_is_refused() {
    let mut e = event();
    assert_eq!(
        add_score_course(&mut e, "Sc", "S1", "F1", 0, None),
        Err(EditError::BadTimeLimit)
    );
    assert!(matches!(
        add_score_course(&mut e, "Sc", "nope", "F1", 30, None),
        Err(EditError::Invalid(_))
    ));
    assert!(matches!(
        add_score_course(&mut e, "A", "S1", "F1", 30, None),
        Err(EditError::Invalid(_))
    ));
    assert_eq!(e.courses.len(), 2);
}

#[test]
fn value_must_match_code_or_is_refused() {
    let mut e = score_event();
    let before = e.clone();
    assert_eq!(
        score_of(&e, "Sc").2,
        [("31".into(), 1), ("32".into(), 2), ("33".into(), 3)]
    );
    // A value the code does not carry is refused, in both ops.
    assert_eq!(
        set_score_controls(&mut e, "Sc", &[input("33", Some(5))]),
        Err(EditError::ValueDisagreesWithCode {
            code: code("33"),
            value: 5,
            expected: 3
        })
    );
    assert_eq!(
        set_control_value(&mut e, "Sc", &code("33"), 4),
        Err(EditError::ValueDisagreesWithCode {
            code: code("33"),
            value: 4,
            expected: 3
        })
    );
    // The value the code carries is accepted; a stored value that drifted is repaired.
    set_control_value(&mut e, "Sc", &code("33"), 3).unwrap();
    assert_eq!(e, before);
    // A value above the event's highest value is refused. Code 39 carries 9; value_max is 5.
    e.controls.push(control("39"));
    assert!(matches!(
        set_score_controls(&mut e, "Sc", &[input("39", None)]),
        Err(EditError::Score(
            freemapper_courseplan::score::ScoreError::BadValue {
                value: 9,
                value_max: 5
            }
        ))
    ));
    // Duplicates, unknown controls and codes without a value.
    assert_eq!(
        set_score_controls(&mut e, "Sc", &[input("31", None), input("31", None)]),
        Err(EditError::DuplicateScoreControl(code("31")))
    );
    assert!(matches!(
        set_score_controls(&mut e, "Sc", &[input("77", None)]),
        Err(EditError::NotFound {
            what: "control",
            ..
        })
    ));
    e.controls.push(control("A1"));
    assert_eq!(
        set_score_controls(&mut e, "Sc", &[input("A1", None)]),
        Err(EditError::CodeCarriesNoValue(code("A1")))
    );
    set_score_controls(&mut e, "Sc", &[input("A1", Some(2))]).unwrap();
    assert_eq!(score_of(&e, "Sc").2, [("A1".to_owned(), 2)]);
    // Not a score course, not found.
    assert_eq!(
        set_control_value(&mut e, "A", &code("31"), 1),
        Err(EditError::NotScoreCourse { course: "A".into() })
    );
    assert!(matches!(
        set_control_value(&mut e, "Sc", &code("33"), 3),
        Err(EditError::NotFound {
            what: "control",
            ..
        })
    ));
}

#[test]
fn link_ops_enforce_the_model_rules() {
    let mut e = score_event();
    add_score_link(&mut e, "Sc", &code("31"), &code("32")).unwrap();
    // Either direction counts as the same link.
    assert!(matches!(
        add_score_link(&mut e, "Sc", &code("32"), &code("31")),
        Err(EditError::Invalid(_))
    ));
    assert!(matches!(
        add_score_link(&mut e, "Sc", &code("31"), &code("31")),
        Err(EditError::Invalid(_))
    ));
    // A control the course does not have.
    e.controls.push(control("34"));
    assert!(matches!(
        add_score_link(&mut e, "Sc", &code("31"), &code("34")),
        Err(EditError::Invalid(_))
    ));
    // A chain 31-32-33 is fine, a ring is not.
    add_score_link(&mut e, "Sc", &code("32"), &code("33")).unwrap();
    assert!(matches!(
        add_score_link(&mut e, "Sc", &code("33"), &code("31")),
        Err(EditError::Invalid(_))
    ));
    assert_eq!(score_of(&e, "Sc").3.len(), 2);
    // A linked control cannot be dropped from the course.
    assert!(matches!(
        set_score_controls(&mut e, "Sc", &[input("31", None)]),
        Err(EditError::Invalid(_))
    ));
    // Removing matches either direction; a link that is not there is not found.
    remove_score_link(&mut e, "Sc", &code("33"), &code("32")).unwrap();
    assert_eq!(score_of(&e, "Sc").3, [("31".to_owned(), "32".to_owned())]);
    assert!(matches!(
        remove_score_link(&mut e, "Sc", &code("32"), &code("33")),
        Err(EditError::NotFound { what: "link", .. })
    ));
    assert_eq!(
        add_score_link(&mut e, "A", &code("31"), &code("32")),
        Err(EditError::NotScoreCourse { course: "A".into() })
    );
    // A recoded control keeps its links.
    rename_control(&mut e, &code("31"), &code("41"));
    assert_eq!(score_of(&e, "Sc").3, [("41".to_owned(), "32".to_owned())]);
}

#[test]
fn a_recoded_score_control_takes_the_value_of_its_new_code() {
    let mut e = score_event();
    add_score_link(&mut e, "Sc", &code("31"), &code("32")).unwrap();
    assert_eq!(score_of(&e, "Sc").2[0], ("31".to_owned(), 1));
    rename_control(&mut e, &code("31"), &code("35"));
    assert_eq!(score_of(&e, "Sc").2[0], ("35".to_owned(), 5));
    assert_eq!(score_of(&e, "Sc").3, [("35".to_owned(), "32".to_owned())]);
    // A code that carries no value keeps the old value; `check` reports the mismatch.
    rename_control(&mut e, &code("35"), &code("A1"));
    assert_eq!(score_of(&e, "Sc").2[0], ("A1".to_owned(), 5));
    rename_control(&mut e, &code("A1"), &code("ABC"));
    assert_eq!(score_of(&e, "Sc").2[0], ("ABC".to_owned(), 5));
}

#[test]
fn the_bands_and_their_tolerance_are_stored_and_checked() {
    let mut e = score_event();
    let stored = set_score_settings(
        &mut e,
        &ScoreSettingsChange {
            good_band_percent: Some((80, 95)),
            very_good_band_percent: Some((90, 100)),
            band_tolerance_percent: Some(5),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(stored.good_band_percent, (80, 95));
    assert_eq!(stored.very_good_band_percent, (90, 100));
    assert_eq!(stored.band_tolerance_percent, 5);
    let before = e.clone();
    for change in [
        ScoreSettingsChange {
            band_tolerance_percent: Some(11),
            ..Default::default()
        },
        ScoreSettingsChange {
            good_band_percent: Some((95, 80)),
            ..Default::default()
        },
        ScoreSettingsChange {
            good_band_percent: Some((0, 101)),
            ..Default::default()
        },
        ScoreSettingsChange {
            very_good_band_percent: Some((79, 100)),
            ..Default::default()
        },
    ] {
        assert!(matches!(
            set_score_settings(&mut e, &change),
            Err(EditError::Invalid(_))
        ));
        assert_eq!(e, before);
    }
}

#[test]
fn score_settings_and_details_are_checked_and_stored() {
    let mut e = score_event();
    let stored = set_score_settings(
        &mut e,
        &ScoreSettingsChange {
            seed: Some(7),
            good_pace_s_per_km: Some(260),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!((stored.seed, stored.good_pace_s_per_km), (7, 260));
    assert_eq!(e.score.as_ref().unwrap().seed, 7);
    let before = e.clone();
    // Out of range: the model refuses, the event stays.
    assert!(matches!(
        set_score_settings(
            &mut e,
            &ScoreSettingsChange {
                value_max: Some(12),
                ..Default::default()
            }
        ),
        Err(EditError::Invalid(_))
    ));
    assert_eq!(e, before);
    assert_eq!(
        set_score_course_details(&mut e, "Sc", Some(60), PenaltyChange::Set(4), None),
        Ok(limits(60, 4, false))
    );
    assert_eq!(
        set_score_course_details(&mut e, "Sc", None, PenaltyChange::Set(6), None),
        Ok(limits(60, 6, false))
    );
    assert_eq!(
        set_score_course_details(&mut e, "Sc", Some(0), PenaltyChange::Keep, None),
        Err(EditError::BadTimeLimit)
    );
    assert_eq!(
        set_score_course_details(&mut e, "A", Some(30), PenaltyChange::Keep, None),
        Err(EditError::NotScoreCourse { course: "A".into() })
    );
}

#[test]
fn individual_ops_still_refuse_team_and_relay() {
    let mut e = score_event();
    for (name, kind) in [
        (
            "T",
            CourseKind::Team {
                team_size: 2,
                mandatory: vec![cc("31")],
                free: vec![],
            },
        ),
        (
            "R",
            CourseKind::Relay {
                legs: 2,
                parts: vec![],
            },
        ),
    ] {
        e.courses.push(course(name, kind));
        let refused = EditError::NotSupported {
            course: name.to_owned(),
        };
        assert_eq!(
            set_course_controls(&mut e, name, &[code("31")]),
            Err(refused.clone())
        );
        assert_eq!(
            set_course_details(
                &mut e,
                name,
                CourseDetails {
                    classes: Some(vec![]),
                    ..Default::default()
                }
            ),
            Err(refused.clone())
        );
        assert_eq!(
            set_leg(
                &mut e,
                extent(),
                name,
                LegStart::Start,
                vec![],
                Flagging::None
            ),
            Err(refused)
        );
        // The score operations do not take them either.
        assert_eq!(
            add_score_link(&mut e, name, &code("31"), &code("32")),
            Err(EditError::NotScoreCourse {
                course: name.to_owned()
            })
        );
    }
    // A score course refuses the individual-only ops with its own message, and takes details and removal.
    let refused = EditError::ScoreCourse {
        course: "Sc".into(),
    };
    assert_eq!(
        set_course_controls(&mut e, "Sc", &[code("31")]),
        Err(refused.clone())
    );
    assert_eq!(
        set_course_number(&mut e, "Sc", 0, None),
        Err(refused.clone())
    );
    assert_eq!(
        set_leg(
            &mut e,
            extent(),
            "Sc",
            LegStart::Start,
            vec![],
            Flagging::None
        ),
        Err(refused)
    );
    set_course_details(
        &mut e,
        "Sc",
        CourseDetails {
            classes: Some(vec!["H21".to_owned()]),
            planned_print_scale: Some(Some(4000)),
            ..Default::default()
        },
    )
    .unwrap();
    let sc = e.courses.iter().find(|c| c.name == "Sc").unwrap();
    assert_eq!(
        (sc.classes.clone(), sc.planned_print_scale),
        (vec!["H21".to_owned()], Some(4000))
    );
    change_course_name(&mut e, "Sc", "Score").unwrap();
    remove_course(&mut e, "Score").unwrap();
    assert!(e.courses.iter().all(|c| c.name != "Score"));
}

#[test]
fn value_max_below_a_control_value_is_refused() {
    let mut e = score_event();
    let before = e.clone();
    // 33 is worth 3: a highest value of 2 would leave it out of range; 3 is fine.
    assert_eq!(
        set_score_settings(
            &mut e,
            &ScoreSettingsChange {
                value_max: Some(2),
                ..Default::default()
            }
        ),
        Err(EditError::ValueMaxBelowControl {
            value_max: 2,
            code: code("33"),
            value: 3,
        })
    );
    assert_eq!(e, before);
    let stored = set_score_settings(
        &mut e,
        &ScoreSettingsChange {
            value_max: Some(3),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(stored.value_max, 3);
}

#[test]
fn the_practical_sprint_settings_are_stored_and_checked() {
    let mut e = score_event();
    let stored = set_score_settings(
        &mut e,
        &ScoreSettingsChange {
            dead_end_max_m: Some(90),
            start_finish_max_m: Some(600),
            map_margin_m: Some(0),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(
        (
            stored.dead_end_max_m,
            stored.start_finish_max_m,
            stored.map_margin_m
        ),
        (90, 600, 0)
    );
    let before = e.clone();
    for bad in [
        ScoreSettingsChange {
            dead_end_max_m: Some(19),
            ..Default::default()
        },
        ScoreSettingsChange {
            start_finish_max_m: Some(2001),
            ..Default::default()
        },
        ScoreSettingsChange {
            map_margin_m: Some(201),
            ..Default::default()
        },
    ] {
        assert!(matches!(
            set_score_settings(&mut e, &bad),
            Err(EditError::Invalid(_))
        ));
        assert_eq!(e, before);
    }
}

#[test]
fn score_distance_settings_are_stored_and_checked() {
    let mut e = score_event();
    let stored = set_score_settings(
        &mut e,
        &ScoreSettingsChange {
            value1_min_m: Some(120),
            min_gap_m: Some(110),
            max_reach_m: Some(Some(800)),
            high_value_gap_m: Some(250),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(
        (
            stored.value1_min_m,
            stored.min_gap_m,
            stored.max_reach_m,
            stored.high_value_gap_m
        ),
        (120, 110, Some(800), 250)
    );
    // Back to automatic.
    let stored = set_score_settings(
        &mut e,
        &ScoreSettingsChange {
            max_reach_m: Some(None),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(stored.max_reach_m, None);
    let before = e.clone();
    for bad in [
        ScoreSettingsChange {
            min_gap_m: Some(99),
            ..Default::default()
        },
        ScoreSettingsChange {
            high_value_gap_m: Some(50),
            ..Default::default()
        },
        ScoreSettingsChange {
            max_reach_m: Some(Some(100)),
            ..Default::default()
        },
    ] {
        assert!(matches!(
            set_score_settings(&mut e, &bad),
            Err(EditError::Invalid(_))
        ));
        assert_eq!(e, before);
    }
}

#[test]
fn rejected_sites_are_added_once_and_taken_back_within_the_tolerance() {
    let mut e = score_event();
    assert!(reject_site(&mut e, &pt(10.0, 10.0), 0.5).unwrap());
    // The same site a little beside it is not a second rejection.
    assert!(!reject_site(&mut e, &pt(10.2, 10.1), 0.5).unwrap());
    assert!(reject_site(&mut e, &pt(20.0, 10.0), 0.5).unwrap());
    assert_eq!(e.rejected_sites, vec![pt(10.0, 10.0), pt(20.0, 10.0)]);
    // Taking back works with a position near the stored one.
    assert_eq!(unreject_site(&mut e, &pt(10.3, 10.0), 0.5).unwrap(), 1);
    assert_eq!(e.rejected_sites, vec![pt(20.0, 10.0)]);
    // A site that is not rejected is an error and changes nothing.
    assert!(matches!(
        unreject_site(&mut e, &pt(50.0, 50.0), 0.5),
        Err(EditError::NotFound {
            what: "rejected site",
            ..
        })
    ));
    assert_eq!(e.rejected_sites.len(), 1);
}

fn with_f_text(text: &str) -> ControlDescription {
    ControlDescription {
        f_text: Some(text.to_owned()),
        ..Default::default()
    }
}

#[test]
fn f_text_is_stored_and_trimmed() {
    let mut e = event();
    describe_control(&mut e, &code("31"), with_f_text(" 5x5|3 ")).unwrap();
    assert_eq!(e.controls[0].description.f_text.as_deref(), Some("5x5|3"));
}

#[test]
fn f_text_longer_than_200_is_refused() {
    let mut e = event();
    let before = e.clone();
    describe_control(&mut e, &code("31"), with_f_text(&"x".repeat(200))).unwrap();
    let mut e2 = before.clone();
    let r = describe_control(&mut e2, &code("31"), with_f_text(&"x".repeat(201)));
    assert!(matches!(r, Err(EditError::BadColumnText { .. })), "{r:?}");
    assert_eq!(e2, before);
}

#[test]
fn f_text_with_newline_is_refused() {
    let mut e = event();
    for t in ["a\nb", "a\tb"] {
        let r = describe_control(&mut e, &code("31"), with_f_text(t));
        assert!(matches!(r, Err(EditError::BadColumnText { .. })), "{r:?}");
    }
}

#[test]
fn f_text_on_a_crossing_point_is_refused() {
    let mut e = event();
    e.controls[0].kind = ControlKind::CrossingPoint;
    let r = describe_control(&mut e, &code("31"), with_f_text("5x5"));
    assert!(matches!(r, Err(EditError::BadColumnText { .. })), "{r:?}");
}

#[test]
fn empty_f_text_clears() {
    let mut e = event();
    describe_control(&mut e, &code("31"), with_f_text("5x5|3")).unwrap();
    describe_control(&mut e, &code("31"), with_f_text("  ")).unwrap();
    assert_eq!(e.controls[0].description.f_text, None);
}

#[test]
fn describe_special_sets_a_start_description() {
    let mut e = event();
    let d = ControlDescription {
        d: Some("5.2".to_owned()),
        f_text: Some("  5x5|3 ".to_owned()),
        ..Default::default()
    };
    describe_special(&mut e, "S1", d).unwrap();
    let got = e.specials[0].description().unwrap();
    assert_eq!(got.d.as_deref(), Some("5.2"));
    assert_eq!(got.f_text.as_deref(), Some("5x5|3"));
    describe_special(&mut e, "S1", ControlDescription::default()).unwrap();
    assert!(e.specials[0].description().unwrap().is_empty());
}

#[test]
fn describe_special_refuses_a_marked_route() {
    let mut e = event();
    e.specials.push(SpecialObject::MarkedRoute {
        id: "M1".to_owned(),
        ppen_id: None,
        points: vec![pt(0.0, 0.0), pt(1.0, 1.0)],
        courses: vec![],
    });
    let before = e.clone();
    assert!(matches!(
        describe_special(&mut e, "M1", ControlDescription::default()),
        Err(EditError::NoDescription { id }) if id == "M1"
    ));
    assert!(matches!(
        describe_special(&mut e, "nope", ControlDescription::default()),
        Err(EditError::NotFound { .. })
    ));
    assert_eq!(e, before);
}

#[test]
fn describe_special_checks_symbols_and_the_finish_column() {
    let mut e = event();
    let before = e.clone();
    let bad = ControlDescription {
        d: Some("1.3".to_owned()),
        e: Some("zzz".to_owned()),
        ..Default::default()
    };
    assert!(matches!(
        describe_special(&mut e, "S1", bad),
        Err(EditError::BadSymbol { column: 'E', .. })
    ));
    // A finish has one symbol, from Purple Pen's three, and no text.
    let two = ControlDescription {
        c: Some("16.3".to_owned()),
        d: Some("5.2".to_owned()),
        ..Default::default()
    };
    assert!(matches!(
        describe_special(&mut e, "F1", two),
        Err(EditError::BadSymbol { column: 'D', .. })
    ));
    let other = ControlDescription {
        c: Some("13.3".to_owned()),
        ..Default::default()
    };
    assert!(matches!(
        describe_special(&mut e, "F1", other),
        Err(EditError::BadSymbol { column: 'C', .. })
    ));
    let text = ControlDescription {
        f_text: Some("x".to_owned()),
        ..Default::default()
    };
    assert!(matches!(
        describe_special(&mut e, "F1", text),
        Err(EditError::BadColumnText { .. })
    ));
    assert_eq!(e, before);
    let ok = ControlDescription {
        c: Some("16.1".to_owned()),
        ..Default::default()
    };
    describe_special(&mut e, "F1", ok.clone()).unwrap();
    assert_eq!(e.specials[1].description(), Some(&ok));
}

#[test]
fn unchanged_invalid_f_text_does_not_block_other_changes_of_a_control() {
    for stored in ["x".repeat(201), "a\u{7}b".to_owned()] {
        let mut e = event();
        e.controls[0].description.f_text = Some(stored.clone());
        let mut d = e.controls[0].description.clone();
        d.d = Some("5.2".to_owned());
        describe_control(&mut e, &code("31"), d).unwrap();
        assert_eq!(e.controls[0].description.d.as_deref(), Some("5.2"));
        assert_eq!(e.controls[0].description.f_text.as_ref(), Some(&stored));
        // A changed invalid text is still refused.
        let mut d = e.controls[0].description.clone();
        d.f_text = Some(format!("{stored}y"));
        let before = e.clone();
        assert!(matches!(
            describe_control(&mut e, &code("31"), d),
            Err(EditError::BadColumnText { .. })
        ));
        assert_eq!(e, before);
    }
}

#[test]
fn unchanged_invalid_f_text_does_not_block_other_changes_of_a_special() {
    let mut e = event();
    let stored = "x".repeat(201);
    if let SpecialObject::Start { description, .. } = &mut e.specials[0] {
        description.f_text = Some(stored.clone());
    }
    let mut d = e.specials[0].description().unwrap().clone();
    d.d = Some("5.2".to_owned());
    describe_special(&mut e, "S1", d).unwrap();
    let got = e.specials[0].description().unwrap();
    assert_eq!(got.d.as_deref(), Some("5.2"));
    assert_eq!(got.f_text.as_ref(), Some(&stored));
    // A finish with a stored text (hand-edited file) can still change its symbol, and keeps the text.
    if let SpecialObject::Finish { description, .. } = &mut e.specials[1] {
        description.f_text = Some("lost".to_owned());
    }
    let mut d = e.specials[1].description().unwrap().clone();
    d.c = Some("16.1".to_owned());
    describe_special(&mut e, "F1", d).unwrap();
    let got = e.specials[1].description().unwrap();
    assert_eq!(got.c.as_deref(), Some("16.1"));
    assert_eq!(got.f_text.as_deref(), Some("lost"));
    // A changed text on a finish is still refused.
    let mut d = got.clone();
    d.f_text = Some("other".to_owned());
    assert!(matches!(
        describe_special(&mut e, "F1", d),
        Err(EditError::BadColumnText { .. })
    ));
}

// ---- circle gaps and leg gaps ----

fn cgap(start: f64, end: f64) -> CircleGap {
    CircleGap { start, end }
}

fn lgap(from: f64, to: f64) -> LegGap {
    LegGap { from, to }
}

/// The event with the controls 31, 32, 33 on a line, 20 mm apart, and start (0, 0), finish (1, 1).
fn gap_event() -> Event {
    let mut e = event();
    for (i, c) in e.controls.iter_mut().enumerate() {
        c.map_mm = pt(20.0 * (i as f64 + 1.0), 10.0);
    }
    e
}

fn controls_of<'a>(e: &'a Event, name: &str) -> &'a Vec<CourseControl> {
    match &e.courses.iter().find(|c| c.name == name).unwrap().kind {
        CourseKind::Individual { controls } => controls,
        _ => panic!("not individual"),
    }
}

fn course_of<'a>(e: &'a Event, name: &str) -> &'a Course {
    e.courses.iter().find(|c| c.name == name).unwrap()
}

#[test]
fn circle_gaps_are_stored_normalised() {
    let mut e = gap_event();
    let gaps = vec![cgap(100.0, 120.0), cgap(-30.0, 30.004), cgap(110.0, 150.0)];
    set_circle_gaps(&mut e, 10_000, "A", CircleSite::Control(0), gaps, false).unwrap();
    assert_eq!(
        controls_of(&e, "A")[0].circle_gaps,
        [cgap(100.0, 150.0), cgap(330.0, 390.0)]
    );
}

#[test]
fn empty_list_clears_circle_gaps() {
    let mut e = gap_event();
    set_circle_gaps(
        &mut e,
        10_000,
        "A",
        CircleSite::Control(1),
        vec![cgap(0.0, 10.0)],
        false,
    )
    .unwrap();
    set_circle_gaps(&mut e, 10_000, "A", CircleSite::Control(1), vec![], false).unwrap();
    assert!(controls_of(&e, "A")[1].circle_gaps.is_empty());
}

#[test]
fn circle_gaps_on_a_crossing_point_are_refused() {
    let mut e = gap_event();
    e.controls[0].kind = ControlKind::CrossingPoint;
    let before = e.clone();
    let err = set_circle_gaps(
        &mut e,
        10_000,
        "A",
        CircleSite::Control(0),
        vec![cgap(0.0, 10.0)],
        false,
    )
    .unwrap_err();
    assert_eq!(
        err,
        EditError::NoCircleGaps {
            code: "31".to_owned()
        }
    );
    assert_eq!(e, before);
}

#[test]
fn circle_gaps_on_a_score_course_are_refused() {
    let mut e = gap_event();
    e.courses.push(course(
        "S",
        CourseKind::Score {
            time_limit_min: 60,
            penalty_per_min: None,
            controls: vec![ScoreControl {
                code: code("32"),
                value: 10,
            }],
            links: vec![],
        },
    ));
    let err = set_circle_gaps(
        &mut e,
        10_000,
        "S",
        CircleSite::Finish,
        vec![cgap(0.0, 10.0)],
        false,
    )
    .unwrap_err();
    assert!(matches!(err, EditError::ScoreCourse { .. }));
}

#[test]
fn circle_gap_index_beyond_the_course_is_bad_index() {
    let mut e = gap_event();
    let err = set_circle_gaps(
        &mut e,
        10_000,
        "A",
        CircleSite::Control(2),
        vec![cgap(0.0, 10.0)],
        false,
    )
    .unwrap_err();
    assert!(matches!(err, EditError::BadIndex { index: 2, .. }));
}

#[test]
fn same_scale_copies_to_the_other_courses_at_that_scale() {
    let mut e = gap_event();
    e.courses.push(course("C", individual(&["32", "31", "31"])));
    let gaps = vec![cgap(10.0, 40.0)];
    set_circle_gaps(
        &mut e,
        10_000,
        "A",
        CircleSite::Control(0),
        gaps.clone(),
        true,
    )
    .unwrap();
    assert_eq!(controls_of(&e, "A")[0].circle_gaps, gaps);
    assert!(controls_of(&e, "A")[1].circle_gaps.is_empty());
    let c = controls_of(&e, "C");
    assert!(c[0].circle_gaps.is_empty());
    assert_eq!(c[1].circle_gaps, gaps);
    assert_eq!(c[2].circle_gaps, gaps);
    // B never visits 31.
    assert!(
        controls_of(&e, "B")
            .iter()
            .all(|c| c.circle_gaps.is_empty())
    );
    assert_eq!(
        same_scale_courses(&e, 10_000, "A", CircleSite::Control(0)).unwrap(),
        ["C".to_owned()]
    );
}

#[test]
fn same_scale_leaves_courses_at_another_scale_alone() {
    let mut e = gap_event();
    e.courses.push(course("C", individual(&["31"])));
    e.courses[2].planned_print_scale = Some(5_000);
    set_circle_gaps(
        &mut e,
        10_000,
        "A",
        CircleSite::Control(0),
        vec![cgap(10.0, 40.0)],
        true,
    )
    .unwrap();
    assert!(controls_of(&e, "C")[0].circle_gaps.is_empty());
    // The same courses at one scale once the map scale matches the plan scale of C.
    set_circle_gaps(
        &mut e,
        5_000,
        "A",
        CircleSite::Control(0),
        vec![cgap(10.0, 40.0)],
        true,
    )
    .unwrap();
    assert_eq!(controls_of(&e, "C")[0].circle_gaps, [cgap(10.0, 40.0)]);
}

#[test]
fn finish_gaps_go_to_the_course() {
    let mut e = gap_event();
    set_circle_gaps(
        &mut e,
        10_000,
        "A",
        CircleSite::Finish,
        vec![cgap(350.0, 370.0)],
        true,
    )
    .unwrap();
    assert_eq!(course_of(&e, "A").finish_circle_gaps, [cgap(350.0, 370.0)]);
    // B ends at the same finish at the same scale.
    assert_eq!(course_of(&e, "B").finish_circle_gaps, [cgap(350.0, 370.0)]);
}

#[test]
fn leg_gaps_are_stored_normalised_against_the_leg_length() {
    let mut e = gap_event();
    // The leg from 31 to 32 is 20 mm long.
    set_leg_gaps(
        &mut e,
        "A",
        LegStart::After(0),
        vec![lgap(8.0, 12.0), lgap(2.0, 9.0), lgap(15.0, 20.0)],
    )
    .unwrap();
    assert_eq!(
        controls_of(&e, "A")[0].leg_gaps,
        [lgap(2.0, 12.0), lgap(15.0, 20.0)]
    );
    // The leg from the start to 31 runs from (0, 0) to (20, 10).
    set_leg_gaps(&mut e, "A", LegStart::Start, vec![lgap(1.0, 3.0)]).unwrap();
    assert_eq!(course_of(&e, "A").start_leg_gaps, [lgap(1.0, 3.0)]);
}

#[test]
fn leg_gap_beyond_the_leg_is_refused() {
    let mut e = gap_event();
    let err = set_leg_gaps(&mut e, "A", LegStart::After(0), vec![lgap(15.0, 20.5)]).unwrap_err();
    assert!(matches!(
        err,
        EditError::BadGap {
            reason: GapError::BeyondLeg { .. },
            ..
        }
    ));
}

#[test]
fn leg_gaps_survive_set_leg() {
    let mut e = gap_event();
    set_leg_gaps(&mut e, "A", LegStart::After(0), vec![lgap(2.0, 5.0)]).unwrap();
    set_leg(
        &mut e,
        extent(),
        "A",
        LegStart::After(0),
        vec![pt(30.0, 12.0)],
        Flagging::None,
    )
    .unwrap();
    assert_eq!(controls_of(&e, "A")[0].leg_gaps, [lgap(2.0, 5.0)]);
}

#[test]
fn leg_gaps_are_cleared_when_the_leg_runs_to_another_stop() {
    let mut e = gap_event();
    set_leg_gaps(&mut e, "A", LegStart::After(0), vec![lgap(2.0, 5.0)]).unwrap();
    let edit = set_course_controls(&mut e, "A", &[code("31"), code("33")]).unwrap();
    assert_eq!(edit.cleared, [leg("A", 1)]);
    assert!(controls_of(&e, "A")[0].leg_gaps.is_empty());
    // A leg that keeps its next stop keeps its gaps.
    set_leg_gaps(&mut e, "A", LegStart::After(0), vec![lgap(2.0, 5.0)]).unwrap();
    let edit = set_course_controls(&mut e, "A", &[code("31"), code("33")]).unwrap();
    assert!(edit.cleared.is_empty());
    assert_eq!(controls_of(&e, "A")[0].leg_gaps, [lgap(2.0, 5.0)]);
}

#[test]
fn circle_gaps_stay_with_the_control_visit_when_the_order_changes() {
    let mut e = gap_event();
    set_circle_gaps(
        &mut e,
        10_000,
        "A",
        CircleSite::Control(0),
        vec![cgap(10.0, 40.0)],
        false,
    )
    .unwrap();
    set_course_controls(&mut e, "A", &[code("32"), code("31")]).unwrap();
    assert!(controls_of(&e, "A")[0].circle_gaps.is_empty());
    assert_eq!(controls_of(&e, "A")[1].circle_gaps, [cgap(10.0, 40.0)]);
}

#[test]
fn refused_gap_edit_leaves_the_event_unchanged() {
    let mut e = gap_event();
    let before = e.clone();
    let err = set_circle_gaps(
        &mut e,
        10_000,
        "A",
        CircleSite::Control(0),
        vec![cgap(40.0, 40.0)],
        true,
    )
    .unwrap_err();
    assert_eq!(
        err,
        EditError::BadGap {
            course: "A".to_owned(),
            reason: GapError::Empty
        }
    );
    assert_eq!(e, before);
    assert!(set_leg_gaps(&mut e, "A", LegStart::After(0), vec![lgap(5.0, 1.0)]).is_err());
    assert_eq!(e, before);
}

#[test]
fn circle_gaps_go_to_every_visit_of_the_control_in_the_course() {
    let mut e = gap_event();
    e.courses
        .push(course("D", individual(&["31", "32", "33", "32", "31"])));
    let gaps = vec![cgap(10.0, 40.0)];
    // Position 2 is the second control, 32, which the course visits again at position 4.
    set_circle_gaps(
        &mut e,
        10_000,
        "D",
        CircleSite::Control(1),
        gaps.clone(),
        false,
    )
    .unwrap();
    let d = controls_of(&e, "D");
    assert_eq!(d[1].circle_gaps, gaps);
    assert_eq!(d[3].circle_gaps, gaps);
    assert!(d[0].circle_gaps.is_empty() && d[2].circle_gaps.is_empty());
    // Clearing at the other visit clears both.
    set_circle_gaps(&mut e, 10_000, "D", CircleSite::Control(3), vec![], false).unwrap();
    assert!(
        controls_of(&e, "D")
            .iter()
            .all(|c| c.circle_gaps.is_empty())
    );
}

#[test]
fn leg_gaps_belong_to_the_named_course_like_bends() {
    let mut e = gap_event();
    e.courses.push(course("C", individual(&["31", "32"])));
    set_leg_gaps(&mut e, "A", LegStart::After(0), vec![lgap(2.0, 5.0)]).unwrap();
    assert_eq!(controls_of(&e, "A")[0].leg_gaps, [lgap(2.0, 5.0)]);
    assert!(controls_of(&e, "C")[0].leg_gaps.is_empty());
}

fn boundary(id: &str, points: Vec<MapPoint>) -> SpecialObject {
    SpecialObject::Boundary {
        id: id.to_owned(),
        ppen_id: None,
        points,
        courses: vec![],
    }
}

fn line(id: &str, points: Vec<MapPoint>) -> SpecialObject {
    SpecialObject::Line {
        id: id.to_owned(),
        ppen_id: None,
        points,
        appearance: None,
        courses: vec![],
    }
}

fn white_out(id: &str, polygon: Vec<MapPoint>) -> SpecialObject {
    SpecialObject::WhiteOut {
        id: id.to_owned(),
        ppen_id: None,
        polygon,
        courses: vec![],
    }
}

fn text_special(id: &str, text: &str, size_mm: f64, at: MapPoint) -> SpecialObject {
    SpecialObject::Text {
        id: id.to_owned(),
        ppen_id: None,
        map_mm: at,
        text: text.to_owned(),
        size_mm,
        style: Default::default(),
        courses: vec![],
    }
}

fn text_of(event: &Event, id: &str) -> (String, f64) {
    match event.specials.iter().find(|s| s.id() == id).unwrap() {
        SpecialObject::Text { text, size_mm, .. } => (text.clone(), *size_mm),
        other => panic!("not a text: {other:?}"),
    }
}

#[test]
fn add_boundary_and_line_and_white_out_and_text() {
    let mut e = event();
    add_special(
        &mut e,
        extent(),
        boundary("B1", vec![pt(0.0, 0.0), pt(10.0, 5.0)]),
    )
    .unwrap();
    add_special(
        &mut e,
        extent(),
        line("L1", vec![pt(1.0, 1.0), pt(9.0, 9.0)]),
    )
    .unwrap();
    add_special(
        &mut e,
        extent(),
        white_out("W1", vec![pt(0.0, 0.0), pt(5.0, 0.0), pt(5.0, 5.0)]),
    )
    .unwrap();
    add_special(
        &mut e,
        extent(),
        text_special("T1", "Start here", 3.0, pt(2.0, 2.0)),
    )
    .unwrap();
    assert_eq!(e.specials.len(), 6);
}

#[test]
fn add_special_refuses_too_few_points_for_each_new_kind() {
    let mut e = event();
    let before = e.clone();
    for special in [
        boundary("B1", vec![pt(0.0, 0.0)]),
        line("L1", vec![pt(0.0, 0.0)]),
        white_out("W1", vec![pt(0.0, 0.0), pt(5.0, 0.0)]),
    ] {
        let id = special.id().to_owned();
        let err = add_special(&mut e, extent(), special).unwrap_err();
        let EditError::Invalid(errors) = err else {
            panic!("expected Invalid, got {err:?}");
        };
        assert!(
            errors
                .iter()
                .any(|m| matches!(m, ModelError::TooFewPoints { id: i, .. } if *i == id)),
            "{errors:?}"
        );
        assert_eq!(e, before);
    }
}

#[test]
fn add_text_refuses_blank_text_and_bad_size() {
    let mut e = event();
    for (text, size) in [("  ", 3.0), ("x", 0.0), ("x", 60.0), ("a\tb", 3.0)] {
        let err = add_special(
            &mut e,
            extent(),
            text_special("T1", text, size, pt(0.0, 0.0)),
        )
        .unwrap_err();
        let EditError::Invalid(errors) = err else {
            panic!("expected Invalid");
        };
        assert!(
            errors
                .iter()
                .any(|m| matches!(m, ModelError::BadSpecial { id, .. } if id == "T1"))
        );
    }
    assert_eq!(e.specials.len(), 2);
}

#[test]
fn add_text_outside_the_map_is_refused() {
    let mut e = event();
    assert!(matches!(
        add_special(
            &mut e,
            extent(),
            text_special("T1", "x", 3.0, pt(500.0, 0.0))
        ),
        Err(EditError::OutsideMap { .. })
    ));
    assert!(matches!(
        add_special(
            &mut e,
            extent(),
            line("L1", vec![pt(0.0, 0.0), pt(0.0, 99.0)])
        ),
        Err(EditError::OutsideMap { .. })
    ));
}

#[test]
fn new_kinds_take_a_course_list_and_set_special_courses_works() {
    let mut e = event();
    add_special(
        &mut e,
        extent(),
        boundary("B1", vec![pt(0.0, 0.0), pt(10.0, 5.0)]),
    )
    .unwrap();
    add_special(&mut e, extent(), text_special("T1", "x", 3.0, pt(0.0, 0.0))).unwrap();
    for id in ["B1", "T1"] {
        set_special_courses(&mut e, id, vec!["A".to_owned()]).unwrap();
        let s = e.specials.iter().find(|s| s.id() == id).unwrap();
        assert_eq!(s.courses(), ["A".to_owned()]);
    }
    assert!(matches!(
        set_special_courses(&mut e, "B1", vec!["Nope".to_owned()]),
        Err(EditError::Invalid(_))
    ));
}

#[test]
fn set_special_text_changes_text_and_size() {
    let mut e = event();
    add_special(
        &mut e,
        extent(),
        text_special("T1", "old", 3.0, pt(0.0, 0.0)),
    )
    .unwrap();
    set_special_text(&mut e, "T1", Some("new\nline".to_owned()), None).unwrap();
    assert_eq!(text_of(&e, "T1"), ("new\nline".to_owned(), 3.0));
    set_special_text(&mut e, "T1", None, Some(4.567)).unwrap();
    assert_eq!(text_of(&e, "T1"), ("new\nline".to_owned(), 4.57));
}

#[test]
fn set_special_text_on_a_boundary_is_refused() {
    let mut e = event();
    add_special(
        &mut e,
        extent(),
        boundary("B1", vec![pt(0.0, 0.0), pt(10.0, 5.0)]),
    )
    .unwrap();
    assert_eq!(
        set_special_text(&mut e, "B1", Some("x".to_owned()), None),
        Err(EditError::NotAText {
            id: "B1".to_owned()
        })
    );
    assert!(matches!(
        set_special_text(&mut e, "nope", Some("x".to_owned()), None),
        Err(EditError::NotFound { .. })
    ));
}

#[test]
fn set_special_text_with_nothing_is_refused() {
    let mut e = event();
    add_special(
        &mut e,
        extent(),
        text_special("T1", "old", 3.0, pt(0.0, 0.0)),
    )
    .unwrap();
    assert_eq!(
        set_special_text(&mut e, "T1", None, None),
        Err(EditError::NothingToChange)
    );
}

#[test]
fn refused_special_edit_leaves_the_event_unchanged() {
    let mut e = event();
    add_special(
        &mut e,
        extent(),
        text_special("T1", "old", 3.0, pt(0.0, 0.0)),
    )
    .unwrap();
    let before = e.clone();
    assert!(set_special_text(&mut e, "T1", Some(" ".to_owned()), None).is_err());
    assert!(set_special_text(&mut e, "T1", None, Some(0.5)).is_err());
    assert!(set_special_text(&mut e, "T1", Some("a".repeat(201)), None).is_err());
    assert_eq!(e, before);
}

#[test]
fn remove_special_removes_a_new_kind() {
    let mut e = event();
    add_special(
        &mut e,
        extent(),
        white_out("W1", vec![pt(0.0, 0.0), pt(5.0, 0.0), pt(5.0, 5.0)]),
    )
    .unwrap();
    remove_special(&mut e, "W1").unwrap();
    assert!(e.specials.iter().all(|s| s.id() != "W1"));
}

// ---- move, rotate, stretch (Task 10) ----

fn points_of(event: &Event, id: &str) -> Vec<(f64, f64)> {
    event
        .specials
        .iter()
        .find(|s| s.id() == id)
        .unwrap()
        .points()
        .iter()
        .map(|p| (p.x, p.y))
        .collect()
}

fn one_of_each_kind() -> Event {
    let mut e = event();
    let tri = || vec![pt(0.0, 0.0), pt(10.0, 0.0), pt(10.0, 8.0)];
    let path = || vec![pt(0.0, 0.0), pt(10.0, 4.0)];
    let more = vec![
        SpecialObject::MarkedRoute {
            id: "MR1".into(),
            ppen_id: None,
            points: path(),
            courses: vec![],
        },
        SpecialObject::OutOfBoundsArea {
            id: "OOB1".into(),
            ppen_id: None,
            polygon: tri(),
            courses: vec![],
        },
        SpecialObject::ForbiddenRoute {
            id: "FR1".into(),
            ppen_id: None,
            points: path(),
            courses: vec![],
        },
        SpecialObject::DangerousArea {
            id: "DA1".into(),
            ppen_id: None,
            polygon: tri(),
            courses: vec![],
        },
        SpecialObject::FirstAid {
            id: "FA1".into(),
            ppen_id: None,
            map_mm: pt(3.0, 3.0),
            courses: vec![],
        },
        SpecialObject::Water {
            id: "W1".into(),
            ppen_id: None,
            map_mm: pt(4.0, 4.0),
            courses: vec![],
        },
        boundary("B1", path()),
        line("L1", path()),
        white_out("WO1", tri()),
        text_special("T1", "x", 3.0, pt(5.0, 5.0)),
    ];
    for s in more {
        add_special(&mut e, extent(), s).unwrap();
    }
    e
}

#[test]
fn move_special_moves_every_point_of_each_kind() {
    let mut e = one_of_each_kind();
    let ids: Vec<String> = e.specials.iter().map(|s| s.id().to_owned()).collect();
    assert_eq!(ids.len(), 12);
    for id in &ids {
        let before = points_of(&e, id);
        move_special(&mut e, extent(), id, 2.5, -1.25).unwrap();
        let after = points_of(&e, id);
        assert_eq!(before.len(), after.len(), "{id}");
        for (b, a) in before.iter().zip(&after) {
            assert_eq!((b.0 + 2.5, b.1 - 1.25), *a, "{id}");
        }
    }
}

#[test]
fn move_and_move_back_restores_the_coordinates_exactly() {
    let mut e = one_of_each_kind();
    add_special(
        &mut e,
        extent(),
        line("L2", vec![pt(1.234, 2.345), pt(7.891, 3.003)]),
    )
    .unwrap();
    let before = points_of(&e, "L2");
    move_special(&mut e, extent(), "L2", 0.1, 0.2).unwrap();
    move_special(&mut e, extent(), "L2", -0.1, -0.2).unwrap();
    assert_eq!(points_of(&e, "L2"), before);
}

#[test]
fn move_outside_the_map_is_refused_and_leaves_the_event_unchanged() {
    let mut e = one_of_each_kind();
    let before = e.clone();
    assert!(matches!(
        move_special(&mut e, extent(), "OOB1", 95.0, 0.0),
        Err(EditError::OutsideMap { .. })
    ));
    assert_eq!(e, before);
}

#[test]
fn move_special_with_nan_is_refused() {
    let mut e = one_of_each_kind();
    let before = e.clone();
    for (dx, dy) in [(f64::NAN, 0.0), (0.0, f64::INFINITY)] {
        assert!(matches!(
            move_special(&mut e, extent(), "B1", dx, dy),
            Err(EditError::BadTransform(TransformError::NotFinite))
        ));
    }
    assert_eq!(e, before);
}

#[test]
fn move_special_unknown_id_is_not_found() {
    let mut e = event();
    assert!(matches!(
        move_special(&mut e, extent(), "nope", 1.0, 1.0),
        Err(EditError::NotFound { .. })
    ));
}

#[test]
fn rotate_polygon_about_its_centre_keeps_the_centre() {
    let mut e = event();
    add_special(
        &mut e,
        extent(),
        white_out(
            "WO1",
            vec![pt(0.0, 0.0), pt(10.0, 0.0), pt(10.0, 4.0), pt(0.0, 4.0)],
        ),
    )
    .unwrap();
    rotate_special(&mut e, extent(), "WO1", 90.0, None).unwrap();
    let pts = points_of(&e, "WO1");
    // the box centre (5, 2) stays; the 10 x 4 rectangle becomes 4 x 10
    assert_eq!(pts[0], (7.0, -3.0));
    assert_eq!(pts[2], (3.0, 7.0));
    let xs: Vec<f64> = pts.iter().map(|p| p.0).collect();
    let ys: Vec<f64> = pts.iter().map(|p| p.1).collect();
    let cx = (xs.iter().cloned().fold(f64::MAX, f64::min)
        + xs.iter().cloned().fold(f64::MIN, f64::max))
        / 2.0;
    let cy = (ys.iter().cloned().fold(f64::MAX, f64::min)
        + ys.iter().cloned().fold(f64::MIN, f64::max))
        / 2.0;
    assert_eq!((cx, cy), (5.0, 2.0));
}

#[test]
fn rotate_with_pivot_moves_a_single_point() {
    let mut e = event();
    rotate_special(&mut e, extent(), "F1", 90.0, Some(pt(0.0, 0.0))).unwrap();
    assert_eq!(points_of(&e, "F1"), vec![(-1.0, 1.0)]);
}

#[test]
fn rotate_single_point_without_pivot_is_refused_no_extent() {
    let mut e = event();
    let before = e.clone();
    assert!(matches!(
        rotate_special(&mut e, extent(), "F1", 90.0, None),
        Err(EditError::NoExtent { .. })
    ));
    assert!(matches!(
        stretch_special(&mut e, extent(), "F1", 2.0, 2.0, None),
        Err(EditError::NoExtent { .. })
    ));
    assert_eq!(e, before);
}

#[test]
fn rotate_text_moves_the_corner_and_keeps_text_and_size() {
    let mut e = event();
    add_special(
        &mut e,
        extent(),
        text_special("T1", "hi", 3.0, pt(10.0, 0.0)),
    )
    .unwrap();
    rotate_special(&mut e, extent(), "T1", 90.0, Some(pt(0.0, 0.0))).unwrap();
    assert_eq!(points_of(&e, "T1"), vec![(0.0, 10.0)]);
    assert_eq!(text_of(&e, "T1"), ("hi".to_owned(), 3.0));
}

#[test]
fn rotate_out_of_map_is_refused() {
    let mut e = event();
    add_special(
        &mut e,
        extent(),
        line("L1", vec![pt(0.0, 0.0), pt(90.0, 0.0)]),
    )
    .unwrap();
    let before = e.clone();
    assert!(matches!(
        rotate_special(&mut e, extent(), "L1", 90.0, Some(pt(0.0, 0.0))),
        Err(EditError::OutsideMap { .. })
    ));
    assert_eq!(e, before);
    // the pivot itself must lie on the map
    assert!(matches!(
        rotate_special(&mut e, extent(), "L1", 10.0, Some(pt(500.0, 0.0))),
        Err(EditError::OutsideMap { .. })
    ));
}

#[test]
fn rotate_by_more_than_360_is_refused() {
    let mut e = one_of_each_kind();
    assert!(matches!(
        rotate_special(&mut e, extent(), "L1", 361.0, None),
        Err(EditError::BadTransform(TransformError::AngleOutOfRange))
    ));
    assert!(matches!(
        rotate_special(&mut e, extent(), "L1", f64::NAN, None),
        Err(EditError::BadTransform(TransformError::NotFinite))
    ));
}

#[test]
fn stretch_line_about_its_centre_doubles_its_length() {
    let mut e = event();
    add_special(
        &mut e,
        extent(),
        line("L1", vec![pt(10.0, 0.0), pt(20.0, 0.0)]),
    )
    .unwrap();
    stretch_special(&mut e, extent(), "L1", 2.0, 2.0, None).unwrap();
    assert_eq!(points_of(&e, "L1"), vec![(5.0, 0.0), (25.0, 0.0)]);
}

#[test]
fn stretch_x_only_changes_x() {
    let mut e = event();
    add_special(
        &mut e,
        extent(),
        line("L1", vec![pt(10.0, 0.0), pt(20.0, 10.0)]),
    )
    .unwrap();
    stretch_special(&mut e, extent(), "L1", 2.0, 1.0, None).unwrap();
    assert_eq!(points_of(&e, "L1"), vec![(5.0, 0.0), (25.0, 10.0)]);
}

#[test]
fn stretch_by_one_is_refused_no_change() {
    let mut e = one_of_each_kind();
    assert!(matches!(
        stretch_special(&mut e, extent(), "L1", 1.0, 1.0, None),
        Err(EditError::BadTransform(TransformError::NoChange))
    ));
}

#[test]
fn stretch_by_zero_or_negative_is_refused() {
    let mut e = one_of_each_kind();
    let before = e.clone();
    for (fx, fy) in [(0.0, 1.0), (-1.0, 2.0), (2.0, 0.001), (101.0, 1.0)] {
        assert!(
            matches!(
                stretch_special(&mut e, extent(), "L1", fx, fy, None),
                Err(EditError::BadTransform(TransformError::FactorOutOfRange))
            ),
            "{fx} {fy}"
        );
    }
    assert!(matches!(
        stretch_special(&mut e, extent(), "L1", f64::NAN, 1.0, None),
        Err(EditError::BadTransform(TransformError::NotFinite))
    ));
    assert_eq!(e, before);
}

#[test]
fn stretch_text_scales_the_size_by_the_geometric_mean() {
    let mut e = event();
    add_special(
        &mut e,
        extent(),
        text_special("T1", "hi", 3.0, pt(10.0, 0.0)),
    )
    .unwrap();
    stretch_special(&mut e, extent(), "T1", 4.0, 1.0, Some(pt(0.0, 0.0))).unwrap();
    assert_eq!(points_of(&e, "T1"), vec![(40.0, 0.0)]);
    assert_eq!(text_of(&e, "T1"), ("hi".to_owned(), 6.0));
}

#[test]
fn stretch_text_beyond_the_size_range_is_refused() {
    let mut e = event();
    add_special(
        &mut e,
        extent(),
        text_special("T1", "hi", 3.0, pt(1.0, 1.0)),
    )
    .unwrap();
    let before = e.clone();
    assert!(matches!(
        stretch_special(&mut e, extent(), "T1", 0.1, 0.1, Some(pt(0.0, 0.0))),
        Err(EditError::BadTransform(TransformError::TextSizeOutOfRange))
    ));
    assert_eq!(e, before);
}

#[test]
fn moved_start_keeps_courses_valid_and_keeps_bends() {
    let mut e = event();
    {
        let c = e.courses.iter_mut().find(|c| c.name == "A").unwrap();
        c.start_bends = vec![pt(2.0, 2.0)];
        c.start_taped = true;
    }
    move_special(&mut e, extent(), "S1", 5.0, 5.0).unwrap();
    assert_eq!(points_of(&e, "S1"), vec![(5.0, 5.0)]);
    let c = e.courses.iter().find(|c| c.name == "A").unwrap();
    assert_eq!(c.start, "S1");
    assert_eq!(c.start_bends, vec![pt(2.0, 2.0)]);
    assert!(c.start_taped);
}

#[test]
fn special_course_lists_survive_a_transform() {
    let mut e = event();
    add_special(
        &mut e,
        extent(),
        boundary("B1", vec![pt(0.0, 0.0), pt(10.0, 5.0)]),
    )
    .unwrap();
    set_special_courses(&mut e, "B1", vec!["A".to_owned()]).unwrap();
    move_special(&mut e, extent(), "B1", 1.0, 1.0).unwrap();
    rotate_special(&mut e, extent(), "B1", 30.0, None).unwrap();
    stretch_special(&mut e, extent(), "B1", 1.5, 1.5, None).unwrap();
    let s = e.specials.iter().find(|s| s.id() == "B1").unwrap();
    assert_eq!(s.courses(), ["A".to_owned()]);
}

#[test]
fn special_positions_beyond_the_coordinate_limit_are_refused_without_a_map_extent() {
    let mut e = one_of_each_kind();
    let before = e.clone();
    for (dx, dy) in [(1e306, 0.0), (0.0, 2.0e5)] {
        assert!(matches!(
            move_special(&mut e, None, "B1", dx, dy),
            Err(EditError::BadTransform(TransformError::OutOfRange))
        ));
    }
    assert_eq!(e, before);
    assert!(matches!(
        add_special(
            &mut e,
            None,
            SpecialObject::Water {
                id: "far".to_owned(),
                ppen_id: None,
                map_mm: pt(1e9, 0.0),
                courses: vec![],
            }
        ),
        Err(EditError::BadTransform(TransformError::OutOfRange))
    ));
    assert_eq!(e, before);
}

// ---------------------------------------------------------------------------------------------
// Course data and partial flagging

fn data(e: &Event, name: &str) -> Course {
    e.courses.iter().find(|c| c.name == name).unwrap().clone()
}

fn all_details() -> CourseDetails {
    CourseDetails {
        secondary_title: Some(Some("  Sprint | Final  ".to_owned())),
        length_override_m: Some(Some(4100.04)),
        load: Some(Some(0)),
        hide_from_reports: Some(true),
        first_control_number: Some(5),
        ..Default::default()
    }
}

#[test]
fn set_course_details_sets_each_new_value_and_leaves_others() {
    let mut e = event();
    set_course_details(&mut e, "A", all_details()).unwrap();
    let a = data(&e, "A");
    assert_eq!(a.secondary_title.as_deref(), Some("Sprint | Final"));
    assert_eq!(a.length_override_m, Some(4100.0));
    assert_eq!(a.load, Some(0));
    assert!(a.hide_from_reports);
    assert_eq!(a.first_control_number, 5);
    assert_eq!(a.classes, ["H21"]);
    assert_eq!(a.climb_m, None);
    set_course_details(
        &mut e,
        "A",
        CourseDetails {
            load: Some(Some(120)),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(
        data(&e, "A"),
        Course {
            load: Some(120),
            ..a
        }
    );
    assert_eq!(
        set_course_details(&mut e, "A", CourseDetails::default()),
        Err(EditError::NothingToChange)
    );
}

#[test]
fn set_course_details_clears_title_length_and_load_with_some_none() {
    let mut e = event();
    set_course_details(&mut e, "A", all_details()).unwrap();
    set_course_details(
        &mut e,
        "A",
        CourseDetails {
            secondary_title: Some(None),
            length_override_m: Some(None),
            load: Some(None),
            hide_from_reports: Some(false),
            first_control_number: Some(1),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(e, event());
    // A blank title is none.
    set_course_details(&mut e, "A", all_details()).unwrap();
    set_course_details(
        &mut e,
        "A",
        CourseDetails {
            secondary_title: Some(Some("   ".to_owned())),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(data(&e, "A").secondary_title, None);
}

#[test]
fn set_course_details_refuses_bad_values_and_leaves_the_event_unchanged() {
    let title = |t: String| CourseDetails {
        secondary_title: Some(Some(t)),
        ..Default::default()
    };
    let first = |n| CourseDetails {
        first_control_number: Some(n),
        ..Default::default()
    };
    let length = |m| CourseDetails {
        length_override_m: Some(Some(m)),
        ..Default::default()
    };
    let load = CourseDetails {
        load: Some(Some(100_001)),
        ..Default::default()
    };
    let mut e = event();
    let before = e.clone();
    for (change, want) in [
        (first(0), CourseDataError::FirstNumberOutOfRange),
        (first(10_000), CourseDataError::FirstNumberOutOfRange),
        (first(u32::MAX), CourseDataError::FirstNumberOutOfRange),
        (load, CourseDataError::LoadTooLarge { max: 100_000 }),
        (length(0.0), CourseDataError::LengthOutOfRange),
        (length(f64::NAN), CourseDataError::LengthOutOfRange),
        (length(1e12), CourseDataError::LengthOutOfRange),
        (
            title("x".repeat(201)),
            CourseDataError::TitleTooLong { max: 200 },
        ),
        (
            title("a\tb".to_owned()),
            CourseDataError::TitleControlCharacter,
        ),
    ] {
        assert_eq!(
            set_course_details(&mut e, "A", change),
            Err(EditError::BadCourseData {
                course: "A".to_owned(),
                reason: want
            })
        );
        assert_eq!(e, before);
    }
}

#[test]
fn length_override_and_first_number_are_refused_on_a_score_course() {
    let mut e = score_event();
    let before = e.clone();
    for (change, what) in [
        (
            CourseDetails {
                length_override_m: Some(Some(4000.0)),
                ..Default::default()
            },
            "length override",
        ),
        (
            CourseDetails {
                first_control_number: Some(5),
                ..Default::default()
            },
            "first control number",
        ),
    ] {
        assert_eq!(
            set_course_details(&mut e, "Sc", change),
            Err(EditError::NotForScoreCourse {
                course: "Sc".to_owned(),
                what
            })
        );
        assert_eq!(e, before);
    }
}

#[test]
fn title_load_and_hide_work_on_a_score_course() {
    let mut e = score_event();
    set_course_details(
        &mut e,
        "Sc",
        CourseDetails {
            secondary_title: Some(Some("Night".to_owned())),
            load: Some(Some(30)),
            hide_from_reports: Some(true),
            ..Default::default()
        },
    )
    .unwrap();
    let sc = data(&e, "Sc");
    assert_eq!(sc.secondary_title.as_deref(), Some("Night"));
    assert_eq!((sc.load, sc.hide_from_reports), (Some(30), true));
}

const BEGINNING: FlagPart = FlagPart {
    kind: FlagKind::Beginning,
    bend: 0,
};
const END: FlagPart = FlagPart {
    kind: FlagKind::End,
    bend: 0,
};

/// [`bent_course`] with a part on the start leg and on the leg after 31.
fn flagged_course() -> Event {
    let mut e = bent_course();
    for (leg, part) in [(LegStart::Start, BEGINNING), (LegStart::After(0), END)] {
        let bends = match leg {
            LegStart::Start => vec![pt(5.0, 5.0)],
            LegStart::After(_) => vec![pt(15.0, 5.0)],
        };
        set_leg(&mut e, extent(), "A", leg, bends, Flagging::Part(part)).unwrap();
    }
    e
}

fn parts_of(e: &Event) -> Vec<Option<FlagPart>> {
    let CourseKind::Individual { controls } = &e.courses[0].kind else {
        unreachable!()
    };
    std::iter::once(e.courses[0].start_flag_part)
        .chain(controls.iter().map(|c| c.flag_part))
        .collect()
}

#[test]
fn set_leg_with_a_part_stores_kind_and_bend_and_clears_taped() {
    let mut e = bent_course();
    // The leg after 32 is taped as a whole.
    let bends = vec![pt(25.0, 5.0), pt(27.0, 5.0)];
    let part = FlagPart {
        kind: FlagKind::Middle,
        bend: 1,
    };
    set_leg(
        &mut e,
        extent(),
        "A",
        LegStart::After(1),
        bends.clone(),
        Flagging::Part(part),
    )
    .unwrap();
    let CourseKind::Individual { controls } = &e.courses[0].kind else {
        unreachable!()
    };
    assert_eq!(controls[1].bends, bends);
    assert_eq!(controls[1].flag_part, Some(part));
    assert!(!controls[1].taped);
    e.courses[0].start_taped = true;
    set_leg(
        &mut e,
        extent(),
        "A",
        LegStart::Start,
        vec![pt(5.0, 5.0)],
        Flagging::Part(BEGINNING),
    )
    .unwrap();
    assert_eq!(e.courses[0].start_flag_part, Some(BEGINNING));
    assert!(!e.courses[0].start_taped);
}

#[test]
fn set_leg_all_clears_the_part() {
    for (flagging, taped) in [(Flagging::All, true), (Flagging::None, false)] {
        let mut e = flagged_course();
        set_leg(
            &mut e,
            extent(),
            "A",
            LegStart::Start,
            vec![pt(5.0, 5.0)],
            flagging,
        )
        .unwrap();
        set_leg(
            &mut e,
            extent(),
            "A",
            LegStart::After(0),
            vec![pt(15.0, 5.0)],
            flagging,
        )
        .unwrap();
        assert_eq!(parts_of(&e), [None; 4]);
        assert_eq!(e.courses[0].start_taped, taped);
        assert_eq!(legs_of(&e)[0].2, taped);
    }
}

#[test]
fn set_leg_without_bends_clears_the_part() {
    let mut e = flagged_course();
    for leg in [LegStart::Start, LegStart::After(0)] {
        set_leg(&mut e, extent(), "A", leg, vec![], Flagging::None).unwrap();
    }
    assert_eq!(parts_of(&e), [None; 4]);
}

#[test]
fn set_leg_part_on_a_leg_without_bends_is_refused() {
    let mut e = bent_course();
    let before = e.clone();
    for leg in [LegStart::Start, LegStart::After(0)] {
        assert_eq!(
            set_leg(
                &mut e,
                extent(),
                "A",
                leg,
                vec![],
                Flagging::Part(BEGINNING)
            ),
            Err(EditError::FlagBendOutOfRange {
                course: "A".to_owned(),
                bend: 0,
                bends: 0
            })
        );
    }
    assert_eq!(e, before);
}

#[test]
fn set_leg_part_bend_out_of_range_is_refused() {
    let mut e = bent_course();
    let before = e.clone();
    let err = set_leg(
        &mut e,
        extent(),
        "A",
        LegStart::After(0),
        vec![pt(15.0, 5.0)],
        Flagging::Part(FlagPart {
            kind: FlagKind::End,
            bend: 1,
        }),
    )
    .unwrap_err();
    assert_eq!(
        err,
        EditError::FlagBendOutOfRange {
            course: "A".to_owned(),
            bend: 1,
            bends: 1
        }
    );
    // The sentence counts the bend from 1.
    assert!(err.to_string().contains("bend 2"), "{err}");
    assert_eq!(e, before);
}

#[test]
fn changing_the_controls_clears_a_flag_part_with_the_bends() {
    let mut e = flagged_course();
    // Start -> 31 becomes start -> 32; 31 -> 32 becomes 31 -> 33.
    let edit = set_course_controls(&mut e, "A", &[code("32"), code("31"), code("33")]).unwrap();
    assert_eq!(edit.cleared, [leg("A", 0), leg("A", 1), leg("A", 2)]);
    assert_eq!(parts_of(&e), [None; 4]);
}

#[test]
fn removing_the_next_control_clears_the_flag_part() {
    let mut e = flagged_course();
    let removed = remove_control(&mut e, &code("32")).unwrap();
    assert_eq!(removed.cleared, [leg("A", 1)]);
    assert_eq!(parts_of(&e), [Some(BEGINNING), None, None]);
}

#[test]
fn removing_the_first_control_clears_the_start_flag_part() {
    let mut e = flagged_course();
    let removed = remove_control(&mut e, &code("31")).unwrap();
    assert_eq!(removed.cleared, [leg("A", 0)]);
    assert_eq!(parts_of(&e), [None; 3]);
}

#[test]
fn reordering_keeps_the_flag_part_of_an_unchanged_leg() {
    let mut e = flagged_course();
    // 31 -> 32 stays.
    set_course_controls(
        &mut e,
        "A",
        &[code("31"), code("32"), code("34"), code("33")],
    )
    .unwrap();
    assert_eq!(parts_of(&e), [Some(BEGINNING), Some(END), None, None, None]);
}

#[test]
fn bad_course_data_names_the_course() {
    let mut e = event();
    let error = set_course_details(
        &mut e,
        "A",
        CourseDetails {
            first_control_number: Some(0),
            ..Default::default()
        },
    )
    .unwrap_err();
    assert_eq!(
        error.to_string(),
        "course A: invalid course data: the first control number is not between 1 and 9999"
    );
}

#[test]
fn set_leg_bends_keeps_the_part_and_follows_its_bend_point() {
    // The start leg and the leg after 31 each carry a part at their only bend.
    for (leg, part, bend) in [
        (LegStart::Start, BEGINNING, pt(5.0, 5.0)),
        (LegStart::After(0), END, pt(15.0, 5.0)),
    ] {
        let mut e = flagged_course();
        let at = pt(bend.x - 2.0, bend.y);
        set_leg_bends(&mut e, extent(), "A", leg, vec![at.clone(), bend.clone()]).unwrap();
        let followed = FlagPart { bend: 1, ..part };
        assert_eq!(leg_flagging(&e, "A", leg), Flagging::Part(followed));
        // A coordinate read back rounded to 0.001 mm is still the same bend.
        let rounded = pt(bend.x + 0.0004, bend.y);
        set_leg_bends(&mut e, extent(), "A", leg, vec![rounded]).unwrap();
        assert_eq!(leg_flagging(&e, "A", leg), Flagging::Part(part));
        // The flagged bend is gone, so the part is too.
        set_leg_bends(&mut e, extent(), "A", leg, vec![at]).unwrap();
        assert_eq!(leg_flagging(&e, "A", leg), Flagging::None);
    }
}

#[test]
fn set_leg_bends_clears_a_whole_leg_marking_and_refuses_like_set_leg() {
    let mut e = bent_course();
    assert_eq!(leg_flagging(&e, "A", LegStart::After(1)), Flagging::All);
    set_leg_bends(
        &mut e,
        extent(),
        "A",
        LegStart::After(1),
        vec![pt(25.0, 5.0)],
    )
    .unwrap();
    assert_eq!(leg_flagging(&e, "A", LegStart::After(1)), Flagging::None);
    assert_eq!(
        set_leg_bends(&mut e, extent(), "A", LegStart::After(9), vec![]),
        Err(EditError::BadIndex {
            course: "A".to_owned(),
            index: 9
        })
    );
}

#[test]
fn a_part_on_the_second_visit_stays_with_that_visit_when_reordered() {
    let mut e = bent_course();
    set_course_controls(
        &mut e,
        "A",
        &[code("31"), code("32"), code("31"), code("33")],
    )
    .unwrap();
    // The leg after the second visit of 31 runs to 33.
    set_leg(
        &mut e,
        extent(),
        "A",
        LegStart::After(2),
        vec![pt(18.0, 5.0)],
        Flagging::Part(END),
    )
    .unwrap();
    assert_eq!(leg_flagging(&e, "A", LegStart::After(0)), Flagging::None);
    // Another stop in front: both visits of 31 keep their next stop, and the part moves along.
    let codes = ["32", "31", "32", "31", "33"].map(code);
    let edit = set_course_controls(&mut e, "A", &codes).unwrap();
    assert!(!edit.cleared.contains(&leg("A", 4)), "{:?}", edit.cleared);
    let parts = parts_of(&e);
    assert_eq!(parts.iter().flatten().count(), 1, "{parts:?}");
    assert_eq!(
        leg_flagging(&e, "A", LegStart::After(3)),
        Flagging::Part(END)
    );
    // The second visit now runs somewhere else: its part is cleared and listed.
    let codes = ["32", "31", "32", "31", "32"].map(code);
    let edit = set_course_controls(&mut e, "A", &codes).unwrap();
    assert!(edit.cleared.contains(&leg("A", 4)), "{:?}", edit.cleared);
    assert_eq!(parts_of(&e).iter().flatten().count(), 0);
}

fn only_in(name: &str, new_code: Option<&str>) -> MoveScope {
    MoveScope::Course {
        name: name.to_owned(),
        new_code: new_code.map(code),
    }
}

#[test]
fn moving_a_shared_control_everywhere_keeps_one_control() {
    let mut e = event();
    let moved = move_control(
        &mut e,
        extent(),
        &code("32"),
        pt(7.0, 7.0),
        MoveScope::Everywhere,
    )
    .unwrap();
    assert_eq!(moved.code, code("32"));
    assert!(!moved.split && moved.cleared.is_empty() && moved.dropped.is_empty());
    assert_eq!(e.controls.len(), 3);
    assert_eq!(e.controls[1].map_mm, pt(7.0, 7.0));
}

#[test]
fn moving_a_shared_control_in_one_course_splits_it() {
    let mut e = event();
    e.controls[1].description.f_text = Some("pit".to_owned());
    e.controls[1].number = Some(NumberPlacement {
        direction: 45.0,
        gap_mm: 1.5,
    });
    let moved = move_control(
        &mut e,
        extent(),
        &code("32"),
        pt(50.0, 5.0),
        only_in("A", None),
    )
    .unwrap();
    assert_eq!(moved.code, code("34"));
    assert!(moved.split);
    assert_eq!(codes_of(&e, "A"), ["31", "34"]);
    assert_eq!(
        codes_of(&e, "B"),
        ["33", "32"],
        "the other course keeps the original"
    );
    let original = e.controls.iter().find(|c| c.code == code("32")).unwrap();
    assert_eq!(original.map_mm, pt(10.0, 10.0));
    let fresh = e.controls.iter().find(|c| c.code == code("34")).unwrap();
    assert_eq!(fresh.map_mm, pt(50.0, 5.0));
    assert_eq!(fresh.kind, original.kind);
    assert_eq!(fresh.description, original.description);
    assert_eq!(fresh.number, original.number);
}

#[test]
fn a_split_takes_a_given_code_and_refuses_a_taken_one() {
    let mut e = event();
    let before = e.clone();
    assert_eq!(
        move_control(
            &mut e,
            extent(),
            &code("32"),
            pt(1.0, 1.0),
            only_in("A", Some("33"))
        ),
        Err(EditError::CodeTaken(code("33")))
    );
    assert_eq!(
        move_control(
            &mut e,
            extent(),
            &code("32"),
            pt(1.0, 1.0),
            only_in("A", Some("1 2"))
        ),
        Err(EditError::BadCode(code("1 2")))
    );
    assert_eq!(e, before);
    let moved = move_control(
        &mut e,
        extent(),
        &code("32"),
        pt(1.0, 1.0),
        only_in("A", Some("77")),
    )
    .unwrap();
    assert_eq!(moved.code, code("77"));
    assert_eq!(codes_of(&e, "A"), ["31", "77"]);
}

#[test]
fn a_control_only_that_course_visits_is_moved_plainly() {
    let mut e = event();
    let moved = move_control(
        &mut e,
        extent(),
        &code("31"),
        pt(3.0, 3.0),
        only_in("A", None),
    )
    .unwrap();
    assert_eq!(moved.code, code("31"));
    assert!(!moved.split);
    assert_eq!(e.controls.len(), 3);
    assert_eq!(e.controls[0].map_mm, pt(3.0, 3.0));
}

#[test]
fn a_butterfly_course_replaces_all_its_visits() {
    let mut e = event();
    raw_codes(&mut e, "A", &["32", "31", "32"]);
    let moved = move_control(
        &mut e,
        extent(),
        &code("32"),
        pt(9.0, 9.0),
        only_in("A", None),
    )
    .unwrap();
    assert!(moved.split);
    assert_eq!(codes_of(&e, "A"), ["34", "31", "34"]);
    assert_eq!(codes_of(&e, "B"), ["33", "32"]);
}

#[test]
fn a_split_clears_the_legs_to_and_from_the_replaced_visit() {
    let mut e = bent_course();
    e.courses.push(course("B", individual(&["32"])));
    let moved = move_control(
        &mut e,
        extent(),
        &code("32"),
        pt(20.0, 20.0),
        only_in("A", None),
    )
    .unwrap();
    assert_eq!(moved.code, code("35"));
    assert_eq!(moved.cleared, [leg("A", 1), leg("A", 2)]);
    assert_eq!(
        legs_of(&e),
        [
            ("31".to_owned(), 0, false),
            ("35".to_owned(), 0, false),
            ("33".to_owned(), 1, false)
        ]
    );
    let CourseKind::Individual { controls } = &e.courses[0].kind else {
        unreachable!()
    };
    assert_eq!(
        controls[1].number.as_ref().map(|n| n.direction),
        Some(90.0),
        "the visit keeps its own number placement"
    );
}

#[test]
fn a_split_of_the_last_stop_clears_the_leg_to_the_finish() {
    let mut e = bent_course();
    e.courses.push(course("B", individual(&["33"])));
    let moved = move_control(
        &mut e,
        extent(),
        &code("33"),
        pt(30.0, 20.0),
        only_in("A", None),
    )
    .unwrap();
    assert_eq!(moved.cleared, [leg("A", 2), leg("A", 3)]);
}

#[test]
fn a_split_moves_accepted_findings_of_the_course_along() {
    let mut e = bent_course();
    e.courses.push(course("B", individual(&["32"])));
    let on_leg = |after: u32, from: &str, to: &str| LegRef {
        course: "A".to_owned(),
        after,
        from: from.to_owned(),
        to: to.to_owned(),
    };
    e.accepted_findings = vec![
        AcceptedFinding {
            course: Some("A".to_owned()),
            ..acceptance("wkb2026.control.x", &["32"], "on the control")
        },
        AcceptedFinding {
            legs: vec![on_leg(1, "31", "32")],
            ..acceptance("wkb2026.leg.x", &[], "to the replaced stop")
        },
        AcceptedFinding {
            legs: vec![on_leg(3, "33", "F1")],
            ..acceptance("wkb2026.leg.y", &[], "elsewhere")
        },
        AcceptedFinding {
            course: Some("B".to_owned()),
            ..acceptance("wkb2026.control.x", &["32"], "other course")
        },
    ];
    let moved = move_control(
        &mut e,
        extent(),
        &code("32"),
        pt(20.0, 20.0),
        only_in("A", None),
    )
    .unwrap();
    assert_eq!(moved.dropped, [on_leg(1, "31", "32")]);
    assert_eq!(e.accepted_findings.len(), 3);
    assert_eq!(e.accepted_findings[0].controls, [code("35")]);
    assert_eq!(e.accepted_findings[1].legs, [on_leg(3, "33", "F1")]);
    assert_eq!(e.accepted_findings[2].controls, [code("32")]);
}

#[test]
fn a_split_is_refused_for_other_course_kinds_and_for_a_course_without_a_visit() {
    let mut e = event();
    e.courses.push(course(
        "S",
        CourseKind::Score {
            time_limit_min: 60,
            penalty_per_min: None,
            controls: vec![ScoreControl {
                code: code("32"),
                value: 10,
            }],
            links: vec![],
        },
    ));
    let before = e.clone();
    assert_eq!(
        move_control(
            &mut e,
            extent(),
            &code("32"),
            pt(1.0, 1.0),
            only_in("A", None)
        ),
        Err(EditError::NotSupported {
            course: "S".to_owned()
        })
    );
    assert_eq!(
        move_control(
            &mut e,
            extent(),
            &code("32"),
            pt(1.0, 1.0),
            only_in("S", None)
        ),
        Err(EditError::ScoreCourse {
            course: "S".to_owned()
        })
    );
    assert_eq!(
        move_control(
            &mut e,
            extent(),
            &code("31"),
            pt(1.0, 1.0),
            only_in("B", None)
        ),
        Err(EditError::NotVisited {
            course: "B".to_owned(),
            code: code("31")
        })
    );
    assert!(matches!(
        move_control(
            &mut e,
            extent(),
            &code("32"),
            pt(1.0, 1.0),
            only_in("Z", None)
        ),
        Err(EditError::NotFound { what: "course", .. })
    ));
    assert_eq!(e, before);
    // Everywhere still works with a score course around.
    move_control(
        &mut e,
        extent(),
        &code("32"),
        pt(1.0, 1.0),
        MoveScope::Everywhere,
    )
    .unwrap();
}

fn score_course(name: &str, codes: &[&str]) -> Course {
    course(
        name,
        CourseKind::Score {
            time_limit_min: 60,
            penalty_per_min: Some(1),
            controls: codes
                .iter()
                .map(|c| ScoreControl {
                    code: code(c),
                    value: 1,
                })
                .collect(),
            links: vec![],
        },
    )
}

fn control_codes(e: &Event) -> Vec<String> {
    e.controls.iter().map(|c| c.code.0.clone()).collect()
}

#[test]
fn prune_removes_controls_no_course_uses() {
    let mut e = event();
    e.controls.push(control("40"));
    let mut crossing = control("41");
    crossing.kind = ControlKind::CrossingPoint;
    e.controls.push(crossing);
    e.controls.push(control("42"));
    e.courses.push(score_course("S", &["42"]));
    let dry = remove_unused_controls(&mut e, true).unwrap();
    assert_eq!(dry, [code("40"), code("41")]);
    assert_eq!(e.controls.len(), 6);
    let removed = remove_unused_controls(&mut e, false).unwrap();
    assert_eq!(removed, dry);
    assert_eq!(control_codes(&e), ["31", "32", "33", "42"]);
    assert_eq!(e.specials.len(), 2);
    assert!(remove_unused_controls(&mut e, false).unwrap().is_empty());
}

#[test]
fn renumber_follows_the_first_visit_and_handles_collisions() {
    let mut e = event();
    e.controls = ["31", "32", "33", "34", "35"].map(control).to_vec();
    e.courses = vec![course("A", individual(&["35", "34", "33", "32", "31"]))];
    let plan = renumber_controls(&mut e, 31, true, true).unwrap();
    let pairs: Vec<(&str, &str)> = plan
        .iter()
        .map(|c| (c.from.0.as_str(), c.to.0.as_str()))
        .collect();
    assert_eq!(
        pairs,
        [("35", "31"), ("34", "32"), ("32", "34"), ("31", "35")]
    );
    assert_eq!(codes_of(&e, "A"), ["35", "34", "33", "32", "31"]);
    let done = renumber_controls(&mut e, 31, true, false).unwrap();
    assert_eq!(done, plan);
    assert_eq!(codes_of(&e, "A"), ["31", "32", "33", "34", "35"]);
    assert_eq!(control_codes(&e).len(), 5);
    assert!(
        renumber_controls(&mut e, 31, true, false)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn renumber_butterfly_crossing_points_and_unvisited_controls() {
    let mut e = event();
    let mut cp = control("34");
    cp.kind = ControlKind::CrossingPoint;
    e.controls = vec![control("50"), control("60"), cp, control("70")];
    e.courses = vec![course("A", individual(&["60", "34", "50", "60"]))];
    let plan = renumber_controls(&mut e, 33, true, false).unwrap();
    assert_eq!(plan.len(), 3);
    // 34 belongs to the crossing point, so the numbers go 33, 35, 36.
    assert_eq!(codes_of(&e, "A"), ["33", "34", "35", "33"]);
    assert_eq!(control_codes(&e), ["35", "33", "34", "36"]);
}

#[test]
fn renumber_skips_invertible_codes_unless_kept() {
    let mut e = event();
    e.controls = vec![control("40"), control("41")];
    e.courses = vec![course("A", individual(&["40", "41"]))];
    let mut kept = e.clone();
    renumber_controls(&mut e, 68, false, false).unwrap();
    // 68 reads as 89 when turned, 69 reads as itself.
    assert_eq!(codes_of(&e, "A"), ["69", "70"]);
    renumber_controls(&mut kept, 68, true, false).unwrap();
    assert_eq!(codes_of(&kept, "A"), ["68", "69"]);
}

#[test]
fn renumber_refuses_when_a_score_course_uses_a_control() {
    let mut e = event();
    e.courses.push(score_course("S", &["33"]));
    let before = e.clone();
    assert_eq!(
        renumber_controls(&mut e, 40, true, false),
        Err(EditError::InUse {
            id: "33".to_owned(),
            courses: vec!["S".to_owned()]
        })
    );
    assert_eq!(
        renumber_controls(&mut e, 40, true, true),
        Err(EditError::InUse {
            id: "33".to_owned(),
            courses: vec!["S".to_owned()]
        })
    );
    assert_eq!(e, before);
}

#[test]
fn renumber_moves_accepted_findings_along() {
    let mut e = event();
    e.accepted_findings.push(AcceptedFinding {
        rule: "r".to_owned(),
        course: None,
        controls: vec![code("33")],
        legs: vec![],
        note: "n".to_owned(),
    });
    renumber_controls(&mut e, 50, true, false).unwrap();
    assert_eq!(e.accepted_findings[0].controls, [code("52")]);
}

/// Course "A" with bends, flags, gaps, a number placement, course data and an accepted finding.
fn rich_event() -> Event {
    let mut e = event();
    e.specials.push(water(&["A", "B"]));
    e.accepted_findings.push(AcceptedFinding {
        rule: "wkb2026.leg.opposing".to_owned(),
        controls: vec![],
        course: Some("A".to_owned()),
        legs: vec![LegRef::at("A", 1)],
        note: "n".to_owned(),
    });
    let a = &mut e.courses[0];
    a.start_bends = vec![pt(2.0, 2.0)];
    a.start_flag_part = Some(BEGINNING);
    a.start_leg_gaps = vec![lgap(1.0, 2.0)];
    a.finish_circle_gaps = vec![cgap(10.0, 20.0)];
    a.climb_m = Some(40);
    a.planned_print_scale = Some(10_000);
    a.secondary_title = Some("Two".to_owned());
    a.length_override_m = Some(3000.0);
    a.load = Some(25);
    a.hide_from_reports = true;
    a.first_control_number = 5;
    a.ppen_id = Some(7);
    let CourseKind::Individual { controls } = &mut a.kind else {
        panic!()
    };
    controls[0].bends = vec![pt(4.0, 4.0), pt(5.0, 5.0)];
    controls[0].taped = true;
    controls[0].circle_gaps = vec![cgap(30.0, 60.0)];
    controls[0].leg_gaps = vec![lgap(0.5, 1.5)];
    controls[0].number = Some(NumberPlacement {
        direction: 90.0,
        gap_mm: 0.5,
    });
    controls[1].bends = vec![pt(6.0, 6.0)];
    controls[1].flag_part = Some(END);
    e
}

#[test]
fn duplicate_course_copies_legs_data_and_numbers_but_not_classes_or_findings() {
    let mut e = rich_event();
    let findings = e.accepted_findings.clone();
    duplicate_course(&mut e, "A", "A2").unwrap();
    assert_eq!(e.courses.len(), 3);
    let (src, copy) = (e.courses[0].clone(), e.courses[2].clone());
    assert_eq!(copy.name, "A2");
    assert!(copy.classes.is_empty());
    assert_eq!(copy.ppen_id, None);
    let mut expected = src.clone();
    expected.name = "A2".to_owned();
    expected.classes = Vec::new();
    expected.ppen_id = None;
    assert_eq!(copy, expected);
    assert_eq!(e.accepted_findings, findings);
    assert_eq!(src.classes, ["H21"]);
}

#[test]
fn duplicate_course_joins_the_course_lists_of_specials() {
    let mut e = rich_event();
    e.specials.push(SpecialObject::Water {
        id: "w2".to_owned(),
        ppen_id: None,
        map_mm: pt(1.0, 1.0),
        courses: vec!["B".to_owned()],
    });
    e.specials.push(SpecialObject::Water {
        id: "w3".to_owned(),
        ppen_id: None,
        map_mm: pt(2.0, 2.0),
        courses: vec![],
    });
    duplicate_course(&mut e, "A", "A2").unwrap();
    assert_eq!(e.specials[2].courses(), ["A", "B", "A2"]);
    assert_eq!(e.specials[3].courses(), ["B"]);
    assert!(e.specials[4].courses().is_empty());
}

#[test]
fn duplicate_course_refuses_taken_missing_bad_and_unsupported() {
    let mut e = event();
    e.courses.push(course(
        "T",
        CourseKind::Team {
            team_size: 2,
            mandatory: vec![],
            free: vec![],
        },
    ));
    let before = e.clone();
    assert_eq!(
        duplicate_course(&mut e, "A", "B"),
        Err(EditError::NameTaken("B".to_owned()))
    );
    assert_eq!(
        duplicate_course(&mut e, "A", "A"),
        Err(EditError::NameTaken("A".to_owned()))
    );
    assert!(matches!(
        duplicate_course(&mut e, "Z", "Y"),
        Err(EditError::NotFound { what: "course", .. })
    ));
    for bad in ["", " X", "X ", &"x".repeat(201)] {
        assert!(
            matches!(
                duplicate_course(&mut e, "A", bad),
                Err(EditError::Invalid(_))
            ),
            "{bad:?}"
        );
    }
    assert_eq!(
        duplicate_course(&mut e, "T", "T2"),
        Err(EditError::NotSupported {
            course: "T".to_owned()
        })
    );
    assert_eq!(e, before);
}

#[test]
fn duplicate_course_leaves_the_source_alone_when_the_copy_is_edited() {
    let mut e = rich_event();
    duplicate_course(&mut e, "A", "A2").unwrap();
    assert!(freemapper_courseplan_model::validate(&e).is_empty());
    let source = e.courses[0].clone();
    set_leg(
        &mut e,
        extent(),
        "A2",
        LegStart::Start,
        vec![pt(9.0, 9.0)],
        Flagging::None,
    )
    .unwrap();
    set_course_controls(&mut e, "A2", &[code("33")]).unwrap();
    assert_eq!(e.courses[0], source);
}

#[test]
fn duplicate_course_copies_a_score_course() {
    let mut e = event();
    e.courses.push(course(
        "S",
        CourseKind::Score {
            time_limit_min: 60,
            penalty_per_min: Some(2),
            controls: vec![ScoreControl {
                code: code("32"),
                value: 10,
            }],
            links: vec![],
        },
    ));
    duplicate_course(&mut e, "S", "S2").unwrap();
    assert_eq!(e.courses[3].name, "S2");
    assert_eq!(e.courses[3].kind, e.courses[2].kind);
    assert!(e.courses[3].classes.is_empty());
}

// ---- S3b: new kinds, transforms and looks (ADR 0116) ----

mod s3b {
    use super::*;
    use freemapper_courseplan_model::{LineAppearance, LineKind, SpecialColor, TextStyle};

    fn regmark(id: &str, x: f64, y: f64) -> SpecialObject {
        SpecialObject::RegistrationMark {
            id: id.to_owned(),
            ppen_id: None,
            map_mm: pt(x, y),
            courses: vec![],
        }
    }

    fn crossing(id: &str, orientation_deg: f64, stretch: Option<f64>) -> SpecialObject {
        SpecialObject::OptionalCrossing {
            id: id.to_owned(),
            ppen_id: None,
            map_mm: pt(10.0, 10.0),
            orientation_deg,
            stretch,
            courses: vec![],
        }
    }

    fn construction(id: &str) -> SpecialObject {
        SpecialObject::TemporaryConstruction {
            id: id.to_owned(),
            ppen_id: None,
            polygon: vec![pt(0.0, 0.0), pt(20.0, 0.0), pt(20.0, 10.0), pt(0.0, 10.0)],
            courses: vec![],
        }
    }

    fn image(id: &str) -> SpecialObject {
        SpecialObject::Image {
            id: id.to_owned(),
            ppen_id: None,
            from: pt(0.0, 0.0),
            to: pt(20.0, 10.0),
            format: "png".to_owned(),
            data_base64: "iVBORw0KGgo=".to_owned(),
            courses: vec![],
        }
    }

    fn descriptions(id: &str, from: MapPoint, to: MapPoint) -> SpecialObject {
        SpecialObject::Descriptions {
            id: id.to_owned(),
            ppen_id: None,
            from,
            to,
            columns: None,
            courses: vec![],
        }
    }

    fn text(id: &str, style: TextStyle) -> SpecialObject {
        SpecialObject::Text {
            id: id.to_owned(),
            ppen_id: None,
            map_mm: pt(5.0, 5.0),
            text: "Hello".to_owned(),
            size_mm: 4.0,
            style,
            courses: vec![],
        }
    }

    fn line(id: &str, appearance: Option<LineAppearance>) -> SpecialObject {
        SpecialObject::Line {
            id: id.to_owned(),
            ppen_id: None,
            points: vec![pt(0.0, 0.0), pt(10.0, 0.0)],
            appearance,
            courses: vec![],
        }
    }

    fn with(special: SpecialObject) -> Event {
        let mut e = event();
        add_special(&mut e, extent(), special).unwrap();
        e
    }

    fn find<'a>(e: &'a Event, id: &str) -> &'a SpecialObject {
        e.specials.iter().find(|s| s.id() == id).unwrap()
    }

    #[test]
    fn add_registration_mark_and_optional_crossing() {
        let mut e = event();
        add_special(&mut e, extent(), regmark("REGMARK1", 1.0, 2.0)).unwrap();
        add_special(&mut e, extent(), crossing("OPTCROSS1", 30.0, Some(1.5))).unwrap();
        assert_eq!(find(&e, "REGMARK1").kind_name(), "registration_mark");
        assert_eq!(find(&e, "OPTCROSS1").kind_name(), "optional_crossing");
        assert!(matches!(
            add_special(&mut e, extent(), regmark("REGMARK2", 500.0, 0.0)),
            Err(EditError::OutsideMap { .. })
        ));
    }

    #[test]
    fn add_temporary_construction_needs_three_points() {
        let mut e = event();
        let two = SpecialObject::TemporaryConstruction {
            id: "TEMPCON1".to_owned(),
            ppen_id: None,
            polygon: vec![pt(0.0, 0.0), pt(5.0, 5.0)],
            courses: vec![],
        };
        assert!(matches!(
            add_special(&mut e, extent(), two),
            Err(EditError::Invalid(_))
        ));
        add_special(&mut e, extent(), construction("TEMPCON1")).unwrap();
    }

    #[test]
    fn add_image_from_file_checks_magic_bytes() {
        let dir = tempfile::tempdir().unwrap();
        let png = dir.path().join("a.png");
        std::fs::write(&png, b"\x89PNG\r\n\x1a\nrest").unwrap();
        let (format, data) = image_from_file(&png).unwrap();
        assert_eq!(format, "png");
        assert!(!data.is_empty());
        let (format, _) = image_from_bytes(b"\xFF\xD8\xFFxyz").unwrap();
        assert_eq!(format, "jpg");
        let fake = dir.path().join("b.png");
        std::fs::write(&fake, b"not an image").unwrap();
        let err = image_from_file(&fake).unwrap_err();
        assert_eq!(err, EditError::ImageFormat);
        assert!(!err.to_string().contains("not an image"));
        let mut e = event();
        let id = next_special_id(&e, "IMAGE");
        let object = SpecialObject::Image {
            id: id.clone(),
            ppen_id: None,
            from: pt(0.0, 0.0),
            to: pt(20.0, 10.0),
            format: format.to_owned(),
            data_base64: data,
            courses: vec![],
        };
        add_special(&mut e, extent(), object).unwrap();
        assert_eq!(id, "IMAGE1");
    }

    #[test]
    fn add_image_over_six_mib_is_refused() {
        let mut big = b"\x89PNG\r\n\x1a\n".to_vec();
        big.resize(6 * 1024 * 1024 + 1, 0);
        let err = image_from_bytes(&big).unwrap_err();
        assert_eq!(
            err,
            EditError::ImageTooLarge {
                bytes: 6 * 1024 * 1024 + 1
            }
        );
        big.truncate(6 * 1024 * 1024);
        image_from_bytes(&big).unwrap();
    }

    #[test]
    fn add_descriptions_box() {
        let mut e = event();
        add_special(
            &mut e,
            extent(),
            descriptions("DESCRIPTIONS1", pt(0.0, 0.0), pt(30.0, 0.0)),
        )
        .unwrap();
        let same = descriptions("DESCRIPTIONS2", pt(5.0, 5.0), pt(5.0, 5.0));
        assert!(matches!(
            add_special(&mut e, extent(), same),
            Err(EditError::Invalid(_))
        ));
    }

    #[test]
    fn ids_are_numbered_per_kind() {
        let mut e = event();
        assert_eq!(next_special_id(&e, "REGMARK"), "REGMARK1");
        add_special(&mut e, extent(), regmark("REGMARK1", 0.0, 0.0)).unwrap();
        add_special(&mut e, extent(), regmark("REGMARK3", 1.0, 0.0)).unwrap();
        assert_eq!(next_special_id(&e, "REGMARK"), "REGMARK2");
        assert_eq!(next_special_id(&e, "OPTCROSS"), "OPTCROSS1");
    }

    #[test]
    fn move_works_on_every_new_kind() {
        let mut e = event();
        for s in [
            regmark("R", 1.0, 1.0),
            crossing("C", 0.0, None),
            construction("T"),
            image("I"),
            descriptions("D", pt(0.0, 0.0), pt(30.0, 0.0)),
            text("X", TextStyle::default()),
            line("L", None),
        ] {
            add_special(&mut e, extent(), s).unwrap();
        }
        for id in ["R", "C", "T", "I", "D", "X", "L"] {
            let before = find(&e, id)
                .points()
                .into_iter()
                .cloned()
                .collect::<Vec<_>>();
            move_special(&mut e, extent(), id, 2.0, 3.0).unwrap();
            let after = find(&e, id)
                .points()
                .into_iter()
                .cloned()
                .collect::<Vec<_>>();
            for (b, a) in before.iter().zip(&after) {
                assert_eq!((a.x - b.x, a.y - b.y), (2.0, 3.0), "{id}");
            }
        }
    }

    #[test]
    fn rotate_optional_crossing_adds_to_orientation_mod_360() {
        let mut e = with(crossing("C", 350.0, None));
        rotate_special(&mut e, extent(), "C", 20.0, Some(pt(10.0, 10.0))).unwrap();
        let SpecialObject::OptionalCrossing {
            orientation_deg,
            map_mm,
            ..
        } = find(&e, "C")
        else {
            panic!()
        };
        assert_eq!(*orientation_deg, 10.0);
        assert_eq!(*map_mm, pt(10.0, 10.0));
        rotate_special(&mut e, extent(), "C", -30.0, Some(pt(10.0, 10.0))).unwrap();
        let SpecialObject::OptionalCrossing {
            orientation_deg, ..
        } = find(&e, "C")
        else {
            panic!()
        };
        assert_eq!(*orientation_deg, 340.0);
    }

    #[test]
    fn rotate_temporary_construction_about_centre() {
        let mut e = with(construction("T"));
        rotate_special(&mut e, extent(), "T", 90.0, None).unwrap();
        let xs: Vec<(f64, f64)> = find(&e, "T").points().iter().map(|p| (p.x, p.y)).collect();
        // The centre (10, 5) stays; the 20 x 10 rectangle becomes 10 x 20.
        assert_eq!(xs[0], (15.0, -5.0));
        assert_eq!(xs[2], (5.0, 15.0));
    }

    #[test]
    fn rotate_image_is_refused() {
        let mut e = with(image("I"));
        let before = e.clone();
        let err = rotate_special(&mut e, extent(), "I", 10.0, None).unwrap_err();
        assert!(matches!(err, EditError::NotRotatable { .. }), "{err}");
        assert_eq!(e, before);
        let mut e = with(descriptions("D", pt(0.0, 0.0), pt(30.0, 0.0)));
        let err = rotate_special(&mut e, extent(), "D", 10.0, None).unwrap_err();
        assert!(matches!(err, EditError::NotRotatable { .. }), "{err}");
    }

    #[test]
    fn rotate_registration_mark_needs_pivot() {
        let mut e = with(regmark("R", 10.0, 0.0));
        assert!(matches!(
            rotate_special(&mut e, extent(), "R", 90.0, None),
            Err(EditError::NoExtent { .. })
        ));
        rotate_special(&mut e, extent(), "R", 90.0, Some(pt(0.0, 0.0))).unwrap();
        assert_eq!(find(&e, "R").points()[0], &pt(0.0, 10.0));
    }

    #[test]
    fn stretch_image_scales_both_corners() {
        let mut e = with(image("I"));
        stretch_special(&mut e, extent(), "I", 2.0, 3.0, Some(pt(0.0, 0.0))).unwrap();
        let SpecialObject::Image {
            from,
            to,
            data_base64,
            ..
        } = find(&e, "I")
        else {
            panic!()
        };
        assert_eq!((from, to), (&pt(0.0, 0.0), &pt(40.0, 30.0)));
        assert_eq!(data_base64, "iVBORw0KGgo=");
    }

    #[test]
    fn stretch_optional_crossing_multiplies_stretch() {
        let mut e = with(crossing("C", 0.0, Some(1.5)));
        stretch_special(&mut e, extent(), "C", 2.0, 1.0, Some(pt(10.0, 10.0))).unwrap();
        let SpecialObject::OptionalCrossing { stretch, .. } = find(&e, "C") else {
            panic!()
        };
        assert_eq!(*stretch, Some(3.0));
        let mut e = with(crossing("C", 0.0, None));
        stretch_special(&mut e, extent(), "C", 2.0, 1.0, Some(pt(10.0, 10.0))).unwrap();
        let SpecialObject::OptionalCrossing { stretch, .. } = find(&e, "C") else {
            panic!()
        };
        assert_eq!(*stretch, Some(2.0));
    }

    #[test]
    fn stretch_registration_mark_is_refused() {
        let mut e = with(regmark("R", 10.0, 0.0));
        let err = stretch_special(&mut e, extent(), "R", 2.0, 2.0, Some(pt(0.0, 0.0))).unwrap_err();
        assert!(matches!(err, EditError::NotStretchable { .. }), "{err}");
    }

    #[test]
    fn stretch_flat_descriptions_box_refuses_a_vertical_factor() {
        let mut e = with(descriptions("D", pt(0.0, 5.0), pt(30.0, 5.0)));
        let err = stretch_special(&mut e, extent(), "D", 1.0, 2.0, None).unwrap_err();
        assert!(matches!(err, EditError::FlatBox { .. }), "{err}");
        stretch_special(&mut e, extent(), "D", 2.0, 1.0, Some(pt(0.0, 5.0))).unwrap();
        assert_eq!(find(&e, "D").points()[1], &pt(60.0, 5.0));
    }

    #[test]
    fn transform_moving_off_the_map_changes_nothing() {
        for s in [regmark("R", 99.0, 0.0), image("I"), construction("T")] {
            let id = s.id().to_owned();
            let mut e = with(s);
            let before = e.clone();
            assert!(matches!(
                move_special(&mut e, extent(), &id, 95.0, 0.0),
                Err(EditError::OutsideMap { .. })
            ));
            assert_eq!(e, before, "{id}");
        }
    }

    #[test]
    fn move_and_back_restores_imported_value() {
        let mut e = with(crossing("C", 12.5, Some(1.25)));
        move_special(&mut e, extent(), "C", 7.125, -3.5).unwrap();
        move_special(&mut e, extent(), "C", -7.125, 3.5).unwrap();
        assert_eq!(find(&e, "C"), &crossing("C", 12.5, Some(1.25)));
    }

    #[test]
    fn set_text_style_changes_only_given_fields() {
        let style = TextStyle {
            font: Some("Arial".to_owned()),
            italic: true,
            ..TextStyle::default()
        };
        let mut e = with(text("X", style));
        set_text_style(
            &mut e,
            "X",
            TextStylePatch {
                bold: Some(true),
                box_width_mm: Some(30.0),
                box_height_mm: Some(12.0),
                color: Some(SpecialColor::Cmyk([0.0, 1.0, 1.0, 0.0])),
                ..Default::default()
            },
        )
        .unwrap();
        let SpecialObject::Text {
            style,
            size_mm,
            text,
            ..
        } = find(&e, "X")
        else {
            panic!()
        };
        assert_eq!(style.font.as_deref(), Some("Arial"));
        assert!(style.bold && style.italic && !style.auto_size);
        assert_eq!(
            (style.box_width_mm, style.box_height_mm),
            (Some(30.0), Some(12.0))
        );
        assert_eq!(style.color, Some(SpecialColor::Cmyk([0.0, 1.0, 1.0, 0.0])));
        assert_eq!((*size_mm, text.as_str()), (4.0, "Hello"));
        set_text_style(
            &mut e,
            "X",
            TextStylePatch {
                no_box: true,
                no_color: true,
                ..Default::default()
            },
        )
        .unwrap();
        let SpecialObject::Text { style, .. } = find(&e, "X") else {
            panic!()
        };
        assert_eq!(
            (style.box_width_mm, style.box_height_mm, style.color),
            (None, None, None)
        );
        assert!(style.bold);
        assert_eq!(
            set_text_style(&mut e, "X", TextStylePatch::default()),
            Err(EditError::NothingToChange)
        );
    }

    #[test]
    fn set_text_style_box_width_needs_height() {
        let mut e = with(text("X", TextStyle::default()));
        let before = e.clone();
        let err = set_text_style(
            &mut e,
            "X",
            TextStylePatch {
                box_width_mm: Some(30.0),
                ..Default::default()
            },
        )
        .unwrap_err();
        assert!(matches!(err, EditError::Invalid(_)), "{err}");
        assert_eq!(e, before);
    }

    #[test]
    fn set_text_style_on_a_line_is_refused() {
        let mut e = with(line("L", None));
        let err = set_text_style(
            &mut e,
            "L",
            TextStylePatch {
                bold: Some(true),
                ..Default::default()
            },
        )
        .unwrap_err();
        assert_eq!(
            err,
            EditError::WrongKind {
                id: "L".to_owned(),
                kind: "line",
                expected: "text"
            }
        );
        assert!(matches!(
            set_text_style(&mut e, "nope", TextStylePatch::default()),
            Err(EditError::NotFound { .. })
        ));
    }

    #[test]
    fn set_line_appearance_kind_dashed_takes_gap_and_dash() {
        let mut e = with(line("L", None));
        set_line_appearance(
            &mut e,
            "L",
            LineAppearancePatch {
                kind: Some(LineKind::Dashed),
                width_mm: Some(0.6),
                gap_mm: Some(1.0),
                dash_mm: Some(2.0),
                ..Default::default()
            },
        )
        .unwrap();
        let SpecialObject::Line { appearance, .. } = find(&e, "L") else {
            panic!()
        };
        let a = appearance.unwrap();
        assert_eq!(a.kind, LineKind::Dashed);
        assert_eq!(
            (a.width_mm, a.gap_mm, a.dash_mm),
            (0.6, Some(1.0), Some(2.0))
        );
        assert_eq!(a.color, SpecialColor::Purple);
        // Back to a single line drops gap and dash with the kind.
        set_line_appearance(
            &mut e,
            "L",
            LineAppearancePatch {
                kind: Some(LineKind::Single),
                ..Default::default()
            },
        )
        .unwrap();
        let SpecialObject::Line { appearance, .. } = find(&e, "L") else {
            panic!()
        };
        let a = appearance.unwrap();
        assert_eq!((a.gap_mm, a.dash_mm), (None, None));
        // A dash on a single line is refused and changes nothing.
        let before = e.clone();
        let err = set_line_appearance(
            &mut e,
            "L",
            LineAppearancePatch {
                dash_mm: Some(2.0),
                ..Default::default()
            },
        )
        .unwrap_err();
        assert!(matches!(err, EditError::Invalid(_)), "{err}");
        assert_eq!(e, before);
    }

    #[test]
    fn set_line_appearance_no_appearance_clears() {
        let look = LineAppearance {
            kind: LineKind::Double,
            color: SpecialColor::Black,
            width_mm: 0.6,
            gap_mm: Some(0.5),
            dash_mm: None,
        };
        let mut e = with(line("L", Some(look)));
        set_line_appearance(
            &mut e,
            "L",
            LineAppearancePatch {
                no_appearance: true,
                ..Default::default()
            },
        )
        .unwrap();
        let SpecialObject::Line { appearance, .. } = find(&e, "L") else {
            panic!()
        };
        assert_eq!(*appearance, None);
    }

    #[test]
    fn set_line_appearance_on_text_is_refused() {
        let mut e = with(text("X", TextStyle::default()));
        let err = set_line_appearance(
            &mut e,
            "X",
            LineAppearancePatch {
                width_mm: Some(1.0),
                ..Default::default()
            },
        )
        .unwrap_err();
        assert_eq!(
            err,
            EditError::WrongKind {
                id: "X".to_owned(),
                kind: "text",
                expected: "line, rectangle or ellipse"
            }
        );
    }

    #[test]
    fn remove_special_removes_style_with_object() {
        let style = TextStyle {
            bold: true,
            ..TextStyle::default()
        };
        let mut e = with(text("X", style.clone()));
        add_special(&mut e, extent(), text("Y", TextStyle::default())).unwrap();
        remove_special(&mut e, "X").unwrap();
        let SpecialObject::Text { style: kept, .. } = find(&e, "Y") else {
            panic!()
        };
        assert_eq!(*kept, TextStyle::default());
        assert!(e.specials.iter().all(|s| s.id() != "X"));
    }

    #[test]
    fn stretch_text_scales_font_height_not_box_automatically() {
        let style = TextStyle {
            box_width_mm: Some(20.0),
            box_height_mm: Some(10.0),
            ..TextStyle::default()
        };
        let mut e = with(text("X", style));
        stretch_special(&mut e, extent(), "X", 4.0, 1.0, Some(pt(5.0, 5.0))).unwrap();
        let SpecialObject::Text { style, size_mm, .. } = find(&e, "X") else {
            panic!()
        };
        // Font height times the root of the factors; the box width follows fx, its height fy.
        assert_eq!(*size_mm, 8.0);
        assert_eq!(
            (style.box_width_mm, style.box_height_mm),
            (Some(80.0), Some(10.0))
        );
    }

    #[test]
    fn a_refused_style_change_leaves_the_event_untouched() {
        // `edit` has no inverse; `apply` is atomic, so an undo is the caller restoring its copy.
        let mut e = with(text("X", TextStyle::default()));
        let before = e.clone();
        let err = set_text_style(
            &mut e,
            "X",
            TextStylePatch {
                font: Some(String::new()),
                ..Default::default()
            },
        )
        .unwrap_err();
        assert!(matches!(err, EditError::Invalid(_)));
        assert_eq!(e, before);
    }
}

// ADR 0129: map exchange and map issue stops.

fn lane() -> Event {
    // Course A runs S1 (0,0) - 31 (10,0) - 32 (30,0) - F1 (40,0).
    let mut e = event();
    e.controls[0].map_mm = pt(10.0, 0.0);
    e.controls[1].map_mm = pt(30.0, 0.0);
    e.specials[1] = SpecialObject::Finish {
        id: "F1".to_owned(),
        ppen_id: None,
        map_mm: pt(40.0, 0.0),
        description: Default::default(),
        sheet: Default::default(),
    };
    e
}

fn a_stops(e: &Event) -> Vec<String> {
    match &e.courses[0].kind {
        CourseKind::Individual { controls } => controls.iter().map(|c| c.code.0.clone()).collect(),
        _ => unreachable!(),
    }
}

fn a_controls(e: &mut Event) -> &mut Vec<CourseControl> {
    match &mut e.courses[0].kind {
        CourseKind::Individual { controls } => controls,
        _ => unreachable!(),
    }
}

#[test]
fn add_exchange_between_two_controls_inserts_a_stop_and_splits_the_bends() {
    let mut e = lane();
    a_controls(&mut e)[0].bends = vec![pt(15.0, 5.0), pt(25.0, 5.0)];
    a_controls(&mut e)[0].taped = true;
    let added = add_passage(
        &mut e,
        None,
        "A",
        LegStart::After(0),
        ControlKind::MapExchange,
        pt(20.0, 6.0),
        true,
    )
    .unwrap();
    assert_eq!(added.code.0, "XCHG1");
    assert_eq!(a_stops(&e), ["31", "XCHG1", "32"]);
    let x = e.controls.iter().find(|c| c.code.0 == "XCHG1").unwrap();
    assert_eq!(x.kind, ControlKind::MapExchange);
    assert_eq!(x.map_mm, pt(20.0, 6.0));
    let stops = a_controls(&mut e).clone();
    assert!(stops[1].flip && !stops[1].exchange);
    assert_eq!(stops[0].bends, vec![pt(15.0, 5.0)]);
    assert_eq!(stops[1].bends, vec![pt(25.0, 5.0)]);
    assert!(stops[0].taped && stops[1].taped);
}

#[test]
fn add_exchange_after_the_start_and_after_the_last_control() {
    let mut e = lane();
    add_passage(
        &mut e,
        None,
        "A",
        LegStart::Start,
        ControlKind::MapExchange,
        pt(5.0, 0.0),
        false,
    )
    .unwrap();
    add_passage(
        &mut e,
        None,
        "A",
        LegStart::After(2),
        ControlKind::MapExchange,
        pt(35.0, 0.0),
        false,
    )
    .unwrap();
    assert_eq!(a_stops(&e), ["XCHG1", "31", "32", "XCHG2"]);
}

#[test]
fn add_exchange_off_the_map_changes_nothing() {
    let mut e = lane();
    let before = e.clone();
    let extent = Some((pt(0.0, 0.0), pt(50.0, 50.0)));
    let err = add_passage(
        &mut e,
        extent,
        "A",
        LegStart::Start,
        ControlKind::MapExchange,
        pt(90.0, 0.0),
        false,
    )
    .unwrap_err();
    assert!(matches!(err, EditError::OutsideMap { .. }), "{err}");
    assert_eq!(e, before);
}

#[test]
fn add_passage_refuses_other_kinds_and_other_courses() {
    let mut e = lane();
    let err = add_passage(
        &mut e,
        None,
        "A",
        LegStart::Start,
        ControlKind::Control,
        pt(5.0, 0.0),
        false,
    )
    .unwrap_err();
    assert!(matches!(err, EditError::BadStopKind { .. }), "{err}");
    e.courses.push(course(
        "S",
        CourseKind::Score {
            controls: vec![],
            time_limit_min: 30,
            penalty_per_min: None,
            links: vec![],
        },
    ));
    let err = add_passage(
        &mut e,
        None,
        "S",
        LegStart::Start,
        ControlKind::MapExchange,
        pt(5.0, 0.0),
        false,
    )
    .unwrap_err();
    assert!(matches!(err, EditError::ScoreCourse { .. }), "{err}");
}

#[test]
fn add_issue_after_the_start_gets_an_issue_code() {
    let mut e = lane();
    let added = add_passage(
        &mut e,
        None,
        "A",
        LegStart::Start,
        ControlKind::MapIssue,
        pt(2.0, 0.0),
        false,
    )
    .unwrap();
    assert_eq!(added.code.0, "ISSUE1");
    assert_eq!(a_stops(&e), ["ISSUE1", "31", "32"]);
}

#[test]
fn mark_exchange_at_a_normal_control_sets_exchange_and_flip() {
    let mut e = lane();
    set_stop_exchange(&mut e, "A", 1, Some(true)).unwrap();
    let stops = a_controls(&mut e).clone();
    assert!(stops[1].exchange && stops[1].flip);
    set_stop_exchange(&mut e, "A", 1, None).unwrap();
    let stops = a_controls(&mut e).clone();
    assert!(!stops[1].exchange && !stops[1].flip);
}

#[test]
fn mark_on_a_crossing_point_is_refused_and_flip_goes_on_an_exchange_control() {
    let mut e = lane();
    e.controls[0].kind = ControlKind::CrossingPoint;
    let err = set_stop_exchange(&mut e, "A", 0, Some(false)).unwrap_err();
    assert!(matches!(err, EditError::BadStopKind { .. }), "{err}");
    let mut e = lane();
    add_passage(
        &mut e,
        None,
        "A",
        LegStart::Start,
        ControlKind::MapExchange,
        pt(5.0, 0.0),
        false,
    )
    .unwrap();
    set_stop_exchange(&mut e, "A", 0, Some(true)).unwrap();
    assert!(a_controls(&mut e)[0].flip && !a_controls(&mut e)[0].exchange);
}

#[test]
fn remove_passage_merges_the_legs_and_drops_the_unused_control() {
    let mut e = lane();
    a_controls(&mut e)[0].bends = vec![pt(15.0, 5.0), pt(25.0, 5.0)];
    add_passage(
        &mut e,
        None,
        "A",
        LegStart::After(0),
        ControlKind::MapExchange,
        pt(20.0, 6.0),
        false,
    )
    .unwrap();
    remove_passage(&mut e, "A", 1).unwrap();
    assert_eq!(a_stops(&e), ["31", "32"]);
    assert_eq!(
        a_controls(&mut e)[0].bends,
        vec![pt(15.0, 5.0), pt(25.0, 5.0)]
    );
    assert!(
        e.controls
            .iter()
            .all(|c| c.kind != ControlKind::MapExchange)
    );
    let err = remove_passage(&mut e, "A", 0).unwrap_err();
    assert!(matches!(err, EditError::BadStopKind { .. }), "{err}");
}

#[test]
fn old_calls_still_leave_exchange_flags_alone() {
    let mut e = lane();
    set_stop_exchange(&mut e, "A", 0, Some(true)).unwrap();
    set_course_controls(&mut e, "A", &[code("31"), code("32"), code("33")]).unwrap();
    assert!(a_controls(&mut e)[0].exchange);
}

// ---- layer order and batch edits of special objects (M3 P3, ADR 0130) ----

/// The list `[S1, B1, B2, F1, B3]`: three layered objects with a start and a finish between them.
fn layered() -> Event {
    let mut e = event();
    let b = |id: &str| boundary(id, vec![pt(0.0, 0.0), pt(1.0, 1.0)]);
    let s1 = e.specials[0].clone();
    let f1 = e.specials[1].clone();
    e.specials = vec![s1, b("B1"), b("B2"), f1, b("B3")];
    e
}

fn list_ids(e: &Event) -> Vec<String> {
    e.specials.iter().map(|s| s.id().to_owned()).collect()
}

#[test]
fn order_front_moves_to_the_end_of_the_layers() {
    let mut e = layered();
    let answer = order_special(&mut e, "B1", SpecialOrder::Front).unwrap();
    assert_eq!(list_ids(&e), ["S1", "B2", "B3", "F1", "B1"]);
    assert_eq!((answer.position, answer.count), (3, 3));
}

#[test]
fn order_back_moves_to_the_start_of_the_layers() {
    let mut e = layered();
    let answer = order_special(&mut e, "B3", SpecialOrder::Back).unwrap();
    assert_eq!(list_ids(&e), ["S1", "B3", "B1", "F1", "B2"]);
    assert_eq!((answer.position, answer.count), (1, 3));
}

#[test]
fn order_to_places_at_the_position() {
    let mut e = layered();
    let answer = order_special(&mut e, "B3", SpecialOrder::To(2)).unwrap();
    assert_eq!(list_ids(&e), ["S1", "B1", "B3", "F1", "B2"]);
    assert_eq!(answer.position, 2);
}

#[test]
fn order_to_zero_and_too_large_are_refused_and_change_nothing() {
    let mut e = layered();
    let before = e.clone();
    for to in [0, 4] {
        assert!(matches!(
            order_special(&mut e, "B1", SpecialOrder::To(to)),
            Err(EditError::OrderOutOfRange { to: t, count: 3 }) if t == to
        ));
    }
    assert_eq!(e, before);
}

#[test]
fn order_of_a_start_or_finish_is_refused() {
    let mut e = layered();
    for id in ["S1", "F1"] {
        assert!(matches!(
            order_special(&mut e, id, SpecialOrder::Front),
            Err(EditError::NoLayer(_))
        ));
    }
}

#[test]
fn order_unknown_id_is_not_found() {
    let mut e = layered();
    assert!(matches!(
        order_special(&mut e, "nope", SpecialOrder::Back),
        Err(EditError::NotFound { .. })
    ));
}

#[test]
fn move_specials_moves_all_and_is_all_or_nothing() {
    let mut e = layered();
    let ids = vec!["B1".to_owned(), "S1".to_owned()];
    move_specials(&mut e, extent(), &ids, 2.0, 1.0).unwrap();
    assert_eq!(points_of(&e, "B1")[0], (2.0, 1.0));
    assert_eq!(points_of(&e, "S1")[0], (2.0, 1.0));
    let before = e.clone();
    let ids = vec!["B2".to_owned(), "B1".to_owned()];
    // B1 would leave the map at x = 100.
    e.specials[1] = boundary("B1", vec![pt(99.0, 0.0), pt(99.5, 0.0)]);
    let before2 = e.clone();
    assert!(matches!(
        move_specials(&mut e, extent(), &ids, 5.0, 0.0),
        Err(EditError::OutsideMap { .. })
    ));
    assert_eq!(e, before2);
    assert_ne!(before, before2);
}

#[test]
fn remove_specials_removes_all_and_refuses_a_used_start() {
    let mut e = layered();
    remove_specials(&mut e, &["B1".to_owned(), "B3".to_owned()]).unwrap();
    assert_eq!(list_ids(&e), ["S1", "B2", "F1"]);
    let before = e.clone();
    assert!(matches!(
        remove_specials(&mut e, &["B2".to_owned(), "S1".to_owned()]),
        Err(EditError::InUse { .. })
    ));
    assert_eq!(e, before);
}

#[test]
fn selection_with_repeated_id_or_empty_is_refused() {
    let mut e = layered();
    let dup = vec!["B1".to_owned(), "B1".to_owned()];
    assert!(matches!(
        remove_specials(&mut e, &dup),
        Err(EditError::BadSelection)
    ));
    assert!(matches!(
        move_specials(&mut e, extent(), &dup, 1.0, 1.0),
        Err(EditError::BadSelection)
    ));
    assert!(matches!(
        remove_specials(&mut e, &[]),
        Err(EditError::BadSelection)
    ));
}

// ADR 0131: the map issue point before the start or directly after it.

fn lead_of<'a>(e: &'a Event, name: &str) -> Option<&'a IssueLead> {
    e.courses
        .iter()
        .find(|c| c.name == name)
        .unwrap()
        .map_issue
        .as_ref()
}

fn add_lead(e: &mut Event, name: &str) -> ControlCode {
    add_issue_lead(e, None, name, pt(-5.0, 0.0)).unwrap()
}

#[test]
fn a_map_issue_point_before_the_start_gets_a_code_and_changes_no_leg() {
    let mut e = lane();
    e.courses[0].start_bends = vec![pt(5.0, 5.0)];
    let kind = e.courses[0].kind.clone();
    let added = add_lead(&mut e, "A");
    assert_eq!(added.0, "ISSUE1");
    assert_eq!(lead_of(&e, "A"), Some(&IssueLead::new(added.clone())));
    let c = e.controls.iter().find(|c| c.code == added).unwrap();
    assert_eq!(
        (c.kind, c.map_mm.clone()),
        (ControlKind::MapIssue, pt(-5.0, 0.0))
    );
    assert_eq!(e.courses[0].kind, kind);
    assert_eq!(e.courses[0].start_bends, vec![pt(5.0, 5.0)]);
}

#[test]
fn a_score_course_takes_a_map_issue_point_before_the_start() {
    let mut e = lane();
    e.courses.push(course(
        "S",
        CourseKind::Score {
            controls: vec![],
            time_limit_min: 30,
            penalty_per_min: None,
            links: vec![],
        },
    ));
    add_lead(&mut e, "S");
    assert!(lead_of(&e, "S").is_some());
    remove_issue_lead(&mut e, "S").unwrap();
    assert!(lead_of(&e, "S").is_none());
}

#[test]
fn a_map_issue_point_off_the_map_changes_nothing() {
    let mut e = lane();
    let before = e.clone();
    let err = add_issue_lead(&mut e, extent(), "A", pt(500.0, 0.0)).unwrap_err();
    assert!(matches!(err, EditError::OutsideMap { .. }), "{err}");
    assert_eq!(e, before);
}

#[test]
fn a_course_takes_one_map_issue_point_before_or_after_its_start() {
    let mut e = lane();
    add_lead(&mut e, "A");
    let before = e.clone();
    let err = add_issue_lead(&mut e, None, "A", pt(-6.0, 0.0)).unwrap_err();
    assert!(matches!(err, EditError::MapIssueTwice { .. }), "{err}");
    let after = |e: &mut Event| {
        add_passage(
            e,
            None,
            "A",
            LegStart::Start,
            ControlKind::MapIssue,
            pt(2.0, 0.0),
            false,
        )
    };
    let err = after(&mut e).unwrap_err();
    assert!(matches!(err, EditError::MapIssueTwice { .. }), "{err}");
    assert_eq!(e, before);
    let mut e = lane();
    after(&mut e).unwrap();
    let err = add_issue_lead(&mut e, None, "A", pt(-6.0, 0.0)).unwrap_err();
    assert!(matches!(err, EditError::MapIssueTwice { .. }), "{err}");
}

#[test]
fn a_new_map_issue_point_further_back_is_refused() {
    let mut e = lane();
    let before = e.clone();
    for leg in [LegStart::After(0), LegStart::After(1)] {
        let err = add_passage(
            &mut e,
            None,
            "A",
            leg,
            ControlKind::MapIssue,
            pt(20.0, 0.0),
            false,
        )
        .unwrap_err();
        assert!(matches!(err, EditError::MapIssueNotAtStart { .. }), "{err}");
    }
    assert_eq!(e, before);
}

#[test]
fn a_sequence_change_cannot_move_a_map_issue_point_further_back() {
    let mut e = lane();
    add_passage(
        &mut e,
        None,
        "A",
        LegStart::Start,
        ControlKind::MapIssue,
        pt(2.0, 0.0),
        false,
    )
    .unwrap();
    let err =
        set_course_controls(&mut e, "A", &[code("31"), code("ISSUE1"), code("32")]).unwrap_err();
    assert!(matches!(err, EditError::MapIssueNotAtStart { .. }), "{err}");
    let err = add_course(&mut e, course("C", individual(&["31", "ISSUE1"]))).unwrap_err();
    assert!(matches!(err, EditError::MapIssueNotAtStart { .. }), "{err}");
    add_course(&mut e, course("C", individual(&["ISSUE1", "31"]))).unwrap();
    // With one before the start there is no second one after it.
    add_lead(&mut e, "B");
    let err =
        set_course_controls(&mut e, "B", &[code("ISSUE1"), code("33"), code("32")]).unwrap_err();
    assert!(matches!(err, EditError::MapIssueTwice { .. }), "{err}");
}

/// A course of an older project file with a map issue point in its middle.
fn with_old_issue_point() -> Event {
    let mut e = lane();
    e.controls.push(Control {
        kind: ControlKind::MapIssue,
        map_mm: pt(20.0, 0.0),
        ..control("ISSUE1")
    });
    a_controls(&mut e).insert(1, cc("ISSUE1"));
    assert_eq!(freemapper_courseplan_model::validate(&e), vec![]);
    e
}

#[test]
fn an_old_map_issue_point_in_the_middle_stays_editable_and_can_be_removed() {
    let mut e = with_old_issue_point();
    set_course_controls(&mut e, "A", &[code("32"), code("ISSUE1"), code("31")]).unwrap();
    remove_passage(&mut e, "A", 1).unwrap();
    assert_eq!(a_stops(&e), ["32", "31"]);
}

#[test]
fn removing_the_point_before_the_start_drops_an_unused_control_and_keeps_a_used_one() {
    let mut e = lane();
    let code_a = add_lead(&mut e, "A");
    e.courses[1].map_issue = Some(IssueLead::new(code_a.clone()));
    assert_eq!(remove_issue_lead(&mut e, "A").unwrap(), code_a);
    assert!(e.controls.iter().any(|c| c.code == code_a));
    remove_issue_lead(&mut e, "B").unwrap();
    assert!(e.controls.iter().all(|c| c.code != code_a));
    let err = remove_issue_lead(&mut e, "B").unwrap_err();
    assert!(
        matches!(err, EditError::NoMapIssueBeforeStart { .. }),
        "{err}"
    );
}

#[test]
fn control_operations_follow_the_point_before_the_start() {
    let mut e = lane();
    let issue = add_lead(&mut e, "A");
    assert!(remove_unused_controls(&mut e, true).unwrap().is_empty());
    change_code(&mut e, &issue, &code("ISSUE7"), false).unwrap();
    assert_eq!(lead_of(&e, "A").unwrap().code, code("ISSUE7"));
    let removed = remove_control(&mut e, &code("ISSUE7")).unwrap();
    assert_eq!(removed.courses, ["A"]);
    assert_eq!(lead_of(&e, "A"), None);
}

#[test]
fn moving_a_shared_point_before_the_start_for_one_course_splits_it() {
    let mut e = lane();
    let issue = add_lead(&mut e, "A");
    e.courses[1].map_issue = Some(IssueLead {
        code: issue.clone(),
        bends: vec![pt(1.0, 1.0)],
        leg_gaps: Vec::new(),
    });
    e.courses[0].map_issue.as_mut().unwrap().bends = vec![pt(2.0, 2.0)];
    let moved = move_control(
        &mut e,
        None,
        &issue,
        pt(-9.0, 0.0),
        MoveScope::Course {
            name: "A".to_owned(),
            new_code: Some(code("ISSUE2")),
        },
    )
    .unwrap();
    assert!(moved.split);
    let a = lead_of(&e, "A").unwrap();
    assert_eq!(a.code, code("ISSUE2"));
    // The leg has no position in the course that a report could name, so it keeps its shape.
    assert_eq!(a.bends, vec![pt(2.0, 2.0)]);
    assert_eq!(lead_of(&e, "B").unwrap().code, issue);
}

/// Rectangle and ellipse special objects (ADR 0133).
mod shapes {
    use super::*;
    use freemapper_courseplan_model::{LineAppearance, LineKind, SpecialColor};

    fn rect(id: &str) -> SpecialObject {
        SpecialObject::Rectangle {
            id: id.to_owned(),
            ppen_id: None,
            from: pt(10.0, 10.0),
            to: pt(30.0, 20.0),
            corner_radius_mm: 2.0,
            appearance: Some(LineAppearance {
                kind: LineKind::Single,
                color: SpecialColor::Black,
                width_mm: 0.6,
                gap_mm: None,
                dash_mm: None,
            }),
            courses: vec![],
        }
    }

    fn ellipse(id: &str) -> SpecialObject {
        SpecialObject::Ellipse {
            id: id.to_owned(),
            ppen_id: None,
            from: pt(0.0, 0.0),
            to: pt(20.0, 10.0),
            appearance: None,
            courses: vec![],
        }
    }

    fn with(special: SpecialObject) -> Event {
        let mut e = event();
        add_special(&mut e, extent(), special).unwrap();
        e
    }

    fn find<'a>(e: &'a Event, id: &str) -> &'a SpecialObject {
        e.specials.iter().find(|s| s.id() == id).unwrap()
    }

    #[test]
    fn add_refuses_a_shape_off_the_map_and_a_flat_one() {
        let mut e = event();
        let mut off = rect("R");
        if let SpecialObject::Rectangle { to, .. } = &mut off {
            *to = pt(500.0, 10.0);
        }
        assert!(matches!(
            add_special(&mut e, extent(), off),
            Err(EditError::OutsideMap { .. })
        ));
        let mut flat = ellipse("E");
        if let SpecialObject::Ellipse { to, .. } = &mut flat {
            *to = pt(20.0, 0.0);
        }
        assert!(matches!(
            add_special(&mut e, extent(), flat),
            Err(EditError::Invalid(_))
        ));
    }

    #[test]
    fn rotate_refuses_rectangle_and_ellipse_and_changes_nothing() {
        for (id, special) in [("R", rect("R")), ("E", ellipse("E"))] {
            let mut e = with(special);
            let before = e.clone();
            let err = rotate_special(&mut e, extent(), id, 10.0, None).unwrap_err();
            assert!(matches!(err, EditError::NotRotatable { .. }), "{err}");
            assert_eq!(e, before);
        }
    }

    #[test]
    fn stretch_scales_corners_not_line_width() {
        let mut e = with(rect("R"));
        stretch_special(&mut e, extent(), "R", 2.0, 2.0, Some(pt(0.0, 0.0))).unwrap();
        let SpecialObject::Rectangle {
            from,
            to,
            corner_radius_mm,
            appearance,
            ..
        } = find(&e, "R")
        else {
            panic!()
        };
        assert_eq!((from, to), (&pt(20.0, 20.0), &pt(60.0, 40.0)));
        assert_eq!(*corner_radius_mm, 2.0);
        assert_eq!(appearance.unwrap().width_mm, 0.6);
    }

    #[test]
    fn move_moves_both_corners() {
        let mut e = with(ellipse("E"));
        move_special(&mut e, extent(), "E", 5.0, 6.0).unwrap();
        assert_eq!(find(&e, "E").points(), vec![&pt(5.0, 6.0), &pt(25.0, 16.0)]);
    }

    #[test]
    fn line_style_applies_to_an_ellipse_and_a_rectangle() {
        let mut e = with(ellipse("E"));
        add_special(&mut e, extent(), rect("R")).unwrap();
        for id in ["E", "R"] {
            set_line_appearance(
                &mut e,
                id,
                LineAppearancePatch {
                    kind: Some(LineKind::Dashed),
                    color: Some(SpecialColor::Black),
                    gap_mm: Some(1.0),
                    dash_mm: Some(2.0),
                    ..Default::default()
                },
            )
            .unwrap();
            let (SpecialObject::Ellipse { appearance, .. }
            | SpecialObject::Rectangle { appearance, .. }) = find(&e, id)
            else {
                panic!()
            };
            let a = appearance.unwrap();
            assert_eq!((a.kind, a.color), (LineKind::Dashed, SpecialColor::Black));
        }
        // An unstyled ellipse starts from Purple Pen's default.
        let mut e = with(ellipse("E"));
        set_line_appearance(
            &mut e,
            "E",
            LineAppearancePatch {
                width_mm: Some(1.0),
                ..Default::default()
            },
        )
        .unwrap();
        let SpecialObject::Ellipse { appearance, .. } = find(&e, "E") else {
            panic!()
        };
        assert_eq!(appearance.unwrap().color, SpecialColor::Purple);
        // The wrong-kind answer names all three.
        let mut e = with(regmark_for_shapes());
        let err = set_line_appearance(
            &mut e,
            "X",
            LineAppearancePatch {
                width_mm: Some(1.0),
                ..Default::default()
            },
        )
        .unwrap_err();
        assert_eq!(
            err,
            EditError::WrongKind {
                id: "X".to_owned(),
                kind: "registration_mark",
                expected: "line, rectangle or ellipse"
            }
        );
    }

    #[test]
    fn the_corner_radius_changes_with_the_look_of_a_rectangle_only() {
        let mut e = with(rect("R"));
        add_special(&mut e, extent(), ellipse("E")).unwrap();
        set_line_appearance(
            &mut e,
            "R",
            LineAppearancePatch {
                corner_radius_mm: Some(7.5),
                ..Default::default()
            },
        )
        .unwrap();
        let SpecialObject::Rectangle {
            corner_radius_mm,
            appearance,
            ..
        } = find(&e, "R")
        else {
            panic!()
        };
        // Only the radius changed: the look stays.
        assert_eq!(*corner_radius_mm, 7.5);
        assert_eq!(appearance.unwrap().width_mm, 0.6);
        let before = e.clone();
        for (id, radius) in [("E", 1.0), ("R", 51.0), ("R", -1.0)] {
            let err = set_line_appearance(
                &mut e,
                id,
                LineAppearancePatch {
                    corner_radius_mm: Some(radius),
                    ..Default::default()
                },
            );
            assert!(err.is_err(), "{id} {radius}");
            assert_eq!(e, before);
        }
        assert_eq!(
            set_line_appearance(
                &mut e,
                "E",
                LineAppearancePatch {
                    corner_radius_mm: Some(1.0),
                    ..Default::default()
                },
            )
            .unwrap_err(),
            EditError::WrongKind {
                id: "E".to_owned(),
                kind: "ellipse",
                expected: "rectangle"
            }
        );
    }

    fn regmark_for_shapes() -> SpecialObject {
        SpecialObject::RegistrationMark {
            id: "X".to_owned(),
            ppen_id: None,
            map_mm: pt(1.0, 1.0),
            courses: vec![],
        }
    }

    #[test]
    fn a_shape_can_be_limited_to_courses() {
        let mut e = with(rect("R"));
        set_special_courses(&mut e, "R", vec!["A".to_owned()]).unwrap();
        assert_eq!(find(&e, "R").courses(), ["A".to_owned()]);
    }
}

// ---- Texts of the description sheet (ADR 0134) ----

fn patch(text: Option<&str>, before: Option<&str>, after: Option<&str>) -> SheetPatch {
    SheetPatch {
        text: text.map(str::to_owned),
        before: before.map(str::to_owned),
        after: after.map(str::to_owned),
        clear: false,
    }
}

#[test]
fn a_control_takes_its_own_text_and_two_lines_and_gives_them_back() {
    let mut e = event();
    set_control_text(
        &mut e,
        &code("31"),
        &patch(Some("Flamingo"), Some("Up"), None),
    )
    .unwrap();
    let sheet = &e.controls[0].sheet;
    assert_eq!(sheet.text.as_deref(), Some("Flamingo"));
    assert_eq!(sheet.before.as_deref(), Some("Up"));
    assert_eq!(sheet.after, None);
    // A field left out stays; an empty one clears.
    set_control_text(&mut e, &code("31"), &patch(None, Some(""), Some("Down"))).unwrap();
    let sheet = &e.controls[0].sheet;
    assert_eq!(sheet.text.as_deref(), Some("Flamingo"));
    assert_eq!(sheet.before, None);
    assert_eq!(sheet.after.as_deref(), Some("Down"));
    let all = SheetPatch {
        clear: true,
        ..SheetPatch::default()
    };
    set_control_text(&mut e, &code("31"), &all).unwrap();
    assert!(e.controls[0].sheet.is_empty());
}

#[test]
fn a_sheet_text_that_is_too_long_or_has_a_control_character_is_refused_and_changes_nothing() {
    let mut e = event();
    let before = e.clone();
    let long = "x".repeat(201);
    for bad in [long.as_str(), "a\u{7}b"] {
        let err = set_control_text(&mut e, &code("31"), &patch(Some(bad), None, None)).unwrap_err();
        assert!(matches!(err, EditError::BadSheetText { .. }), "{err:?}");
        assert_eq!(e, before);
    }
    // A line break and the bar are kept as given, `<` and `&` too.
    set_control_text(&mut e, &code("31"), &patch(Some("a|b\nc <&>"), None, None)).unwrap();
    assert_eq!(e.controls[0].sheet.text.as_deref(), Some("a|b\nc <&>"));
}

#[test]
fn nothing_to_change_is_refused() {
    let mut e = event();
    assert!(matches!(
        set_control_text(&mut e, &code("31"), &SheetPatch::default()),
        Err(EditError::NothingToChange)
    ));
    assert!(matches!(
        set_control_text(&mut e, &code("99"), &patch(Some("x"), None, None)),
        Err(EditError::NotFound { .. })
    ));
}

#[test]
fn a_start_and_a_finish_take_the_same_texts_and_other_specials_none() {
    let mut e = event();
    set_special_text_lines(&mut e, "S1", &patch(Some("Start"), Some("Map"), Some("Go"))).unwrap();
    set_special_text_lines(&mut e, "F1", &patch(None, None, Some("Done"))).unwrap();
    let SpecialObject::Start { sheet, .. } = &e.specials[0] else {
        panic!()
    };
    assert_eq!(sheet.before.as_deref(), Some("Map"));
    let SpecialObject::Finish { sheet, .. } = &e.specials[1] else {
        panic!()
    };
    assert_eq!(sheet.after.as_deref(), Some("Done"));
    e.specials.push(SpecialObject::FirstAid {
        id: "FA1".to_owned(),
        ppen_id: None,
        map_mm: pt(5.0, 5.0),
        courses: Vec::new(),
    });
    assert!(matches!(
        set_special_text_lines(&mut e, "FA1", &patch(Some("x"), None, None)),
        Err(EditError::NoDescription { .. })
    ));
}

#[test]
fn a_visit_takes_two_lines_for_that_course_only() {
    let mut e = event();
    set_visit_text(&mut e, "A", 1, &patch(None, Some("Gate"), Some("Fence"))).unwrap();
    let CourseKind::Individual { controls } = &e.courses[0].kind else {
        panic!()
    };
    assert_eq!(controls[1].sheet_before.as_deref(), Some("Gate"));
    assert_eq!(controls[1].sheet_after.as_deref(), Some("Fence"));
    let CourseKind::Individual { controls } = &e.courses[1].kind else {
        panic!()
    };
    assert_eq!(controls[1].sheet_before, None);
    // The own text belongs to the control, not to the visit.
    assert!(matches!(
        set_visit_text(&mut e, "A", 1, &patch(Some("x"), None, None)),
        Err(EditError::VisitHasNoOwnText)
    ));
    assert!(matches!(
        set_visit_text(&mut e, "A", 9, &patch(None, Some("x"), None)),
        Err(EditError::BadIndex { .. })
    ));
    let clear = SheetPatch {
        clear: true,
        ..SheetPatch::default()
    };
    set_visit_text(&mut e, "A", 1, &clear).unwrap();
    let CourseKind::Individual { controls } = &e.courses[0].kind else {
        panic!()
    };
    assert_eq!(controls[1].sheet_before, None);
}

#[test]
fn duplicate_course_copies_the_visit_lines_and_renaming_a_control_keeps_the_texts() {
    let mut e = event();
    set_visit_text(&mut e, "A", 0, &patch(None, Some("Gate"), None)).unwrap();
    set_control_text(&mut e, &code("31"), &patch(Some("Flamingo"), None, None)).unwrap();
    duplicate_course(&mut e, "A", "A2").unwrap();
    let CourseKind::Individual { controls } = &e.courses[2].kind else {
        panic!()
    };
    assert_eq!(controls[0].sheet_before.as_deref(), Some("Gate"));
    change_code(&mut e, &code("31"), &code("41"), false).unwrap();
    let c = e.controls.iter().find(|c| c.code == code("41")).unwrap();
    assert_eq!(c.sheet.text.as_deref(), Some("Flamingo"));
}

// ---- Description settings and custom symbol texts (ADR 0134) ----

fn entry(lang: &str, text: &str) -> freemapper_courseplan_model::SymbolTextEntry {
    freemapper_courseplan_model::SymbolTextEntry {
        lang: lang.to_owned(),
        plural: false,
        gender: String::new(),
        case: String::new(),
        modified_case: String::new(),
        text: text.to_owned(),
    }
}

#[test]
fn the_standard_and_the_language_are_set_and_cleared() {
    use freemapper_courseplan_model::DescriptionStandard;
    let mut e = event();
    set_description_settings(
        &mut e,
        &DescriptionChange {
            standard: Some(Some(DescriptionStandard::Iof2004)),
            language: Some(Some("de".into())),
        },
    )
    .unwrap();
    let d = e.descriptions.as_ref().unwrap();
    assert_eq!(d.standard, Some(DescriptionStandard::Iof2004));
    assert_eq!(d.language.as_deref(), Some("de"));
    // A field left out stays.
    set_description_settings(
        &mut e,
        &DescriptionChange {
            standard: Some(None),
            language: None,
        },
    )
    .unwrap();
    let d = e.descriptions.as_ref().unwrap();
    assert_eq!((d.standard, d.language.as_deref()), (None, Some("de")));
    // Nothing set any more: the settings go.
    set_description_settings(
        &mut e,
        &DescriptionChange {
            standard: None,
            language: Some(None),
        },
    )
    .unwrap();
    assert_eq!(e.descriptions, None);
    assert!(matches!(
        set_description_settings(&mut e, &DescriptionChange::default()),
        Err(EditError::NothingToChange)
    ));
    let before = e.clone();
    assert!(matches!(
        set_description_settings(
            &mut e,
            &DescriptionChange {
                standard: None,
                language: Some(Some("de de".into())),
            },
        ),
        Err(EditError::BadDescriptionSetting { .. })
    ));
    assert_eq!(e, before);
}

#[test]
fn a_symbol_text_is_added_replaced_keyed_and_removed() {
    let mut e = event();
    set_symbol_text(&mut e, "6.2", Some(entry("en", "Flamingo")), Some(true)).unwrap();
    set_symbol_text(&mut e, "6.2", Some(entry("de", "Flamingo")), None).unwrap();
    set_symbol_text(&mut e, "6.2", Some(entry("en", "Garden flamingo")), None).unwrap();
    let s = &e.descriptions.as_ref().unwrap().symbols[0];
    assert!(s.show_key);
    assert_eq!(s.texts.len(), 2);
    assert_eq!(
        s.texts[0].text, "Garden flamingo",
        "the same language replaces"
    );
    // The plural form is a text of its own.
    let mut plural = entry("en", "Flamingos");
    plural.plural = true;
    set_symbol_text(&mut e, "6.2", Some(plural), None).unwrap();
    assert_eq!(e.descriptions.as_ref().unwrap().symbols[0].texts.len(), 3);
    // The key alone.
    set_symbol_text(&mut e, "6.2", None, Some(false)).unwrap();
    assert!(!e.descriptions.as_ref().unwrap().symbols[0].show_key);
    // Remove one language, then the symbol.
    remove_symbol_text(&mut e, "6.2", Some("de")).unwrap();
    assert_eq!(e.descriptions.as_ref().unwrap().symbols[0].texts.len(), 2);
    assert!(matches!(
        remove_symbol_text(&mut e, "6.2", Some("fr")),
        Err(EditError::NoSymbolText { .. })
    ));
    remove_symbol_text(&mut e, "6.2", None).unwrap();
    assert_eq!(e.descriptions, None);
    assert!(matches!(
        remove_symbol_text(&mut e, "6.2", None),
        Err(EditError::NoSymbolText { .. })
    ));
}

#[test]
fn an_unknown_symbol_or_a_bad_text_is_refused_and_changes_nothing() {
    let mut e = event();
    let before = e.clone();
    for (symbol, text) in [("99.9", "x"), ("6.2", ""), ("6.2", "a\u{7}")] {
        let r = set_symbol_text(&mut e, symbol, Some(entry("en", text)), None);
        assert!(r.is_err(), "{symbol} {text:?}");
        assert_eq!(e, before);
    }
    let mut bad = entry("e n", "x");
    assert!(set_symbol_text(&mut e, "6.2", Some(bad.clone()), None).is_err());
    bad.lang = "en".into();
    bad.gender = "a b".into();
    assert!(set_symbol_text(&mut e, "6.2", Some(bad), None).is_err());
    assert_eq!(e, before);
    assert!(matches!(
        set_symbol_text(&mut e, "6.2", None, None),
        Err(EditError::NothingToChange)
    ));
}

#[test]
fn a_map_issue_point_takes_no_sheet_text() {
    let mut e = event();
    e.controls
        .iter_mut()
        .find(|c| c.code == code("32"))
        .unwrap()
        .kind = ControlKind::MapIssue;
    let before = e.clone();
    let patch = SheetPatch {
        text: Some("x".into()),
        ..SheetPatch::default()
    };
    assert!(matches!(
        set_control_text(&mut e, &code("32"), &patch),
        Err(EditError::MapIssueHasNoText { .. })
    ));
    assert_eq!(e, before);
}

#[test]
fn one_form_of_a_symbol_text_is_removed_alone() {
    let mut e = event();
    set_symbol_text(&mut e, "6.2", Some(entry("en", "Flamingo")), None).unwrap();
    let mut plural = entry("en", "Flamingos");
    plural.plural = true;
    set_symbol_text(&mut e, "6.2", Some(plural.clone()), None).unwrap();
    set_symbol_text(&mut e, "6.2", Some(entry("de", "Flamingo")), None).unwrap();
    remove_symbol_entry(&mut e, "6.2", &plural).unwrap();
    let texts = &e.descriptions.as_ref().unwrap().symbols[0].texts;
    assert_eq!(texts.len(), 2);
    assert!(texts.iter().all(|t| !t.plural));
    // The same form twice is no longer there.
    assert!(matches!(
        remove_symbol_entry(&mut e, "6.2", &plural),
        Err(EditError::NoSymbolText { .. })
    ));
    // The last text takes the symbol and the settings with it.
    remove_symbol_entry(&mut e, "6.2", &entry("en", "")).unwrap();
    remove_symbol_entry(&mut e, "6.2", &entry("de", "")).unwrap();
    assert_eq!(e.descriptions, None);
}

// ---- Punch patterns and the punch card (ADR 0135) ----

fn punch(rows: &str) -> freemapper_courseplan_model::Punch {
    freemapper_courseplan_model::Punch::parse_list(rows).unwrap()
}

#[test]
fn a_control_takes_a_punch_pattern_and_gives_it_back() {
    let mut e = event();
    set_punch_pattern(&mut e, &code("31"), Some(punch("010,101,010"))).unwrap();
    assert_eq!(e.controls[0].punch, Some(punch("010,101,010")));
    assert_eq!(e.controls[1].punch, None);
    set_punch_pattern(&mut e, &code("31"), None).unwrap();
    assert_eq!(e.controls[0].punch, None);
    assert!(matches!(
        set_punch_pattern(&mut e, &code("99"), None),
        Err(EditError::NotFound { .. })
    ));
}

#[test]
fn a_punch_pattern_belongs_to_a_normal_control() {
    let mut e = event();
    e.controls[2].kind = ControlKind::CrossingPoint;
    assert!(matches!(
        set_punch_pattern(&mut e, &code("33"), Some(punch("1"))),
        Err(EditError::PunchNeedsControl { .. })
    ));
    assert_eq!(e.controls[2].punch, None);
}

#[test]
fn the_punch_card_merges_given_values_and_keeps_absent_ones_absent() {
    let mut e = event();
    assert!(matches!(
        set_punch_card(&mut e, &PunchCardChange::default()),
        Err(EditError::NothingToChange)
    ));
    set_punch_card(
        &mut e,
        &PunchCardChange {
            rows: Some(3),
            ..Default::default()
        },
    )
    .unwrap();
    let card = e.punch_card.clone().unwrap();
    assert_eq!((card.rows, card.columns), (Some(3), None));
    set_punch_card(
        &mut e,
        &PunchCardChange {
            columns: Some(8),
            left_to_right: Some(true),
            ..Default::default()
        },
    )
    .unwrap();
    let card = e.punch_card.clone().unwrap();
    assert_eq!(
        (
            card.rows,
            card.columns,
            card.left_to_right,
            card.top_to_bottom
        ),
        (Some(3), Some(8), Some(true), None)
    );
    clear_punch_card(&mut e);
    assert!(e.punch_card.is_none());
}

#[test]
fn a_punch_card_out_of_range_is_refused_and_changes_nothing() {
    let mut e = event();
    let before = e.clone();
    for change in [
        PunchCardChange {
            rows: Some(0),
            ..Default::default()
        },
        PunchCardChange {
            columns: Some(17),
            ..Default::default()
        },
    ] {
        assert!(matches!(
            set_punch_card(&mut e, &change),
            Err(EditError::BadPunchCard { .. })
        ));
        assert_eq!(e, before);
    }
}

#[test]
fn renumber_code_changes_swap_and_split_keep_the_pattern_with_its_control() {
    let mut e = event();
    set_punch_pattern(&mut e, &code("31"), Some(punch("10,01"))).unwrap();
    set_punch_pattern(&mut e, &code("32"), Some(punch("01,10"))).unwrap();
    change_code(&mut e, &code("31"), &code("32"), true).unwrap();
    let of = |e: &Event, c: &str| {
        e.controls
            .iter()
            .find(|k| k.code.0 == c)
            .unwrap()
            .punch
            .clone()
    };
    assert_eq!(of(&e, "32"), Some(punch("10,01")));
    assert_eq!(of(&e, "31"), Some(punch("01,10")));
    let mut e = event();
    e.controls = ["31", "32", "33"].map(control).to_vec();
    e.courses = vec![course("A", individual(&["33", "32", "31"]))];
    set_punch_pattern(&mut e, &code("33"), Some(punch("1"))).unwrap();
    renumber_controls(&mut e, 31, true, false).unwrap();
    assert_eq!(of(&e, "31"), Some(punch("1")));
    assert_eq!(of(&e, "33"), None);
    // a split copies the pattern
    let mut e = event();
    set_punch_pattern(&mut e, &code("32"), Some(punch("10,01"))).unwrap();
    let moved = move_control(
        &mut e,
        extent(),
        &code("32"),
        pt(50.0, 5.0),
        only_in("A", None),
    )
    .unwrap();
    assert!(moved.split);
    assert_eq!(of(&e, "34"), Some(punch("10,01")));
    assert_eq!(of(&e, "32"), Some(punch("10,01")));
}

#[test]
fn removing_a_control_removes_its_pattern() {
    let mut e = event();
    set_punch_pattern(&mut e, &code("33"), Some(punch("1"))).unwrap();
    e.courses.truncate(1);
    remove_control(&mut e, &code("33")).unwrap();
    assert!(e.controls.iter().all(|c| c.punch.is_none()));
}

// ---- Appearance (ADR 0136) ----

use freemapper_courseplan_model::{Appearance, Blend, ScaleSizes};

#[test]
fn the_appearance_merges_given_values_and_keeps_absent_ones_absent() {
    let mut e = event();
    assert!(matches!(
        set_appearance(&mut e, &AppearanceChange::default()),
        Err(EditError::NothingToChange)
    ));
    assert_eq!(e.appearance, None);
    set_appearance(
        &mut e,
        &AppearanceChange {
            circle_size_ratio: Some(1.5),
            number_font: Some("Arial".into()),
            ..Default::default()
        },
    )
    .unwrap();
    set_appearance(
        &mut e,
        &AppearanceChange {
            scale_sizes: Some(ScaleSizes::RelativeToMap),
            blend: Some(Blend::Layer { map_layer: 2 }),
            purple_cmyk: Some([0.1, 0.2, 0.3, 0.4]),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(
        e.appearance,
        Some(Appearance {
            circle_size_ratio: Some(1.5),
            number_font: Some("Arial".into()),
            scale_sizes: Some(ScaleSizes::RelativeToMap),
            blend: Some(Blend::Layer { map_layer: 2 }),
            purple_cmyk: Some([0.1, 0.2, 0.3, 0.4]),
            ..Default::default()
        })
    );
    // the default purple drops the colour and keeps the rest
    set_appearance(
        &mut e,
        &AppearanceChange {
            default_purple: true,
            ..Default::default()
        },
    )
    .unwrap();
    let a = e.appearance.clone().unwrap();
    assert_eq!(a.purple_cmyk, None);
    assert_eq!(a.circle_size_ratio, Some(1.5));
    clear_appearance(&mut e);
    assert_eq!(e.appearance, None);
}

#[test]
fn an_appearance_value_out_of_range_is_refused_and_changes_nothing() {
    let mut e = event();
    set_appearance(
        &mut e,
        &AppearanceChange {
            line_width_ratio: Some(2.0),
            ..Default::default()
        },
    )
    .unwrap();
    let before = e.clone();
    for change in [
        AppearanceChange {
            circle_size_ratio: Some(0.05),
            ..Default::default()
        },
        AppearanceChange {
            line_width_ratio: Some(10.5),
            ..Default::default()
        },
        AppearanceChange {
            number_size_ratio: Some(f64::NAN),
            ..Default::default()
        },
        AppearanceChange {
            center_dot_mm: Some(-0.1),
            ..Default::default()
        },
        AppearanceChange {
            number_outline_mm: Some(20.5),
            ..Default::default()
        },
        AppearanceChange {
            auto_leg_gap_mm: Some(21.0),
            ..Default::default()
        },
        AppearanceChange {
            purple_cmyk: Some([0.0, 1.5, 0.0, 0.0]),
            ..Default::default()
        },
        AppearanceChange {
            number_font: Some("Comic Sans".into()),
            ..Default::default()
        },
        AppearanceChange {
            blend: Some(Blend::Layer { map_layer: 1001 }),
            ..Default::default()
        },
        AppearanceChange {
            blend: Some(Blend::Layer { map_layer: -1 }),
            ..Default::default()
        },
        // one bad value among good ones refuses the whole change
        AppearanceChange {
            circle_size_ratio: Some(3.0),
            center_dot_mm: Some(99.0),
            ..Default::default()
        },
    ] {
        assert!(
            matches!(
                set_appearance(&mut e, &change),
                Err(EditError::BadAppearance(_))
            ),
            "{change:?}"
        );
        assert_eq!(e, before, "{change:?}");
    }
}

#[test]
fn a_purple_and_the_default_purple_together_are_refused() {
    let mut e = event();
    let before = e.clone();
    assert!(matches!(
        set_appearance(
            &mut e,
            &AppearanceChange {
                purple_cmyk: Some([0.0; 4]),
                default_purple: true,
                ..Default::default()
            }
        ),
        Err(EditError::PurpleBothWays)
    ));
    assert_eq!(e, before);
}

#[test]
fn the_blend_words_and_the_layer_belong_together() {
    assert_eq!(parse_blend(None, None).unwrap(), None);
    assert_eq!(parse_blend(Some("off"), None).unwrap(), Some(Blend::Off));
    assert_eq!(
        parse_blend(Some("blend"), None).unwrap(),
        Some(Blend::Blend)
    );
    assert_eq!(
        parse_blend(Some("layer"), Some(3)).unwrap(),
        Some(Blend::Layer { map_layer: 3 })
    );
    assert!(matches!(
        parse_blend(Some("layer"), None),
        Err(EditError::BlendNeedsLayer)
    ));
    assert!(matches!(
        parse_blend(Some("off"), Some(3)),
        Err(EditError::LayerNeedsBlend)
    ));
    assert!(matches!(
        parse_blend(None, Some(3)),
        Err(EditError::LayerNeedsBlend)
    ));
    assert!(matches!(
        parse_blend(Some("mix"), None),
        Err(EditError::BadAppearanceChoice { .. })
    ));
    assert_eq!(
        parse_scale_sizes("relative_to_15000").unwrap(),
        ScaleSizes::RelativeTo15000
    );
    assert!(matches!(
        parse_scale_sizes("huge"),
        Err(EditError::BadAppearanceChoice { .. })
    ));
}

#[test]
fn renumber_and_swap_leave_the_appearance_alone() {
    let mut e = event();
    set_appearance(
        &mut e,
        &AppearanceChange {
            circle_size_ratio: Some(1.5),
            blend: Some(Blend::Blend),
            ..Default::default()
        },
    )
    .unwrap();
    let appearance = e.appearance.clone();
    change_code(&mut e, &code("31"), &code("32"), true).unwrap();
    assert_eq!(e.appearance, appearance);
    e.controls = ["31", "32", "33"].map(control).to_vec();
    e.courses = vec![course("A", individual(&["33", "32", "31"]))];
    renumber_controls(&mut e, 31, true, false).unwrap();
    assert_eq!(e.appearance, appearance);
}

#[test]
fn unset_takes_single_appearance_values_back_to_not_set() {
    use freemapper_courseplan_model::AppearanceField as F;
    let mut e = event();
    set_appearance(
        &mut e,
        &AppearanceChange {
            number_bold: Some(true),
            ocad_overprint: Some(false),
            circle_size_ratio: Some(1.5),
            blend: Some(Blend::Layer { map_layer: 2 }),
            ..Default::default()
        },
    )
    .unwrap();
    set_appearance(
        &mut e,
        &AppearanceChange {
            unset: vec![F::NumberBold, F::OcadOverprint, F::Blend],
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(
        e.appearance,
        Some(Appearance {
            circle_size_ratio: Some(1.5),
            ..Default::default()
        })
    );
    // the last value gone leaves no appearance at all
    set_appearance(
        &mut e,
        &AppearanceChange {
            unset: vec![F::CircleSizeRatio],
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(e.appearance, None);
}

#[test]
fn unset_and_a_value_for_the_same_field_are_refused() {
    use freemapper_courseplan_model::AppearanceField as F;
    let mut e = event();
    let before = e.clone();
    for change in [
        AppearanceChange {
            number_bold: Some(true),
            unset: vec![F::NumberBold],
            ..Default::default()
        },
        AppearanceChange {
            blend: Some(Blend::Off),
            unset: vec![F::Blend],
            ..Default::default()
        },
    ] {
        assert!(matches!(
            set_appearance(&mut e, &change),
            Err(EditError::UnsetAndSet { .. })
        ));
        assert_eq!(e, before);
    }
    assert!(matches!(
        parse_unset(&["number_bold".to_owned(), "colour".to_owned()]),
        Err(EditError::BadAppearanceChoice { .. })
    ));
    assert_eq!(parse_unset(&["blend".to_owned()]).unwrap(), vec![F::Blend]);
}
