// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashSet;

use freemapper_course::{FitError, Special};
use freemapper_courseplan_model::{
    CircleGap, Control, ControlDescription, ControlKind, Course, CourseControl, CourseKind,
    FlagKind, FlagPart, LegGap, MapPoint, NumberPlacement, SpecialObject,
};

use super::*;
use crate::check::testing::{map, point_object};
use crate::omap::MapDocument;

/// A sprint map at 1:4000 whose objects span (0, -200) to (200, 200) map mm, so that every point of
/// the test files (y up, 0 to 200 mm) lies on it after the fit.
fn sprint_map() -> MapDocument {
    map(
        4000,
        vec![point_object(0, 0.0, -200.0), point_object(0, 200.0, 200.0)],
    )
}

/// A `.ppen` at map scale 1:`scale` with `body` after the event.
fn ppen_at(scale: u32, body: &str) -> String {
    format!(
        r#"<course-scribe-event>
  <event id="1"><title>Test</title><map kind="none" scale="{scale}" /></event>
{body}
</course-scribe-event>"#
    )
}

fn ppen(body: &str) -> String {
    ppen_at(4000, body)
}

fn import(body: &str) -> PpenImport {
    import_ppen(ppen(body).as_bytes(), &sprint_map()).unwrap()
}

/// Start 1 at (10, 10), finish 2 at (100, 10) and normal controls 3 (code 31) at (30, 30), 4 (code
/// 32) at (60, 60), with descriptions given by `extra` per control id.
fn controls(extra: &[(u32, &str)]) -> String {
    let more = |id: u32| {
        extra
            .iter()
            .filter(|(i, _)| *i == id)
            .map(|(_, x)| *x)
            .collect::<String>()
    };
    format!(
        r#"  <control id="1" kind="start"><location x="10" y="10" />{}</control>
  <control id="2" kind="finish"><location x="100" y="10" />{}</control>
  <control id="3" kind="normal"><code>31</code><location x="30" y="30" />{}</control>
  <control id="4" kind="normal"><code>32</code><location x="60" y="60" />{}</control>
"#,
        more(1),
        more(2),
        more(3),
        more(4)
    )
}

/// A normal course `name` with id `id` over the controls of `chain` (control ids), with course-control
/// ids from `first` on; `cc_extra` adds children to the course-control of a control id.
fn course(
    id: u32,
    name: &str,
    first: u32,
    chain: &[u32],
    options: &str,
    cc_extra: &[(u32, &str)],
) -> String {
    let mut out = format!(
        r#"  <course id="{id}" kind="normal" order="{id}"><name>{name}</name><first course-control="{first}" />{options}</course>
"#
    );
    for (i, control) in chain.iter().enumerate() {
        let cc = first + i as u32;
        let next = if i + 1 < chain.len() {
            format!(r#"<next course-control="{}" />"#, cc + 1)
        } else {
            String::new()
        };
        let extra: String = cc_extra
            .iter()
            .filter(|(c, _)| c == control)
            .map(|(_, x)| *x)
            .collect();
        out.push_str(&format!(
            r#"  <course-control id="{cc}" control="{control}">{next}{extra}</course-control>
"#
        ));
    }
    out
}

fn plain_course() -> String {
    course(
        1,
        "A",
        1,
        &[1, 3, 4, 2],
        r#"<options print-scale="4000" />"#,
        &[],
    )
}

fn control<'a>(import: &'a PpenImport, code: &str) -> &'a Control {
    import
        .controls
        .iter()
        .find(|c| c.code.0 == code)
        .unwrap_or_else(|| panic!("no control {code} in {:?}", import.controls))
}

fn course_named<'a>(import: &'a PpenImport, name: &str) -> &'a Course {
    import
        .courses
        .iter()
        .find(|c| c.name == name)
        .unwrap_or_else(|| panic!("no course {name} in {:?}", import.courses))
}

fn course_controls(course: &Course) -> &[CourseControl] {
    match &course.kind {
        CourseKind::Individual { controls } => controls,
        other => panic!("not individual: {other:?}"),
    }
}

fn pt(x: f64, y: f64) -> MapPoint {
    MapPoint { x, y }
}

/// Half the width of the box of a one-digit number on a sprint map.
fn half_box() -> f64 {
    crate::numbers::number_box_mm(crate::map::MapKind::Sprint, 1).0 / 2.0
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 0.01
}

#[test]
fn normal_control_keeps_code_position_and_ppen_id() {
    let got = import(&format!("{}{}", controls(&[]), plain_course()));
    let c = control(&got, "31");
    assert_eq!(c.kind, ControlKind::Control);
    // y up in the file, y down in the project.
    assert_eq!(c.map_mm, pt(30.0, -30.0));
    assert_eq!(c.ppen_id, Some(3));
    assert_eq!(c.description, ControlDescription::default());
    assert_eq!(control(&got, "32").ppen_id, Some(4));
    assert_eq!(course_named(&got, "A").ppen_id, Some(1));
    assert_eq!(got.controls.len(), 2, "start and finish are no controls");
}

#[test]
fn start_and_finish_become_special_objects() {
    let got = import(&format!("{}{}", controls(&[]), plain_course()));
    assert_eq!(
        got.specials,
        vec![
            SpecialObject::Start {
                id: "STA1".to_owned(),
                ppen_id: Some(1),
                map_mm: pt(10.0, -10.0),
                description: Default::default(),
                sheet: Default::default(),
            },
            SpecialObject::Finish {
                id: "FIN1".to_owned(),
                ppen_id: Some(2),
                map_mm: pt(100.0, -10.0),
                description: Default::default(),
                sheet: Default::default(),
            },
        ]
    );
    let a = course_named(&got, "A");
    assert_eq!(a.start, "STA1");
    assert_eq!(a.finish, "FIN1");
    let codes: Vec<&str> = course_controls(a)
        .iter()
        .map(|c| c.code.0.as_str())
        .collect();
    assert_eq!(codes, ["31", "32"]);
    assert!(a.classes.is_empty(), "Purple Pen has no classes");
    assert!(got.notes.is_empty(), "{:?}", got.notes);
}

#[test]
fn crossing_point_keeps_kind() {
    let body = format!(
        r#"{}  <control id="5" kind="crossing-point"><location x="45" y="45" /><description box="all" iof-2004-ref="13.3" /></control>
{}"#,
        controls(&[]),
        course(1, "A", 1, &[1, 3, 5, 4, 2], "", &[])
    );
    let got = import(&body);
    let x = control(&got, "CROSS1");
    assert_eq!(x.kind, ControlKind::CrossingPoint);
    assert_eq!(x.map_mm, pt(45.0, -45.0));
    assert_eq!(x.description.c.as_deref(), Some("15.3"));
    let codes: Vec<&str> = course_controls(course_named(&got, "A"))
        .iter()
        .map(|c| c.code.0.as_str())
        .collect();
    assert_eq!(codes, ["31", "CROSS1", "32"]);
}

#[test]
fn course_stops_follow_the_chain_with_bends_and_taped_legs() {
    let legs = r#"  <leg id="1" start-control="1" end-control="3"><flagging kind="all" /></leg>
  <leg id="2" start-control="3" end-control="4"><bends><location x="40" y="35" /><location x="50" y="45" /></bends></leg>
  <leg id="3" start-control="4" end-control="2"><flagging kind="all" /><bends><location x="80" y="20" /></bends></leg>
"#;
    let got = import(&format!("{}{}{legs}", controls(&[]), plain_course()));
    let a = course_named(&got, "A");
    assert!(a.start_taped);
    assert!(a.start_bends.is_empty());
    let ccs = course_controls(a);
    assert_eq!(ccs[0].bends, vec![pt(40.0, -35.0), pt(50.0, -45.0)]);
    assert!(!ccs[0].taped);
    assert_eq!(ccs[1].bends, vec![pt(80.0, -20.0)]);
    assert!(ccs[1].taped);
}

#[test]
fn number_location_becomes_direction_and_gap() {
    // Sprint map: circle 6 mm, line 0.35 mm, so the outer radius is 3.175 mm; the box of a one-digit
    // number is as wide as the renderer draws it (3.23 mm, `half_box`) and 4 mm high. Ratio 1 (print scale =
    // map scale).
    let right = r#"<number-location x="6" y="0" />"#;
    let up = r#"<number-location x="0" y="7" />"#;
    let into = r#"<number-location x="2" y="0" />"#;
    let body = format!(
        "{}{}{}",
        controls(&[]),
        course(
            1,
            "A",
            1,
            &[1, 3, 4, 2],
            r#"<options print-scale="4000" />"#,
            &[(3, right), (4, right)]
        ),
        course(
            2,
            "B",
            11,
            &[1, 3, 4, 2],
            r#"<options print-scale="4000" />"#,
            &[(3, right), (4, up)]
        ),
    );
    let got = import(&body);
    // Both courses put 31 to the east: one central placement.
    let central = control(&got, "31").number.clone().expect("central number");
    assert!(close(central.direction, 0.0), "{central:?}");
    assert!(
        close(central.gap_mm, 6.0 - 3.175 - half_box()),
        "{central:?}"
    );
    for name in ["A", "B"] {
        assert_eq!(course_controls(course_named(&got, name))[0].number, None);
    }
    // 32 differs between the courses: one placement per course.
    assert_eq!(control(&got, "32").number, None);
    let a = course_controls(course_named(&got, "A"))[1]
        .number
        .clone()
        .unwrap();
    assert!(
        close(a.direction, 0.0) && close(a.gap_mm, 6.0 - 3.175 - half_box()),
        "{a:?}"
    );
    let b = course_controls(course_named(&got, "B"))[1]
        .number
        .clone()
        .unwrap();
    // Up in the file is north on the map: 90 degrees.
    assert!(
        close(b.direction, 90.0) && close(b.gap_mm, 5.0 - 3.175),
        "{b:?}"
    );
    assert!(got.notes.is_empty(), "{:?}", got.notes);

    let inside = import(&format!(
        "{}{}",
        controls(&[]),
        course(
            1,
            "A",
            1,
            &[1, 3, 4, 2],
            r#"<options print-scale="4000" />"#,
            &[(3, into)]
        )
    ));
    let n = control(&inside, "31").number.clone().unwrap();
    assert!(close(n.gap_mm, 2.0 - half_box() - 3.175), "{n:?}");
    assert_eq!(
        inside.notes,
        vec![ImportNote::NumberIntoCircle {
            control: "31".to_owned()
        }]
    );
}

#[test]
fn description_columns_c_to_h_map_to_iof_2024_ids() {
    let d31 = r#"<description box="C" iof-2004-ref="0.1N" /><description box="D" iof-2004-ref="5.24" /><description box="E" iof-2004-ref="8.4" /><description box="F" iof-2004-ref="9.1high" /><description box="G" iof-2004-ref="11.8NE" /><description box="H" iof-2004-ref="12.4" />"#;
    let d32 = r#"<description box="D" iof-2004-ref="5.2" /><description box="F" iof-2004-ref="10.1single" /><description box="G" iof-2004-ref="11.15" /><description box="H" iof-2004-ref="12.1" />"#;
    let got = import(&format!(
        "{}{}",
        controls(&[(3, d31), (4, d32)]),
        plain_course()
    ));
    let some = |s: &str| Some(s.to_owned());
    assert_eq!(
        control(&got, "31").description,
        ControlDescription {
            c: some("0.1N"),
            d: some("5.22"),
            e: some("8.4"),
            f: some("9.1"),
            g: some("12.7NE"),
            h: some("13.3"),
            f_text: None,
        }
    );
    // "Crossing (objects of the same kind)": the 2024 standard names both features, so D goes to E too.
    assert_eq!(
        control(&got, "32").description,
        ControlDescription {
            c: None,
            d: some("5.2"),
            e: some("5.2"),
            f: some("10.1"),
            g: some("12.14"),
            h: some("13.1"),
            f_text: None,
        }
    );
    assert!(got.notes.is_empty(), "{:?}", got.notes);
}

#[test]
fn bend_in_column_g_moves_to_column_f() {
    let d =
        r#"<description box="D" iof-2004-ref="5.2" /><description box="G" iof-2004-ref="11.7" />"#;
    let got = import(&format!("{}{}", controls(&[(3, d)]), plain_course()));
    let desc = &control(&got, "31").description;
    assert_eq!(desc.f.as_deref(), Some("11.1"));
    assert_eq!(desc.g, None);
}

#[test]
fn unmapped_2004_symbol_is_only_noted_not_kept() {
    let d = r#"<description box="D" iof-2004-ref="1.99" /><description box="H" iof-2004-ref="12.3" /><description box="F">5x5|3</description>"#;
    let got = import(&format!("{}{}", controls(&[(3, d)]), plain_course()));
    let desc = &control(&got, "31").description;
    // 2004 12.3 is not 2024 12.3 ("West part"): an id without a 2024 counterpart stays out of the column.
    assert_eq!(desc.d, None);
    assert_eq!(desc.h, None);
    assert_eq!(desc.f, None);
    // The text of column F is kept (ADR 0105), so no note names it as lost.
    assert_eq!(desc.f_text.as_deref(), Some("5x5|3"));
    assert_eq!(
        got.notes,
        vec![
            ImportNote::UnmappedSymbol {
                control: "31".to_owned(),
                column: 'D',
                id: "1.99".to_owned(),
            },
            ImportNote::UnmappedSymbol {
                control: "31".to_owned(),
                column: 'H',
                id: "12.3".to_owned(),
            },
        ]
    );
}

#[test]
fn secondary_title_is_imported_without_a_note() {
    let got = import_course_data(
        r#"<secondary-title>Men|Women</secondary-title><options print-scale="5000" climb="35.4" />"#,
    );
    let a = course_named(&got, "A");
    assert_eq!(a.climb_m, Some(35));
    assert_eq!(a.planned_print_scale, Some(5000));
    assert_eq!(a.secondary_title.as_deref(), Some("Men|Women"));
    assert_eq!(got.notes, vec![]);
}

#[test]
fn length_override_is_imported() {
    let got = import_course_data(r#"<options course-length="2100.25" />"#);
    assert_eq!(course_named(&got, "A").length_override_m, Some(2100.25));
    assert_eq!(got.notes, vec![]);
}

#[test]
fn load_hide_and_first_number_are_imported() {
    let body = format!(
        "{}{}",
        controls(&[]),
        course(
            1,
            "A",
            1,
            &[1, 3, 4, 2],
            r#"<options load="0" hide-from-reports="true" />"#,
            &[]
        )
        .replace(
            r#"<first course-control="1" />"#,
            r#"<first course-control="1" control-number="7" />"#
        )
    );
    let got = import(&body);
    let a = course_named(&got, "A");
    assert_eq!(
        (a.load, a.hide_from_reports, a.first_control_number),
        (Some(0), true, 7)
    );
    assert_eq!(got.notes, vec![]);
}

#[test]
fn course_without_course_data_gets_the_defaults() {
    let got = import_course_data("");
    let a = course_named(&got, "A");
    assert_eq!(a.secondary_title, None);
    assert_eq!(a.length_override_m, None);
    assert_eq!(a.load, None);
    assert!(!a.hide_from_reports);
    assert_eq!(a.first_control_number, 1);
    assert_eq!(a.start_flag_part, None);
    assert!(course_controls(a).iter().all(|c| c.flag_part.is_none()));
}

#[test]
fn first_number_over_limit_is_dropped_with_a_note() {
    let body = format!("{}{}", controls(&[]), plain_course()).replace(
        r#"<first course-control="1" />"#,
        r#"<first course-control="1" control-number="10000" />"#,
    );
    let got = import(&body);
    assert_eq!(course_named(&got, "A").first_control_number, 1);
    assert_eq!(got.notes, vec![value_dropped("first control number")]);
}

#[test]
fn length_over_limit_is_dropped_with_a_note() {
    let got = import_course_data(r#"<options course-length="1000000" load="100001" />"#);
    let a = course_named(&got, "A");
    assert_eq!((a.length_override_m, a.load), (None, None));
    assert_eq!(
        got.notes,
        vec![value_dropped("length"), value_dropped("load")]
    );
}

#[test]
fn secondary_title_over_limit_is_dropped_with_a_note() {
    let got = import_course_data("<secondary-title>a|b|c|d|e</secondary-title>");
    assert_eq!(course_named(&got, "A").secondary_title, None);
    assert_eq!(got.notes, vec![value_dropped("secondary title")]);
}

fn flag_leg(id: u32, from: u32, to: u32, flagging: &str, bends: &[(f64, f64)]) -> String {
    let bends: String = bends
        .iter()
        .map(|(x, y)| format!(r#"<location x="{x}" y="{y}" />"#))
        .collect();
    format!(
        r#"  <leg id="{id}" start-control="{from}" end-control="{to}">{flagging}<bends>{bends}</bends></leg>
"#
    )
}

#[test]
fn beginning_end_and_middle_parts_are_imported_as_bend_indexes() {
    let legs = [
        flag_leg(
            1,
            1,
            3,
            r#"<flagging kind="beginning-part" x="20" y="15" />"#,
            &[(20.0, 15.0)],
        ),
        flag_leg(
            2,
            3,
            4,
            r#"<flagging kind="end-part" x="50" y="45" />"#,
            &[(40.0, 35.0), (50.0, 45.0)],
        ),
        flag_leg(
            3,
            4,
            2,
            r#"<flagging kind="map-issue-middle" x="80" y="20" />"#,
            &[(80.0, 20.0)],
        ),
    ]
    .concat();
    let got = import(&format!("{}{}{legs}", controls(&[]), plain_course()));
    let a = course_named(&got, "A");
    let part = |kind, bend| Some(FlagPart { kind, bend });
    assert_eq!(a.start_flag_part, part(FlagKind::Beginning, 0));
    assert!(!a.start_taped);
    let ccs = course_controls(a);
    assert_eq!(ccs[0].flag_part, part(FlagKind::End, 1));
    assert_eq!(ccs[1].flag_part, part(FlagKind::Middle, 0));
    assert!(ccs.iter().all(|c| !c.taped));
    assert_eq!(got.notes, vec![]);
}

#[test]
fn flag_part_whose_point_is_no_bend_is_dropped_with_a_note() {
    let legs = [
        flag_leg(
            1,
            1,
            3,
            r#"<flagging kind="beginning-part" x="21" y="15" />"#,
            &[(20.0, 15.0)],
        ),
        flag_leg(
            2,
            3,
            4,
            r#"<flagging kind="end-part" x="1" y="1" />"#,
            &[(40.0, 35.0)],
        ),
    ]
    .concat();
    let got = import(&format!("{}{}{legs}", controls(&[]), plain_course()));
    let a = course_named(&got, "A");
    assert_eq!(a.start_flag_part, None);
    assert!(course_controls(a).iter().all(|c| c.flag_part.is_none()));
    assert_eq!(
        got.notes,
        vec![
            ImportNote::FlagPartDropped {
                course: "A".to_owned(),
                control: None,
            },
            ImportNote::FlagPartDropped {
                course: "A".to_owned(),
                control: Some("31".to_owned()),
            },
        ]
    );
}

/// Course A runs from control 3 through the map exchange 5 to control 4.
fn across_an_exchange(into: &str, out: &str) -> PpenImport {
    let body = format!(
        r#"{}  <control id="5" kind="map-exchange"><location x="45" y="45" /></control>
{}{}{}"#,
        controls(&[]),
        course(1, "A", 1, &[1, 3, 5, 4, 2], "", &[]),
        flag_leg(1, 3, 5, into, &[(35.0, 40.0)]),
        flag_leg(2, 5, 4, out, &[(50.0, 55.0)]),
    );
    import(&body)
}

#[test]
fn flag_part_on_the_leg_out_of_a_map_exchange_is_kept_on_that_leg() {
    // Purple Pen tapes the leg into a map exchange as a whole; the leg out can hold a part.
    let got = across_an_exchange("", r#"<flagging kind="end-part" x="50" y="55" />"#);
    let ccs = course_controls(course_named(&got, "A"));
    assert_eq!(ccs.len(), 3);
    // Purple Pen tapes the leg into an exchange on its own, and the reader says so.
    assert!(ccs[0].taped && ccs[0].flag_part.is_none());
    assert_eq!(
        ccs[1].flag_part,
        Some(FlagPart {
            kind: FlagKind::End,
            bend: 0
        })
    );
    assert!(got.notes.is_empty(), "{:?}", got.notes);
}

#[test]
fn all_across_a_map_exchange_tapes_both_legs() {
    let all = r#"<flagging kind="all" />"#;
    let got = across_an_exchange(all, all);
    let ccs = course_controls(course_named(&got, "A"));
    assert!(ccs[0].taped && ccs[1].taped);
    assert!(got.notes.is_empty(), "{:?}", got.notes);
}

/// Course A over the controls 31 and 32, `inner` between its name and its first control or after.
fn import_course_data(inner: &str) -> PpenImport {
    import(&format!(
        "{}{}",
        controls(&[]),
        course(1, "A", 1, &[1, 3, 4, 2], inner, &[])
    ))
}

fn value_dropped(field: &'static str) -> ImportNote {
    ImportNote::CourseValueDropped {
        course: "A".to_owned(),
        field,
    }
}

#[test]
fn number_offsets_are_read_with_the_width_of_the_printed_number() {
    let at = [(3, r#"<number-location x="5" y="0" />"#)];
    let body = format!(
        "{}{}",
        controls(&[]),
        course(
            1,
            "A",
            1,
            &[1, 3, 4, 2],
            r#"<options print-scale="4000" />"#,
            &at
        )
    );
    let one = import(&body);
    let two = import(&body.replace(
        r#"<first course-control="1" />"#,
        r#"<first course-control="1" control-number="10" />"#,
    ));
    let gap = |i: &PpenImport| control(i, "31").number.as_ref().unwrap().gap_mm;
    assert!(
        gap(&two) < gap(&one),
        "a wider box at the same centre is closer to the circle: {} and {}",
        gap(&two),
        gap(&one)
    );
}

#[test]
fn special_objects_map_to_their_counterparts() {
    let specials = r#"  <special-object id="1" kind="out-of-bounds"><location x="10" y="10" /><location x="20" y="10" /><location x="20" y="20" /><courses all="true" /></special-object>
  <special-object id="2" kind="dangerous-area"><location x="30" y="10" /><location x="40" y="10" /><location x="40" y="20" /><courses><course course="2" /></courses></special-object>
  <special-object id="3" kind="forbidden-route"><location x="50" y="50" /></special-object>
  <special-object id="4" kind="first-aid"><location x="70" y="70" /><courses><course course="1" /><course course="2" /></courses></special-object>
  <special-object id="5" kind="water"><location x="80" y="80" /></special-object>
  <special-object id="6" kind="boundary"><location x="1" y="1" /><location x="2" y="2" /></special-object>
  <special-object id="7" kind="line"><location x="1" y="1" /><location x="2" y="2" /></special-object>
  <special-object id="8" kind="text"><text>Hi</text><location x="1" y="5" /><location x="5" y="1" /></special-object>
  <special-object id="9" kind="white-out"><location x="1" y="1" /><location x="5" y="1" /><location x="5" y="5" /></special-object>
"#;
    let body = format!(
        "{}{}{}{specials}",
        controls(&[]),
        plain_course(),
        course(2, "B", 11, &[1, 4, 2], "", &[])
    );
    let got = import(&body);
    let names = |v: &[&str]| v.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    assert_eq!(
        got.specials[2..],
        [
            SpecialObject::OutOfBoundsArea {
                id: "OOB1".to_owned(),
                ppen_id: Some(1),
                polygon: vec![pt(10.0, -10.0), pt(20.0, -10.0), pt(20.0, -20.0)],
                courses: vec![],
            },
            SpecialObject::DangerousArea {
                id: "DANGER1".to_owned(),
                ppen_id: Some(2),
                polygon: vec![pt(30.0, -10.0), pt(40.0, -10.0), pt(40.0, -20.0)],
                courses: names(&["B"]),
            },
            SpecialObject::ForbiddenRoute {
                id: "FORBID1".to_owned(),
                ppen_id: Some(3),
                points: vec![pt(50.0, -50.0)],
                courses: vec![],
            },
            SpecialObject::FirstAid {
                id: "AID1".to_owned(),
                ppen_id: Some(4),
                map_mm: pt(70.0, -70.0),
                courses: names(&["A", "B"]),
            },
            SpecialObject::Water {
                id: "WATER1".to_owned(),
                ppen_id: Some(5),
                map_mm: pt(80.0, -80.0),
                courses: vec![],
            },
            SpecialObject::Boundary {
                id: "BOUNDARY1".to_owned(),
                ppen_id: Some(6),
                points: vec![pt(1.0, -1.0), pt(2.0, -2.0)],
                courses: vec![],
            },
            SpecialObject::Line {
                id: "LINE1".to_owned(),
                ppen_id: Some(7),
                points: vec![pt(1.0, -1.0), pt(2.0, -2.0)],
                appearance: None,
                courses: vec![],
            },
            SpecialObject::Text {
                id: "TEXT1".to_owned(),
                ppen_id: Some(8),
                map_mm: pt(1.0, -5.0),
                text: "Hi".to_owned(),
                size_mm: 4.0,
                style: freemapper_courseplan_model::TextStyle {
                    auto_size: true,
                    box_width_mm: Some(4.0),
                    box_height_mm: Some(4.0),
                    ..Default::default()
                },
                courses: vec![],
            },
            SpecialObject::WhiteOut {
                id: "WHITEOUT1".to_owned(),
                ppen_id: Some(9),
                polygon: vec![pt(1.0, -1.0), pt(5.0, -1.0), pt(5.0, -5.0)],
                courses: vec![],
            },
        ]
    );
    assert_eq!(got.notes, vec![]);
}

#[test]
fn marked_route_special_becomes_a_marked_route() {
    let raw = read(ppen(&format!("{}{}", controls(&[]), plain_course())).as_bytes()).unwrap();
    let mut fitted = freemapper_course::fit(raw, &sprint_map(), &FitOptions::default())
        .unwrap()
        .event;
    fitted.specials.push(Special::MarkedRoute {
        id: None,
        path: vec![MapCoord::new(1000, -2000), MapCoord::new(3000, -4000)],
        courses: CourseFilter::Only(vec!["A".to_owned()]),
    });
    let got = from_fitted(fitted, MapKind::Sprint);
    assert_eq!(
        got.specials.last(),
        Some(&SpecialObject::MarkedRoute {
            id: "ROUTE1".to_owned(),
            ppen_id: None,
            points: vec![pt(1.0, -2.0), pt(3.0, -4.0)],
            courses: vec!["A".to_owned()],
        })
    );
}

#[test]
fn special_of_skipped_courses_only_is_left_out() {
    let specials = r#"  <special-object id="5" kind="water"><location x="80" y="80" /><courses><course course="3" /></courses></special-object>
"#;
    let score = r#"  <course id="3" kind="score" order="3"><name>S</name><first course-control="21" /></course>
  <course-control id="21" control="3" />
"#;
    let got = import(&format!(
        "{}{}{score}{specials}",
        controls(&[]),
        plain_course()
    ));
    assert_eq!(got.specials.len(), 2, "{:?}", got.specials);
    assert_eq!(
        got.notes,
        vec![
            ImportNote::Skipped {
                course: "S".to_owned(),
                why: "no start",
            },
            ImportNote::SpecialWithoutCourse { kind: "water" },
        ]
    );
}

#[test]
fn variation_course_is_skipped_and_named() {
    let body = format!(
        r#"{}{}  <course id="2" kind="normal" order="2"><name>Fork</name><first course-control="11" /></course>
  <course-control id="11" control="1"><next course-control="12" /></course-control>
  <course-control id="12" control="3" variation="A"><next course-control="13" /></course-control>
  <course-control id="13" control="2" />
"#,
        controls(&[]),
        plain_course()
    );
    let got = import(&body);
    assert_eq!(
        got.courses
            .iter()
            .map(|c| c.name.as_str())
            .collect::<Vec<_>>(),
        ["A"]
    );
    assert_eq!(
        got.notes,
        vec![ImportNote::Skipped {
            course: "Fork".to_owned(),
            why: "variations",
        }]
    );
}

#[test]
fn course_without_start_or_finish_is_skipped() {
    let body = format!(
        "{}{}{}",
        controls(&[]),
        course(1, "NoStart", 1, &[3, 4, 2], "", &[]),
        course(2, "NoFinish", 11, &[1, 3, 4], "", &[])
    );
    let got = import(&body);
    assert!(got.courses.is_empty());
    assert_eq!(
        got.notes,
        vec![
            ImportNote::Skipped {
                course: "NoStart".to_owned(),
                why: "no start",
            },
            ImportNote::Skipped {
                course: "NoFinish".to_owned(),
                why: "no finish",
            },
        ]
    );
}

#[test]
fn map_exchange_control_becomes_a_stop() {
    let body = format!(
        r#"{}  <control id="5" kind="map-exchange"><location x="45" y="45" /></control>
{}  <leg id="1" start-control="3" end-control="5"><bends><location x="35" y="40" /></bends></leg>
  <leg id="2" start-control="5" end-control="4"><bends><location x="50" y="55" /></bends></leg>
"#,
        controls(&[]),
        course(1, "A", 1, &[1, 3, 5, 4, 2], "", &[])
    );
    let got = import(&body);
    let x = got.controls.iter().find(|c| c.code.0 == "XCHG1").unwrap();
    assert_eq!(x.kind, ControlKind::MapExchange);
    assert_eq!(x.map_mm, pt(45.0, -45.0));
    let ccs = course_controls(course_named(&got, "A"));
    let codes: Vec<&str> = ccs.iter().map(|c| c.code.0.as_str()).collect();
    assert_eq!(codes, ["31", "XCHG1", "32"]);
    assert_eq!(ccs[0].bends, vec![pt(35.0, -40.0)]);
    assert_eq!(ccs[1].bends, vec![pt(50.0, -55.0)]);
    assert!(!ccs[1].exchange && !ccs[1].flip);
    assert!(got.notes.is_empty(), "{:?}", got.notes);
}

#[test]
fn exchange_at_a_normal_control_sets_the_flag_and_the_flip() {
    let body = format!(
        "{}{}",
        controls(&[]),
        course(1, "A", 1, &[1, 3, 4, 2], "", &[(3, ""), (4, "")])
            .replace(r#"control="3">"#, r#"control="3" map-exchange="true">"#)
            .replace(
                r#"control="4">"#,
                r#"control="4" map-exchange="true" map-flip="true">"#
            )
    );
    let got = import(&body);
    let ccs = course_controls(course_named(&got, "A"));
    assert!(ccs[0].exchange && !ccs[0].flip);
    assert!(ccs[1].exchange && ccs[1].flip);
    assert!(got.notes.is_empty(), "{:?}", got.notes);
}

#[test]
fn mid_course_map_issue_becomes_a_stop_and_no_start() {
    let body = format!(
        r#"{}  <control id="6" kind="map-issue"><location x="20" y="20" /></control>
{}"#,
        controls(&[]),
        course(1, "A", 1, &[1, 6, 3, 4, 2], "", &[])
    );
    let got = import(&body);
    let issue = got
        .controls
        .iter()
        .find(|c| c.kind == ControlKind::MapIssue)
        .unwrap();
    assert_eq!(issue.map_mm, pt(20.0, -20.0));
    assert!(got.specials.iter().all(|s| s.id() != issue.code.0));
    let ccs = course_controls(course_named(&got, "A"));
    assert_eq!(ccs[0].code, issue.code);
    assert_eq!(ccs.len(), 3);
    assert!(got.notes.is_empty(), "{:?}", got.notes);
}

#[test]
fn map_issue_as_first_stop_stays_the_start_with_a_note() {
    let body = format!(
        r#"{}  <control id="6" kind="map-issue"><location x="20" y="20" /></control>
{}"#,
        controls(&[]),
        course(1, "A", 1, &[6, 3, 4, 2], "", &[])
    );
    let got = import(&body);
    assert!(got.controls.iter().all(|c| c.kind != ControlKind::MapIssue));
    assert!(
        got.notes
            .iter()
            .any(|n| matches!(n, ImportNote::MapIssueAsStart { .. })),
        "{:?}",
        got.notes
    );
}

/// Control 6 is a map issue point at (20, 20) in the file.
fn issue_control() -> String {
    format!(
        r#"{}  <control id="6" kind="map-issue"><location x="20" y="20" /></control>
"#,
        controls(&[])
    )
}

// Purple Pen puts the map issue point before the start (ADR 0131).
#[test]
fn map_issue_before_the_start_keeps_the_real_start() {
    let body = format!(
        "{}{}",
        issue_control(),
        course(1, "A", 1, &[6, 1, 3, 4, 2], "", &[])
    );
    let got = import(&body);
    let plain = import(&format!("{}{}", controls(&[]), plain_course()));
    let a = course_named(&got, "A");
    assert_eq!(a.start, course_named(&plain, "A").start);
    assert!(
        got.specials.iter().all(
            |s| !matches!(s, SpecialObject::Start { map_mm, .. } if *map_mm == pt(20.0, -20.0))
        ),
        "the issue point is no start: {:?}",
        got.specials
    );
    let issue = got
        .controls
        .iter()
        .find(|c| c.kind == ControlKind::MapIssue)
        .expect("a map issue control");
    assert_eq!(issue.map_mm, pt(20.0, -20.0));
}

#[test]
fn the_leg_from_the_map_issue_point_keeps_its_bends_and_the_course_keeps_its_legs() {
    let body = format!(
        r#"{}{}  <leg id="1" start-control="6" end-control="1"><bends><location x="15" y="15" /></bends></leg>
  <leg id="2" start-control="1" end-control="3"><bends><location x="20" y="25" /></bends></leg>
"#,
        issue_control(),
        course(1, "A", 1, &[6, 1, 3, 4, 2], "", &[])
    );
    let got = import(&body);
    let a = course_named(&got, "A");
    let lead = a
        .map_issue
        .as_ref()
        .expect("a map issue point before the start");
    assert_eq!(lead.bends, vec![pt(15.0, -15.0)]);
    assert_eq!(a.start_bends, vec![pt(20.0, -25.0)]);
    let codes: Vec<&str> = course_controls(a)
        .iter()
        .map(|c| c.code.0.as_str())
        .collect();
    assert_eq!(codes, ["31", "32"]);
    assert!(got.notes.is_empty(), "{:?}", got.notes);
}

#[test]
fn courses_sharing_a_map_issue_point_and_one_without_import_together() {
    let body = format!(
        "{}{}{}{}",
        issue_control(),
        course(1, "A", 1, &[6, 1, 3, 4, 2], "", &[]),
        course(2, "B", 11, &[6, 1, 4, 2], "", &[]),
        course(3, "C", 21, &[1, 3, 2], "", &[])
    );
    let got = import(&body);
    assert_eq!(got.courses.len(), 3, "{:?}", got.notes);
    let code = |name: &str| {
        course_named(&got, name)
            .map_issue
            .as_ref()
            .map(|l| l.code.clone())
    };
    assert!(code("A").is_some());
    assert_eq!(code("A"), code("B"));
    assert_eq!(code("C"), None);
    let starts: HashSet<&str> = got.courses.iter().map(|c| c.start.as_str()).collect();
    assert_eq!(starts.len(), 1);
    assert_eq!(
        got.controls
            .iter()
            .filter(|c| c.kind == ControlKind::MapIssue)
            .count(),
        1
    );
    assert!(got.notes.is_empty(), "{:?}", got.notes);
}

#[test]
fn a_map_issue_point_before_and_after_the_start_in_two_courses() {
    let body = format!(
        "{}{}{}",
        issue_control(),
        course(1, "A", 1, &[6, 1, 3, 2], "", &[]),
        course(2, "B", 11, &[1, 6, 4, 2], "", &[])
    );
    let got = import(&body);
    assert_eq!(got.courses.len(), 2, "{:?}", got.notes);
    let lead = course_named(&got, "A").map_issue.clone().expect("before");
    assert_eq!(course_named(&got, "B").map_issue, None);
    assert_eq!(course_controls(course_named(&got, "B"))[0].code, lead.code);
}

#[test]
fn a_score_course_keeps_its_map_issue_point_before_the_start() {
    let body = format!(
        "{}{}",
        issue_control(),
        course(1, "S", 1, &[6, 1, 3, 4, 2], "", &[]).replace(r#"kind="normal""#, r#"kind="score""#)
    );
    let got = import(&body);
    let s = course_named(&got, "S");
    assert!(matches!(s.kind, CourseKind::Score { .. }), "{:?}", s.kind);
    assert!(s.map_issue.is_some());
    assert!(got.specials.iter().any(|o| o.id() == s.start));
}

#[test]
fn a_map_issue_point_no_course_uses_stays_a_map_issue_point() {
    let body = format!("{}{}", issue_control(), plain_course());
    let got = import(&body);
    assert!(got.controls.iter().any(|c| c.kind == ControlKind::MapIssue));
    assert_eq!(
        got.specials
            .iter()
            .filter(|s| matches!(s, SpecialObject::Start { .. }))
            .count(),
        1
    );
}

fn cg(start: f64, end: f64) -> CircleGap {
    CircleGap { start, end }
}

fn lg(from: f64, to: f64) -> LegGap {
    LegGap { from, to }
}

/// A leg element of the test files with one gap `start`, `length`.
fn leg_with_gap(id: u32, from: u32, to: u32, start: f64, length: f64) -> String {
    format!(
        r#"  <leg id="{id}" start-control="{from}" end-control="{to}"><gaps><gap start="{start}" length="{length}" /></gaps></leg>
"#
    )
}

#[test]
fn circle_gaps_of_a_stop_go_to_its_course_control() {
    // The file has y up, so its angles turn into -b, -a on the map.
    let body = format!(
        "{}{}",
        controls(&[
            (3, r#"<circle-gaps scale="4000">10:20</circle-gaps>"#),
            (
                4,
                r#"<circle-gaps scale="4000">100:130,200:210</circle-gaps>"#
            ),
        ]),
        plain_course()
    );
    let got = import(&body);
    let ccs = course_controls(course_named(&got, "A"));
    assert_eq!(ccs[0].circle_gaps, vec![cg(340.0, 350.0)]);
    assert_eq!(ccs[1].circle_gaps, vec![cg(150.0, 160.0), cg(230.0, 260.0)]);
    assert!(ccs.iter().all(|c| c.leg_gaps.is_empty()));
    assert!(got.notes.is_empty(), "{:?}", got.notes);
}

#[test]
fn circle_gap_across_east_is_normalised() {
    let body = format!(
        "{}{}",
        controls(&[(3, r#"<circle-gaps scale="4000">-30:30</circle-gaps>"#)]),
        plain_course()
    );
    let got = import(&body);
    let ccs = course_controls(course_named(&got, "A"));
    assert_eq!(ccs[0].circle_gaps, vec![cg(330.0, 390.0)]);
}

#[test]
fn finish_circle_gaps_go_to_the_course() {
    let body = format!(
        "{}{}",
        controls(&[(2, r#"<circle-gaps scale="4000">10:20</circle-gaps>"#)]),
        plain_course()
    );
    let got = import(&body);
    let a = course_named(&got, "A");
    assert_eq!(a.finish_circle_gaps, vec![cg(340.0, 350.0)]);
    assert!(a.start_leg_gaps.is_empty());
}

#[test]
fn start_and_crossing_point_gaps_are_ignored() {
    let body = format!(
        r#"{}  <control id="5" kind="crossing-point"><location x="45" y="45" /><description box="all" iof-2004-ref="13.3" /><circle-gaps scale="4000">10:20</circle-gaps></control>
{}"#,
        controls(&[(1, r#"<circle-gaps scale="4000">10:20</circle-gaps>"#)]),
        course(
            1,
            "A",
            1,
            &[1, 3, 5, 4, 2],
            r#"<options print-scale="4000" />"#,
            &[]
        )
    );
    let got = import(&body);
    let a = course_named(&got, "A");
    assert!(
        course_controls(a).iter().all(|c| c.circle_gaps.is_empty()),
        "{a:?}"
    );
    assert!(a.finish_circle_gaps.is_empty());
    assert!(got.notes.is_empty(), "{:?}", got.notes);
}

#[test]
fn leg_gaps_go_to_the_leg_that_leaves_the_control() {
    let legs = format!(
        "{}{}",
        leg_with_gap(1, 3, 4, 1.0, 2.0),
        leg_with_gap(2, 4, 2, 5.5, 1.25)
    );
    let got = import(&format!("{}{}{legs}", controls(&[]), plain_course()));
    let ccs = course_controls(course_named(&got, "A"));
    assert_eq!(ccs[0].leg_gaps, vec![lg(1.0, 3.0)]);
    assert_eq!(ccs[1].leg_gaps, vec![lg(5.5, 6.75)]);
    assert!(course_named(&got, "A").start_leg_gaps.is_empty());
    assert!(got.notes.is_empty(), "{:?}", got.notes);
}

#[test]
fn start_leg_gaps_go_to_the_course() {
    let legs = leg_with_gap(1, 1, 3, 4.0, 3.0);
    let got = import(&format!("{}{}{legs}", controls(&[]), plain_course()));
    let a = course_named(&got, "A");
    assert_eq!(a.start_leg_gaps, vec![lg(4.0, 7.0)]);
    assert!(
        course_controls(a).iter().all(|c| c.leg_gaps.is_empty()),
        "{a:?}"
    );
}

#[test]
fn leg_gaps_across_a_map_exchange_stay_on_both_legs() {
    let body = format!(
        r#"{}  <control id="5" kind="map-exchange"><location x="45" y="45" /></control>
{}{}{}"#,
        controls(&[]),
        course(1, "A", 1, &[1, 3, 5, 4, 2], "", &[]),
        leg_with_gap(1, 3, 5, 1.0, 2.0),
        leg_with_gap(2, 5, 4, 3.0, 1.0),
    );
    let got = import(&body);
    let ccs = course_controls(course_named(&got, "A"));
    assert_eq!(ccs[0].leg_gaps, vec![lg(1.0, 3.0)]);
    assert_eq!(ccs[1].leg_gaps, vec![lg(3.0, 4.0)]);
    assert!(got.notes.is_empty(), "{:?}", got.notes);
}

#[test]
fn gaps_beyond_the_limit_are_cut_with_a_note() {
    let many: Vec<String> = (0..65)
        .map(|i| format!("{}:{}", i * 5, i * 5 + 2))
        .collect();
    let gaps = format!(
        r#"<circle-gaps scale="4000">{}</circle-gaps>"#,
        many.join(",")
    );
    let body = format!("{}{}", controls(&[(3, &gaps), (4, &gaps)]), plain_course());
    let got = import(&body);
    let ccs = course_controls(course_named(&got, "A"));
    assert_eq!(ccs[0].circle_gaps.len(), 64);
    assert_eq!(ccs[1].circle_gaps.len(), 64);
    assert_eq!(
        got.notes,
        vec![ImportNote::GapsLimited {
            course: "A".to_owned(),
            limit: 64,
        }]
    );
}

#[test]
fn import_values_are_rounded() {
    let body = format!(
        "{}{}{}",
        controls(&[(
            3,
            r#"<circle-gaps scale="4000">224.4232:330.1188</circle-gaps>"#
        )]),
        plain_course(),
        leg_with_gap(1, 3, 4, 1.00049, 2.0006),
    );
    let got = import(&body);
    let ccs = course_controls(course_named(&got, "A"));
    assert_eq!(ccs[0].circle_gaps, vec![cg(29.88, 135.58)]);
    assert_eq!(ccs[0].leg_gaps, vec![lg(1.0, 3.001)]);
}

#[test]
fn scale_mismatch_is_an_error() {
    let file = ppen_at(10000, &format!("{}{}", controls(&[]), plain_course()));
    let err = import_ppen(file.as_bytes(), &sprint_map()).unwrap_err();
    assert!(
        matches!(
            err,
            PpenImportError::Fit(FitError::ScaleMismatch {
                file: 10000,
                map: 4000
            })
        ),
        "{err:?}"
    );
}

#[test]
fn unreadable_file_is_a_read_error() {
    let err = import_ppen(b"<course-scribe-event>", &sprint_map()).unwrap_err();
    assert!(matches!(err, PpenImportError::Read(_)), "{err:?}");
}

#[test]
fn unknown_elements_arrive_as_notes() {
    let body = format!("{}{}  <future-thing />\n", controls(&[]), plain_course());
    let got = import(&body);
    assert_eq!(
        got.notes,
        vec![ImportNote::UnknownElement("future-thing".to_owned())]
    );
}

#[test]
fn a_number_left_to_purple_pen_in_one_course_keeps_the_others_per_course() {
    let right = r#"<number-location x="6" y="0" />"#;
    let body = format!(
        "{}{}{}",
        controls(&[]),
        course(
            1,
            "A",
            1,
            &[1, 3, 4, 2],
            r#"<options print-scale="4000" />"#,
            &[(3, right)]
        ),
        course(2, "B", 11, &[1, 3, 4, 2], "", &[])
    );
    let got = import(&body);
    // Course B leaves 31 to Purple Pen's own placement, so A's placement stays A's.
    assert_eq!(control(&got, "31").number, None);
    let a = course_controls(course_named(&got, "A"))[0].number.clone();
    assert_eq!(
        a,
        Some(NumberPlacement {
            direction: 0.0,
            gap_mm: 1.21,
        })
    );
    assert_eq!(course_controls(course_named(&got, "B"))[0].number, None);
}

/// Every description symbol id of Purple Pen's `symbols.xml` (`201417f9`), columns C to H and the
/// instruction rows.
const PURPLE_PEN_IDS: &str = "0.1N 0.2NE 0.1E 0.2SE 0.1S 0.2SW 0.1W 0.2NW 0.3 0.4 0.5 1.1 1.2 1.3 1.4 1.5 1.6 1.7 1.8 1.9 1.10 1.11 1.12 1.13 1.14 1.15 1.16 2.1 2.2 2.3 2.4 2.5 2.6 2.7 2.8 2.9 2.10 3.1 3.2 3.3 3.4 3.5 3.6 3.7 3.8 3.9 3.10 3.11 4.1 4.2 4.3 4.4 4.5 4.6 4.7 4.8 4.9 4.10 5.1 5.2 5.3 5.4 5.5 5.6 5.7 5.8 5.9 5.10 5.11 5.12 5.13 5.14 5.15 5.16 5.17 5.18 5.19 5.20 5.23 5.24 5.25 5.26 6.1 6.2 8.1 8.2 8.3 8.4 8.5 8.6 8.7 8.8 8.9 8.10 8.11 10.1 10.1single 10.2 10.2single 11.7 9.1high 9.1deep 9.2 9.3high 9.3deep 9.4 11.1N 11.1NE 11.1E 11.1SE 11.1S 11.1SW 11.1W 11.1NW 11.2N 11.2NE 11.2E 11.2SE 11.2S 11.2SW 11.2W 11.2NW 11.3N 11.3NE 11.3E 11.3SE 11.3S 11.3SW 11.3W 11.3NW 11.4N 11.4NE 11.4E 11.4SE 11.4S 11.4SW 11.4W 11.4NW 11.5N 11.5NE 11.5E 11.5SE 11.5S 11.5SW 11.5W 11.5NW 11.6N 11.6NE 11.6E 11.6SE 11.6S 11.6SW 11.6W 11.6NW 11.8N 11.8NE 11.8E 11.8SE 11.8S 11.8SW 11.8W 11.8NW 11.14N 11.14NE 11.14E 11.14SE 11.14S 11.14SW 11.14W 11.14NW 11.9 11.10 11.11 11.12 11.13 11.15 11.15single 12.1 12.2 12.3 12.4 13.1 13.2 13.3 13.4 13.5 13.5control 15.6 13.6 14.1 14.2 14.3";

#[test]
fn every_purple_pen_id_has_a_2024_number_but_radio_control_and_map_issue() {
    let unmapped: Vec<&str> = PURPLE_PEN_IDS
        .split(' ')
        .filter(|id| iof_2024(id).is_none())
        .collect();
    assert_eq!(unmapped, ["12.3", "13.6"]);
    let to = |id: &str| iof_2024(id).map(|m| m.id);
    for (from, want) in [
        ("1.10", "1.10"),
        ("2.10", "2.10"),
        ("5.20", "5.20"),
        ("5.23", "5.21"),
        ("5.26", "5.24"),
        ("9.3deep", "9.3"),
        ("10.2single", "10.2"),
        ("11.7", "11.1"),
        ("11.1N", "12.1N"),
        ("11.6SW", "12.6SW"),
        ("11.8W", "12.7W"),
        ("11.9", "12.8"),
        ("11.10", "12.9"),
        ("11.11", "12.10"),
        ("11.13", "12.11"),
        ("11.14NE", "12.12NE"),
        ("11.12", "12.13"),
        ("11.15single", "12.14"),
        ("12.2", "13.2"),
        ("12.4", "13.3"),
        ("13.3", "15.3"),
        ("13.5control", "15.5"),
        ("15.6", "15.6"),
        ("14.3", "16.3"),
    ] {
        assert_eq!(to(from).as_deref(), Some(want), "{from}");
    }
    for nonsense in ["", "1", "1.17", "11.1", "1.1N", "x.1", "11.7NE", "9.1wide"] {
        assert_eq!(to(nonsense), None, "{nonsense}");
    }
}

#[test]
fn unused_control_without_a_position_is_dropped_with_a_note() {
    let lost = r#"  <control id="9" kind="normal"><code>77</code></control>
"#;
    let got = import(&format!("{}{lost}{}", controls(&[]), plain_course()));
    assert!(got.controls.iter().all(|c| c.code.0 != "77"));
    assert!(
        got.notes.contains(&ImportNote::ControlWithoutPosition {
            control: "77".to_owned()
        }),
        "{:?}",
        got.notes
    );
}

#[test]
fn a_far_number_gap_is_clamped_to_the_maximum_and_noted() {
    let far = r#"<number-location x="90" y="0" />"#;
    let got = import(&format!(
        "{}{}",
        controls(&[]),
        course(
            1,
            "A",
            1,
            &[1, 3, 4, 2],
            r#"<options print-scale="4000" />"#,
            &[(3, far)]
        )
    ));
    let n = control(&got, "31").number.clone().unwrap();
    assert!(close(n.gap_mm, crate::numbers::MAX_GAP_MM), "{n:?}");
    assert_eq!(
        got.notes,
        vec![ImportNote::NumberGapClamped {
            control: "31".to_owned()
        }]
    );
}

#[test]
fn courses_with_one_name_get_distinct_names_and_the_special_notes_it() {
    let water = r#"  <special-object id="5" kind="water"><location x="80" y="80" /><courses><course course="2" /></courses></special-object>
"#;
    let second = course(2, "A", 11, &[1, 4, 2], "", &[]);
    let got = import(&format!(
        "{}{}{second}{water}",
        controls(&[]),
        plain_course()
    ));
    let names: Vec<&str> = got.courses.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(names, ["A", "A (2)"]);
    let SpecialObject::Water { courses, .. } = got.specials.last().unwrap() else {
        panic!("{:?}", got.specials);
    };
    // The file names the course twice as "A", so the special goes to both.
    assert_eq!(courses, &["A".to_owned(), "A (2)".to_owned()]);
    assert!(got.notes.contains(&ImportNote::CourseRenamed {
        from: "A".to_owned(),
        to: "A (2)".to_owned()
    }));
    assert!(got.notes.contains(&ImportNote::SpecialCourseAmbiguous {
        kind: "water",
        name: "A".to_owned()
    }));
}

/// `count` controls with codes 100 and up, all at (30, 30), plus start 1 and finish 2.
fn many_controls(count: u32) -> String {
    let mut out = String::from(
        r#"  <control id="1" kind="start"><location x="10" y="10" /></control>
  <control id="2" kind="finish"><location x="100" y="10" /></control>
"#,
    );
    for i in 0..count {
        out.push_str(&format!(
            r#"  <control id="{id}" kind="normal"><code>{code}</code><location x="30" y="30" /></control>
"#,
            id = 100 + i,
            code = 100 + i
        ));
    }
    out
}

#[test]
fn many_clamped_numbers_give_one_note_per_control_and_stay_fast() {
    let (controls_n, courses_n) = (400_u32, 5_u32);
    let far = r#"<number-location x="90" y="0" />"#;
    let chain: Vec<u32> = std::iter::once(1)
        .chain(100..100 + controls_n)
        .chain(std::iter::once(2))
        .collect();
    let extras: Vec<(u32, &str)> = (100..100 + controls_n).map(|c| (c, far)).collect();
    let mut body = many_controls(controls_n);
    for k in 0..courses_n {
        body.push_str(&course(
            k + 1,
            &format!("C{k}"),
            1000 * (k + 1),
            &chain,
            r#"<options print-scale="4000" />"#,
            &extras,
        ));
    }
    let started = std::time::Instant::now();
    let got = import(&body);
    assert!(started.elapsed().as_secs() < 20, "{:?}", started.elapsed());
    assert_eq!(got.courses.len(), courses_n as usize);
    let clamped = got
        .notes
        .iter()
        .filter(|n| matches!(n, ImportNote::NumberGapClamped { .. }))
        .count();
    assert_eq!(clamped, controls_n as usize);
}

#[test]
fn a_special_with_a_point_off_the_map_is_left_out_and_noted() {
    let specials = r#"  <special-object id="5" kind="water"><location x="500" y="500" /><courses all="true" /></special-object>
  <special-object id="6" kind="first-aid"><location x="80" y="80" /><courses all="true" /></special-object>
  <special-object id="7" kind="out-of-bounds"><location x="10" y="10" /><location x="20" y="10" /><location x="-900" y="20" /><courses all="true" /></special-object>
"#;
    let got = import(&format!("{}{}{specials}", controls(&[]), plain_course()));
    let kinds: Vec<&SpecialObject> = got.specials.iter().skip(2).collect();
    assert_eq!(kinds.len(), 1, "{kinds:?}");
    assert!(matches!(kinds[0], SpecialObject::FirstAid { .. }));
    assert_eq!(
        got.notes,
        vec![
            ImportNote::SpecialOffMap { kind: "water" },
            ImportNote::SpecialOffMap {
                kind: "out-of-bounds"
            },
        ]
    );
}

#[test]
fn a_purple_pen_4_course_with_unknown_attribute_and_element_imports_with_notes() {
    let body = format!(
        r#"{}  <course id="1" kind="normal" order="1" future-flag="yes"><name>A</name><first course-control="1" /><options print-scale="4000" future-option="3" /><future-child detail="x" /></course>
  <course-control id="1" control="1"><next course-control="2" /></course-control>
  <course-control id="2" control="3"><next course-control="3" /></course-control>
  <course-control id="3" control="2" />
"#,
        controls(&[])
    );
    let got = import(&body);
    assert_eq!(got.courses.len(), 1);
    assert_eq!(course_controls(&got.courses[0]).len(), 1);
    assert!(
        got.notes
            .iter()
            .any(|n| matches!(n, ImportNote::UnknownElement(_))),
        "{:?}",
        got.notes
    );
}

fn specials_body(specials: &str) -> PpenImport {
    import(&format!("{}{}{specials}", controls(&[]), plain_course()))
}

fn last_specials(got: &PpenImport, n: usize) -> &[SpecialObject] {
    &got.specials[got.specials.len() - n..]
}

#[test]
fn boundary_is_imported_with_its_points() {
    let got = specials_body(
        r#"  <special-object id="6" kind="boundary"><location x="10" y="10" /><location x="20" y="15" /><location x="30" y="10" /><courses all="true" /></special-object>
"#,
    );
    assert_eq!(
        last_specials(&got, 1),
        [SpecialObject::Boundary {
            id: "BOUNDARY1".to_owned(),
            ppen_id: Some(6),
            points: vec![pt(10.0, -10.0), pt(20.0, -15.0), pt(30.0, -10.0)],
            courses: vec![],
        }]
    );
}

#[test]
fn line_is_imported() {
    let got = specials_body(
        r#"  <special-object id="7" kind="line"><appearance line-kind="single" color="purple" line-width="0.35" /><location x="10" y="10" /><location x="20" y="15" /><courses><course course="1" /></courses></special-object>
"#,
    );
    assert_eq!(
        last_specials(&got, 1),
        [SpecialObject::Line {
            id: "LINE1".to_owned(),
            ppen_id: Some(7),
            points: vec![pt(10.0, -10.0), pt(20.0, -15.0)],
            appearance: Some(freemapper_courseplan_model::LineAppearance {
                kind: freemapper_courseplan_model::LineKind::Single,
                color: freemapper_courseplan_model::SpecialColor::Purple,
                width_mm: 0.35,
                gap_mm: None,
                dash_mm: None,
            }),
            courses: vec!["A".to_owned()],
        }]
    );
}

#[test]
fn white_out_ring_is_imported_as_polygon() {
    let got = specials_body(
        r#"  <special-object id="9" kind="white-out"><location x="10" y="10" /><location x="20" y="10" /><location x="20" y="20" /><courses all="true" /></special-object>
"#,
    );
    assert_eq!(
        last_specials(&got, 1),
        [SpecialObject::WhiteOut {
            id: "WHITEOUT1".to_owned(),
            ppen_id: Some(9),
            polygon: vec![pt(10.0, -10.0), pt(20.0, -10.0), pt(20.0, -20.0)],
            courses: vec![],
        }]
    );
}

#[test]
fn white_out_with_two_rings_becomes_two_objects() {
    let raw = read(ppen(&format!("{}{}", controls(&[]), plain_course())).as_bytes()).unwrap();
    let mut fitted = freemapper_course::fit(raw, &sprint_map(), &FitOptions::default())
        .unwrap()
        .event;
    let ring = |x: i32| {
        vec![
            MapCoord::new(x, -1000),
            MapCoord::new(x + 5000, -1000),
            MapCoord::new(x + 5000, -6000),
        ]
    };
    fitted.specials.push(Special::WhiteOut {
        id: Some(9),
        rings: vec![ring(1000), ring(20000)],
        courses: CourseFilter::All,
    });
    let got = from_fitted(fitted, MapKind::Sprint);
    let whites: Vec<(&str, Option<u32>)> = got
        .specials
        .iter()
        .filter(|s| matches!(s, SpecialObject::WhiteOut { .. }))
        .map(|s| (s.id(), s.ppen_id()))
        .collect();
    assert_eq!(whites, vec![("WHITEOUT1", Some(9)), ("WHITEOUT2", None)]);
}

#[test]
fn text_is_imported_with_corner_text_and_size() {
    let got = specials_body(
        r#"  <special-object id="8" kind="text"><text>Hello</text><font name="Arial" bold="false" italic="false" height="4.5" /><location x="30" y="40" /><location x="50" y="32" /><courses all="true" /></special-object>
"#,
    );
    assert_eq!(
        last_specials(&got, 1),
        [SpecialObject::Text {
            id: "TEXT1".to_owned(),
            ppen_id: Some(8),
            map_mm: pt(30.0, -40.0),
            text: "Hello".to_owned(),
            size_mm: 4.5,
            style: freemapper_courseplan_model::TextStyle {
                box_width_mm: Some(20.0),
                box_height_mm: Some(8.0),
                ..Default::default()
            },
            courses: vec![],
        }]
    );
    assert_eq!(got.notes, vec![]);
}

#[test]
fn text_beyond_the_limits_is_fitted_and_noted() {
    let got = specials_body(
        r#"  <special-object id="8" kind="text"><text>Hi</text><font name="Arial" bold="false" italic="false" height="80" /><location x="30" y="40" /><location x="50" y="32" /><courses all="true" /></special-object>
"#,
    );
    let SpecialObject::Text { size_mm, .. } = &got.specials[got.specials.len() - 1] else {
        panic!("{:?}", got.specials);
    };
    assert_eq!(*size_mm, 50.0);
    assert_eq!(got.notes.len(), 1, "{:?}", got.notes);
}

#[test]
fn special_ids_are_unique_per_kind() {
    let got = specials_body(
        r#"  <special-object id="6" kind="boundary"><location x="10" y="10" /><location x="20" y="15" /><courses all="true" /></special-object>
  <special-object id="7" kind="boundary"><location x="30" y="10" /><location x="40" y="15" /><courses all="true" /></special-object>
  <special-object id="8" kind="line"><location x="30" y="10" /><location x="40" y="15" /><courses all="true" /></special-object>
"#,
    );
    let ids: Vec<&str> = got.specials.iter().skip(2).map(SpecialObject::id).collect();
    assert_eq!(ids, vec!["BOUNDARY1", "BOUNDARY2", "LINE1"]);
}

#[test]
fn text_outside_the_map_is_left_out_with_the_off_map_note() {
    let got = specials_body(
        r#"  <special-object id="8" kind="text"><text>Far</text><location x="900" y="900" /><location x="910" y="890" /><courses all="true" /></special-object>
"#,
    );
    assert_eq!(got.specials.len(), 2);
    assert_eq!(got.notes, vec![ImportNote::SpecialOffMap { kind: "text" }]);
}

#[test]
fn kinds_for_missing_courses_give_the_without_course_note() {
    let score = r#"  <course id="3" kind="score" order="3"><name>S</name><first course-control="21" /></course>
  <course-control id="21" control="3" />
"#;
    let specials = r#"  <special-object id="6" kind="boundary"><location x="10" y="10" /><location x="20" y="15" /><courses><course course="3" /></courses></special-object>
  <special-object id="7" kind="line"><location x="10" y="10" /><location x="20" y="15" /><courses><course course="3" /></courses></special-object>
  <special-object id="8" kind="text"><text>T</text><location x="30" y="40" /><location x="50" y="32" /><courses><course course="3" /></courses></special-object>
  <special-object id="9" kind="white-out"><location x="10" y="10" /><location x="20" y="10" /><location x="20" y="20" /><courses><course course="3" /></courses></special-object>
"#;
    let got = import(&format!(
        "{}{}{score}{specials}",
        controls(&[]),
        plain_course()
    ));
    assert_eq!(got.specials.len(), 2);
    let without: Vec<&ImportNote> = got
        .notes
        .iter()
        .filter(|n| matches!(n, ImportNote::SpecialWithoutCourse { .. }))
        .collect();
    assert_eq!(without.len(), 4, "{:?}", got.notes);
}

/// A score course S: start 1, controls 3 (code 31) and 4 (code 32) with `points`, finish 2.
fn score_body(points_32: u32) -> String {
    format!(
        r#"{}{}  <course id="3" kind="score" order="3"><name>S</name><first course-control="21" /></course>
  <course-control id="21" control="1"><next course-control="22" /></course-control>
  <course-control id="22" control="3" points="1"><next course-control="23" /></course-control>
  <course-control id="23" control="4" points="{points_32}"><next course-control="24" /></course-control>
  <course-control id="24" control="2" />
"#,
        controls(&[]),
        plain_course()
    )
}

#[test]
fn a_score_course_is_imported_with_its_controls() {
    let got = import(&score_body(2));
    let s = got.courses.iter().find(|c| c.name == "S").expect("S");
    let CourseKind::Score {
        controls, links, ..
    } = &s.kind
    else {
        panic!("{:?}", s.kind);
    };
    let list: Vec<(&str, u32)> = controls
        .iter()
        .map(|c| (c.code.0.as_str(), c.value))
        .collect();
    assert_eq!(list, vec![("31", 1), ("32", 2)]);
    assert!(links.is_empty());
    assert_eq!(s.ppen_id, Some(3));
    assert!(
        got.notes.contains(&ImportNote::ScoreDetailsAssumed {
            course: "S".to_owned()
        }),
        "{:?}",
        got.notes
    );
}

#[test]
fn points_that_differ_from_the_code_are_ignored() {
    let got = import(&score_body(7));
    let s = got.courses.iter().find(|c| c.name == "S").expect("S");
    let CourseKind::Score { controls, .. } = &s.kind else {
        panic!();
    };
    assert_eq!(controls[1].value, 2);
    assert!(got.notes.contains(&ImportNote::ScorePointsIgnored {
        course: "S".to_owned(),
        control: "32".to_owned()
    }));
}
