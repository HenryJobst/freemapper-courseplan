// SPDX-License-Identifier: AGPL-3.0-or-later

//! The loss audit of M2 (ADR 0117): which fields of core's `CourseEvent` survive the way from the project to
//! the `.ppen`. `diff_events` names the fields that differ; the fixtures go through import and export and the
//! re-read event is compared with the original.

mod common;

use common::event_diff::diff_events;
use common::{bytes, frame_map, valid_event};
use freemapper_course::{RawEvent, read_ppen};
use freemapper_courseplan::ppen_export::{Deletions, Target, export_ppen};
use freemapper_courseplan::ppen_import::import_ppen;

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
    let i = a.controls.iter().position(|c| c.position.is_some()).unwrap();
    let code = a.controls[i].code.clone();
    let mut b = a.clone();
    b.controls[i].position.as_mut().unwrap().x_mm += 0.01;
    assert_eq!(diff_events(&a, &b), vec![format!("control {code}.position")]);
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
