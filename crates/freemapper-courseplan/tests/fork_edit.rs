// SPDX-License-Identifier: AGPL-3.0-or-later

//! Editing forks and loops (ADR 0139): every graph goes through core before it is kept.

mod common;

use common::{bytes, frame_map, valid_event};
use freemapper_courseplan::edit::EditError;
use freemapper_courseplan::fork_edit::{branch_set, fork_add, loop_add, split_remove};
use freemapper_courseplan::ppen_export::{Deletions, Target, export_ppen};
use freemapper_courseplan::ppen_import::import_ppen;
use freemapper_courseplan_model::{
    ControlCode, Course, CourseControl, CourseKind, Event, MapPoint, validate,
};

fn codes(list: &[&str]) -> Vec<ControlCode> {
    list.iter().map(|c| ControlCode((*c).to_owned())).collect()
}

/// The project of `variations.ppen` with an individual course `Plain`: start, four controls, finish.
fn event() -> Event {
    let file = bytes("variations.ppen");
    let mut event = valid_event(&import_ppen(&file, &frame_map(&file)).unwrap());
    let template = event
        .courses
        .iter()
        .find(|c| c.name == "SimpleForks")
        .unwrap()
        .clone();
    event.courses.push(Course {
        name: "Plain".to_owned(),
        ppen_id: None,
        kind: CourseKind::Individual {
            controls: ["34", "43", "36", "38"]
                .iter()
                .map(|c| CourseControl::new(ControlCode((*c).to_owned())))
                .collect(),
        },
        ..template
    });
    assert_eq!(validate(&event), vec![]);
    event
}

fn plain_codes(event: &Event) -> Vec<String> {
    match &event
        .courses
        .iter()
        .find(|c| c.name == "Plain")
        .unwrap()
        .kind
    {
        CourseKind::Individual { controls } => controls.iter().map(|c| c.code.0.clone()).collect(),
        other => panic!("{other:?}"),
    }
}

fn forked(event: &Event) -> (u64, usize) {
    match &event
        .courses
        .iter()
        .find(|c| c.name == "Plain")
        .unwrap()
        .kind
    {
        CourseKind::Forked {
            variations, splits, ..
        } => (*variations, splits.len()),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_fork_turns_an_individual_course_into_a_forked_one() {
    let mut e = event();
    let change = fork_add(&mut e, "Plain", 1, vec![codes(&["50"]), codes(&["48"])]).unwrap();
    assert_eq!(change.kind, "forked");
    assert_eq!(change.variations, Some(2));
    assert_eq!(change.splits, 1);
    assert!(!change.stop_data_dropped);
    assert_eq!(forked(&e), (2, 1));
    assert_eq!(validate(&e), vec![]);
}

#[test]
fn two_forks_give_four_variations_and_a_loop_adds_a_split() {
    let mut e = event();
    fork_add(&mut e, "Plain", 1, vec![codes(&["50"]), codes(&["48"])]).unwrap();
    let change = fork_add(&mut e, "Plain", 4, vec![codes(&["31"]), codes(&["32"])]).unwrap();
    assert_eq!(change.variations, Some(4));
    assert_eq!(forked(&e).1, 2);
}

#[test]
fn a_loop_runs_a_body_before_the_stop_that_follows() {
    let mut e = event();
    let change = loop_add(&mut e, "Plain", 1, codes(&["50"])).unwrap();
    assert_eq!(change.kind, "forked");
    assert_eq!(forked(&e).1, 1);
    assert_eq!(validate(&e), vec![]);
}

#[test]
fn a_branch_is_replaced() {
    let mut e = event();
    fork_add(&mut e, "Plain", 1, vec![codes(&["50"]), codes(&["48"])]).unwrap();
    let change = branch_set(&mut e, "Plain", 0, 1, codes(&["48", "31"])).unwrap();
    assert_eq!(change.variations, Some(2));
    // The first branch too: the trunk arrives at it.
    branch_set(&mut e, "Plain", 0, 0, codes(&["32"])).unwrap();
    let CourseKind::Forked { nodes, .. } = &e.courses.last().unwrap().kind else {
        panic!()
    };
    let used: Vec<&str> = nodes.iter().map(|n| n.control.0.as_str()).collect();
    assert!(used.contains(&"32") && used.contains(&"31") && !used.contains(&"50"));
}

#[test]
fn removing_the_last_split_gives_the_individual_course_back() {
    let mut e = event();
    fork_add(&mut e, "Plain", 1, vec![codes(&["50"]), codes(&["48"])]).unwrap();
    let change = split_remove(&mut e, "Plain", 0).unwrap();
    assert_eq!(change.kind, "individual");
    assert_eq!(change.variations, None);
    // The first branch stays on the course.
    assert_eq!(plain_codes(&e), ["34", "50", "43", "36", "38"]);
    assert_eq!(validate(&e), vec![]);
}

#[test]
fn removing_one_of_two_splits_keeps_the_other() {
    let mut e = event();
    fork_add(&mut e, "Plain", 1, vec![codes(&["50"]), codes(&["48"])]).unwrap();
    fork_add(&mut e, "Plain", 4, vec![codes(&["31"]), codes(&["32"])]).unwrap();
    let change = split_remove(&mut e, "Plain", 0).unwrap();
    assert_eq!(
        (change.kind, change.variations, change.splits),
        ("forked", Some(2), 1)
    );
}

#[test]
fn the_stop_data_of_an_individual_course_is_reported_as_dropped() {
    let mut e = event();
    let CourseKind::Individual { controls } = &mut e
        .courses
        .iter_mut()
        .find(|c| c.name == "Plain")
        .unwrap()
        .kind
    else {
        panic!()
    };
    controls[0].bends.push(MapPoint { x: 20.0, y: 20.0 });
    let change = fork_add(&mut e, "Plain", 1, vec![codes(&["50"]), codes(&["48"])]).unwrap();
    assert!(change.stop_data_dropped);
}

#[test]
fn a_refused_change_leaves_the_event_as_it_was() {
    let mut e = event();
    let before = e.clone();
    let refused = |r: Result<_, EditError>| r.unwrap_err();
    assert!(matches!(
        refused(fork_add(&mut e, "Plain", 1, vec![codes(&["50"])])),
        EditError::ForkTooFewBranches
    ));
    assert!(matches!(
        refused(fork_add(&mut e, "Plain", 1, vec![codes(&["50"]), vec![]])),
        EditError::ForkEmptyBranch
    ));
    assert!(matches!(
        refused(fork_add(
            &mut e,
            "Plain",
            1,
            vec![codes(&["50"]), codes(&["99"])]
        )),
        EditError::NotFound {
            what: "control",
            ..
        }
    ));
    assert!(matches!(
        refused(fork_add(
            &mut e,
            "Plain",
            5,
            vec![codes(&["50"]), codes(&["48"])]
        )),
        EditError::BadIndex { index: 5, .. }
    ));
    assert!(matches!(
        refused(fork_add(
            &mut e,
            "Nope",
            1,
            vec![codes(&["50"]), codes(&["48"])]
        )),
        EditError::NotFound { what: "course", .. }
    ));
    assert!(matches!(
        refused(branch_set(&mut e, "Plain", 0, 0, codes(&["50"]))),
        EditError::NotForked { .. }
    ));
    assert!(matches!(
        refused(split_remove(&mut e, "Plain", 0)),
        EditError::NotForked { .. }
    ));
    assert_eq!(e, before);
}

#[test]
fn shapes_core_does_not_verify_are_refused_with_its_reason() {
    let mut e = event();
    let before = e.clone();
    // A loop whose exit is the finish: no Purple Pen sample shows it.
    let r = loop_add(&mut e, "Plain", 4, codes(&["50"]));
    assert!(matches!(r, Err(EditError::Fork { .. })), "{r:?}");
    assert_eq!(e, before);
}

#[test]
fn split_and_branch_numbers_must_exist() {
    let mut e = event();
    fork_add(&mut e, "Plain", 1, vec![codes(&["50"]), codes(&["48"])]).unwrap();
    let before = e.clone();
    assert!(matches!(
        split_remove(&mut e, "Plain", 4),
        Err(EditError::NoSuchSplit { split: 4, .. })
    ));
    assert!(matches!(
        branch_set(&mut e, "Plain", 0, 2, codes(&["31"])),
        Err(EditError::NoSuchBranch { branch: 2, .. })
    ));
    assert_eq!(e, before);
}

#[test]
fn a_branch_with_a_fork_of_its_own_cannot_be_replaced() {
    let mut e = event();
    fork_add(
        &mut e,
        "Plain",
        1,
        vec![codes(&["50", "31"]), codes(&["48"])],
    )
    .unwrap();
    // A second fork behind the first control of the first branch.
    fork_add(&mut e, "Plain", 2, vec![codes(&["32"]), codes(&["33"])]).unwrap();
    let r = branch_set(&mut e, "Plain", 0, 0, codes(&["34"]));
    assert!(matches!(r, Err(EditError::ForkNested { .. })), "{r:?}");
}

#[test]
fn a_score_course_and_a_course_with_a_map_issue_point_are_refused() {
    let mut e = event();
    let course = e.courses.iter_mut().find(|c| c.name == "Plain").unwrap();
    course.map_issue = Some(freemapper_courseplan_model::IssueLead::new(ControlCode(
        "ISSUE1".to_owned(),
    )));
    let r = fork_add(&mut e, "Plain", 1, vec![codes(&["50"]), codes(&["48"])]);
    assert!(matches!(r, Err(EditError::ForkIssuePoint { .. })), "{r:?}");
}

#[test]
fn an_edited_course_is_written_and_reads_back_with_the_same_count() {
    let mut e = event();
    fork_add(&mut e, "Plain", 1, vec![codes(&["50"]), codes(&["48"])]).unwrap();
    fork_add(&mut e, "Plain", 4, vec![codes(&["31"]), codes(&["32"])]).unwrap();
    let file = bytes("variations.ppen");
    let map = frame_map(&file);
    // A new file, and a patch of the linked one.
    for base in [None, Some(file.as_slice())] {
        let target = Target {
            base,
            linked: true,
            map_path: "map.omap".to_owned(),
            lang: "en",
            delete: Deletions::default(),
        };
        let out = export_ppen(&e, &map, target).unwrap();
        let read = freemapper_course::read_ppen_with_variations(out.text.as_bytes())
            .unwrap()
            .1;
        assert!(read.refused.is_empty(), "{:?}", read.refused);
        let plain = read.courses.iter().find(|c| c.name == "Plain").unwrap();
        assert_eq!(plain.count(), 4, "{base:?}");
    }
}
