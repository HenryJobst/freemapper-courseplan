// SPDX-License-Identifier: AGPL-3.0-or-later

//! Courses with forks and loops (ADR 0138): read from Purple Pen's `variations.ppen`.

mod common;

use common::{bytes, frame_map, valid_event};
use freemapper_courseplan::ppen_import::{ImportNote, import_ppen};
use freemapper_courseplan_model::CourseKind;

#[test]
fn forks_and_loops_are_imported_as_forked_courses() {
    let file = bytes("variations.ppen");
    let got = import_ppen(&file, &frame_map(&file)).unwrap();
    valid_event(&got);
    let count = |name: &str| match &got.courses.iter().find(|c| c.name == name).unwrap().kind {
        CourseKind::Forked { variations, .. } => *variations,
        other => panic!("{name}: {other:?}"),
    };
    assert_eq!(count("Course 1"), 37);
    assert_eq!(count("SimpleForks"), 4);
    // Nothing is skipped any more.
    assert!(
        !got.notes.iter().any(|n| matches!(
            n,
            ImportNote::Skipped {
                why: "variations",
                ..
            }
        )),
        "{:?}",
        got.notes
    );
}

pub mod export {
    use super::*;
    use freemapper_courseplan::ppen_export::{Deletions, Target, export_ppen};

    pub fn target_for(base: &[u8]) -> Target<'_> {
        target(Some(base), true)
    }

    fn target(base: Option<&[u8]>, linked: bool) -> Target<'_> {
        Target {
            base,
            linked,
            map_path: "map.omap".to_owned(),
            lang: "en",
            delete: Deletions::default(),
        }
    }

    #[test]
    fn the_linked_file_keeps_its_forked_courses() {
        let file = bytes("variations.ppen");
        let map = frame_map(&file);
        let event = valid_event(&import_ppen(&file, &map).unwrap());
        let out = export_ppen(&event, &map, target(Some(&file), true)).unwrap();
        let read = freemapper_course::read_ppen_with_variations(out.text.as_bytes())
            .unwrap()
            .1;
        let counts: Vec<u64> = read.courses.iter().map(|c| c.count()).collect();
        assert_eq!(counts, [37, 4], "{:?}", read.refused);
    }

    #[test]
    fn an_unchanged_export_onto_the_linked_file_gives_the_file_back() {
        let file = bytes("variations.ppen");
        let map = frame_map(&file);
        let event = valid_event(&import_ppen(&file, &map).unwrap());
        let out = export_ppen(&event, &map, target(Some(&file), true)).unwrap();
        // The export normalises the appearance element (`blend-style`), which has nothing to do with forks.
        let without_appearance = |t: &str| {
            t.lines()
                .filter(|l| !l.contains("course-appearance"))
                .collect::<Vec<_>>()
                .join("\n")
        };
        assert_eq!(
            without_appearance(&out.text),
            without_appearance(&String::from_utf8(file).unwrap())
        );
        assert!(
            !out.notes
                .iter()
                .any(|n| format!("{n:?}").contains("CourseSkipped")),
            "{:?}",
            out.notes
        );
    }

    #[test]
    fn a_new_file_writes_them_and_reads_back_the_same_variations() {
        let file = bytes("variations.ppen");
        let map = frame_map(&file);
        let event = valid_event(&import_ppen(&file, &map).unwrap());
        let out = export_ppen(&event, &map, target(None, true)).unwrap();
        assert!(
            !out.notes
                .iter()
                .any(|n| format!("{n:?}").contains("CourseSkipped")),
            "{:?}",
            out.notes
        );
        let read = freemapper_course::read_ppen_with_variations(out.text.as_bytes())
            .unwrap()
            .1;
        assert!(read.refused.is_empty(), "{:?}", read.refused);
        let counts: Vec<u64> = read.courses.iter().map(|c| c.count()).collect();
        assert_eq!(counts, [37, 4]);
        // The ids of the written courses come back for the project.
        assert_eq!(out.ids.courses.len(), 2);
    }
}

mod sync {
    use super::*;
    use freemapper_courseplan::map::MapKind;
    use freemapper_courseplan::ppen_export::export_ppen;
    use freemapper_courseplan::sync::{SyncInput, SyncPlan, sync_ppen};

    #[test]
    fn a_file_with_forks_syncs_with_itself_without_a_change() {
        let file = bytes("variations.ppen");
        let map = frame_map(&file);
        let project = valid_event(&import_ppen(&file, &map).unwrap());
        let plan = sync_ppen(SyncInput {
            project: &project,
            base: Some(&file),
            theirs: &file,
            map: &map,
            kind: MapKind::Sprint,
            take: &[],
            base_note: None,
        })
        .unwrap();
        let SyncPlan::Ready {
            project: merged,
            ppen,
            report,
            ..
        } = plan
        else {
            panic!("conflicts");
        };
        assert!(report.changes.is_empty(), "{:?}", report.changes);
        // Whatever the writer normalises, the forks stay in the file.
        if let Some(text) = ppen {
            let read = freemapper_course::read_ppen_with_variations(text.as_bytes())
                .unwrap()
                .1;
            let counts: Vec<u64> = read.courses.iter().map(|c| c.count()).collect();
            assert_eq!(counts, [37, 4]);
        }
        let forked = |e: &freemapper_courseplan_model::Event| {
            e.courses
                .iter()
                .filter(|c| matches!(c.kind, CourseKind::Forked { .. }))
                .count()
        };
        assert_eq!(forked(&merged), 2);
    }

    use freemapper_courseplan::sync::SyncChange;
    use freemapper_courseplan_model::{ControlCode, ControlKind, Event};

    /// The project with the control of one inner node of `SimpleForks` changed to another control: the
    /// shape of the graph stays, so core accepts it.
    fn edited(project: &Event) -> (Event, String, String) {
        let mut event = project.clone();
        let other: Vec<String> = event
            .controls
            .iter()
            .filter(|c| c.kind == ControlKind::Control)
            .map(|c| c.code.0.clone())
            .collect();
        let course = event
            .courses
            .iter_mut()
            .find(|c| c.name == "SimpleForks")
            .unwrap();
        let CourseKind::Forked { nodes, .. } = &mut course.kind else {
            panic!()
        };
        let node = nodes
            .iter_mut()
            .find(|n| other.contains(&n.control.0))
            .unwrap();
        let from = node.control.0.clone();
        let to = other.iter().find(|c| **c != from).unwrap().clone();
        node.control = ControlCode(to.clone());
        (event, from, to)
    }

    fn graph_codes(event: &Event) -> Vec<String> {
        let course = event
            .courses
            .iter()
            .find(|c| c.name == "SimpleForks")
            .unwrap();
        let CourseKind::Forked { nodes, .. } = &course.kind else {
            panic!()
        };
        nodes.iter().map(|n| n.control.0.clone()).collect()
    }

    fn run(
        project: &Event,
        base: &[u8],
        theirs: &[u8],
    ) -> (Event, Option<String>, Vec<SyncChange>) {
        let map = frame_map(base);
        let plan = sync_ppen(SyncInput {
            project,
            base: Some(base),
            theirs,
            map: &map,
            kind: MapKind::Sprint,
            take: &[],
            base_note: None,
        })
        .unwrap();
        let SyncPlan::Ready {
            project,
            ppen,
            report,
            ..
        } = plan
        else {
            panic!("conflicts");
        };
        (project, ppen, report.changes)
    }

    #[test]
    fn a_graph_the_project_changed_is_written_into_the_file() {
        let file = bytes("variations.ppen");
        let map = frame_map(&file);
        let original = valid_event(&import_ppen(&file, &map).unwrap());
        let (project, _, _) = edited(&original);
        let (merged, ppen, changes) = run(&project, &file, &file);
        assert_eq!(graph_codes(&merged), graph_codes(&project));
        assert!(
            changes.iter().any(|c| c.key.ends_with("/graph")),
            "{changes:?}"
        );
        let text = ppen.expect("the file changes");
        let read = freemapper_course::read_ppen_with_variations(text.as_bytes())
            .unwrap()
            .1;
        let simple = read
            .courses
            .iter()
            .find(|c| c.name == "SimpleForks")
            .unwrap();
        let codes: Vec<String> = simple
            .nodes()
            .iter()
            .map(|n| n.stop.control.clone())
            .collect();
        assert_eq!(codes, graph_codes(&project));
    }

    #[test]
    fn a_graph_purple_pen_changed_comes_into_the_project() {
        let file = bytes("variations.ppen");
        let map = frame_map(&file);
        let original = valid_event(&import_ppen(&file, &map).unwrap());
        let (changed, _, _) = edited(&original);
        let theirs = export_ppen(&changed, &map, super::export::target_for(&file)).unwrap();
        let (merged, _, changes) = run(&original, &file, theirs.text.as_bytes());
        assert_eq!(graph_codes(&merged), graph_codes(&changed));
        assert!(
            changes.iter().any(|c| c.key.ends_with("/graph")),
            "{changes:?}"
        );
    }

    #[test]
    fn a_graph_both_sides_changed_differently_is_a_conflict() {
        let file = bytes("variations.ppen");
        let map = frame_map(&file);
        let original = valid_event(&import_ppen(&file, &map).unwrap());
        let (changed, _, _) = edited(&original);
        let theirs = export_ppen(&changed, &map, super::export::target_for(&file)).unwrap();
        // The project's own change goes to the other control.
        let mut project = original.clone();
        let CourseKind::Forked { nodes, .. } = &mut project
            .courses
            .iter_mut()
            .find(|c| c.name == "SimpleForks")
            .unwrap()
            .kind
        else {
            panic!()
        };
        let used: Vec<String> = [graph_codes(&changed), graph_codes(&original)].concat();
        let spare = original
            .controls
            .iter()
            .map(|c| c.code.0.clone())
            .find(|c| !used.contains(c) && c.chars().all(|ch| ch.is_ascii_digit()))
            .expect("a spare control");
        let node = nodes
            .iter_mut()
            .find(|n| n.control.0.chars().all(|c| c.is_ascii_digit()))
            .unwrap();
        node.control = ControlCode(spare);
        let plan = sync_ppen(SyncInput {
            project: &project,
            base: Some(&file),
            theirs: theirs.text.as_bytes(),
            map: &map,
            kind: MapKind::Sprint,
            take: &[],
            base_note: None,
        })
        .unwrap();
        assert!(matches!(plan, SyncPlan::Conflicts(_)));
    }
}
