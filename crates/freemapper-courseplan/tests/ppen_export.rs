// SPDX-License-Identifier: AGPL-3.0-or-later

//! Exports projects to Purple Pen events (`.ppen`): onto the three test events of `tests/fixtures/ppen`
//! they were imported from (fitted against frame maps, see `common`), and from scratch for the Lübeck
//! example.

mod common;

use std::path::{Path, PathBuf};

use common::{FIXTURES, bytes, course_data_with_decimals, frame_map, valid_event};
use freemapper_course::{KeptObject, RawEvent, read_ppen};
use freemapper_courseplan::map::map_kind;
use freemapper_courseplan::omap::MapDocument;
use freemapper_courseplan::omap::read::read_map_file;
use freemapper_courseplan::ppen_course_data::adopt_course_data;
use freemapper_courseplan::ppen_export::{
    Deletions, ExportNote, PpenExport, PpenExportError, Target, export_ppen, store_ids,
};
use freemapper_courseplan::ppen_import::import_ppen;
use freemapper_courseplan_model::{
    CircleGap, Control, ControlCode, ControlDescription, ControlKind, Course, CourseControl,
    CourseKind, Event, FlagKind, FlagPart, IssueAt, LegGap, LineAppearance, LineKind, MapPoint,
    NumberPlacement, ProjectFile, SpecialColor, SpecialObject, TextStyle,
};

fn target(base: Option<&[u8]>, linked: bool) -> Target<'_> {
    Target {
        base,
        linked,
        map_path: "map.omap".to_owned(),
        lang: "en",
        delete: Deletions::default(),
    }
}

/// A fixture imported onto its frame map, as a project.
fn imported(name: &str) -> (Vec<u8>, MapDocument, Event) {
    let file = bytes(name);
    let map = frame_map(&file);
    let import = import_ppen(&file, &map).unwrap_or_else(|e| panic!("{name}: {e}"));
    let event = valid_event(&import);
    (file, map, event)
}

fn export(event: &Event, map: &MapDocument, base: &[u8], linked: bool) -> PpenExport {
    export_ppen(event, map, target(Some(base), linked)).unwrap_or_else(|e| panic!("{e}"))
}

fn read(text: &str) -> RawEvent {
    read_ppen(text.as_bytes()).unwrap()
}

fn ccs(course: &mut Course) -> &mut Vec<CourseControl> {
    match &mut course.kind {
        CourseKind::Individual { controls } => controls,
        other => panic!("{other:?}"),
    }
}

fn course_mut<'a>(event: &'a mut Event, name: &str) -> &'a mut Course {
    event.courses.iter_mut().find(|c| c.name == name).unwrap()
}

/// The lines of `a` that differ from `b`, which must have as many.
fn changed_lines(a: &str, b: &str) -> Vec<String> {
    let (a, b): (Vec<&str>, Vec<&str>) = (a.split('\n').collect(), b.split('\n').collect());
    assert_eq!(a.len(), b.len(), "{}", b.join("\n"));
    a.iter()
        .zip(&b)
        .filter(|(x, y)| x != y)
        .map(|(_, y)| y.to_string())
        .collect()
}

#[test]
fn import_then_export_onto_the_same_file_is_byte_identical() {
    for name in FIXTURES {
        let (file, map, event) = imported(name);
        for linked in [true, false] {
            let out = export(&event, &map, &file, linked);
            assert_eq!(
                out.text.as_bytes(),
                file.as_slice(),
                "{name}, linked {linked}"
            );
            assert_eq!(out.courses, event.courses.len(), "{name}");
        }
    }
}

#[test]
fn the_ids_of_the_base_are_returned() {
    let (file, map, event) = imported("lincoln-park.ppen");
    let out = export(&event, &map, &file, true);
    assert_eq!(
        out.ids.controls,
        vec![(ControlCode("31".into()), 2), (ControlCode("32".into()), 3)]
    );
    assert_eq!(out.ids.courses, vec![("Short".to_owned(), 1)]);
    assert_eq!(
        out.ids.specials,
        vec![("STA1".to_owned(), 1), ("FIN1".to_owned(), 5)]
    );
}

#[test]
fn moved_control_changes_only_that_control() {
    for (name, code) in [
        ("lincoln-park.ppen", "31"),
        ("overlapper.ppen", "38"),
        ("sampleevent8.ppen", "41"),
    ] {
        let (file, map, mut event) = imported(name);
        let c = event
            .controls
            .iter_mut()
            .find(|c| c.code.0 == code)
            .unwrap();
        c.map_mm.x += 1.0;
        for linked in [true, false] {
            let out = export(&event, &map, &file, linked);
            let text = String::from_utf8(file.clone()).unwrap();
            assert_eq!(
                changed_lines(&text, &out.text).len(),
                1,
                "{name}: {}",
                out.text
            );
            let base = read(&text);
            let mut back = read(&out.text);
            let was = base.controls.iter().find(|c| c.code == code).unwrap();
            let now = back.controls.iter_mut().find(|c| c.code == code).unwrap();
            let (p, q) = (was.position.unwrap(), now.position.unwrap());
            assert!((q.x_mm - (p.x_mm + 1.0)).abs() < 0.001, "{name}: {q:?}");
            assert_eq!(q.y_mm as f32, p.y_mm as f32, "{name}");
            now.position = was.position;
            assert_eq!(back, base, "{name}");
        }
    }
}

#[test]
fn changed_course_keeps_what_the_project_does_not_hold() {
    // Lincoln Park: circle gaps, a leg gap and the course's own print scale; sampleevent8: a map
    // exchange control in the course, a map exchange and a map flip at controls, number offsets.
    for (name, course) in [
        ("lincoln-park.ppen", "Short"),
        ("sampleevent8.ppen", "Exchanges"),
        ("overlapper.ppen", "Course 1"),
    ] {
        let (file, map, mut event) = imported(name);
        course_mut(&mut event, course).climb_m = Some(20);
        let out = export(&event, &map, &file, false);
        let text = String::from_utf8(file).unwrap();
        let mut base = read(&text);
        let back = read(&out.text);
        base.courses
            .iter_mut()
            .find(|c| c.name == course)
            .unwrap()
            .climb_m = Some(20.0);
        assert_eq!(back, base, "{name}");
    }
}

#[test]
fn changed_course_keeps_load_hiding_and_first_number_of_the_base() {
    // A changed course keeps the three values, which the import took over, as the base file has them.
    let text = String::from_utf8(bytes("lincoln-park.ppen"))
        .unwrap()
        .replace(
            r#"<first course-control="1" />"#,
            r#"<first course-control="1" control-number="5" />"#,
        )
        .replace(
            r#"<options print-scale="5000" description-kind="symbols" />"#,
            r#"<options print-scale="5000" description-kind="symbols" load="40" hide-from-reports="true" />"#,
        );
    let file = text.into_bytes();
    let map = frame_map(&file);
    let mut event = valid_event(&import_ppen(&file, &map).unwrap());
    course_mut(&mut event, "Short").climb_m = Some(20);
    let out = export(&event, &map, &file, false);
    let back = read(&out.text);
    let short = back.courses.iter().find(|c| c.name == "Short").unwrap();
    assert_eq!(short.first_control_number, 5);
    assert_eq!(short.load, Some(40));
    assert!(short.hide_from_reports);
}

#[test]
fn changed_description_keeps_column_f_text() {
    // Control 53 of sampleevent8 has the text "2" in column F.
    let (file, map, mut event) = imported("sampleevent8.ppen");
    let c = event
        .controls
        .iter_mut()
        .find(|c| c.code.0 == "53")
        .unwrap();
    c.description.h = None;
    let out = export(&event, &map, &file, true);
    let back = read(&out.text);
    let d = back
        .controls
        .iter()
        .find(|c| c.code == "53")
        .unwrap()
        .description
        .clone()
        .unwrap();
    assert_eq!(d.column_f_text.as_deref(), Some("2"));
    assert_eq!(d.columns[5], None);
    assert_eq!(d.standard, "2018");
}

#[test]
fn the_bend_goes_to_box_g_in_a_2004_file() {
    // Lincoln Park states no description standard, which is 2004; 2004 has the bend in box G.
    let (file, map, mut event) = imported("lincoln-park.ppen");
    let c = event
        .controls
        .iter_mut()
        .find(|c| c.code.0 == "31")
        .unwrap();
    c.description.f = Some("11.1".to_owned());
    let out = export(&event, &map, &file, true);
    let d = read(&out.text)
        .controls
        .into_iter()
        .find(|c| c.code == "31")
        .unwrap()
        .description
        .unwrap();
    assert_eq!(d.standard, "2004");
    assert_eq!(
        (d.columns[3].as_deref(), d.columns[4].as_deref()),
        (None, Some("11.7"))
    );
    let back = import_ppen(out.text.as_bytes(), &map).unwrap();
    let c = back.controls.iter().find(|c| c.code.0 == "31").unwrap();
    assert_eq!(c.description.f.as_deref(), Some("11.1"));
}

#[test]
fn changed_number_rewrites_only_its_offset() {
    // Control 38 is numbered by Course 1 only, centrally.
    let (file, map, mut event) = imported("overlapper.ppen");
    let c = event
        .controls
        .iter_mut()
        .find(|c| c.code.0 == "38")
        .unwrap();
    let p = c.number.as_mut().unwrap();
    p.direction = (p.direction + 90.0) % 360.0;
    let out = export(&event, &map, &file, true);
    let text = String::from_utf8(file).unwrap();
    let mut base = read(&text);
    let back = read(&out.text);
    let course = |ev: &RawEvent| -> usize {
        ev.courses
            .iter()
            .position(|c| c.name == "Course 1")
            .unwrap()
    };
    let (i, j) = (course(&base), course(&back));
    let at = base.courses[i]
        .stops
        .iter()
        .position(|s| s.control == "38")
        .unwrap();
    assert_ne!(
        back.courses[j].stops[at].number_text_at,
        base.courses[i].stops[at].number_text_at
    );
    base.courses[i].stops[at].number_text_at = back.courses[j].stops[at].number_text_at;
    assert_eq!(back, base);
    // The new placement comes back from the file.
    let again = import_ppen(out.text.as_bytes(), &map).unwrap();
    let c38 = again.controls.iter().find(|c| c.code.0 == "38").unwrap();
    let want = event.controls.iter().find(|c| c.code.0 == "38").unwrap();
    let (x, y) = (c38.number.clone().unwrap(), want.number.clone().unwrap());
    assert!(
        (x.direction - y.direction).abs() <= 0.01 + 1e-9,
        "{x:?} {y:?}"
    );
    assert!((x.gap_mm - y.gap_mm).abs() <= 0.01 + 1e-9, "{x:?} {y:?}");
}

#[test]
fn course_without_print_scale_keeps_purple_pens_default() {
    // Without a print scale Purple Pen prints at 1:15000; the import leaves the planned print scale
    // empty, which the project reads as the map scale. A changed course keeps the file's meaning.
    let text = String::from_utf8(bytes("lincoln-park.ppen")).unwrap();
    let file = text.replace(
        "    <options print-scale=\"5000\" description-kind=\"symbols\" />\r\n",
        "",
    );
    assert_ne!(file, text);
    let map = frame_map(file.as_bytes());
    let import = import_ppen(file.as_bytes(), &map).unwrap();
    let mut event = valid_event(&import);
    assert_eq!(event.courses[0].planned_print_scale, None);
    event.courses[0].climb_m = Some(10);
    let out = export(&event, &map, file.as_bytes(), true);
    let (was, now) = (&read(&file).courses[0], &read(&out.text).courses[0]);
    assert_eq!(now.print_scale_hint.unwrap_or(15000), 15000);
    assert_eq!(now.course_obj_ratio, was.course_obj_ratio);
    assert_eq!(now.climb_m, Some(10.0));
}

#[test]
fn removed_stop_rewrites_only_its_course() {
    let (file, map, mut event) = imported("overlapper.ppen");
    let removed = ccs(course_mut(&mut event, "Course 1")).remove(2).code.0;
    let out = export(&event, &map, &file, true);
    let text = String::from_utf8(file).unwrap();
    let base = read(&text);
    let back = read(&out.text);
    let stops = |ev: &RawEvent| -> Vec<String> {
        let c = ev.courses.iter().find(|c| c.name == "Course 1").unwrap();
        c.stops.iter().map(|s| s.control.clone()).collect()
    };
    let mut expected = stops(&base);
    let at = expected.iter().position(|c| *c == removed).unwrap();
    expected.remove(at);
    assert_eq!(stops(&back), expected);
    // The control stays; only explicit deletions delete.
    assert!(back.controls.iter().any(|c| c.code == removed));
    for name in ["Course 2", "Score"] {
        let a = base.courses.iter().find(|c| c.name == name);
        let b = back.courses.iter().find(|c| c.name == name);
        assert_eq!(a, b, "{name}");
    }
    assert_eq!(
        out.text.matches("<course-control id=").count(),
        text.matches("<course-control id=").count() - 1
    );
}

#[test]
fn deleted_control_is_kept_and_reported() {
    let (file, map, mut event) = imported("overlapper.ppen");
    let course2: Vec<String> = match &event.courses[1].kind {
        CourseKind::Individual { controls } => controls.iter().map(|c| c.code.0.clone()).collect(),
        other => panic!("{other:?}"),
    };
    let on_score: Vec<String> = match &course_mut(&mut event, "Score").kind {
        CourseKind::Score { controls, .. } => controls.iter().map(|c| c.code.0.clone()).collect(),
        other => panic!("{other:?}"),
    };
    let course1 = ccs(course_mut(&mut event, "Course 1"));
    let at = course1
        .iter()
        .position(|c| !course2.contains(&c.code.0) && !on_score.contains(&c.code.0))
        .unwrap();
    let code = course1.remove(at).code.0;
    event.controls.retain(|c| c.code.0 != code);
    let out = export(&event, &map, &file, true);
    assert!(read(&out.text).controls.iter().any(|c| c.code == code));
    assert!(
        out.notes.iter().any(
            |n| matches!(n, ExportNote::Kept(KeptObject::Control { code: c, .. }) if *c == code)
        ),
        "{:?}",
        out.notes
    );
}

#[test]
fn kept_objects_are_reported() {
    let (file, map, mut event) = imported("overlapper.ppen");
    event.courses.retain(|c| c.name != "Score");
    let out = export(&event, &map, &file, true);
    assert!(
        out.notes.contains(&ExportNote::Kept(KeptObject::Course {
            id: 3,
            name: "Score".to_owned()
        })),
        "{:?}",
        out.notes
    );
}

#[test]
fn hostile_and_foreign_bases_are_refused_or_kept() {
    let (file, map, event) = imported("lincoln-park.ppen");
    // Not a .ppen at all.
    assert!(matches!(
        export_ppen(&event, &map, target(Some(b"not a course file"), true)),
        Err(PpenExportError::Base(_))
    ));
    // A Purple Pen version the writer does not know.
    let text = String::from_utf8(file.clone()).unwrap();
    let newer = text.replace(
        "<course-scribe-event>",
        "<course-scribe-event version=\"9\">",
    );
    assert!(export_ppen(&event, &map, target(Some(newer.as_bytes()), true)).is_err());
    // An entity bomb.
    let bomb =
        "<!DOCTYPE x [<!ENTITY a \"aaaaaaaaaa\">]><course-scribe-event>&a;</course-scribe-event>";
    assert!(export_ppen(&event, &map, target(Some(bomb.as_bytes()), true)).is_err());
    // The event of another map (1:10000 against this 1:5000 map).
    let other = bytes("overlapper.ppen");
    assert!(matches!(
        export_ppen(&event, &map, target(Some(&other), false)),
        Err(PpenExportError::Base(_))
    ));
    // A file of the same map whose controls have other codes: nothing of it is taken over, all of it
    // is kept.
    let foreign = text
        .replace("<code>31</code>", "<code>91</code>")
        .replace("<code>32</code>", "<code>92</code>");
    let out = export(&event, &map, foreign.as_bytes(), false);
    let back = read(&out.text);
    let codes: Vec<&str> = back.controls.iter().map(|c| c.code.as_str()).collect();
    for code in ["31", "32", "91", "92"] {
        assert!(codes.contains(&code), "{code} in {codes:?}");
    }
    for code in ["91", "92"] {
        assert!(out.notes.iter().any(
            |n| matches!(n, ExportNote::Kept(KeptObject::Control { code: c, .. }) if c == code)
        ));
    }
}

// ---- from scratch: the Lübeck example ----

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The Lübeck example with what the example lacks: bends, a taped leg, a planned print scale on the
/// second course, a course-control placement next to central ones, and special objects.
fn luebeck() -> (Event, MapDocument) {
    let path = repo_root().join("tests/fixtures/luebeck-sprint/luebeck-sprint.courseplan.toml");
    let mut event = ProjectFile::load(&path).unwrap().event;
    let map = read_map_file(&path.parent().unwrap().join(&event.sources.map)).unwrap();
    let a = &mut event.courses[0];
    a.start_bends = vec![MapPoint { x: -80.0, y: -5.0 }];
    let controls = ccs(a);
    controls[1].bends = vec![
        MapPoint {
            x: -49.5,
            y: -30.25,
        },
        MapPoint { x: -40.0, y: -50.0 },
    ];
    controls[3].taped = true;
    let mut b = event.courses[0].clone();
    b.name = "B".to_owned();
    b.planned_print_scale = Some(5000);
    b.climb_m = None;
    let controls = ccs(&mut b);
    controls.truncate(3);
    controls[1].number = None;
    event.courses.push(b);
    let c32 = event
        .controls
        .iter_mut()
        .find(|c| c.code.0 == "32")
        .unwrap();
    c32.number = Some(NumberPlacement {
        direction: 45.0,
        gap_mm: 0.8,
    });
    c32.description.d = Some("5.2".to_owned());
    event.controls.push(Control {
        issue_at: Default::default(),
        punch: None,
        code: ControlCode("CP".to_owned()),
        kind: ControlKind::CrossingPoint,
        map_mm: MapPoint { x: -60.0, y: 20.0 },
        description: Default::default(),
        number: None,
        ppen_id: None,
        sheet: Default::default(),
    });
    ccs(&mut event.courses[0]).insert(
        4,
        CourseControl {
            exchange: false,
            flip: false,
            circle_gaps: Vec::new(),
            leg_gaps: Vec::new(),
            code: ControlCode("CP".to_owned()),
            number: None,
            bends: vec![],
            taped: false,
            flag_part: None,
            sheet_after: None,
            sheet_before: None,
        },
    );
    event.specials.extend([
        SpecialObject::Water {
            id: "W1".to_owned(),
            ppen_id: None,
            map_mm: MapPoint { x: -30.0, y: 0.0 },
            courses: vec![],
        },
        SpecialObject::ForbiddenRoute {
            id: "X1".to_owned(),
            ppen_id: None,
            points: vec![MapPoint { x: -20.0, y: -20.0 }],
            courses: vec!["B".to_owned()],
        },
        SpecialObject::OutOfBoundsArea {
            id: "OOB1".to_owned(),
            ppen_id: None,
            polygon: vec![
                MapPoint { x: -10.0, y: -10.0 },
                MapPoint { x: -5.0, y: -10.0 },
                MapPoint { x: -5.0, y: -5.0 },
            ],
            courses: vec![],
        },
    ]);
    assert_eq!(freemapper_courseplan_model::validate(&event), vec![]);
    (event, map)
}

fn near(a: &MapPoint, b: &MapPoint, what: &str) {
    assert!(
        (a.x - b.x).abs() <= 0.001 && (a.y - b.y).abs() <= 0.001,
        "{what}: {a:?} against {b:?}"
    );
}

fn near_path(a: &[MapPoint], b: &[MapPoint], what: &str) {
    assert_eq!(a.len(), b.len(), "{what}");
    for (p, q) in a.iter().zip(b) {
        near(p, q, what);
    }
}

/// The position of a start or finish.
fn special_at<'a>(event: &'a Event, id: &str) -> &'a MapPoint {
    match event.specials.iter().find(|s| s.id() == id).unwrap() {
        SpecialObject::Start { map_mm, .. } | SpecialObject::Finish { map_mm, .. } => map_mm,
        other => panic!("{other:?}"),
    }
}

/// The placement each stop of `course` shows: the course control's own, else the control's.
fn numbers(event: &Event, course: &Course) -> Vec<Option<NumberPlacement>> {
    match &course.kind {
        CourseKind::Individual { controls } => controls
            .iter()
            .map(|cc| {
                let c = event.controls.iter().find(|c| c.code == cc.code).unwrap();
                match c.kind {
                    ControlKind::Control => cc.number.clone().or(c.number.clone()),
                    _ => None,
                }
            })
            .collect(),
        other => panic!("{other:?}"),
    }
}

#[test]
fn export_from_scratch_reads_back() {
    let (event, map) = luebeck();
    let out = export_ppen(&event, &map, target(None, true)).unwrap();
    assert_eq!(out.courses, 2);
    // Purple Pen stores no code for starts, finishes and crossing points; that is expected and not noted.
    assert!(
        !out.notes
            .iter()
            .any(|n| matches!(n, ExportNote::CodeNotStored { .. })),
        "{:?}",
        out.notes
    );
    let back = import_ppen(out.text.as_bytes(), &map).unwrap();
    let back = valid_event(&back);

    assert_eq!(back.controls.len(), event.controls.len());
    for c in &event.controls {
        let b = back
            .controls
            .iter()
            .find(|b| b.code.0 == rename(&c.code.0))
            .unwrap_or_else(|| {
                panic!(
                    "{} in {:?}",
                    c.code.0,
                    back.controls
                        .iter()
                        .map(|c| (&c.code.0, c.kind))
                        .collect::<Vec<_>>()
                )
            });
        assert_eq!(b.kind, c.kind, "{}", c.code.0);
        near(&b.map_mm, &c.map_mm, &c.code.0);
        if c.kind == ControlKind::CrossingPoint && c.description == Default::default() {
            // The writer gives a crossing point without a symbol Purple Pen's own default (13.3),
            // which the import reads as the 2024 instruction row 15.3.
            assert_eq!(b.description.c.as_deref(), Some("15.3"), "{}", c.code.0);
        } else {
            assert_eq!(b.description, c.description, "{}", c.code.0);
        }
    }
    fn rename(id: &str) -> &str {
        match id {
            "S1" => "STA1",
            "F1" => "FIN1",
            "CP" => "CROSS1",
            other => other,
        }
    }
    for id in ["S1", "F1"] {
        near(special_at(&back, rename(id)), special_at(&event, id), id);
    }
    assert_eq!(back.courses.len(), event.courses.len());
    for c in &event.courses {
        let b = back.courses.iter().find(|b| b.name == c.name).unwrap();
        assert_eq!(
            (b.start.as_str(), b.finish.as_str()),
            (rename(&c.start), rename(&c.finish))
        );
        near_path(&b.start_bends, &c.start_bends, &c.name);
        assert_eq!(b.start_taped, c.start_taped, "{}", c.name);
        assert_eq!(b.climb_m, c.climb_m, "{}", c.name);
        // A course without a planned print scale is printed at the map scale, which the file states.
        let scale = map.georef.scale_denominator;
        assert_eq!(
            b.planned_print_scale.unwrap_or(scale),
            c.planned_print_scale.unwrap_or(scale),
            "{}",
            c.name
        );
        let (CourseKind::Individual { controls: bs }, CourseKind::Individual { controls: cs }) =
            (&b.kind, &c.kind)
        else {
            panic!("individual courses");
        };
        assert_eq!(bs.len(), cs.len(), "{}", c.name);
        for (x, y) in bs.iter().zip(cs) {
            assert_eq!(x.code.0, rename(&y.code.0), "{}", c.name);
            near_path(&x.bends, &y.bends, &c.name);
            assert_eq!(x.taped, y.taped, "{} {}", c.name, y.code.0);
        }
        for (n, (x, y)) in numbers(&back, b)
            .into_iter()
            .zip(numbers(&event, c))
            .enumerate()
        {
            match (x, y) {
                (Some(x), Some(y)) => {
                    let what = format!("{} stop {n}", c.name);
                    let turn = (x.direction - y.direction + 540.0) % 360.0 - 180.0;
                    assert!(turn.abs() <= 0.01 + 1e-9, "{what}: {x:?} against {y:?}");
                    assert!(
                        (x.gap_mm - y.gap_mm).abs() <= 0.01 + 1e-9,
                        "{what}: {x:?} against {y:?}"
                    );
                }
                (x, y) => assert_eq!(x, y, "{} stop {n}", c.name),
            }
        }
    }

    let others = |e: &Event| -> Vec<SpecialObject> {
        e.specials
            .iter()
            .filter(|s| {
                !matches!(
                    s,
                    SpecialObject::Start { .. } | SpecialObject::Finish { .. }
                )
            })
            .cloned()
            .collect()
    };
    let (a, b) = (others(&event), others(&back));
    assert_eq!(a.len(), b.len(), "{b:?}");
    for (x, y) in a.iter().zip(&b) {
        assert_eq!(x.courses(), y.courses(), "{x:?}");
        match (x, y) {
            (SpecialObject::Water { map_mm: p, .. }, SpecialObject::Water { map_mm: q, .. }) => {
                near(p, q, "water")
            }
            (
                SpecialObject::ForbiddenRoute { points: p, .. },
                SpecialObject::ForbiddenRoute { points: q, .. },
            ) => near_path(p, q, "forbidden route"),
            (
                SpecialObject::OutOfBoundsArea { polygon: p, .. },
                SpecialObject::OutOfBoundsArea { polygon: q, .. },
            ) => near_path(p, q, "out of bounds"),
            other => panic!("{other:?}"),
        }
    }
}

#[test]
fn same_project_twice_same_bytes() {
    let (event, map) = luebeck();
    let one = export_ppen(&event, &map, target(None, true)).unwrap();
    let two = export_ppen(&event, &map, target(None, true)).unwrap();
    assert_eq!(one.text, two.text);
    assert_eq!(one.ids, two.ids);
    let (file, map, mut event) = imported("sampleevent8.ppen");
    course_mut(&mut event, "Exchanges").climb_m = Some(7);
    let one = export(&event, &map, &file, true);
    let two = export(&event, &map, &file, true);
    assert_eq!(one.text, two.text);
}

#[test]
fn exporting_onto_its_own_export_changes_nothing() {
    let (mut event, map) = luebeck();
    let first = export_ppen(&event, &map, target(None, true)).unwrap();
    // Before and after the assigned ids are written back into the project, as `export --ppen` does.
    let again = export(&event, &map, first.text.as_bytes(), true);
    assert_eq!(again.text, first.text);
    for (code, id) in &first.ids.controls {
        let c = event.controls.iter_mut().find(|c| c.code == *code).unwrap();
        c.ppen_id = Some(*id);
    }
    for (name, id) in &first.ids.courses {
        event
            .courses
            .iter_mut()
            .find(|c| c.name == *name)
            .unwrap()
            .ppen_id = Some(*id);
    }
    let again = export(&event, &map, first.text.as_bytes(), true);
    assert_eq!(again.text, first.text);
    assert_eq!(again.ids, first.ids);
}

#[test]
fn a_comment_with_a_multibyte_character_does_not_upset_the_patch() {
    // The example has no descriptions, so the patch takes the standard from the base file's element.
    let path = repo_root().join("tests/fixtures/luebeck-sprint/luebeck-sprint.courseplan.toml");
    let event = ProjectFile::load(&path).unwrap().event;
    let map = read_map_file(&path.parent().unwrap().join(&event.sources.map)).unwrap();
    let first = export_ppen(&event, &map, target(None, true)).unwrap();
    for comment in [
        "<!-- <standards description=\u{e9}> -->",
        "<!-- <standards description=\u{e4}\"x\"> -->",
    ] {
        let hostile = first.text.replacen(
            "<course-scribe-event",
            &format!("{comment}<course-scribe-event"),
            1,
        );
        assert_ne!(hostile, first.text);
        let out = export(&event, &map, hostile.as_bytes(), true);
        assert_eq!(out.text, hostile, "{comment}");
    }
}

#[test]
fn gaps_over_the_copy_limit_still_give_circle_gap_limit() {
    use freemapper_course::model::{MAX_POINTS_PER_PATH, MAX_TOTAL_POINTS};
    // Control 31 of Lincoln Park with the most circle gaps the reader takes at one control and scale.
    let text = String::from_utf8(bytes("lincoln-park.ppen")).unwrap();
    let many = vec!["1:2"; MAX_POINTS_PER_PATH].join(",");
    let hostile = text.replace(
        "<circle-gaps scale=\"5000\">224.4232:330.1188</circle-gaps>",
        &format!("<circle-gaps scale=\"5000\">{many}</circle-gaps>"),
    );
    assert_ne!(hostile, text);
    let map = frame_map(hostile.as_bytes());
    let import = import_ppen(hostile.as_bytes(), &map).unwrap();
    let mut event = valid_event(&import);
    // A course that visits 31 often enough that its stops would copy more gaps than the reader allows.
    let visits = MAX_TOTAL_POINTS / MAX_POINTS_PER_PATH + 1;
    let mut long = event.courses[0].clone();
    long.name = "Long".to_owned();
    let stops = ccs(&mut long);
    let template = stops[0].clone();
    stops.clear();
    for i in 0..2 * visits {
        let mut cc = template.clone();
        cc.code = ControlCode(if i % 2 == 0 { "31" } else { "32" }.to_owned());
        cc.bends.clear();
        // No gaps of its own: the stops copy the base file's.
        cc.circle_gaps.clear();
        cc.leg_gaps.clear();
        stops.push(cc);
    }
    event.courses.push(long);
    let got = export_ppen(&event, &map, target(Some(hostile.as_bytes()), false));
    assert!(
        matches!(got, Err(PpenExportError::CircleGapLimit { limit }) if limit == MAX_TOTAL_POINTS),
        "{got:?}"
    );
}

#[test]
fn a_pair_visited_twice_keeps_its_map_exchange_stop() {
    // Exchanges runs 47, map exchange 81, 71. The crafted file goes on 71, 47, 71, 77, so the pair 47 to
    // 71 comes twice: once through the map exchange (a stop of its own) and once straight.
    let text = String::from_utf8(bytes("sampleevent8.ppen")).unwrap();
    let old = "  <course-control id=\"307\" control=\"71\">\r\n    <next course-control=\"308\" />\r\n  </course-control>\r\n";
    let new = concat!(
        "  <course-control id=\"307\" control=\"71\">\r\n    <next course-control=\"317\" />\r\n  </course-control>\r\n",
        "  <course-control id=\"317\" control=\"47\">\r\n    <next course-control=\"318\" />\r\n  </course-control>\r\n",
        "  <course-control id=\"318\" control=\"71\">\r\n    <next course-control=\"308\" />\r\n  </course-control>\r\n",
    );
    assert!(text.contains(old));
    let file = text.replace(old, new);
    let map = frame_map(file.as_bytes());
    let import = import_ppen(file.as_bytes(), &map).unwrap();
    let mut event = valid_event(&import);
    let course = course_mut(&mut event, "Exchanges");
    let codes: Vec<&str> = match &course.kind {
        CourseKind::Individual { controls } => controls.iter().map(|c| c.code.0.as_str()).collect(),
        other => panic!("{other:?}"),
    };
    let at = codes
        .windows(5)
        .position(|w| w == ["47", "XCHG1", "71", "47", "71"]);
    assert!(at.is_some(), "{codes:?}");
    course.climb_m = Some(20);
    let out = export(&event, &map, file.as_bytes(), false);
    let mut base = read(&file);
    base.courses
        .iter_mut()
        .find(|c| c.name == "Exchanges")
        .unwrap()
        .climb_m = Some(20.0);
    assert_eq!(read(&out.text), base);
}

#[test]
fn unlinked_starts_finishes_and_crossing_points_pair_by_their_order() {
    use freemapper_course::ControlKind as PKind;
    // From scratch and without a link the project keeps S1, F1 and CP, while a re-import names them STA1,
    // FIN1 and CROSS1. Neither id nor name pairs them, so the k-th of each kind pairs with the k-th.
    let (mut event, map) = luebeck();
    for s in &mut event.specials {
        if let SpecialObject::Start { ppen_id, .. } | SpecialObject::Finish { ppen_id, .. } = s {
            *ppen_id = None;
        }
    }
    let first = export_ppen(&event, &map, target(None, false)).unwrap();
    let start = event
        .specials
        .iter_mut()
        .find_map(|s| match s {
            SpecialObject::Start { map_mm, .. } => Some(map_mm),
            _ => None,
        })
        .unwrap();
    start.x += 7.4;
    let moved_start = start.clone();
    let cp = event
        .controls
        .iter_mut()
        .find(|c| c.code.0 == "CP")
        .unwrap();
    cp.map_mm.y += 2.0;
    let moved_cp = cp.map_mm.clone();
    let out = export(&event, &map, first.text.as_bytes(), false);
    let back = read(&out.text);
    let of = |kind| -> Vec<_> { back.controls.iter().filter(|c| c.kind == kind).collect() };
    let starts = of(PKind::Start);
    assert_eq!(starts.len(), 1, "{}", out.text);
    let at = starts[0].position.unwrap();
    assert!((at.x_mm - moved_start.x).abs() < 0.001 && (at.y_mm + moved_start.y).abs() < 0.001);
    assert_eq!(of(PKind::Finish).len(), 1);
    let crossings = of(PKind::CrossingPoint);
    assert_eq!(crossings.len(), 1, "{}", out.text);
    let at = crossings[0].position.unwrap();
    assert!((at.x_mm - moved_cp.x).abs() < 0.001 && (at.y_mm + moved_cp.y).abs() < 0.001);
    assert!(
        !out.notes.iter().any(|n| matches!(n, ExportNote::Kept(_))),
        "{:?}",
        out.notes
    );
    // The ids come back under the project's names.
    assert!(
        out.ids.specials.iter().any(|(id, _)| id == "S1"),
        "{:?}",
        out.ids
    );
    assert!(
        out.ids.controls.iter().any(|(code, _)| code.0 == "CP"),
        "{:?}",
        out.ids
    );
    // Only the moved objects changed.
    let text = first.text.clone();
    assert_eq!(changed_lines(&text, &out.text).len(), 2, "{}", out.text);
}

// ---- the committed example and the round trip through our own reader ----

const EXAMPLE_PPEN: &str = "tests/fixtures/luebeck-sprint/luebeck-sprint.ppen";

/// The Lübeck example project as it is committed, with the map it names.
fn luebeck_example() -> (Event, MapDocument) {
    let path = repo_root().join("tests/fixtures/luebeck-sprint/luebeck-sprint.courseplan.toml");
    let event = ProjectFile::load(&path).unwrap().event;
    let map = read_map_file(&path.parent().unwrap().join(&event.sources.map)).unwrap();
    (event, map)
}

/// The export `export --ppen tests/fixtures/luebeck-sprint/luebeck-sprint.ppen` makes for a new file: no base,
/// the map named relative to the `.ppen`, English texts.
fn example_export() -> PpenExport {
    let (event, map) = luebeck_example();
    let target = Target {
        base: None,
        linked: true,
        map_path: "../maps/luebeck.omap".to_owned(),
        lang: "en",
        delete: Deletions::default(),
    };
    export_ppen(&event, &map, target).unwrap()
}

#[test]
fn courseplan_reads_its_own_export_twice() {
    let (original, map) = luebeck_example();
    let first = example_export();
    // Import the first export into a new project on the same map.
    let import = import_ppen(first.text.as_bytes(), &map).unwrap();
    let second = valid_event(&import);
    // Our own export is read back without notes about anything we wrote.
    assert_eq!(second.courses.len(), original.courses.len());
    for c in &original.controls {
        let name = match c.code.0.as_str() {
            "S1" => "STA1",
            "F1" => "FIN1",
            other => other,
        };
        let back = second
            .controls
            .iter()
            .find(|b| b.code.0 == name)
            .unwrap_or_else(|| panic!("{name}"));
        near(&back.map_mm, &c.map_mm, name);
    }
    for (a, b) in original.courses.iter().zip(&second.courses) {
        assert_eq!(a.name, b.name);
        let (x, y) = (numbers(&original, a), numbers(&second, b));
        assert_eq!(x.len(), y.len(), "{}", a.name);
        for (p, q) in x.iter().zip(&y) {
            match (p, q) {
                (None, None) => {}
                (Some(p), Some(q)) => {
                    assert!((p.direction - q.direction).abs() <= 0.01, "{}", a.name);
                    assert!((p.gap_mm - q.gap_mm).abs() <= 0.01, "{}", a.name);
                }
                other => panic!("{}: {other:?}", a.name),
            }
        }
    }
    // Export again onto the first file, linked: the same bytes, and reading them gives the same project.
    let again = export(&second, &map, first.text.as_bytes(), true);
    assert_eq!(again.text, first.text);
    let third = valid_event(&import_ppen(again.text.as_bytes(), &map).unwrap());
    assert_eq!(third.controls, second.controls);
    assert_eq!(third.courses, second.courses);
    assert_eq!(third.specials, second.specials);
}

#[test]
fn the_committed_example_ppen_is_the_current_export() {
    let text = example_export().text;
    let path = repo_root().join(EXAMPLE_PPEN);
    if std::env::var_os("UPDATE_SNAPSHOT").is_some() {
        std::fs::write(&path, &text).unwrap();
    }
    let committed = std::fs::read_to_string(&path).unwrap();
    assert!(
        text == committed,
        "{EXAMPLE_PPEN} is stale; rerun with UPDATE_SNAPSHOT=1"
    );
}

fn set_special_description(
    event: &mut Event,
    start: bool,
    d: freemapper_courseplan_model::ControlDescription,
) {
    for s in &mut event.specials {
        match s {
            SpecialObject::Start { description, .. } if start => *description = d.clone(),
            SpecialObject::Finish { description, .. } if !start => *description = d.clone(),
            _ => {}
        }
    }
}

#[test]
fn start_and_finish_descriptions_round_trip() {
    let (file, map, mut event) = imported("lincoln-park.ppen");
    let start = freemapper_courseplan_model::ControlDescription {
        d: Some("1.10".to_owned()),
        f_text: Some("5x5|3".to_owned()),
        ..Default::default()
    };
    set_special_description(&mut event, true, start.clone());
    for linked in [true, false] {
        let out = export(&event, &map, &file, linked);
        let back = import_ppen(out.text.as_bytes(), &map).unwrap();
        let got = |start_kind: bool| {
            back.specials
                .iter()
                .find(|s| matches!(s, SpecialObject::Start { .. }) == start_kind)
                .and_then(SpecialObject::description)
                .cloned()
                .unwrap()
        };
        assert_eq!(got(true), start, "linked {linked}");
        // The finish keeps the description it was imported with.
        let finish = event
            .specials
            .iter()
            .find(|s| matches!(s, SpecialObject::Finish { .. }))
            .and_then(SpecialObject::description)
            .unwrap();
        assert_eq!(&got(false), finish, "linked {linked}");
    }
}

#[test]
fn finish_keeps_column_c_only() {
    let (file, map, mut event) = imported("lincoln-park.ppen");
    let finish = freemapper_courseplan_model::ControlDescription {
        c: Some("16.1".to_owned()),
        e: Some("5.2".to_owned()),
        f_text: Some("text".to_owned()),
        ..Default::default()
    };
    set_special_description(&mut event, false, finish);
    let out = export(&event, &map, &file, true);
    let back = import_ppen(out.text.as_bytes(), &map).unwrap();
    let d = back
        .specials
        .iter()
        .find(|s| matches!(s, SpecialObject::Finish { .. }))
        .and_then(SpecialObject::description)
        .unwrap();
    assert_eq!(d.c.as_deref(), Some("16.1"));
    assert_eq!((&d.e, &d.f_text), (&None, &None), "{d:?}");
    assert!(
        out.notes
            .iter()
            .any(|n| matches!(n, ExportNote::SymbolWithoutPpenId { column: 'E', .. })),
        "{:?}",
        out.notes
    );
}

// ---- circle gaps and leg gaps ----

fn cg(start: f64, end: f64) -> CircleGap {
    CircleGap { start, end }
}

fn lg(from: f64, to: f64) -> LegGap {
    LegGap { from, to }
}

fn sorted(mut gaps: Vec<(f64, f64)>) -> Vec<(f64, f64)> {
    gaps.sort_by(|a, b| a.partial_cmp(b).unwrap());
    gaps
}

/// The file's gap angles at stop `stop` of the course `name` (stop 0 is the start).
fn file_circle_gaps_at(raw: &RawEvent, name: &str, stop: usize) -> Vec<(f64, f64)> {
    let course = raw.courses.iter().find(|c| c.name == name).unwrap();
    sorted(course.stops[stop].circle_gaps.clone())
}

/// The file's gaps of the leg that leaves stop `leg` of the course `name`.
fn file_leg_gaps_at(raw: &RawEvent, name: &str, leg: usize) -> Vec<(f64, f64)> {
    let course = raw.courses.iter().find(|c| c.name == name).unwrap();
    sorted(course.legs[leg].gaps.clone())
}

fn reimport(out: &PpenExport, map: &MapDocument) -> Event {
    valid_event(&import_ppen(out.text.as_bytes(), map).unwrap())
}

#[test]
fn project_circle_gaps_are_written() {
    let (mut event, map) = luebeck();
    ccs(&mut event.courses[0])[1].circle_gaps = vec![cg(29.88, 135.58), cg(330.0, 370.0)];
    let out = export_ppen(&event, &map, target(None, true)).unwrap();
    let raw = read(&out.text);
    // Stop 0 is the start, so the control with index 1 is stop 2.
    assert_eq!(
        file_circle_gaps_at(&raw, "A", 2),
        vec![(-10.0, 30.0), (224.42, 330.12)]
    );
    assert!(file_circle_gaps_at(&raw, "A", 1).is_empty());
    let back = reimport(&out, &map);
    assert_eq!(
        ccs(&mut course_mut(&mut back.clone(), "A").clone())[1].circle_gaps,
        vec![cg(29.88, 135.58), cg(330.0, 370.0)]
    );
}

#[test]
fn project_leg_gaps_are_written() {
    let (mut event, map) = luebeck();
    // Both courses run these legs, and Purple Pen keeps one leg per pair of controls.
    for course in &mut event.courses {
        course.start_leg_gaps = vec![lg(1.0, 2.5)];
        ccs(course)[1].leg_gaps = vec![lg(0.5, 1.5), lg(3.0, 4.0)];
    }
    let out = export_ppen(&event, &map, target(None, true)).unwrap();
    let raw = read(&out.text);
    assert_eq!(file_leg_gaps_at(&raw, "A", 0), vec![(1.0, 2.5)]);
    assert_eq!(file_leg_gaps_at(&raw, "A", 2), vec![(0.5, 1.5), (3.0, 4.0)]);
    assert!(file_leg_gaps_at(&raw, "A", 1).is_empty());
    let mut back = reimport(&out, &map);
    let a = course_mut(&mut back, "A");
    assert_eq!(a.start_leg_gaps, vec![lg(1.0, 2.5)]);
    assert_eq!(ccs(a)[1].leg_gaps, vec![lg(0.5, 1.5), lg(3.0, 4.0)]);
}

#[test]
fn finish_circle_gaps_are_written() {
    let (mut event, map) = luebeck();
    event.courses[0].finish_circle_gaps = vec![cg(330.0, 390.0)];
    let out = export_ppen(&event, &map, target(None, true)).unwrap();
    let raw = read(&out.text);
    let stops = raw
        .courses
        .iter()
        .find(|c| c.name == "A")
        .unwrap()
        .stops
        .len();
    assert_eq!(
        file_circle_gaps_at(&raw, "A", stops - 1),
        vec![(-30.0, 30.0)]
    );
    let mut back = reimport(&out, &map);
    assert_eq!(
        course_mut(&mut back, "A").finish_circle_gaps,
        vec![cg(330.0, 390.0)]
    );
}

#[test]
fn lincoln_park_exports_byte_for_byte_with_its_gaps() {
    let (file, map, event) = imported("lincoln-park.ppen");
    let short = &event.courses[0];
    assert!(!short.finish_circle_gaps.is_empty());
    let controls = match &short.kind {
        CourseKind::Individual { controls } => controls,
        other => panic!("{other:?}"),
    };
    assert!(!controls[0].circle_gaps.is_empty() && !controls[1].leg_gaps.is_empty());
    for linked in [true, false] {
        let out = export(&event, &map, &file, linked);
        assert_eq!(out.text.as_bytes(), file.as_slice(), "linked {linked}");
        assert_eq!(reimport(&out, &map), event, "linked {linked}");
    }
}

#[test]
fn changed_gap_replaces_the_base_gap() {
    let (file, map, mut event) = imported("lincoln-park.ppen");
    ccs(&mut event.courses[0])[0].circle_gaps = vec![cg(40.0, 100.0)];
    let out = export(&event, &map, &file, true);
    let raw = read(&out.text);
    assert_eq!(file_circle_gaps_at(&raw, "Short", 1), vec![(260.0, 320.0)]);
    // The writer drops the legacy bit string of the control's circle gaps together with the old angles; nothing
    // else changes.
    let text = String::from_utf8(file).unwrap();
    let old = "    <gaps scale=\"5000\">11100000000011111111111111111111</gaps>\r\n    <circle-gaps scale=\"5000\">224.4232:330.1188</circle-gaps>\r\n";
    let new = "    <circle-gaps scale=\"5000\">260:320</circle-gaps>\r\n";
    assert!(text.contains(old));
    assert_eq!(text.replace(old, new), out.text);
    assert_eq!(reimport(&out, &map), event);
}

#[test]
fn cleared_gap_is_gone_from_the_file() {
    let (file, map, mut event) = imported("lincoln-park.ppen");
    ccs(&mut event.courses[0])[0].circle_gaps = Vec::new();
    let out = export(&event, &map, &file, true);
    let raw = read(&out.text);
    assert!(file_circle_gaps_at(&raw, "Short", 1).is_empty());
    let text = String::from_utf8(file).unwrap();
    assert_eq!(
        text.matches("<circle-gaps").count() - 1,
        out.text.matches("<circle-gaps").count(),
        "{}",
        out.text
    );
    assert_eq!(reimport(&out, &map), event);
}

#[test]
fn cleared_in_one_course_only_gives_shared_circle_gaps_error() {
    let (file, map, mut event) = imported("lincoln-park.ppen");
    let mut copy = event.courses[0].clone();
    copy.name = "Copy".to_owned();
    copy.ppen_id = None;
    event.courses.push(copy);
    ccs(&mut event.courses[0])[0].circle_gaps = Vec::new();
    let got = export_ppen(&event, &map, target(Some(&file), true));
    assert!(
        matches!(
            got,
            Err(PpenExportError::Write(
                freemapper_course::PpenWriteError::SharedCircleGaps { .. }
            ))
        ),
        "{got:?}"
    );
}

#[test]
fn new_course_next_to_a_gapped_one_copies_the_base_gaps() {
    let (file, map, mut event) = imported("lincoln-park.ppen");
    let mut other = event.courses[0].clone();
    other.name = "Other".to_owned();
    other.ppen_id = None;
    other.finish_circle_gaps = Vec::new();
    // The legs are shared with Short, so only the circle gaps are left out.
    for cc in ccs(&mut other) {
        cc.circle_gaps = Vec::new();
    }
    event.courses.push(other);
    let out = export(&event, &map, &file, true);
    let raw = read(&out.text);
    let original = read(&String::from_utf8(file).unwrap());
    let short = original.courses.iter().find(|c| c.name == "Short").unwrap();
    for stop in 1..short.stops.len() {
        assert_eq!(
            file_circle_gaps_at(&raw, "Other", stop),
            sorted(short.stops[stop].circle_gaps.clone()),
            "stop {stop}"
        );
    }
}

/// A from-scratch export with a taped leg that carries a gap, read back as the base of the next patch.
fn taped_leg_with_gap() -> (PpenExport, MapDocument, Event) {
    let (mut event, map) = luebeck();
    ccs(&mut event.courses[0])[3].leg_gaps = vec![lg(1.0, 2.0)];
    let out = export_ppen(&event, &map, target(None, true)).unwrap();
    let back = reimport(&out, &map);
    (out, map, back)
}

#[test]
fn leg_with_changed_tape_keeps_its_gaps_and_leg_with_changed_gaps_keeps_its_tape() {
    let (base, map, event) = taped_leg_with_gap();
    let original = read(&base.text);
    // Leg after control index 3 is the one leaving stop 4.
    assert!(original.courses[0].legs[4].marked_route);
    assert_eq!(file_leg_gaps_at(&original, "A", 4), vec![(1.0, 2.0)]);

    // The tape goes: the gap stays.
    let mut untaped = event.clone();
    ccs(course_mut(&mut untaped, "A"))[3].taped = false;
    let out = export(&untaped, &map, base.text.as_bytes(), true);
    let raw = read(&out.text);
    assert!(!raw.courses[0].legs[4].marked_route);
    assert_eq!(file_leg_gaps_at(&raw, "A", 4), vec![(1.0, 2.0)]);

    // The gap changes: the tape stays.
    let mut regapped = event.clone();
    ccs(course_mut(&mut regapped, "A"))[3].leg_gaps = vec![lg(0.5, 3.0)];
    let out = export(&regapped, &map, base.text.as_bytes(), true);
    let raw = read(&out.text);
    assert!(raw.courses[0].legs[4].marked_route);
    assert_eq!(file_leg_gaps_at(&raw, "A", 4), vec![(0.5, 3.0)]);
    assert_eq!(reimport(&out, &map), regapped);

    // The gap goes: the tape stays.
    let mut cleared = event.clone();
    ccs(course_mut(&mut cleared, "A"))[3].leg_gaps = Vec::new();
    let out = export(&cleared, &map, base.text.as_bytes(), true);
    let raw = read(&out.text);
    assert!(raw.courses[0].legs[4].marked_route);
    assert!(file_leg_gaps_at(&raw, "A", 4).is_empty());
}

// ---- boundary, line, white-out and text (S3a) ----

fn special_mut<'a>(event: &'a mut Event, id: &str) -> &'a mut SpecialObject {
    event
        .specials
        .iter_mut()
        .find(|s| s.id() == id)
        .unwrap_or_else(|| panic!("no special object {id}"))
}

fn raw_kinds(text: &str) -> Vec<&'static str> {
    use freemapper_course::Special;
    // The kinds the project does not keep yet stay in the file untouched; they are not listed here.
    read(text)
        .specials
        .iter()
        .filter_map(|s| match s {
            Special::Boundary { .. } => Some("boundary"),
            Special::Line { .. } => Some("line"),
            Special::WhiteOut { .. } => Some("white-out"),
            Special::Text { .. } => Some("text"),
            Special::Rectangle { .. } => Some("rectangle"),
            Special::Ellipse { .. } => Some("ellipse"),
            _ => None,
        })
        .collect()
}

#[test]
fn specials_fixture_exports_byte_for_byte() {
    let (file, map, event) = imported("specials.ppen");
    for linked in [true, false] {
        let out = export(&event, &map, &file, linked);
        assert_eq!(out.text.as_bytes(), file.as_slice(), "linked {linked}");
        assert!(
            out.notes
                .iter()
                .all(|n| !matches!(n, ExportNote::SpecialSkipped { .. })),
            "{:?}",
            out.notes
        );
    }
}

#[test]
fn new_boundary_line_white_out_are_written_and_reimport_equal() {
    let (file, map, mut event) = imported("lincoln-park.ppen");
    let p = |x: f64, y: f64| MapPoint { x, y };
    event.specials.extend([
        SpecialObject::Boundary {
            id: "BOUNDARY1".to_owned(),
            ppen_id: None,
            points: vec![p(80.0, -60.0), p(100.0, -70.0)],
            courses: vec![],
        },
        SpecialObject::Line {
            id: "LINE1".to_owned(),
            ppen_id: None,
            points: vec![p(90.0, -40.0), p(110.0, -50.0), p(120.0, -45.0)],
            appearance: None,
            courses: vec!["Short".to_owned()],
        },
        SpecialObject::WhiteOut {
            id: "WHITEOUT1".to_owned(),
            ppen_id: None,
            polygon: vec![p(75.0, -100.0), p(90.0, -100.0), p(90.0, -110.0)],
            courses: vec![],
        },
    ]);
    for linked in [true, false] {
        let out = export(&event, &map, &file, linked);
        assert_eq!(
            raw_kinds(&out.text),
            ["boundary", "line", "white-out"],
            "{}",
            out.text
        );
        assert!(out.text.contains("line-width=\"0.35\""), "{}", out.text);
        let back = import_ppen(out.text.as_bytes(), &map).unwrap();
        for id in ["BOUNDARY1", "LINE1", "WHITEOUT1"] {
            let want = event.specials.iter().find(|s| s.id() == id).unwrap();
            let got = back.specials.iter().find(|s| s.id() == id).unwrap();
            assert_eq!(got.points(), want.points(), "{id}");
            assert_eq!(got.courses(), want.courses(), "{id}");
        }
    }
}

#[test]
fn moved_boundary_replaces_the_base_geometry() {
    let (file, map, mut event) = imported("specials.ppen");
    let SpecialObject::Boundary { points, .. } = special_mut(&mut event, "BOUNDARY1") else {
        panic!("not a boundary");
    };
    for p in points.iter_mut() {
        p.x += 3.0;
    }
    let out = export(&event, &map, &file, true);
    let back = import_ppen(out.text.as_bytes(), &map).unwrap();
    let got = back
        .specials
        .iter()
        .find(|s| s.id() == "BOUNDARY1")
        .unwrap();
    let want = event
        .specials
        .iter()
        .find(|s| s.id() == "BOUNDARY1")
        .unwrap();
    assert_eq!(got.points(), want.points());
    // Nothing else changed: the other special objects keep their bytes.
    let base = String::from_utf8(file).unwrap();
    for needle in [
        "kind=\"registration-mark\"",
        "kind=\"temporary-construction\"",
        "<text>Hello</text>",
        "line-kind=\"double\" color=\"purple\" line-width=\"0.6\"",
    ] {
        assert!(base.contains(needle), "{needle}");
        assert!(out.text.contains(needle), "{needle}");
    }
}

#[test]
fn changed_line_points_keep_or_reset_the_appearance() {
    // Observed: core's patch rewrites only the `location` elements of a line whose points changed; the
    // base file's `appearance` stays (ADR 0109).
    let (file, map, mut event) = imported("specials.ppen");
    let SpecialObject::Line { points, .. } = special_mut(&mut event, "LINE1") else {
        panic!("not a line");
    };
    points[1].x += 2.0;
    let out = export(&event, &map, &file, true);
    assert!(
        out.text
            .contains("line-kind=\"double\" color=\"purple\" line-width=\"0.6\""),
        "{}",
        out.text
    );
    let back = import_ppen(out.text.as_bytes(), &map).unwrap();
    let got = back.specials.iter().find(|s| s.id() == "LINE1").unwrap();
    let want = event.specials.iter().find(|s| s.id() == "LINE1").unwrap();
    assert_eq!(got.points(), want.points());
}

#[test]
fn unchanged_text_keeps_its_bytes() {
    let (file, map, event) = imported("specials.ppen");
    let out = export(&event, &map, &file, true);
    assert!(out.text.contains("<text>Hello</text>"));
    assert!(
        out.text
            .contains("<font name=\"Arial\" bold=\"false\" italic=\"false\" height=\"4.5\" />")
    );
}

fn text_of<'a>(event: &'a Event, text: &str) -> &'a SpecialObject {
    event
        .specials
        .iter()
        .find(|s| matches!(s, SpecialObject::Text { text: t, .. } if t == text))
        .unwrap_or_else(|| panic!("no text {text}"))
}

fn new_text(id: &str, text: &str, y: f64, style: TextStyle) -> SpecialObject {
    SpecialObject::Text {
        id: id.to_owned(),
        ppen_id: None,
        map_mm: MapPoint { x: 100.0, y },
        text: text.to_owned(),
        size_mm: 3.0,
        style,
        courses: vec![],
    }
}

fn bold_style() -> TextStyle {
    TextStyle {
        font: Some("Verdana".to_owned()),
        bold: true,
        italic: true,
        box_width_mm: Some(40.0),
        box_height_mm: Some(6.0),
        color: Some(SpecialColor::Black),
        ..TextStyle::default()
    }
}

fn without_ppen_ids(event: &Event) -> Vec<SpecialObject> {
    let mut list = event.specials.clone();
    list.iter_mut().for_each(|s| s.set_ppen_id(None));
    list.sort_by(|a, b| a.id().cmp(b.id()));
    list
}

#[test]
fn export_new_project_writes_all_five_kinds() {
    let (file, map, event) = imported("s3b-all.ppen");
    let out = export_ppen(&event, &map, target(None, true)).unwrap();
    let raw = read(&out.text);
    assert_eq!(raw.specials.len(), 7, "{}", out.text);
    let back = import_ppen(out.text.as_bytes(), &map).unwrap();
    assert!(back.notes.is_empty(), "{:?}", back.notes);
    assert_eq!(
        without_ppen_ids(&valid_event(&back)),
        without_ppen_ids(&event)
    );
    // The fixture's own bytes are the reference for what Purple Pen reads.
    assert_eq!(read_ppen(&file).unwrap().specials.len(), 7);
}

#[test]
fn export_writes_a_new_text_with_its_style() {
    let (file, map, mut event) = imported("lincoln-park.ppen");
    event
        .specials
        .push(new_text("TEXT1", "New", -80.0, bold_style()));
    for (base, linked) in [
        (Some(file.as_slice()), true),
        (Some(file.as_slice()), false),
        (None, true),
    ] {
        let out = export_ppen(&event, &map, target(base, linked)).unwrap();
        assert!(
            out.text
                .contains("<font name=\"Verdana\" bold=\"true\" italic=\"true\" height=\"3\" />"),
            "{}",
            out.text
        );
        assert!(
            !out.notes
                .iter()
                .any(|n| matches!(n, ExportNote::TextBoxEstimated { .. }))
        );
        let back = back_event(&import_ppen(out.text.as_bytes(), &map).unwrap());
        let SpecialObject::Text { style, .. } = text_of(&back, "New") else {
            panic!("not a text");
        };
        assert_eq!(*style, bold_style());
    }
}

fn back_event(back: &freemapper_courseplan::ppen_import::PpenImport) -> Event {
    valid_event(back)
}

#[test]
fn export_estimates_box_and_says_so_once() {
    let (file, map, mut event) = imported("lincoln-park.ppen");
    event
        .specials
        .push(new_text("TEXT1", "Hello", -80.0, TextStyle::default()));
    let out = export(&event, &map, &file, true);
    let estimated = out
        .notes
        .iter()
        .filter(|n| matches!(n, ExportNote::TextBoxEstimated { id } if id == "TEXT1"))
        .count();
    assert_eq!(estimated, 1, "{:?}", out.notes);
    let back = back_event(&import_ppen(out.text.as_bytes(), &map).unwrap());
    let SpecialObject::Text { style, .. } = text_of(&back, "Hello") else {
        panic!("not a text");
    };
    // Core's estimate: 0.55 times the font height per character, 1.2 times per line.
    let close = |got: Option<f64>, want: f64| got.is_some_and(|g| (g - want).abs() < 0.01);
    assert!(close(style.box_width_mm, 8.25), "{style:?}");
    assert!(close(style.box_height_mm, 3.6), "{style:?}");
}

#[test]
fn export_changed_text_reaches_the_file() {
    let (file, map, mut event) = imported("specials.ppen");
    let SpecialObject::Text { text, .. } = special_mut(&mut event, "TEXT1") else {
        panic!("not a text");
    };
    *text = "Changed".to_owned();
    // Only a linked export matches by id; core matches an unlinked patch by kind and points.
    let out = export(&event, &map, &file, true);
    assert!(out.text.contains("<text>Changed</text>"), "{}", out.text);
    assert!(!out.text.contains("Hello"), "{}", out.text);
    assert!(
        out.notes.iter().all(|n| !matches!(
            n,
            ExportNote::SpecialSkipped { .. } | ExportNote::TextBoxEstimated { .. }
        )),
        "{:?}",
        out.notes
    );
    read_ppen(out.text.as_bytes()).unwrap();
}

#[test]
fn export_patch_without_changes_is_byte_identical_for_the_fixture() {
    for name in ["s3b-all.ppen", "s3b-kinds.ppen", "specials.ppen"] {
        let (file, map, event) = imported(name);
        for linked in [true, false] {
            let out = export(&event, &map, &file, linked);
            assert_eq!(
                out.text.as_bytes(),
                file.as_slice(),
                "{name}, linked {linked}"
            );
            assert!(
                out.notes
                    .iter()
                    .all(|n| !matches!(n, ExportNote::SpecialSkipped { .. } | ExportNote::Kept(_))),
                "{name}: {:?}",
                out.notes
            );
        }
    }
}

#[test]
fn export_patch_changes_only_the_changed_part() {
    let (file, map, mut event) = imported("s3b-all.ppen");
    let SpecialObject::Text { style, .. } = special_mut(&mut event, "TEXT1") else {
        panic!("not a text");
    };
    style.color = Some(SpecialColor::Black);
    let out = export(&event, &map, &file, true);
    let changed = changed_lines(&String::from_utf8(file).unwrap(), &out.text);
    assert_eq!(changed.len(), 1, "{changed:?}");
    assert!(changed[0].contains("color=\"black\""), "{changed:?}");
}

#[test]
fn export_image_bytes_are_unchanged_after_a_move() {
    let (file, map, mut event) = imported("s3b-all.ppen");
    let SpecialObject::Image { from, to, .. } = special_mut(&mut event, "IMAGE1") else {
        panic!("not an image");
    };
    from.x -= 2.0;
    to.x -= 2.0;
    let out = export(&event, &map, &file, true);
    let changed = changed_lines(&String::from_utf8(file).unwrap(), &out.text);
    assert_eq!(changed.len(), 2, "{changed:?}");
    assert!(
        changed.iter().all(|l| l.contains("<location")),
        "{changed:?}"
    );
    assert!(out.text.contains(">iVBORw0KGgo=</image-data>"));
}

fn gone_water() -> SpecialObject {
    SpecialObject::Water {
        id: "WATER1".to_owned(),
        ppen_id: None,
        map_mm: MapPoint { x: 100.0, y: -70.0 },
        courses: vec!["Gone".to_owned()],
    }
}

fn double_line() -> LineAppearance {
    LineAppearance {
        kind: LineKind::Double,
        color: SpecialColor::Black,
        width_mm: 0.6,
        gap_mm: Some(0.4),
        dash_mm: None,
    }
}

#[test]
fn styles_follow_their_object_when_a_special_is_skipped() {
    let (file, map, mut event) = imported("lincoln-park.ppen");
    event.specials.extend([
        gone_water(),
        SpecialObject::Line {
            id: "LINE1".to_owned(),
            ppen_id: None,
            points: vec![
                MapPoint { x: 90.0, y: -40.0 },
                MapPoint { x: 110.0, y: -45.0 },
            ],
            appearance: Some(double_line()),
            courses: vec![],
        },
        new_text("TEXT1", "Styled", -90.0, bold_style()),
    ]);
    for base in [Some(file.as_slice()), None] {
        let out = export_ppen(&event, &map, target(base, true)).unwrap();
        let back = back_event(&import_ppen(out.text.as_bytes(), &map).unwrap());
        let SpecialObject::Text { style, .. } = text_of(&back, "Styled") else {
            panic!("not a text");
        };
        assert_eq!(*style, bold_style());
        let SpecialObject::Line { appearance, .. } =
            special_mut(&mut back.clone(), "LINE1").clone()
        else {
            panic!("not a line");
        };
        assert_eq!(appearance, Some(double_line()));
    }
}

#[test]
fn styles_follow_their_object_after_remove_and_add() {
    let (file, map, mut event) = imported("specials.ppen");
    let old_text = text_of(&event, "Hello").clone();
    event.specials.retain(|s| s.id() != "BOUNDARY1");
    event
        .specials
        .insert(0, new_text("TEXT2", "New", -60.0, bold_style()));
    let out = export_ppen(&event, &map, target(None, true)).unwrap();
    let back = back_event(&import_ppen(out.text.as_bytes(), &map).unwrap());
    let (SpecialObject::Text { style: kept, .. }, SpecialObject::Text { style: old, .. }) =
        (text_of(&back, "Hello"), &old_text)
    else {
        panic!("not a text");
    };
    assert_eq!(kept, old);
    let SpecialObject::Text { style, .. } = text_of(&back, "New") else {
        panic!("not a text");
    };
    assert_eq!(*style, bold_style());
    let line = back
        .specials
        .iter()
        .find(|s| matches!(s, SpecialObject::Line { .. }))
        .unwrap();
    let SpecialObject::Line { appearance, .. } = line else {
        panic!("not a line");
    };
    assert_eq!(
        appearance.map(|a| (a.kind, a.width_mm)),
        Some((LineKind::Double, 0.6))
    );
    let _ = file;
}

#[test]
fn removed_text_is_removed_from_the_file() {
    // An export deletes nothing by itself: without a deletion the text stays and is noted as kept. The sync
    // passes the deletion when Purple Pen's side did not remove it.
    let (file, map, mut event) = imported("specials.ppen");
    let text_ppen_id = event
        .specials
        .iter()
        .find(|s| s.id() == "TEXT1")
        .and_then(SpecialObject::ppen_id)
        .unwrap();
    event.specials.retain(|s| s.id() != "TEXT1");
    let kept = export(&event, &map, &file, true);
    assert!(kept.text.contains("<text>Hello</text>"));
    assert!(
        kept.notes
            .iter()
            .any(|n| matches!(n, ExportNote::Kept(KeptObject::Special { .. }))),
        "{:?}",
        kept.notes
    );
    let mut t = target(Some(&file), true);
    t.delete.specials.push(text_ppen_id);
    let out = export_ppen(&event, &map, t).unwrap();
    assert!(!out.text.contains("Hello"), "{}", out.text);
    assert_eq!(raw_kinds(&out.text), ["boundary", "line", "white-out"]);
}

#[test]
fn unknown_special_kinds_survive_an_edit_of_another_special() {
    let (file, map, mut event) = imported("specials.ppen");
    let SpecialObject::Boundary { points, .. } = special_mut(&mut event, "BOUNDARY1") else {
        panic!("not a boundary");
    };
    points[0].y -= 1.0;
    let out = export(&event, &map, &file, true);
    let base = String::from_utf8(file).unwrap();
    let element = |text: &str, kind: &str| -> String {
        let start = text.find(&format!("kind=\"{kind}\"")).unwrap();
        let start = text[..start].rfind("<special-object").unwrap();
        let end = start + text[start..].find("</special-object>").unwrap();
        text[start..end].to_owned()
    };
    for kind in ["registration-mark", "temporary-construction"] {
        assert_eq!(element(&out.text, kind), element(&base, kind), "{kind}");
    }
    assert_ne!(out.text, base);
}

#[test]
fn export_after_text_edit_still_parses_with_read_ppen() {
    let (file, map, mut event) = imported("specials.ppen");
    let SpecialObject::Text {
        map_mm, size_mm, ..
    } = special_mut(&mut event, "TEXT1")
    else {
        panic!("not a text");
    };
    map_mm.x += 5.0;
    *size_mm = 8.0;
    let out = export(&event, &map, &file, true);
    let back = read(&out.text);
    assert_eq!(
        raw_kinds(&out.text),
        ["boundary", "line", "white-out", "text"]
    );
    // The two kinds the project does not keep yet stay in the file.
    assert!(back.specials.len() == 6);
}

// ---- move, rotate and stretch (S3a) ----

use freemapper_courseplan::edit::{move_special, rotate_special};

#[test]
fn moved_special_is_written_to_the_file_and_moved_back_gives_the_base_bytes() {
    let (file, map, mut event) = imported("specials.ppen");
    move_special(&mut event, None, "BOUNDARY1", 3.0, 2.0).unwrap();
    let out = export(&event, &map, &file, true);
    assert_ne!(out.text.as_bytes(), file.as_slice());
    let back = import_ppen(out.text.as_bytes(), &map).unwrap();
    let got = back
        .specials
        .iter()
        .find(|s| s.id() == "BOUNDARY1")
        .unwrap();
    let want = special_mut(&mut event, "BOUNDARY1").points();
    assert_eq!(got.points(), want);
    move_special(&mut event, None, "BOUNDARY1", -3.0, -2.0).unwrap();
    let again = export(&event, &map, &file, true);
    assert_eq!(again.text.as_bytes(), file.as_slice());
}

#[test]
fn rotated_white_out_is_written() {
    let (file, map, mut event) = imported("specials.ppen");
    rotate_special(&mut event, None, "WHITEOUT1", 90.0, None).unwrap();
    let out = export(&event, &map, &file, true);
    assert_eq!(
        raw_kinds(&out.text),
        ["boundary", "line", "white-out", "text"]
    );
    let back = import_ppen(out.text.as_bytes(), &map).unwrap();
    let got = back
        .specials
        .iter()
        .find(|s| s.id() == "WHITEOUT1")
        .unwrap();
    let want = special_mut(&mut event, "WHITEOUT1").points();
    assert_eq!(got.points(), want);
}

#[test]
fn moved_start_writes_the_new_control_position() {
    let (file, map, mut event) = imported("lincoln-park.ppen");
    let start = event
        .specials
        .iter()
        .find(|s| matches!(s, SpecialObject::Start { .. }))
        .unwrap()
        .id()
        .to_owned();
    let before = special_at(&event, &start).clone();
    move_special(&mut event, None, &start, 4.0, -3.0).unwrap();
    let out = export(&event, &map, &file, true);
    let back = import_ppen(out.text.as_bytes(), &map).unwrap();
    let got = back
        .specials
        .iter()
        .find(|s| matches!(s, SpecialObject::Start { .. }))
        .unwrap();
    near(
        got.points()[0],
        &MapPoint {
            x: before.x + 4.0,
            y: before.y - 3.0,
        },
        "start",
    );
}

const COURSE_DATA: &str = "course-data.ppen";

/// The course data fixture with one change to its course Long: the output and the base text.
fn changed_long(change: impl FnOnce(&mut Course)) -> (String, String) {
    let (file, map, mut event) = imported(COURSE_DATA);
    change(course_mut(&mut event, "Long"));
    let out = export(&event, &map, &file, true);
    (out.text, String::from_utf8(file).unwrap())
}

#[test]
fn course_data_fixture_exports_byte_for_byte() {
    let (file, map, event) = imported(COURSE_DATA);
    for linked in [true, false] {
        let out = export(&event, &map, &file, linked);
        assert_eq!(
            out.text,
            String::from_utf8(file.clone()).unwrap(),
            "linked {linked}"
        );
    }
}

#[test]
fn changed_first_number_changes_only_that_attribute() {
    let (out, base) = changed_long(|c| c.first_control_number = 6);
    assert_eq!(
        changed_lines(&base, &out),
        [r#"    <first course-control="1" control-number="6" />"#]
    );
}

#[test]
fn changed_flag_kind_changes_only_the_flagging_element() {
    let (out, base) = changed_long(|c| {
        ccs(c)[0].flag_part = Some(FlagPart {
            kind: FlagKind::Beginning,
            bend: 0,
        });
    });
    assert_eq!(
        changed_lines(&base, &out),
        [r#"    <flagging kind="beginning-part" x="60" y="22" />"#]
    );
}

#[test]
fn moved_flag_bend_changes_only_the_flagging_point() {
    let (out, base) = changed_long(|c| {
        ccs(c)[0].flag_part = Some(FlagPart {
            kind: FlagKind::End,
            bend: 1,
        });
    });
    assert_eq!(
        changed_lines(&base, &out),
        [r#"    <flagging kind="end-part" x="70" y="35" />"#]
    );
}

#[test]
fn removed_flag_part_removes_the_flagging_element() {
    let (out, base) = changed_long(|c| ccs(c)[0].flag_part = None);
    let line = "    <flagging kind=\"end-part\" x=\"60\" y=\"22\" />\n";
    assert!(base.contains(line));
    assert_eq!(out, base.replace(line, ""));
}

#[test]
fn removed_length_override_removes_course_length_only() {
    let (out, base) = changed_long(|c| c.length_override_m = None);
    assert_eq!(out, base.replace(r#" course-length="3200""#, ""));
}

/// What the course data of a course is, for a comparison across a round trip.
fn course_data(course: &Course) -> impl PartialEq + std::fmt::Debug + use<> {
    let legs: Vec<_> = match &course.kind {
        CourseKind::Individual { controls } => {
            controls.iter().map(|c| (c.taped, c.flag_part)).collect()
        }
        other => panic!("{other:?}"),
    };
    (
        course.secondary_title.clone(),
        course.length_override_m,
        course.load,
        course.hide_from_reports,
        course.first_control_number,
        (course.start_taped, course.start_flag_part),
        legs,
    )
}

fn set_other_course_data(c: &mut Course) {
    c.secondary_title = Some("Men".to_owned());
    c.length_override_m = Some(4100.5);
    c.load = Some(7);
    c.hide_from_reports = false;
    c.first_control_number = 9;
    ccs(c)[0].flag_part = Some(FlagPart {
        kind: FlagKind::Middle,
        bend: 1,
    });
    ccs(c)[1].taped = false;
}

#[test]
fn new_course_in_project_writes_its_course_data_without_a_base() {
    let (_, map, mut event) = imported(COURSE_DATA);
    set_other_course_data(course_mut(&mut event, "Long"));
    let out = export_ppen(&event, &map, target(None, false)).unwrap();
    let back = valid_event(&import_ppen(out.text.as_bytes(), &map).unwrap());
    assert_eq!(
        course_data(&back.courses[0]),
        course_data(&event.courses[0])
    );
}

#[test]
fn export_then_import_gives_equal_course_data() {
    let (file, map, mut event) = imported(COURSE_DATA);
    set_other_course_data(course_mut(&mut event, "Long"));
    let out = export(&event, &map, &file, true);
    let back = valid_event(&import_ppen(out.text.as_bytes(), &map).unwrap());
    assert_eq!(
        course_data(&back.courses[0]),
        course_data(&event.courses[0])
    );
}

/// Exports the seven-decimal variant after `change` to its course Long, and returns the file and
/// what it reads back as.
fn changed_decimals(base: Vec<u8>, change: impl FnOnce(&mut Event)) -> (String, Course, Course) {
    let map = frame_map(&base);
    let mut event = valid_event(&import_ppen(&base, &map).unwrap());
    change(&mut event);
    let out = export(&event, &map, &base, true);
    let mut back = valid_event(&import_ppen(out.text.as_bytes(), &map).unwrap());
    let want = course_mut(&mut event, "Long").clone();
    let got = course_mut(&mut back, "Long").clone();
    (out.text, want, got)
}

fn flag(kind: FlagKind, bend: u16) -> Option<FlagPart> {
    Some(FlagPart { kind, bend })
}

#[test]
fn changed_flag_part_on_a_leg_with_fine_coordinates_is_written_not_dropped() {
    let (out, want, got) = changed_decimals(course_data_with_decimals(), |e| {
        // The start leg, which both courses run, and two legs between controls, all with
        // unchanged bends.
        course_mut(e, "Short").start_flag_part = flag(FlagKind::End, 0);
        let long = course_mut(e, "Long");
        long.start_flag_part = flag(FlagKind::End, 0);
        ccs(long)[0].flag_part = flag(FlagKind::End, 1);
        ccs(long)[2].flag_part = flag(FlagKind::Beginning, 0);
    });
    assert_eq!(course_data(&got), course_data(&want), "{out}");
    // The bends stay as the file had them.
    assert!(
        out.contains(r#"<location x="70.2345671" y="35.6543217" />"#),
        "{out}"
    );
}

#[test]
fn flag_part_gained_on_a_leg_with_fine_coordinates_is_written() {
    let base = String::from_utf8(course_data_with_decimals()).unwrap();
    let line = "    <flagging kind=\"end-part\" x=\"60.1234567\" y=\"22.7654321\" />\n";
    assert!(base.contains(line));
    let (out, want, got) = changed_decimals(base.replace(line, "").into_bytes(), |e| {
        ccs(course_mut(e, "Long"))[0].flag_part = flag(FlagKind::Middle, 1);
    });
    assert_eq!(course_data(&got), course_data(&want), "{out}");
}

/// The project as a version before this slice left it: linked, without course data, flag parts or
/// the marker.
fn as_linked_before(event: &mut Event) {
    event.sources.ppen_course_data = false;
    for c in &mut event.courses {
        c.secondary_title = None;
        c.length_override_m = None;
        c.load = None;
        c.hide_from_reports = false;
        c.first_control_number = 1;
        c.start_flag_part = None;
        ccs(c).iter_mut().for_each(|cc| cc.flag_part = None);
    }
}

#[test]
fn old_project_gains_the_course_data_of_the_file_and_a_later_removal_is_written() {
    let (file, map, original) = imported(COURSE_DATA);
    let mut event = original.clone();
    as_linked_before(&mut event);
    let notes = adopt_course_data(&mut event, &map, map_kind(&map), &file).unwrap();
    let taken = |field| ExportNote::CourseDataAdopted {
        course: "Long".to_owned(),
        field,
    };
    assert_eq!(
        notes,
        [
            "secondary title",
            "length",
            "load",
            "hide from reports",
            "first control number",
            "partial flagging",
        ]
        .map(taken)
    );
    assert!(event.sources.ppen_course_data);
    assert_eq!(
        course_data(&event.courses[0]),
        course_data(&original.courses[0])
    );
    let out = export(&event, &map, &file, true);
    assert_eq!(out.text.as_bytes(), file.as_slice());

    // The project holds the values now, so a removal is the user's and goes to the file.
    event.courses[0].load = None;
    assert!(
        adopt_course_data(&mut event, &map, map_kind(&map), &file)
            .unwrap()
            .is_empty()
    );
    assert_eq!(event.courses[0].load, None);
    let out = export(&event, &map, &file, true);
    assert_eq!(
        out.text,
        String::from_utf8(file)
            .unwrap()
            .replace(r#" load="120""#, "")
    );
}

#[test]
fn adoption_keeps_what_the_project_holds_itself() {
    let (file, map, mut event) = imported(COURSE_DATA);
    as_linked_before(&mut event);
    event.courses[0].load = Some(40);
    ccs(&mut event.courses[0])[0].taped = true;
    adopt_course_data(&mut event, &map, map_kind(&map), &file).unwrap();
    assert_eq!(event.courses[0].load, Some(40));
    assert_eq!(ccs(&mut event.courses[0])[0].flag_part, None);
    assert_eq!(
        event.courses[0].secondary_title.as_deref(),
        Some("Damen|Lang")
    );
}

#[test]
fn a_file_without_course_data_writes_no_marker() {
    // The finish keeps its default symbol 14.3, which every file has: it is no course data.
    let file = without_gap_elements(&String::from_utf8(bytes("lincoln-park.ppen")).unwrap());
    assert!(file.contains(r#"<description box="all" iof-2004-ref="14.3" />"#));
    let map = frame_map(file.as_bytes());
    let mut event = valid_event(&import_ppen(file.as_bytes(), &map).unwrap());
    let file = file.into_bytes();
    let mut before = event.clone();
    assert!(
        adopt_course_data(&mut event, &map, map_kind(&map), &file)
            .unwrap()
            .is_empty()
    );
    // The punch card every file has raises the punch level and nothing else.
    before.sources.ppen_extras = 2;
    assert_eq!(event, before);
    assert!(!event.sources.ppen_course_data);
}

/// Lincoln Park with a placed number on control 31, as it is and with `control-number="10"`.
fn placed_number_files() -> (Vec<u8>, Vec<u8>) {
    let plain = String::from_utf8(bytes("lincoln-park.ppen")).unwrap();
    let cc = r#"<course-control id="2" control="2">"#;
    assert!(plain.contains(cc));
    let plain = plain.replace(cc, &format!(r#"{cc}<number-location x="5" y="0" />"#));
    let first = r#"<first course-control="1" />"#;
    assert!(plain.contains(first));
    let tenth = plain.replace(first, r#"<first course-control="1" control-number="10" />"#);
    (plain.into_bytes(), tenth.into_bytes())
}

#[test]
fn adopting_the_first_number_keeps_the_number_placements() {
    let (plain, tenth) = placed_number_files();
    let map = frame_map(&plain);
    // The old import read the offset with the width of the sequence number, as that of a file
    // without a first number does.
    let mut event = valid_event(&import_ppen(&plain, &map).unwrap());
    adopt_course_data(&mut event, &map, map_kind(&map), &tenth).unwrap();
    assert_eq!(event.courses[0].first_control_number, 10);
    let out = export(&event, &map, &tenth, true);
    assert_eq!(out.text, String::from_utf8(tenth.clone()).unwrap());
    let fresh = valid_event(&import_ppen(&tenth, &map).unwrap());
    assert_eq!(event.controls, fresh.controls);
    assert_eq!(event.courses, fresh.courses);
}

#[test]
fn a_flag_part_that_cannot_be_adopted_is_noted() {
    let (file, map, mut event) = imported(COURSE_DATA);
    as_linked_before(&mut event);
    // The leg 31 to 32 got other bends, so its flag part has no bend to go to.
    ccs(&mut event.courses[0])[0].bends = vec![MapPoint { x: 55.0, y: -25.0 }];
    let notes = adopt_course_data(&mut event, &map, map_kind(&map), &file).unwrap();
    assert!(
        notes.contains(&ExportNote::PartialFlaggingDropped {
            course: "Long".to_owned(),
            from: "31".to_owned(),
            to: "32".to_owned(),
        }),
        "{notes:?}"
    );
}

/// The file without its circle and leg gaps.
fn without_gap_elements(text: &str) -> String {
    let mut out = String::new();
    let mut inside = false;
    for line in text.split_inclusive('\n') {
        inside |= line.trim() == "<gaps>";
        if !inside && !line.contains("<gaps ") && !line.contains("<circle-gaps ") {
            out.push_str(line);
        }
        inside &= line.trim() != "</gaps>";
    }
    out
}

/// Course data with its course Long copied as a new course of the project, without flag parts.
fn with_new_course_on_flagged_legs() -> (Vec<u8>, MapDocument, Event) {
    let (file, map, mut event) = imported(COURSE_DATA);
    let mut new = event.courses[0].clone();
    new.name = "New".to_owned();
    new.ppen_id = None;
    new.start_flag_part = None;
    ccs(&mut new).iter_mut().for_each(|cc| cc.flag_part = None);
    event.courses.push(new);
    (file, map, event)
}

fn flag_parts(course: &Course) -> Vec<Option<FlagPart>> {
    let CourseKind::Individual { controls } = &course.kind else {
        panic!("{course:?}");
    };
    std::iter::once(course.start_flag_part)
        .chain(controls.iter().map(|c| c.flag_part))
        .collect()
}

#[test]
fn a_new_course_takes_over_the_flag_parts_of_the_legs_it_shares() {
    let (file, map, mut event) = with_new_course_on_flagged_legs();
    let out = export(&event, &map, &file, true);
    store_ids(&mut event, &out.ids);
    let long = flag_parts(&event.courses[0]);
    let new = event.courses.iter().find(|c| c.name == "New").unwrap();
    assert_eq!(flag_parts(new), long);
    assert!(
        out.notes.contains(&ExportNote::CourseDataAdopted {
            course: "New".to_owned(),
            field: "partial flagging",
        }),
        "{:?}",
        out.notes
    );
    // The new course is in the file now, and the next export agrees with it.
    let again = export(&event, &map, out.text.as_bytes(), true);
    assert_eq!(again.text, out.text);
}

#[test]
fn a_new_course_takes_over_the_flag_parts_in_a_file_from_scratch() {
    let (_, map, mut event) = with_new_course_on_flagged_legs();
    let out = export_ppen(&event, &map, target(None, true)).unwrap();
    store_ids(&mut event, &out.ids);
    assert_eq!(
        flag_parts(event.courses.last().unwrap()),
        flag_parts(&event.courses[0])
    );
}

/// Lincoln Park as a version before gaps left it: imported, without circle and leg gaps and without
/// the marker.
fn without_gaps(event: &mut Event) {
    event.sources.ppen_course_data = false;
    for c in &mut event.courses {
        c.start_leg_gaps.clear();
        c.finish_circle_gaps.clear();
        for cc in ccs(c) {
            cc.circle_gaps.clear();
            cc.leg_gaps.clear();
        }
    }
}

#[test]
fn a_project_linked_before_gaps_gets_them_back_and_a_later_removal_is_written() {
    let (file, map, original) = imported("lincoln-park.ppen");
    let mut event = original.clone();
    without_gaps(&mut event);
    let notes = adopt_course_data(&mut event, &map, map_kind(&map), &file).unwrap();
    let out = export(&event, &map, &file, true);
    assert_eq!(out.text, String::from_utf8(file.clone()).unwrap());
    assert_eq!(event.courses, original.courses);
    let taken = |field| ExportNote::CourseDataAdopted {
        course: "Short".to_owned(),
        field,
    };
    assert_eq!(notes, ["circle gaps", "leg gaps"].map(taken));
    assert!(event.sources.ppen_course_data);

    ccs(&mut event.courses[0])[0].circle_gaps.clear();
    adopt_course_data(&mut event, &map, map_kind(&map), &file).unwrap();
    let out = export(&event, &map, &file, true);
    assert!(file_circle_gaps_at(&read(&out.text), "Short", 1).is_empty());
}

#[test]
fn a_project_that_holds_gaps_keeps_its_own_removals() {
    // As a project used with a version that had gaps: some are there, one was removed.
    let (file, map, mut event) = imported("lincoln-park.ppen");
    event.sources.ppen_course_data = false;
    ccs(&mut event.courses[0])[0].circle_gaps.clear();
    let notes = adopt_course_data(&mut event, &map, map_kind(&map), &file).unwrap();
    // Nothing is taken over; the one that goes is named.
    assert_eq!(
        notes,
        [ExportNote::CircleGapsRemoved {
            course: "Short".to_owned(),
            control: "31".to_owned(),
        }]
    );
    assert!(ccs(&mut event.courses[0])[0].circle_gaps.is_empty());
    let out = export(&event, &map, &file, true);
    assert!(file_circle_gaps_at(&read(&out.text), "Short", 1).is_empty());
}

#[test]
fn gaps_of_a_leg_whose_bends_differ_are_noted() {
    let (file, map, mut event) = imported("lincoln-park.ppen");
    without_gaps(&mut event);
    ccs(&mut event.courses[0])[1].bends = vec![MapPoint { x: 60.0, y: -60.0 }];
    let notes = adopt_course_data(&mut event, &map, map_kind(&map), &file).unwrap();
    assert!(
        notes.contains(&ExportNote::LegGapsDropped {
            course: "Short".to_owned(),
            from: "32".to_owned(),
            to: "FIN1".to_owned(),
        }),
        "{notes:?}"
    );
}

#[test]
fn an_old_project_with_a_gap_of_its_own_names_the_file_gaps_it_removes() {
    let (file, map, mut event) = imported("lincoln-park.ppen");
    without_gaps(&mut event);
    // As `course gap Short --control 1 --range 10,40` on an old project.
    ccs(&mut event.courses[0])[0].circle_gaps = vec![cg(10.0, 40.0)];
    let notes = adopt_course_data(&mut event, &map, map_kind(&map), &file).unwrap();
    let circle = |control: &str| ExportNote::CircleGapsRemoved {
        course: "Short".to_owned(),
        control: control.to_owned(),
    };
    assert_eq!(
        notes,
        [
            circle("31"),
            circle("32"),
            circle("FIN1"),
            ExportNote::LegGapsRemoved {
                course: "Short".to_owned(),
                from: "32".to_owned(),
                to: "FIN1".to_owned(),
            },
        ]
    );
    // The marker is set, so the next write says nothing.
    assert!(
        adopt_course_data(&mut event, &map, map_kind(&map), &file)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn a_file_that_is_not_linked_claims_nothing_for_the_project() {
    let (file, map, event) = with_new_course_on_flagged_legs();
    for base in [None, Some(file.as_slice())] {
        let out = export_ppen(&event, &map, target(base, false)).unwrap();
        assert!(
            !out.notes
                .iter()
                .any(|n| matches!(n, ExportNote::CourseDataAdopted { .. })),
            "{:?}",
            out.notes
        );
    }
}

/// Lincoln Park without gaps and without the description of its finish, with `edit` written into it.
/// Returns the file, the map and what the file imports as.
fn described_file(edit: impl FnOnce(&mut Event)) -> (Vec<u8>, MapDocument, Event) {
    let plain = without_gap_elements(&String::from_utf8(bytes("lincoln-park.ppen")).unwrap())
        .replace(
            "    <description box=\"all\" iof-2004-ref=\"14.3\" />\n",
            "",
        );
    let map = frame_map(plain.as_bytes());
    let mut event = valid_event(&import_ppen(plain.as_bytes(), &map).unwrap());
    edit(&mut event);
    let out = export(&event, &map, plain.as_bytes(), true);
    let event = valid_event(&import_ppen(out.text.as_bytes(), &map).unwrap());
    (out.text.into_bytes(), map, event)
}

fn control_mut<'a>(event: &'a mut Event, code: &str) -> &'a mut Control {
    event
        .controls
        .iter_mut()
        .find(|c| c.code.0 == code)
        .unwrap()
}

/// The description of the start (`"STA1"`) or finish (`"FIN1"`).
fn special_description<'a>(event: &'a mut Event, id: &str) -> &'a mut ControlDescription {
    let found = event.specials.iter_mut().find(|s| s.id() == id).unwrap();
    found.description_mut().unwrap()
}

fn all_descriptions(event: &mut Event) {
    control_mut(event, "31").description.f_text = Some("5x5|3".to_owned());
    control_mut(event, "32").description.f_text = Some("2.0".to_owned());
    special_description(event, "STA1").d = Some("1.10".to_owned());
    special_description(event, "FIN1").c = Some("16.1".to_owned());
}

/// The project as 0.18 left it: no text of column F, no description of a start or finish.
fn without_descriptions(event: &mut Event) {
    event.sources.ppen_course_data = false;
    event
        .controls
        .iter_mut()
        .for_each(|c| c.description.f_text = None);
    for s in &mut event.specials {
        if let Some(d) = s.description_mut() {
            *d = ControlDescription::default();
        }
    }
}

fn adopted(control: &str, field: &'static str) -> ExportNote {
    ExportNote::DescriptionAdopted {
        control: control.to_owned(),
        field,
    }
}

#[test]
fn a_project_linked_before_descriptions_gets_them_back_and_a_later_removal_is_written() {
    let (file, map, original) = described_file(all_descriptions);
    let mut event = original.clone();
    without_descriptions(&mut event);
    let notes = adopt_course_data(&mut event, &map, map_kind(&map), &file).unwrap();
    assert_eq!(
        notes,
        [
            adopted("31", "column text"),
            adopted("32", "column text"),
            adopted("STA1", "description"),
            adopted("FIN1", "description"),
        ]
    );
    assert_eq!(event.controls, original.controls);
    assert_eq!(event.specials, original.specials);
    // Descriptions alone set the marker.
    assert!(event.sources.ppen_course_data);
    let out = export(&event, &map, &file, true);
    assert_eq!(out.text.as_bytes(), file.as_slice());

    control_mut(&mut event, "31").description.f_text = None;
    assert!(
        adopt_course_data(&mut event, &map, map_kind(&map), &file)
            .unwrap()
            .is_empty()
    );
    let out = export(&event, &map, &file, true);
    assert!(!out.text.contains("5x5|3"), "{}", out.text);
    assert!(out.text.contains("2.0"), "{}", out.text);
}

#[test]
fn a_project_that_holds_a_description_of_its_own_keeps_its_own_and_names_what_goes() {
    let (file, map, mut event) = described_file(all_descriptions);
    without_descriptions(&mut event);
    // As `control describe 31 --f-text 1x1` on an old project.
    control_mut(&mut event, "31").description.f_text = Some("1x1".to_owned());
    let notes = adopt_course_data(&mut event, &map, map_kind(&map), &file).unwrap();
    let removed = |control: &str, field| ExportNote::DescriptionRemoved {
        control: control.to_owned(),
        field,
    };
    assert_eq!(
        notes,
        [
            removed("32", "column text"),
            removed("STA1", "description"),
            removed("FIN1", "description"),
        ]
    );
    assert_eq!(control_mut(&mut event, "32").description.f_text, None);
    assert!(special_description(&mut event, "STA1").is_empty());
}

#[test]
fn a_text_reset_to_the_default_look_is_written_onto_a_file_with_another_look() {
    let (file, map, mut event) = imported("s3b-all.ppen");
    let SpecialObject::Text { style, .. } = special_mut(&mut event, "TEXT1") else {
        panic!("not a text");
    };
    assert!(style.bold, "the fixture text is bold");
    *style = TextStyle::default();
    for linked in [true, false] {
        let out = export(&event, &map, &file, linked);
        let back = import_ppen(out.text.as_bytes(), &map).unwrap();
        let SpecialObject::Text { style, .. } = back
            .specials
            .iter()
            .find(|s| s.id() == "TEXT1")
            .expect("text")
        else {
            panic!("not a text");
        };
        assert!(!style.bold && !style.italic, "linked {linked}: {style:?}");
        assert!(
            matches!(style.color, None | Some(SpecialColor::Purple)),
            "linked {linked}: {style:?}"
        );
    }
}

#[test]
fn a_line_reset_to_the_default_look_is_written_onto_a_file_with_another_look() {
    let (file, map, mut event) = imported("s3b-all.ppen");
    let SpecialObject::Line { appearance, .. } = special_mut(&mut event, "LINE1") else {
        panic!("not a line");
    };
    assert!(appearance.is_some(), "the fixture line is double");
    *appearance = None;
    let out = export(&event, &map, &file, true);
    assert!(!out.text.contains("line-kind=\"double\""), "{}", out.text);
}

// ADR 0129: map exchange and map issue stops.

#[test]
fn a_new_file_gets_the_exchange_control_the_stop_kind_and_the_flip() {
    let (_, map, event) = imported("sampleevent8.ppen");
    let out = export_ppen(&event, &map, target(None, false)).unwrap();
    let raw = read(&out.text);
    let exchanges = raw.courses.iter().find(|c| c.name == "Exchanges").unwrap();
    let kind_of = |code: &str| raw.controls.iter().find(|c| c.code == code).unwrap().kind;
    assert!(
        exchanges
            .stops
            .iter()
            .any(|s| kind_of(&s.control) == freemapper_course::ControlKind::MapExchange)
    );
    let stop = |code: &str| exchanges.stops.iter().find(|s| s.control == code).unwrap();
    assert_eq!(
        stop("41").kind,
        Some(freemapper_course::ControlKind::MapExchange)
    );
    assert!(!stop("41").map_flip);
    assert!(stop("75").map_flip);
    assert!(out.text.contains("map-exchange=\"true\""));
}

#[test]
fn a_leg_into_an_added_exchange_is_written_taped_without_a_note() {
    let (file, map, mut event) = imported("lincoln-park.ppen");
    freemapper_courseplan::edit::add_passage(
        &mut event,
        None,
        "Short",
        freemapper_courseplan::edit::LegStart::After(0),
        ControlKind::MapExchange,
        MapPoint {
            x: 100.0,
            y: -115.0,
        },
        false,
    )
    .unwrap();
    let out = export(&event, &map, &file, true);
    assert!(
        out.notes
            .iter()
            .all(|n| !matches!(n, ExportNote::FlaggingImplied { .. })),
        "{:?}",
        out.notes
    );
    let raw = read(&out.text);
    let course = raw.courses.iter().find(|c| c.name == "Short").unwrap();
    assert_eq!(course.stops.len(), 5);
    assert!(course.legs[1].marked_route);
}

/// Lincoln Park with a map issue point between the start and the first control.
fn with_map_issue() -> Vec<u8> {
    let text = String::from_utf8(bytes("lincoln-park.ppen")).unwrap();
    let eol = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let control = format!(
        "  <control id=\"7\" kind=\"map-issue\">{eol}    <location x=\"138\" y=\"50\" />{eol}    <description box=\"all\" iof-2004-ref=\"13.6\" />{eol}  </control>{eol}"
    );
    let text = text.replacen(
        "  <course id=\"1\"",
        &format!("{control}  <course id=\"1\""),
        1,
    );
    let old = format!(
        "  <course-control id=\"1\" control=\"1\">{eol}    <next course-control=\"2\" />{eol}  </course-control>{eol}"
    );
    let new = format!(
        "  <course-control id=\"1\" control=\"1\">{eol}    <next course-control=\"7\" />{eol}  </course-control>{eol}  <course-control id=\"7\" control=\"7\">{eol}    <next course-control=\"2\" />{eol}  </course-control>{eol}"
    );
    assert!(text.contains(&old));
    text.replace(&old, &new).into_bytes()
}

#[test]
fn a_map_issue_point_is_kept_in_its_own_file_and_left_out_of_a_new_one() {
    let file = with_map_issue();
    let map = frame_map(&file);
    let import = import_ppen(&file, &map).unwrap();
    let event = valid_event(&import);
    let issue = event
        .controls
        .iter()
        .find(|c| c.kind == ControlKind::MapIssue)
        .expect("a map issue control");
    let code = issue.code.clone();
    // Onto its own file: byte identical, the point stays a map issue point.
    for linked in [true, false] {
        let out = export(&event, &map, &file, linked);
        assert_eq!(out.text.as_bytes(), file.as_slice(), "linked {linked}");
    }
    // Into a new file: left out with a note, and the leg runs on.
    let out = export_ppen(&event, &map, target(None, false)).unwrap();
    assert!(!out.text.contains("map-issue"), "{}", out.text);
    assert!(
        out.notes.iter().any(|n| matches!(n,
            ExportNote::MapIssueNotWritten { control, .. } if *control == code.0)),
        "{:?}",
        out.notes
    );
    let raw = read(&out.text);
    let course = raw.courses.iter().find(|c| c.name == "Short").unwrap();
    assert_eq!(course.stops.len(), 4);
}

#[test]
fn a_mark_set_on_a_stop_of_the_linked_file_is_written() {
    let (file, map, mut event) = imported("lincoln-park.ppen");
    freemapper_courseplan::edit::set_stop_exchange(&mut event, "Short", 0, Some(true)).unwrap();
    let out = export(&event, &map, &file, true);
    let raw = read(&out.text);
    let course = raw.courses.iter().find(|c| c.name == "Short").unwrap();
    assert_eq!(
        course.stops[1].kind,
        Some(freemapper_course::ControlKind::MapExchange)
    );
    assert!(course.stops[1].map_flip);
    // Taking the mark away again gives the file back byte for byte.
    freemapper_courseplan::edit::set_stop_exchange(&mut event, "Short", 0, None).unwrap();
    assert_eq!(
        export(&event, &map, &file, true).text.as_bytes(),
        file.as_slice()
    );
}

// ADR 0131: the map issue point before the start.

/// Lincoln Park with a map issue point before the start, as Purple Pen writes it.
fn with_leading_map_issue() -> Vec<u8> {
    let text = String::from_utf8(bytes("lincoln-park.ppen")).unwrap();
    let eol = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let control = format!(
        "  <control id=\"7\" kind=\"map-issue\">{eol}    <location x=\"138\" y=\"50\" />{eol}    <description box=\"all\" iof-2004-ref=\"13.6\" />{eol}  </control>{eol}"
    );
    let text = text.replacen(
        "  <course id=\"1\"",
        &format!("{control}  <course id=\"1\""),
        1,
    );
    let first = "<first course-control=\"1\" />";
    assert!(text.contains(first));
    let text = text.replacen(first, "<first course-control=\"7\" />", 1);
    let old = format!("  <course-control id=\"1\" control=\"1\">{eol}");
    assert!(text.contains(&old));
    let new = format!(
        "  <course-control id=\"7\" control=\"7\">{eol}    <next course-control=\"1\" />{eol}  </course-control>{eol}{old}"
    );
    text.replacen(&old, &new, 1).into_bytes()
}

fn leading() -> (Vec<u8>, MapDocument, Event) {
    let file = with_leading_map_issue();
    let map = frame_map(&file);
    let event = valid_event(&import_ppen(&file, &map).unwrap());
    let course = &event.courses[0];
    assert!(course.map_issue.is_some(), "{course:?}");
    (file, map, event)
}

/// The course "Short" of the exported text as a project course, read back.
fn reread(out: &PpenExport, map: &MapDocument) -> Course {
    let back = valid_event(&import_ppen(out.text.as_bytes(), map).unwrap());
    back.courses
        .into_iter()
        .find(|c| c.name == "Short")
        .unwrap()
}

fn issue_not_written(out: &PpenExport) -> bool {
    out.notes
        .iter()
        .any(|n| matches!(n, ExportNote::MapIssueNotWritten { .. }))
}

#[test]
fn a_leading_map_issue_is_kept_byte_for_byte_in_its_own_file() {
    let (file, map, event) = leading();
    for linked in [true, false] {
        let out = export(&event, &map, &file, linked);
        assert_eq!(out.text.as_bytes(), file.as_slice(), "linked {linked}");
    }
}

#[test]
fn a_new_issue_point_is_in_the_new_ppen() {
    let (_, map, mut event) = leading();
    let lead = course_mut(&mut event, "Short").map_issue.as_mut().unwrap();
    lead.bends = vec![MapPoint { x: 130.0, y: -60.0 }];
    let lead = lead.clone();
    let out = export_ppen(&event, &map, target(None, false)).unwrap();
    assert!(out.text.contains("kind=\"map-issue\""), "{}", out.text);
    assert!(!issue_not_written(&out), "{:?}", out.notes);
    // Read back, the course has the same lead and the same start.
    let back = reread(&out, &map);
    assert_eq!(back.map_issue.as_ref().map(|l| &l.bends), Some(&lead.bends));
    assert_eq!(back.start, "STA1");
    let again = valid_event(&import_ppen(out.text.as_bytes(), &map).unwrap());
    let point = again
        .controls
        .iter()
        .find(|c| c.kind == ControlKind::MapIssue)
        .unwrap();
    assert_eq!(point.issue_at, IssueAt::Beginning);
}

#[test]
fn middle_location_survives() {
    for at in [IssueAt::Middle, IssueAt::End] {
        let (_, map, mut event) = leading();
        let code = course_mut(&mut event, "Short")
            .map_issue
            .as_ref()
            .unwrap()
            .code
            .clone();
        let control = event.controls.iter_mut().find(|c| c.code == code).unwrap();
        control.issue_at = at;
        let out = export_ppen(&event, &map, target(None, false)).unwrap();
        let word = if at == IssueAt::Middle {
            "middle"
        } else {
            "end"
        };
        assert!(
            out.text.contains(&format!("map-issue-location=\"{word}\"")),
            "{}",
            out.text
        );
        let again = valid_event(&import_ppen(out.text.as_bytes(), &map).unwrap());
        let point = again
            .controls
            .iter()
            .find(|c| c.kind == ControlKind::MapIssue)
            .unwrap();
        assert_eq!(point.issue_at, at);
    }
}

#[test]
fn a_mid_course_point_is_still_noted() {
    let file = with_map_issue();
    let map = frame_map(&file);
    let event = valid_event(&import_ppen(&file, &map).unwrap());
    assert!(event.courses.iter().all(|c| c.map_issue.is_none()));
    let out = export_ppen(&event, &map, target(None, false)).unwrap();
    assert!(!out.text.contains("map-issue"), "{}", out.text);
    assert!(issue_not_written(&out), "{:?}", out.notes);
}

#[test]
fn a_change_of_the_course_keeps_the_leading_map_issue_in_the_linked_file() {
    let (file, map, mut event) = leading();
    let course = course_mut(&mut event, "Short");
    let bend = MapPoint { x: 130.0, y: -60.0 };
    course.map_issue.as_mut().unwrap().bends = vec![bend.clone()];
    course.climb_m = Some(10);
    let out = export(&event, &map, &file, true);
    assert!(!issue_not_written(&out), "{:?}", out.notes);
    assert!(
        out.notes
            .iter()
            .all(|n| !matches!(n, ExportNote::FlaggingImplied { .. })),
        "{:?}",
        out.notes
    );
    let back = reread(&out, &map);
    assert_eq!(back.map_issue, course_mut(&mut event, "Short").map_issue);
    assert_eq!(back.climb_m, Some(10));
    assert_eq!(back.start, "STA1");
}

#[test]
fn a_leading_map_issue_can_be_removed_from_and_added_to_the_linked_file() {
    let (file, map, mut event) = leading();
    let lead = course_mut(&mut event, "Short").map_issue.take().unwrap();
    let out = export(&event, &map, &file, true);
    assert_eq!(reread(&out, &map).map_issue, None);
    // Added again to the file without it: the control is still there, so it is written.
    let without = out.text.into_bytes();
    course_mut(&mut event, "Short").map_issue = Some(lead.clone());
    let out = export(&event, &map, &without, true);
    assert!(!issue_not_written(&out), "{:?}", out.notes);
    assert_eq!(reread(&out, &map).map_issue, Some(lead));
}

#[test]
fn a_map_issue_point_can_move_from_before_the_start_to_after_it_and_back() {
    let (file, map, mut event) = leading();
    let course = course_mut(&mut event, "Short");
    let code = course.map_issue.take().unwrap().code;
    ccs(course).insert(0, CourseControl::new(code.clone()));
    // Purple Pen marks the leg out of a map issue point.
    ccs(course)[0].taped = true;
    let out = export(&event, &map, &file, true);
    assert!(!issue_not_written(&out), "{:?}", out.notes);
    let mut back = reread(&out, &map);
    assert_eq!(back.map_issue, None);
    assert_eq!(ccs(&mut back)[0].code, code);
    assert_eq!(ccs(&mut back).len(), 3);
    let after = out.text.into_bytes();
    let (_, _, event) = leading();
    let out = export(&event, &map, &after, true);
    assert_eq!(reread(&out, &map).map_issue, event.courses[0].map_issue);
}

// ---- layer order of special objects (M3 P3, ADR 0130) ----

use freemapper_courseplan::edit::{SpecialOrder, order_special};

/// The kinds of the `special-object` elements in the order the file holds them.
fn special_kinds(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|l| l.trim().strip_prefix("<special-object "))
        .filter_map(|l| l.split("kind=\"").nth(1))
        .filter_map(|l| l.split('"').next())
        .map(str::to_owned)
        .collect()
}

fn layered_ids(event: &Event) -> Vec<String> {
    event
        .specials
        .iter()
        .filter(|s| {
            !matches!(
                s,
                SpecialObject::Start { .. } | SpecialObject::Finish { .. }
            )
        })
        .map(|s| s.id().to_owned())
        .collect()
}

#[test]
fn import_keeps_the_file_order_of_special_objects() {
    let (file, _map, event) = imported("specials.ppen");
    let text = String::from_utf8(file).unwrap();
    let file_ids: Vec<u32> = text
        .lines()
        .filter_map(|l| l.trim().strip_prefix("<special-object id=\""))
        .filter_map(|l| l.split('"').next()?.parse().ok())
        .collect();
    let project_ids: Vec<u32> = event
        .specials
        .iter()
        .filter(|s| {
            !matches!(
                s,
                SpecialObject::Start { .. } | SpecialObject::Finish { .. }
            )
        })
        .filter_map(SpecialObject::ppen_id)
        .collect();
    assert_eq!(project_ids, file_ids);
}

#[test]
fn reorder_reaches_the_linked_file() {
    let (file, map, mut event) = imported("specials.ppen");
    let before = special_kinds(&String::from_utf8(file.clone()).unwrap());
    let first = layered_ids(&event)[0].clone();
    order_special(&mut event, &first, SpecialOrder::Front).unwrap();
    let out = export(&event, &map, &file, true);
    let after = special_kinds(&out.text);
    let mut expected = before.clone();
    let moved = expected.remove(0);
    expected.push(moved);
    assert_eq!(after, expected);
}

#[test]
fn export_import_round_trip_keeps_the_changed_order() {
    let (file, map, mut event) = imported("specials.ppen");
    let last = layered_ids(&event).pop().unwrap();
    order_special(&mut event, &last, SpecialOrder::Back).unwrap();
    let out = export(&event, &map, &file, true);
    let back = import_ppen(out.text.as_bytes(), &map).unwrap();
    let kinds_back: Vec<String> = back
        .specials
        .iter()
        .filter(|s| {
            !matches!(
                s,
                SpecialObject::Start { .. } | SpecialObject::Finish { .. }
            )
        })
        .map(|s| s.id().to_owned())
        .collect();
    // Names are the importer's own; compare the order through the kinds.
    let kinds = |list: &[SpecialObject]| -> Vec<String> {
        list.iter()
            .filter(|s| {
                !matches!(
                    s,
                    SpecialObject::Start { .. } | SpecialObject::Finish { .. }
                )
            })
            .map(|s| format!("{:?}", std::mem::discriminant(s)))
            .collect()
    };
    assert_eq!(kinds(&back.specials), kinds(&event.specials));
    assert_eq!(kinds_back.len(), layered_ids(&event).len());
}

#[test]
fn export_from_scratch_writes_the_list_order() {
    let (_file, map, mut event) = imported("specials.ppen");
    let first = layered_ids(&event)[0].clone();
    order_special(&mut event, &first, SpecialOrder::Front).unwrap();
    let out = export_ppen(&event, &map, target(None, false)).unwrap();
    let kinds = special_kinds(&out.text);
    let expected: Vec<String> = {
        let mut k = special_kinds(&String::from_utf8(bytes("specials.ppen")).unwrap());
        let moved = k.remove(0);
        k.push(moved);
        k
    };
    assert_eq!(kinds, expected);
}

// ADR 0133: rectangle and ellipse.

#[test]
fn shapes_fixture_exports_byte_for_byte() {
    let (file, map, event) = imported("s3b-shapes.ppen");
    for linked in [true, false] {
        let out = export(&event, &map, &file, linked);
        assert_eq!(out.text.as_bytes(), file.as_slice(), "linked {linked}");
    }
}

fn dashed_red() -> LineAppearance {
    LineAppearance {
        kind: LineKind::Dashed,
        color: SpecialColor::Cmyk([0.0, 1.0, 1.0, 0.0]),
        width_mm: 0.6,
        gap_mm: Some(0.4),
        dash_mm: Some(1.5),
    }
}

#[test]
fn new_rectangle_and_ellipse_are_written_and_reimport_equal() {
    let (file, map, mut event) = imported("lincoln-park.ppen");
    let p = |x: f64, y: f64| MapPoint { x, y };
    event.specials.extend([
        SpecialObject::Rectangle {
            id: "RECT1".to_owned(),
            ppen_id: None,
            from: p(80.0, -100.0),
            to: p(110.0, -80.0),
            corner_radius_mm: 3.0,
            appearance: Some(dashed_red()),
            courses: vec!["Short".to_owned()],
        },
        SpecialObject::Ellipse {
            id: "ELLIPSE1".to_owned(),
            ppen_id: None,
            from: p(120.0, -100.0),
            to: p(150.0, -85.0),
            appearance: None,
            courses: vec![],
        },
    ]);
    for (base, linked) in [
        (Some(file.as_slice()), true),
        (Some(file.as_slice()), false),
        (None, true),
    ] {
        let out = export_ppen(&event, &map, target(base, linked)).unwrap();
        assert_eq!(
            raw_kinds(&out.text),
            ["rectangle", "ellipse"],
            "{}",
            out.text
        );
        assert!(out.text.contains("corner-radius=\"3\""), "{}", out.text);
        assert!(
            out.notes
                .iter()
                .all(|n| !matches!(n, ExportNote::SpecialSkipped { .. })),
            "{:?}",
            out.notes
        );
        let back = import_ppen(out.text.as_bytes(), &map).unwrap();
        for id in ["RECT1", "ELLIPSE1"] {
            let want = event.specials.iter().find(|s| s.id() == id).unwrap();
            let got = back.specials.iter().find(|s| s.id() == id).unwrap();
            assert_eq!(got.points(), want.points(), "{id}");
            assert_eq!(got.courses(), want.courses(), "{id}");
        }
        let SpecialObject::Rectangle {
            corner_radius_mm,
            appearance,
            ..
        } = back.specials.iter().find(|s| s.id() == "RECT1").unwrap()
        else {
            panic!("not a rectangle");
        };
        assert_eq!(*corner_radius_mm, 3.0);
        assert_eq!(*appearance, Some(dashed_red()));
    }
}

#[test]
fn a_moved_rectangle_changes_only_its_own_lines() {
    let (file, map, mut event) = imported("s3b-shapes.ppen");
    let SpecialObject::Rectangle { from, to, .. } = special_mut(&mut event, "RECT1") else {
        panic!("not a rectangle");
    };
    from.x -= 2.0;
    to.x -= 2.0;
    let out = export(&event, &map, &file, true);
    let changed = changed_lines(&String::from_utf8(file.clone()).unwrap(), &out.text);
    assert!(
        changed.iter().all(|l| l.contains("location")),
        "{changed:?}"
    );
    assert_eq!(changed.len(), 2, "{changed:?}");
    let back = import_ppen(out.text.as_bytes(), &map).unwrap();
    let want = event.specials.iter().find(|s| s.id() == "RECT1").unwrap();
    let got = back.specials.iter().find(|s| s.id() == "RECT1").unwrap();
    assert_eq!(got.points(), want.points());
    // The look and the corner radius of the file stay.
    assert!(out.text.contains("corner-radius=\"2\""));
}

#[test]
fn a_recoloured_ellipse_and_a_changed_radius_reach_the_file() {
    let (file, map, mut event) = imported("s3b-shapes.ppen");
    let SpecialObject::Ellipse { appearance, .. } = special_mut(&mut event, "ELLIPSE1") else {
        panic!("not an ellipse");
    };
    *appearance = Some(LineAppearance {
        kind: LineKind::Single,
        color: SpecialColor::Black,
        width_mm: 0.8,
        gap_mm: None,
        dash_mm: None,
    });
    let SpecialObject::Rectangle {
        corner_radius_mm,
        appearance,
        ..
    } = special_mut(&mut event, "RECT1")
    else {
        panic!("not a rectangle");
    };
    *corner_radius_mm = 5.0;
    *appearance = None;
    let out = export(&event, &map, &file, true);
    let back = import_ppen(out.text.as_bytes(), &map).unwrap();
    let SpecialObject::Ellipse { appearance, .. } =
        back.specials.iter().find(|s| s.id() == "ELLIPSE1").unwrap()
    else {
        panic!("not an ellipse");
    };
    let a = appearance.expect("the new look");
    assert_eq!((a.color, a.width_mm), (SpecialColor::Black, 0.8));
    let SpecialObject::Rectangle {
        corner_radius_mm,
        appearance,
        ..
    } = back.specials.iter().find(|s| s.id() == "RECT1").unwrap()
    else {
        panic!("not a rectangle");
    };
    assert_eq!(*corner_radius_mm, 5.0);
    // A look reset to the default is written out onto a file with another look.
    assert!(
        appearance.is_some_and(|a| a.kind == LineKind::Single && a.width_mm == 0.35),
        "{appearance:?}"
    );
    assert!(!out.text.contains("line-kind=\"dashed\""), "{}", out.text);
}

// ---- Texts of the description sheet (ADR 0134) ----

use freemapper_course::read_ppen_full;

fn extras_of(text: &str) -> freemapper_course::PpenExtras {
    read_ppen_full(text.as_bytes()).unwrap().2
}

fn control_extras(
    text: &str,
    extras: &freemapper_course::PpenExtras,
    code: &str,
) -> freemapper_course::extras::ControlExtras {
    let raw = read(text);
    let i = raw.controls.iter().position(|c| c.code == code).unwrap();
    extras.controls.get(&i).cloned().unwrap_or_default()
}

#[test]
fn a_changed_sheet_text_is_written_into_the_file_and_nothing_else() {
    let (file, map, mut event) = imported("sheet-texts.ppen");
    event.sources.ppen_extras = 1;
    let c = event
        .controls
        .iter_mut()
        .find(|c| c.code.0 == "31")
        .unwrap();
    c.sheet.text = Some("Look left".into());
    for linked in [true, false] {
        let out = export(&event, &map, &file, linked);
        let extras = extras_of(&out.text);
        let got = control_extras(&out.text, &extras, "31");
        assert_eq!(got.description_text.as_deref(), Some("Look left"));
        assert_eq!(got.text_before.as_deref(), Some("Above"));
        assert_eq!(got.text_after.as_deref(), Some("Below & <fence>"));
        let text = String::from_utf8(file.clone()).unwrap();
        assert_eq!(
            changed_lines(&text.replace("\r\n", "\n"), &out.text.replace("\r\n", "\n")).len(),
            1,
            "{}",
            out.text
        );
    }
}

#[test]
fn visit_lines_and_start_and_finish_texts_round_trip_through_a_patch() {
    let (file, map, mut event) = imported("sheet-texts.ppen");
    event.sources.ppen_extras = 1;
    ccs(course_mut(&mut event, "Short"))[1].sheet_after = Some("After 32".into());
    ccs(course_mut(&mut event, "Short"))[0].sheet_before = None;
    for s in &mut event.specials {
        if let SpecialObject::Finish { sheet, .. } = s {
            sheet.after = None;
            sheet.before = Some("Last".into());
        }
    }
    let out = export(&event, &map, &file, true);
    let back = import_ppen(out.text.as_bytes(), &map).unwrap();
    let CourseKind::Individual { controls } = &back.courses[0].kind else {
        panic!()
    };
    assert_eq!(controls[0].sheet_before, None);
    assert_eq!(controls[0].sheet_after.as_deref(), Some("Two lines|apart"));
    assert_eq!(controls[1].sheet_after.as_deref(), Some("After 32"));
    let fin = back
        .specials
        .iter()
        .find_map(|s| match s {
            SpecialObject::Finish { sheet, .. } => Some(sheet.clone()),
            _ => None,
        })
        .unwrap();
    assert_eq!((fin.before.as_deref(), fin.after), (Some("Last"), None));
}

#[test]
fn a_new_file_gets_the_texts_of_the_project() {
    let (file, map, event) = imported("sheet-texts.ppen");
    let out = export_ppen(&event, &map, target(None, true)).unwrap();
    let back = import_ppen(out.text.as_bytes(), &map).unwrap();
    let from = import_ppen(&file, &map).unwrap();
    for (a, b) in back.controls.iter().zip(&from.controls) {
        assert_eq!(a.sheet, b.sheet, "{}", a.code.0);
    }
    assert_eq!(back.courses[0].kind, from.courses[0].kind);
}

#[test]
fn texts_with_markup_and_line_breaks_survive_and_a_linked_project_below_the_level_keeps_the_files()
{
    let (file, map, mut event) = imported("sheet-texts.ppen");
    // A project that does not hold the level yet writes no entries: the file's texts stay.
    as_linked_before_texts(&mut event);
    let out = export(&event, &map, &file, true);
    assert!(out.text.as_bytes() == file.as_slice(), "the file changed");
    // On a file that is not the linked one, the project's texts are the truth, empty ones included.
    let out = export(&event, &map, &file, false);
    let extras = extras_of(&out.text);
    let got = control_extras(&out.text, &extras, "31");
    assert_eq!(got.description_text, None);
    // Markup and a line break are escaped and come back.
    event.sources.ppen_extras = 1;
    event
        .controls
        .iter_mut()
        .find(|c| c.code.0 == "31")
        .unwrap()
        .sheet
        .text = Some("a <b> & \"c\"\nd".into());
    let out = export(&event, &map, &file, true);
    let back = import_ppen(out.text.as_bytes(), &map).unwrap();
    let c = back.controls.iter().find(|c| c.code.0 == "31").unwrap();
    assert_eq!(c.sheet.text.as_deref(), Some("a <b> & \"c\"\nd"));
}

#[test]
fn an_entry_keeps_the_punch_pattern_and_a_text_the_project_cannot_hold() {
    // The file has punch patterns; the project holds the texts (level 1) but not yet the patterns.
    let (file, map, mut event) = imported("sampleevent8.ppen");
    event.sources.ppen_extras = 1;
    for linked in [true, false] {
        let out = export(&event, &map, &file, linked);
        assert_eq!(out.text.as_bytes(), file.as_slice(), "linked {linked}");
    }
    assert!(
        !extras_of(&String::from_utf8(file).unwrap())
            .controls
            .is_empty()
    );

    // A line of 250 characters is left out of the project; the entry carries it over.
    let long = "x".repeat(250);
    let text = String::from_utf8(bytes("sheet-texts.ppen")).unwrap();
    let file = text.replace(">Above<", &format!(">{long}<")).into_bytes();
    let map = frame_map(&file);
    let import = import_ppen(&file, &map).unwrap();
    assert!(import.notes.iter().any(|n| matches!(
        n,
        freemapper_courseplan::ppen_import::ImportNote::SheetTextDropped { .. }
    )));
    let mut event = valid_event(&import);
    event.sources.ppen_extras = 1;
    let out = export(&event, &map, &file, true);
    assert_eq!(out.text.as_bytes(), file.as_slice());
}

// ---- Take-over of the texts for a project linked before (level 1, ADR 0134) ----

/// The project as a version before the texts left it: linked, without texts and description settings,
/// and without the level.
fn as_linked_before_texts(event: &mut Event) {
    event.sources.ppen_extras = 0;
    event.descriptions = None;
    for c in &mut event.controls {
        c.sheet = Default::default();
    }
    for s in &mut event.specials {
        if let SpecialObject::Start { sheet, .. } | SpecialObject::Finish { sheet, .. } = s {
            *sheet = Default::default();
        }
    }
    for c in &mut event.courses {
        ccs(c).iter_mut().for_each(|cc| {
            cc.sheet_before = None;
            cc.sheet_after = None;
        });
    }
}

#[test]
fn a_project_linked_before_keeps_the_files_texts_on_export() {
    let (file, map, original) = imported("sheet-texts.ppen");
    let mut event = original.clone();
    as_linked_before_texts(&mut event);
    // Without the take-over a plain export leaves the file's texts alone.
    assert_eq!(export(&event, &map, &file, true).text.as_bytes(), file);

    let notes = adopt_course_data(&mut event, &map, map_kind(&map), &file).unwrap();
    let adopted = |what: &str| {
        notes
            .iter()
            .any(|n| matches!(n, ExportNote::SheetTextAdopted { what: w, .. } if *w == what))
    };
    assert!(
        adopted("text") && adopted("line before") && adopted("line after"),
        "{notes:?}"
    );
    assert!(
        adopted("standard") && adopted("language") && adopted("symbol text"),
        "{notes:?}"
    );
    // bit 1 is the texts; the punch card of the file adds bit 2 (ADR 0135)
    assert_eq!(event.sources.ppen_extras & 1, 1);
    assert_eq!(event.controls, original.controls);
    assert_eq!(event.specials, original.specials);
    assert_eq!(event.courses, original.courses);
    assert_eq!(event.descriptions, original.descriptions);
    let out = export(&event, &map, &file, true);
    assert_eq!(out.text.as_bytes(), file.as_slice());
    // Taking over twice changes nothing.
    assert!(
        adopt_course_data(&mut event, &map, map_kind(&map), &file)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn a_project_that_holds_some_texts_keeps_its_own_and_takes_the_missing_ones() {
    let (file, map, original) = imported("sheet-texts.ppen");
    let mut event = original.clone();
    as_linked_before_texts(&mut event);
    let c = event
        .controls
        .iter_mut()
        .find(|c| c.code.0 == "31")
        .unwrap();
    c.sheet.text = Some("Mine".into());
    adopt_course_data(&mut event, &map, map_kind(&map), &file).unwrap();
    let c = event.controls.iter().find(|c| c.code.0 == "31").unwrap();
    assert_eq!(c.sheet.text.as_deref(), Some("Mine"));
    assert_eq!(c.sheet.before.as_deref(), Some("Above"));
    // bit 1 is the texts; the punch card of the file adds bit 2 (ADR 0135)
    assert_eq!(event.sources.ppen_extras & 1, 1);
}

#[test]
fn after_the_take_over_a_cleared_line_is_removed_from_the_file() {
    let (file, map, mut event) = imported("sheet-texts.ppen");
    as_linked_before_texts(&mut event);
    adopt_course_data(&mut event, &map, map_kind(&map), &file).unwrap();
    event
        .controls
        .iter_mut()
        .find(|c| c.code.0 == "31")
        .unwrap()
        .sheet
        .before = None;
    let out = export(&event, &map, &file, true);
    assert!(!out.text.contains(">Above<"), "{}", out.text);
    assert!(out.text.contains(">Below &amp; &lt;fence&gt;<"));
    let text = String::from_utf8(file).unwrap();
    assert_eq!(text.lines().count(), out.text.lines().count() + 1);
}

#[test]
fn a_file_without_texts_does_not_raise_the_level() {
    // A file with neither texts nor a description language.
    let text = String::from_utf8(bytes("lincoln-park.ppen")).unwrap();
    let file = text
        .replace("    <descriptions lang=\"en\" />\r\n", "")
        .into_bytes();
    assert!(!String::from_utf8_lossy(&file).contains("<descriptions"));
    let map = frame_map(&file);
    let mut event = valid_event(&import_ppen(&file, &map).unwrap());
    as_linked_before_texts(&mut event);
    let notes = adopt_course_data(&mut event, &map, map_kind(&map), &file).unwrap();
    assert!(
        !notes
            .iter()
            .any(|n| matches!(n, ExportNote::SheetTextAdopted { .. }))
    );
    assert_eq!(event.sources.ppen_extras & 1, 0);
}

// ---- Description settings and custom symbol texts (ADR 0134) ----

fn settings(
    standard: Option<freemapper_courseplan_model::DescriptionStandard>,
    language: Option<&str>,
) -> freemapper_courseplan_model::DescriptionSettings {
    freemapper_courseplan_model::DescriptionSettings {
        standard,
        language: language.map(str::to_owned),
        symbols: Vec::new(),
    }
}

#[test]
fn a_new_file_uses_the_standard_and_language_of_the_project() {
    use freemapper_courseplan_model::DescriptionStandard;
    let (file, map, mut event) = imported("lincoln-park.ppen");
    // Absent: 2018 and the language of the call, as before.
    event.descriptions = None;
    let out = export_ppen(&event, &map, target(None, true)).unwrap();
    assert!(out.text.contains(r#"description="2018""#), "{}", out.text);
    assert!(
        out.text.contains(r#"<descriptions lang="en""#),
        "{}",
        out.text
    );
    event.descriptions = Some(settings(Some(DescriptionStandard::Iof2004), Some("de")));
    let out = export_ppen(&event, &map, target(None, true)).unwrap();
    assert!(out.text.contains(r#"description="2004""#), "{}", out.text);
    assert!(
        out.text.contains(r#"<descriptions lang="de""#),
        "{}",
        out.text
    );
    // The file reads back as 2004 with the same descriptions.
    let back = import_ppen(out.text.as_bytes(), &map).unwrap();
    assert_eq!(
        back.descriptions.unwrap().standard,
        Some(DescriptionStandard::Iof2004)
    );
    let _ = file;
}

#[test]
fn a_2004_file_notes_what_2004_cannot_hold() {
    use freemapper_courseplan_model::DescriptionStandard;
    let (_, map, mut event) = imported("lincoln-park.ppen");
    let c = &mut event.controls[0];
    c.description = ControlDescription {
        d: Some("2.10".into()),
        e: Some("5.2".into()),
        ..Default::default()
    };
    event.descriptions = Some(settings(Some(DescriptionStandard::Iof2004), None));
    let out = export_ppen(&event, &map, target(None, true)).unwrap();
    assert!(
        out.notes.iter().any(|n| matches!(
            n,
            ExportNote::SymbolNotInStandard { id, standard, .. } if id == "2.10" && standard == "2004"
        )),
        "{:?}",
        out.notes
    );
}

#[test]
fn a_symbol_text_round_trips_through_both_exports() {
    use freemapper_courseplan_model::{CustomSymbolText, SymbolTextEntry};
    let (file, map, mut event) = imported("lincoln-park.ppen");
    let symbol = CustomSymbolText {
        symbol: "6.2".into(),
        show_key: true,
        texts: vec![
            SymbolTextEntry {
                lang: "en".into(),
                plural: false,
                gender: String::new(),
                case: String::new(),
                modified_case: String::new(),
                text: "garden <flamingo> & friends".into(),
            },
            SymbolTextEntry {
                lang: "de".into(),
                plural: true,
                gender: "n".into(),
                case: "dative".into(),
                modified_case: "genitive".into(),
                text: "Gartenflamingos".into(),
            },
        ],
    };
    event
        .descriptions
        .get_or_insert_with(Default::default)
        .symbols
        .push(symbol.clone());
    for out in [
        export_ppen(&event, &map, target(None, true)).unwrap(),
        export(&event, &map, &file, true),
        export(&event, &map, &file, false),
    ] {
        let back = import_ppen(out.text.as_bytes(), &map).unwrap();
        assert_eq!(
            back.descriptions.unwrap().symbols,
            vec![symbol.clone()],
            "{}",
            out.text
        );
    }
    // Removing it removes it from the file, once the project holds the level.
    event.sources.ppen_extras = 1;
    let with = export(&event, &map, &file, true);
    event.descriptions.as_mut().unwrap().symbols.clear();
    let out = export(&event, &map, with.text.as_bytes(), true);
    assert!(!out.text.contains("custom-symbol-text"), "{}", out.text);
}

#[test]
fn visit_lines_follow_their_control_when_the_course_changed() {
    let (file, map, original) = imported("sheet-texts.ppen");
    let mut event = original.clone();
    as_linked_before_texts(&mut event);
    // The lines of the file sit on the first visit of "Short"; the project put another control before it.
    let wanted = original
        .courses
        .iter()
        .find(|c| c.name == "Short")
        .map(|c| {
            ccs_ref(c)
                .iter()
                .find(|cc| cc.sheet_before.is_some() || cc.sheet_after.is_some())
                .cloned()
                .expect("a visit with lines")
        })
        .unwrap();
    {
        let short = event
            .courses
            .iter_mut()
            .find(|c| c.name == "Short")
            .unwrap();
        let visits = ccs(short);
        let last = visits.last().unwrap().clone();
        assert!(last.code != wanted.code);
        let mut front = last;
        front.sheet_before = None;
        front.sheet_after = None;
        visits.insert(0, front);
    }
    adopt_course_data(&mut event, &map, map_kind(&map), &file).unwrap();
    let short = event.courses.iter().find(|c| c.name == "Short").unwrap();
    let got = ccs_ref(short)
        .iter()
        .find(|cc| cc.code == wanted.code)
        .unwrap();
    assert_eq!(got.sheet_before, wanted.sheet_before);
    assert_eq!(got.sheet_after, wanted.sheet_after);
}

fn ccs_ref(
    course: &freemapper_courseplan_model::Course,
) -> &Vec<freemapper_courseplan_model::CourseControl> {
    match &course.kind {
        freemapper_courseplan_model::CourseKind::Individual { controls } => controls,
        _ => panic!("not individual"),
    }
}

// ---- Punch patterns and the punch card (ADR 0135) ----

fn punch_of(text: &str, code: &str) -> Option<freemapper_course::extras::PunchPattern> {
    let extras = extras_of(text);
    control_extras(text, &extras, code).punch
}

fn pattern(rows: &str) -> freemapper_courseplan_model::Punch {
    freemapper_courseplan_model::Punch::parse_list(rows).unwrap()
}

/// A project as one linked before level 2 was there: it has no punch and no card, and the marker is 0.
fn as_linked_before_punch(event: &mut Event) {
    event.sources.ppen_extras &= !2;
    event.punch_card = None;
    event.controls.iter_mut().for_each(|c| c.punch = None);
}

#[test]
fn a_linked_export_of_an_imported_file_keeps_its_punch_bytes() {
    let (file, map, event) = imported("sampleevent8.ppen");
    let out = export(&event, &map, &file, true);
    let (a, b) = (
        extras_of(&String::from_utf8(file.clone()).unwrap()),
        extras_of(&out.text),
    );
    assert_eq!(a.event.punch_card, b.event.punch_card);
    for code in ["38", "41"] {
        let was = String::from_utf8(file.clone()).unwrap();
        assert_eq!(punch_of(&was, code), punch_of(&out.text, code), "{code}");
    }
    assert!(punch_of(&out.text, "38").is_some());
}

#[test]
fn a_new_file_gets_the_punch_patterns_and_the_card_of_the_project() {
    let (_, map, event) = imported("sampleevent8.ppen");
    let out = export_ppen(&event, &map, target(None, true)).unwrap();
    let p = punch_of(&out.text, "38").expect("a pattern");
    assert_eq!(p.size, 7);
    assert_eq!(
        p.dots.iter().filter(|d| **d).count(),
        5,
        "the five dots of control 38"
    );
    let card = extras_of(&out.text).event.punch_card.expect("a card");
    assert_eq!((card.rows, card.columns), (Some(3), Some(8)));
}

#[test]
fn a_changed_pattern_and_card_reach_a_linked_file_and_nothing_else_changes() {
    let (file, map, mut event) = imported("sampleevent8.ppen");
    let c = event
        .controls
        .iter_mut()
        .find(|c| c.code.0 == "38")
        .unwrap();
    c.punch = Some(pattern(
        "1000000,0000000,0000000,0000000,0000000,0000000,0000001",
    ));
    event.punch_card = Some(freemapper_courseplan_model::PunchCard {
        rows: Some(5),
        columns: None,
        left_to_right: Some(false),
        top_to_bottom: Some(true),
    });
    let out = export(&event, &map, &file, true);
    let p = punch_of(&out.text, "38").unwrap();
    assert!(p.dots[0] && p.dots[48] && p.dots.iter().filter(|d| **d).count() == 2);
    let was = String::from_utf8(file.clone()).unwrap();
    assert_eq!(punch_of(&was, "41"), punch_of(&out.text, "41"));
    let card = extras_of(&out.text).event.punch_card.unwrap();
    assert_eq!(card.rows, Some(5));
    assert_eq!(card.top_to_bottom, Some(true));
    assert_eq!(card.left_to_right, Some(false));
}

#[test]
fn a_cleared_pattern_is_removed_from_the_file_at_level_two() {
    let (file, map, mut event) = imported("sampleevent8.ppen");
    assert_eq!(event.sources.ppen_extras & 2, 0, "valid_event starts at 0");
    event.sources.ppen_extras |= 2;
    event
        .controls
        .iter_mut()
        .find(|c| c.code.0 == "38")
        .unwrap()
        .punch = None;
    let out = export(&event, &map, &file, true);
    assert_eq!(punch_of(&out.text, "38"), None);
    assert!(punch_of(&out.text, "41").is_some());
}

#[test]
fn a_project_linked_before_keeps_the_files_punch_on_export() {
    let (file, map, original) = imported("sampleevent8.ppen");
    let mut event = original.clone();
    as_linked_before_punch(&mut event);
    // Without the take-over a plain export leaves the file's punch alone.
    let plain = export(&event, &map, &file, true);
    let was = String::from_utf8(file.clone()).unwrap();
    assert_eq!(punch_of(&plain.text, "38"), punch_of(&was, "38"));
    assert_eq!(
        extras_of(&plain.text).event.punch_card,
        extras_of(&was).event.punch_card
    );

    let notes = adopt_course_data(&mut event, &map, map_kind(&map), &file).unwrap();
    let adopted = |what: &str| {
        notes
            .iter()
            .any(|n| matches!(n, ExportNote::SheetTextAdopted { what: w, .. } if *w == what))
    };
    assert!(
        adopted("punch pattern") && adopted("punch card"),
        "{notes:?}"
    );
    assert_eq!(event.sources.ppen_extras & 2, 2);
    assert_eq!(event.controls, original.controls);
    assert_eq!(event.punch_card, original.punch_card);
    let out = export(&event, &map, &file, true);
    assert_eq!(punch_of(&out.text, "38"), punch_of(&was, "38"));
    assert_eq!(out.text.as_bytes(), plain.text.as_bytes());
    // Taking over twice changes nothing.
    assert!(
        adopt_course_data(&mut event, &map, map_kind(&map), &file)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn after_the_take_over_a_cleared_pattern_is_removed_from_the_file() {
    let (file, map, mut event) = imported("sampleevent8.ppen");
    as_linked_before_punch(&mut event);
    adopt_course_data(&mut event, &map, map_kind(&map), &file).unwrap();
    event
        .controls
        .iter_mut()
        .find(|c| c.code.0 == "38")
        .unwrap()
        .punch = None;
    let out = export(&event, &map, &file, true);
    assert_eq!(punch_of(&out.text, "38"), None);
    assert!(punch_of(&out.text, "41").is_some());
}

#[test]
fn a_project_that_holds_some_patterns_keeps_its_own_and_takes_the_missing_ones() {
    let (file, map, original) = imported("sampleevent8.ppen");
    let mut event = original.clone();
    as_linked_before_punch(&mut event);
    event
        .controls
        .iter_mut()
        .find(|c| c.code.0 == "38")
        .unwrap()
        .punch = Some(pattern("1"));
    adopt_course_data(&mut event, &map, map_kind(&map), &file).unwrap();
    let c38 = event.controls.iter().find(|c| c.code.0 == "38").unwrap();
    assert_eq!(c38.punch, Some(pattern("1")));
    let c41 = event.controls.iter().find(|c| c.code.0 == "41").unwrap();
    assert!(c41.punch.is_some());
}

#[test]
fn the_punch_level_does_not_claim_the_texts() {
    // A file with a punch card and no texts raises only bit 2, so a text added later is still taken over.
    let (file, map, mut event) = imported("lincoln-park.ppen");
    as_linked_before_punch(&mut event);
    adopt_course_data(&mut event, &map, map_kind(&map), &file).unwrap();
    assert_eq!(event.sources.ppen_extras, 2);
}

#[test]
fn a_removed_card_stays_in_the_file_and_a_file_without_one_gets_none() {
    // Core keeps the file's value for one that is absent.
    let (file, map, mut event) = imported("sampleevent8.ppen");
    event.sources.ppen_extras |= 2;
    event.punch_card = None;
    let out = export(&event, &map, &file, true);
    let card = extras_of(&out.text)
        .event
        .punch_card
        .expect("the card stays");
    assert_eq!(card.rows, Some(3));
    let (file, map, mut event) = imported("lincoln-park.ppen");
    let bare = String::from_utf8(file).unwrap().replace(
        "    <punch-card rows=\"3\" columns=\"8\" left-to-right=\"true\" top-to-bottom=\"false\" />\r\n",
        "",
    );
    assert!(!bare.contains("punch-card"));
    event.sources.ppen_extras |= 2;
    event.punch_card = None;
    let out = export(&event, &map, bare.as_bytes(), true);
    assert!(!out.text.contains("punch-card"));
}

#[test]
fn the_standard_and_language_are_written_on_a_linked_file_below_both_levels() {
    // A file without a punch card, a project that holds neither texts nor punch, but names a standard.
    let (file, map, mut event) = imported("lincoln-park.ppen");
    let bare = String::from_utf8(file).unwrap().replace(
        "    <punch-card rows=\"3\" columns=\"8\" left-to-right=\"true\" top-to-bottom=\"false\" />\r\n",
        "",
    );
    assert!(!bare.contains("punch-card"));
    event.sources.ppen_extras = 0;
    event.punch_card = None;
    event.descriptions = Some(freemapper_courseplan_model::DescriptionSettings {
        standard: Some(freemapper_courseplan_model::DescriptionStandard::Iof2004),
        language: Some("de".into()),
        symbols: Vec::new(),
    });
    let out = export(&event, &map, bare.as_bytes(), true);
    let extras = extras_of(&out.text);
    assert_eq!(extras.event.description_standard.as_deref(), Some("2004"));
    assert_eq!(extras.event.description_lang.as_deref(), Some("de"));
}

#[test]
fn taking_over_the_texts_keeps_the_punch_bit() {
    let (file, map, mut event) = imported("sheet-texts.ppen");
    as_linked_before_texts(&mut event);
    event.sources.ppen_extras = 2;
    adopt_course_data(&mut event, &map, map_kind(&map), &file).unwrap();
    assert_eq!(event.sources.ppen_extras, 3);
}

// ---- Appearance (ADR 0136) ----

use freemapper_courseplan_model::{Appearance, Blend, ScaleSizes};

fn appearance_of(text: &str) -> Option<freemapper_course::extras::Appearance> {
    extras_of(text).event.appearance
}

/// A project as one linked before bit 4 was there: no appearance, and the marker has no bit 4.
fn as_linked_before_appearance(event: &mut Event) {
    event.sources.ppen_extras &= !4;
    event.appearance = None;
}

/// The `course-appearance`, `descriptions` and `ocad` lines of an event, with the rest of the file kept.
fn without_appearance_lines(text: &str) -> String {
    text.lines()
        .filter(|l| {
            let t = l.trim_start();
            !(t.starts_with("<course-appearance")
                || t.starts_with("<descriptions ")
                || t.starts_with("<ocad "))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn a_linked_export_of_an_imported_file_keeps_its_appearance_bytes() {
    for name in [
        "sampleevent8.ppen",
        "appearance.ppen",
        "luebeck-sprint-pp4-changed.ppen",
        "lincoln-park.ppen",
    ] {
        let (file, map, event) = imported(name);
        let out = export(&event, &map, &file, true);
        let was = String::from_utf8(file.clone()).unwrap();
        assert_eq!(appearance_of(&out.text), appearance_of(&was), "{name}");
        // The same bytes as before the project held an appearance, which wrote none.
        let mut old = event.clone();
        as_linked_before_appearance(&mut old);
        let before = export(&old, &map, &file, true);
        assert_eq!(out.text.as_bytes(), before.text.as_bytes(), "{name}");
    }
}

#[test]
fn a_new_file_gets_the_appearance_of_the_project() {
    let (_, map, event) = imported("appearance.ppen");
    let want = event.appearance.clone().expect("the fixture has values");
    let out = export_ppen(&event, &map, target(None, true)).unwrap();
    let got = import_ppen(out.text.as_bytes(), &map).unwrap();
    assert_eq!(got.appearance, Some(want));
    // a project with no appearance writes none
    let mut bare = event.clone();
    bare.appearance = None;
    let out = export_ppen(&bare, &map, target(None, true)).unwrap();
    assert_eq!(
        import_ppen(out.text.as_bytes(), &map).unwrap().appearance,
        None
    );
}

#[test]
fn a_changed_appearance_reaches_a_linked_file_and_nothing_else_changes() {
    let (file, map, mut event) = imported("sampleevent8.ppen");
    {
        let a = event.appearance.as_mut().unwrap();
        a.circle_size_ratio = Some(2.0);
        a.number_font = Some("Arial".into());
        a.blend = Some(Blend::Layer { map_layer: 3 });
        a.purple_cmyk = Some([0.0, 1.0, 0.5, 0.0]);
        a.descriptions_purple = Some(true);
        a.ocad_overprint = Some(true);
    }
    let out = export(&event, &map, &file, true);
    let got = import_ppen(out.text.as_bytes(), &map).unwrap();
    assert_eq!(got.appearance, event.appearance);
    let was = String::from_utf8(file).unwrap();
    assert_eq!(
        without_appearance_lines(&out.text),
        without_appearance_lines(&was)
    );
}

#[test]
fn a_value_the_project_leaves_absent_keeps_the_files_value() {
    let (file, map, mut event) = imported("sampleevent8.ppen");
    event.sources.ppen_extras |= 4;
    event.appearance.as_mut().unwrap().auto_leg_gap_mm = None;
    let out = export(&event, &map, &file, true);
    let got = import_ppen(out.text.as_bytes(), &map).unwrap().appearance;
    assert_eq!(got.unwrap().auto_leg_gap_mm, Some(3.5), "core keeps it");
    event.appearance = None;
    let out = export(&event, &map, &file, true);
    assert_eq!(
        appearance_of(&out.text),
        appearance_of(&String::from_utf8(file).unwrap())
    );
}

/// What the stops of the individual courses hold that depends on the item scaling.
type StopKeeps = (
    String,
    usize,
    Vec<(i64, i64)>,
    Vec<(i64, i64)>,
    Option<(i64, i64)>,
);

fn gaps_and_numbers(event: &Event) -> Vec<StopKeeps> {
    let round = |x: f64| (x * 100.0).round() as i64;
    let mut out = Vec::new();
    for c in &event.courses {
        let CourseKind::Individual { controls } = &c.kind else {
            continue;
        };
        for (i, cc) in controls.iter().enumerate() {
            out.push((
                c.name.clone(),
                i,
                cc.circle_gaps
                    .iter()
                    .map(|g| (round(g.start), round(g.end)))
                    .collect(),
                cc.leg_gaps
                    .iter()
                    .map(|g| (round(g.from), round(g.to)))
                    .collect(),
                // The import moves a placement that all visits share to the control.
                cc.number
                    .as_ref()
                    .or(event
                        .controls
                        .iter()
                        .find(|c| c.code == cc.code)
                        .and_then(|c| c.number.as_ref()))
                    .map(|n| (round(n.direction), round(n.gap_mm))),
            ));
        }
    }
    out
}

#[test]
fn export_uses_the_project_scaling_for_gaps_and_numbers() {
    let (file, map, mut event) = imported("lincoln-park.ppen");
    // Give the first course explicit number places, so that there is something to keep.
    {
        let course = event.courses.first_mut().unwrap();
        for (i, cc) in ccs(course).iter_mut().enumerate() {
            cc.number = Some(NumberPlacement {
                direction: 20.0 + 70.0 * i as f64,
                gap_mm: 1.0 + i as f64,
            });
        }
    }
    let before = gaps_and_numbers(&event);
    assert!(
        before.iter().any(|(_, _, g, _, _)| !g.is_empty()),
        "the file has circle gaps"
    );
    for scaling in [
        ScaleSizes::None,
        ScaleSizes::RelativeToMap,
        ScaleSizes::RelativeTo15000,
    ] {
        event.sources.ppen_extras |= 4;
        event
            .appearance
            .get_or_insert_with(Appearance::default)
            .scale_sizes = Some(scaling);
        let out = export(&event, &map, &file, true);
        let got = import_ppen(out.text.as_bytes(), &map).unwrap();
        assert_eq!(
            got.appearance.as_ref().and_then(|a| a.scale_sizes),
            Some(scaling)
        );
        let reread = valid_event(&got);
        assert_eq!(gaps_and_numbers(&reread), before, "{scaling:?}");
    }
}

#[test]
fn a_new_file_with_a_scaling_keeps_gaps_and_numbers_too() {
    let (_, map, mut event) = imported("lincoln-park.ppen");
    {
        let course = event.courses.first_mut().unwrap();
        for (i, cc) in ccs(course).iter_mut().enumerate() {
            cc.number = Some(NumberPlacement {
                direction: 30.0 + 50.0 * i as f64,
                gap_mm: 1.5,
            });
        }
    }
    let before = gaps_and_numbers(&event);
    event.appearance = Some(Appearance {
        scale_sizes: Some(ScaleSizes::RelativeTo15000),
        ..Appearance::default()
    });
    let out = export_ppen(&event, &map, target(None, true)).unwrap();
    let got = valid_event(&import_ppen(out.text.as_bytes(), &map).unwrap());
    assert_eq!(gaps_and_numbers(&got), before);
}

#[test]
fn a_project_linked_before_keeps_the_files_appearance_on_export() {
    let (file, map, original) = imported("appearance.ppen");
    let mut event = original.clone();
    as_linked_before_appearance(&mut event);
    // Without the take-over a plain export leaves the file's values alone.
    let plain = export(&event, &map, &file, true);
    let was = String::from_utf8(file.clone()).unwrap();
    assert_eq!(appearance_of(&plain.text), appearance_of(&was));

    let notes = adopt_course_data(&mut event, &map, map_kind(&map), &file).unwrap();
    assert!(
        notes.iter().any(
            |n| matches!(n, ExportNote::SheetTextAdopted { what, .. } if *what == "appearance")
        ),
        "{notes:?}"
    );
    assert_eq!(event.sources.ppen_extras & 4, 4);
    assert_eq!(event.appearance, original.appearance);
    let out = export(&event, &map, &file, true);
    assert_eq!(out.text.as_bytes(), plain.text.as_bytes());
    // Taking over twice changes nothing.
    assert!(
        adopt_course_data(&mut event, &map, map_kind(&map), &file)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn a_project_that_holds_some_values_keeps_its_own_and_takes_the_missing_ones() {
    let (file, map, original) = imported("appearance.ppen");
    let mut event = original.clone();
    as_linked_before_appearance(&mut event);
    event.appearance = Some(Appearance {
        circle_size_ratio: Some(3.0),
        ..Appearance::default()
    });
    adopt_course_data(&mut event, &map, map_kind(&map), &file).unwrap();
    let a = event.appearance.as_ref().unwrap();
    assert_eq!(a.circle_size_ratio, Some(3.0), "its own value wins");
    assert_eq!(
        a.line_width_ratio,
        Some(0.8),
        "the missing one comes from the file"
    );
    assert_eq!(a.blend, Some(Blend::Layer { map_layer: 4 }));
    assert_eq!(event.sources.ppen_extras & 4, 4);
}

#[test]
fn after_the_take_over_the_files_value_is_deleted_by_nothing() {
    // Core keeps the file's value for one the project has no value for (ADR 0136).
    let (file, map, mut event) = imported("appearance.ppen");
    as_linked_before_appearance(&mut event);
    adopt_course_data(&mut event, &map, map_kind(&map), &file).unwrap();
    event.appearance.as_mut().unwrap().number_font = None;
    let out = export(&event, &map, &file, true);
    assert_eq!(
        appearance_of(&out.text).unwrap().number_font.as_deref(),
        Some("Arial")
    );
}

#[test]
fn the_appearance_bit_does_not_claim_the_texts_or_the_punch() {
    // A file with appearance values and nothing else raises only bit 4.
    let (file, map, mut event) = imported("appearance.ppen");
    let bare = String::from_utf8(file).unwrap().replace(
        "    <punch-card rows=\"3\" columns=\"8\" left-to-right=\"true\" top-to-bottom=\"false\" />\r\n",
        "",
    );
    as_linked_before_appearance(&mut event);
    event.sources.ppen_extras = 0;
    event.punch_card = None;
    adopt_course_data(&mut event, &map, map_kind(&map), bare.as_bytes()).unwrap();
    assert_eq!(event.sources.ppen_extras, 4);
}

#[test]
fn a_file_without_appearance_values_does_not_raise_the_bit() {
    let (file, map, mut event) = imported("lincoln-park.ppen");
    as_linked_before_appearance(&mut event);
    adopt_course_data(&mut event, &map, map_kind(&map), &file).unwrap();
    assert_eq!(event.sources.ppen_extras & 4, 0);
    assert_eq!(event.appearance, None);
}

#[test]
fn the_three_levels_stand_alone_and_in_every_combination() {
    for held in 0u32..8 {
        let (file, map, mut event) = imported("sampleevent8.ppen");
        // The project holds nothing the file has, and has the bits `held` set.
        event.sources.ppen_extras = 0;
        event.punch_card = None;
        event.appearance = None;
        event.descriptions = None;
        event.controls.iter_mut().for_each(|c| {
            c.punch = None;
            c.sheet = Default::default();
        });
        event.sources.ppen_extras = held;
        adopt_course_data(&mut event, &map, map_kind(&map), &file).unwrap();
        // sampleevent8 has symbol texts (1), punch patterns (2) and appearance values (4).
        assert_eq!(
            event.sources.ppen_extras & 7,
            held | takes(held),
            "held {held}"
        );
        // Each bit takes over its own values and only those.
        assert_eq!(
            event.appearance.is_some(),
            held & 4 == 0,
            "appearance, held {held}"
        );
        assert_eq!(
            event.punch_card.is_some(),
            held & 2 == 0,
            "punch, held {held}"
        );
        assert_eq!(
            event
                .descriptions
                .as_ref()
                .is_some_and(|d| !d.symbols.is_empty()),
            held & 1 == 0,
            "texts, held {held}"
        );
    }

    /// The bits that the take-over raises for a project that holds `held`: every one the file has.
    fn takes(held: u32) -> u32 {
        7 & !held
    }
}

#[test]
fn a_changed_course_and_a_new_scaling_keep_numbers_and_gaps_too() {
    // A file with number offsets at every stop; one course differs from it after the change.
    let (file, map, mut event) = imported("luebeck-sprint-pp4-changed.ppen");
    let name = event.courses[0].name.clone();
    {
        let course = course_mut(&mut event, &name);
        let at = course.start_bends.len();
        course.start_bends.insert(at, MapPoint { x: 0.0, y: 0.0 });
    }
    let before = gaps_and_numbers(&event);
    assert!(
        before.iter().any(|(_, _, _, _, n)| n.is_some()),
        "the file has numbers"
    );
    event.sources.ppen_extras |= 4;
    event.appearance = Some(Appearance {
        scale_sizes: Some(ScaleSizes::RelativeTo15000),
        ..Appearance::default()
    });
    let out = export(&event, &map, &file, true);
    let got = valid_event(&import_ppen(out.text.as_bytes(), &map).unwrap());
    assert_eq!(gaps_and_numbers(&got), before);
}
