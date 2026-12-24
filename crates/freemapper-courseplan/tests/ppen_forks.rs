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

mod export {
    use super::*;
    use freemapper_courseplan::ppen_export::{Deletions, Target, export_ppen};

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
    fn a_new_file_leaves_them_out_and_says_so() {
        let file = bytes("variations.ppen");
        let map = frame_map(&file);
        let event = valid_event(&import_ppen(&file, &map).unwrap());
        let out = export_ppen(&event, &map, target(None, true)).unwrap();
        let skipped = out
            .notes
            .iter()
            .filter(|n| format!("{n:?}").contains("CourseSkipped"))
            .count();
        assert_eq!(skipped, 2, "{:?}", out.notes);
        assert_eq!(out.courses, 0);
    }
}

mod sync {
    use super::*;
    use freemapper_courseplan::map::MapKind;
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
}
