// SPDX-License-Identifier: AGPL-3.0-or-later

//! Map exchange and map issue stops in lengths, numbers, reports and IOF XML (ADR 0129).

use freemapper_courseplan::course::{control_numbers, course_length_m};
use freemapper_courseplan::edit::{LegStart, add_passage};
use freemapper_courseplan::iof_xml::export_iof_xml;
use freemapper_courseplan::map::MapKind;
use freemapper_courseplan::report::leg_lengths;
use freemapper_courseplan_model::{
    Class, Control, ControlCode, ControlDescription, ControlKind, Course, CourseControl,
    CourseKind, Event, EventMeta, FORMAT_VERSION, MapPoint, Sources, SpecialObject,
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

fn with_exchange() -> Event {
    let mut e = lane();
    add_passage(
        &mut e,
        None,
        "A",
        LegStart::After(0),
        ControlKind::MapExchange,
        pt(20.0, 0.0),
        false,
    )
    .unwrap();
    e
}

#[test]
fn numbers_skip_an_exchange_and_count_on() {
    let e = with_exchange();
    assert_eq!(control_numbers(&e, &e.courses[0]), [Some(1), None, Some(2)]);
}

#[test]
fn an_exchange_on_the_leg_changes_no_length_and_ends_no_leg() {
    let plain = lane();
    let e = with_exchange();
    let a = course_length_m(&plain, &plain.courses[0], 10000).unwrap();
    let b = course_length_m(&e, &e.courses[0], 10000).unwrap();
    assert!((a - b).abs() < 1e-9, "{a} {b}");
    let legs = leg_lengths(&e, 10000);
    let before = leg_lengths(&plain, 10000);
    assert_eq!(legs[0].legs.len(), before[0].legs.len());
    assert_eq!(legs[0].legs[1].from, "31");
    assert_eq!(legs[0].legs[1].to, "32");
}

#[test]
fn iof_xml_leaves_the_exchange_out_and_keeps_the_leg_length() {
    let e = with_exchange();
    let out = export_iof_xml(&e, 10000, MapKind::Sprint, None, "2026-01-01T00:00:00Z").unwrap();
    assert!(!out.xml.contains("XCHG1"), "{}", out.xml);
    let plain = lane();
    let reference =
        export_iof_xml(&plain, 10000, MapKind::Sprint, None, "2026-01-01T00:00:00Z").unwrap();
    assert_eq!(out.xml, reference.xml);
}
