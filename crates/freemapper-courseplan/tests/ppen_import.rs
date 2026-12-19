// SPDX-License-Identifier: AGPL-3.0-or-later

//! Imports the three Purple Pen test events of `tests/fixtures/ppen` (see the README there), each fitted
//! against a frame map (`common::frame_map`).

mod common;

use std::path::Path;

use common::{bytes, frame_map, valid_event};
use freemapper_courseplan::map::map_kind;
use freemapper_courseplan::omap::read::read_map_file;
use freemapper_courseplan::ppen_import::{ImportNote, PpenImport, PpenImportError, import_ppen};
use freemapper_courseplan_model::{
    ControlKind, Course, CourseControl, CourseKind, FlagKind, FlagPart, NumberPlacement,
    SpecialObject,
};

fn import(name: &str) -> PpenImport {
    let file = bytes(name);
    import_ppen(&file, &frame_map(&file)).unwrap_or_else(|e| panic!("{name}: {e}"))
}

fn course<'a>(import: &'a PpenImport, name: &str) -> &'a Course {
    import.courses.iter().find(|c| c.name == name).unwrap()
}

fn stops(course: &Course) -> Vec<&str> {
    match &course.kind {
        CourseKind::Individual { controls } => controls.iter().map(|c| c.code.0.as_str()).collect(),
        other => panic!("{other:?}"),
    }
}

fn course_controls(course: &Course) -> &[CourseControl] {
    match &course.kind {
        CourseKind::Individual { controls } => controls,
        other => panic!("{other:?}"),
    }
}

fn description<'a>(import: &'a PpenImport, code: &str) -> [Option<&'a str>; 6] {
    let d = &import
        .controls
        .iter()
        .find(|c| c.code.0 == code)
        .unwrap()
        .description;
    [&d.c, &d.d, &d.e, &d.f, &d.g, &d.h].map(|v| v.as_deref())
}

#[test]
fn lincoln_park_imports() {
    let got = import("lincoln-park.ppen");
    valid_event(&got);
    let short = course(&got, "Short");
    assert_eq!(
        (short.start.as_str(), short.finish.as_str()),
        ("STA1", "FIN1")
    );
    assert_eq!(stops(short), ["31", "32"]);
    assert_eq!(short.planned_print_scale, Some(5000));
    assert_eq!(short.ppen_id, Some(1));
    // The leg 32 → finish has one bend.
    assert_eq!(course_controls(short)[1].bends.len(), 1);
    assert_eq!(description(&got, "31")[1], Some("1.10"));
    assert_eq!(
        description(&got, "32"),
        [None, Some("5.2"), Some("5.2"), Some("10.2"), None, None]
    );
    assert!(got.notes.is_empty(), "{:?}", got.notes);
}

#[test]
fn overlapper_imports() {
    let got = import("overlapper.ppen");
    valid_event(&got);
    let names: Vec<&str> = got.courses.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(names, ["Course 1", "Course 2", "Score"]);
    let cross = got.controls.iter().find(|c| c.code.0 == "CROSS1").unwrap();
    assert_eq!(cross.kind, ControlKind::CrossingPoint);
    assert_eq!(cross.description.c.as_deref(), Some("15.3"));
    assert!(
        got.notes.contains(&ImportNote::ScoreDetailsAssumed {
            course: "Score".to_owned(),
        }),
        "{:?}",
        got.notes
    );
    // Only Course 1 numbers 38, and it places the number: a central placement. The file offset
    // (4.28, -3.376) mm, y up, at print scale 7500 on a 1:10000 map (ratio 0.75) points south-east; the
    // forest circle (5 mm, line 0.35 mm) and the two-digit box of number 12 give the gap.
    let c38 = got.controls.iter().find(|c| c.code.0 == "38").unwrap();
    assert_eq!(
        c38.number,
        Some(NumberPlacement {
            direction: 321.73,
            gap_mm: 0.84,
        })
    );
    assert!(
        course_controls(course(&got, "Course 1"))
            .iter()
            .all(|c| c.number.is_none())
    );
    assert!(
        got.specials.iter().any(
            |s| matches!(s, SpecialObject::ForbiddenRoute { points, .. } if points.len() == 1)
        )
    );
    assert!(
        got.specials
            .iter()
            .any(|s| matches!(s, SpecialObject::Water { .. }))
    );
}

#[test]
fn import_keeps_special_and_start_ids() {
    let got = import("sampleevent8.ppen");
    let id_of = |id: &str| {
        got.specials
            .iter()
            .find(|s| s.id() == id)
            .unwrap_or_else(|| panic!("{id} in {:?}", got.specials))
            .ppen_id()
    };
    assert_eq!(id_of("STA1"), Some(1));
    assert_eq!(id_of("FIN1"), Some(2));
    assert_eq!(id_of("WATER1"), Some(4));
}

#[test]
fn sampleevent8_imports() {
    let got = import("sampleevent8.ppen");
    valid_event(&got);
    let exchanges = course(&got, "Exchanges");
    assert!(stops(exchanges).contains(&"XCHG1"));
    // 2018 descriptions: the railway 5.26 is 5.24 in 2024, the bend 11.7 is 11.1.
    assert_eq!(description(&got, "41")[1], Some("5.24"));
    assert_eq!(description(&got, "41")[3], Some("11.1"));
    assert_eq!(description(&got, "43")[0], Some("0.1E"));
    assert_eq!(description(&got, "45")[4], Some("12.6SW"));
    let c53 = got.controls.iter().find(|c| c.code.0 == "53").unwrap();
    assert_eq!(c53.description.f_text.as_deref(), Some("2"));
    let CourseKind::Individual { controls } = &exchanges.kind else {
        unreachable!()
    };
    let at = |code: &str| controls.iter().find(|c| c.code.0 == code).unwrap();
    assert!(at("41").exchange && !at("41").flip);
    assert!(at("75").exchange && at("75").flip);
    let x = got.controls.iter().find(|c| c.code.0 == "XCHG1").unwrap();
    assert_eq!(x.kind, ControlKind::MapExchange);
}

#[test]
fn a_ppen_of_another_map_does_not_fit_luebeck() {
    let map = read_map_file(Path::new(&format!(
        "{}/../../tests/fixtures/maps/luebeck.omap",
        env!("CARGO_MANIFEST_DIR")
    )))
    .unwrap();
    assert_eq!(map_kind(&map), freemapper_courseplan::map::MapKind::Sprint);
    let err = import_ppen(&bytes("lincoln-park.ppen"), &map).unwrap_err();
    assert!(
        matches!(err, PpenImportError::Fit(_)),
        "a 1:5000 file on the 1:4000 map: {err:?}"
    );
}

fn special<'a>(import: &'a PpenImport, id: &str) -> &'a freemapper_courseplan_model::SpecialObject {
    import.specials.iter().find(|s| s.id() == id).unwrap()
}

#[test]
fn start_description_is_kept() {
    // The finish of lincoln-park has the Purple Pen symbol 14.3 in box "all", which is column C.
    let got = import("lincoln-park.ppen");
    let finish = got
        .specials
        .iter()
        .find(|s| matches!(s, freemapper_courseplan_model::SpecialObject::Finish { .. }))
        .unwrap();
    let d = finish.description().unwrap();
    assert_eq!(d.c.as_deref(), Some("16.3"), "{d:?}");
    assert!(
        got.notes
            .iter()
            .all(|n| !format!("{n:?}").contains("StartFinish"))
    );
}

#[test]
fn empty_start_description_is_no_description() {
    let got = import("lincoln-park.ppen");
    let start = got
        .specials
        .iter()
        .find(|s| matches!(s, freemapper_courseplan_model::SpecialObject::Start { .. }))
        .unwrap();
    assert!(start.description().unwrap().is_empty());
    let _ = special(&got, start.id());
}

#[test]
fn lincoln_park_circle_and_leg_gap_are_imported() {
    use freemapper_courseplan_model::{CircleGap, LegGap};
    // The file holds the angles counter-clockwise (y up); the model holds them on the map (y down), rounded to
    // hundredths. The leg gap is `start` 70.4939 and `length` 15.66552, rounded to thousandths.
    let got = import("lincoln-park.ppen");
    let short = course(&got, "Short");
    let ccs = course_controls(short);
    assert_eq!(
        ccs[0].circle_gaps,
        vec![CircleGap {
            start: 29.88,
            end: 135.58
        }]
    );
    assert_eq!(
        ccs[1].circle_gaps,
        vec![CircleGap {
            start: 272.23,
            end: 392.69
        }]
    );
    assert_eq!(
        ccs[1].leg_gaps,
        vec![LegGap {
            from: 70.494,
            to: 86.159
        }]
    );
    assert!(ccs[0].leg_gaps.is_empty());
    assert_eq!(
        short.finish_circle_gaps,
        vec![CircleGap {
            start: 128.97,
            end: 233.52
        }]
    );
    assert!(short.start_leg_gaps.is_empty());
}

#[test]
fn specials_fixture_imports_every_kind() {
    let got = import("specials.ppen");
    valid_event(&got);
    let kinds: Vec<&str> = got
        .specials
        .iter()
        .map(|s| match s {
            SpecialObject::Boundary { .. } => "boundary",
            SpecialObject::Line { .. } => "line",
            SpecialObject::WhiteOut { .. } => "white_out",
            SpecialObject::Text { .. } => "text",
            _ => "other",
        })
        .filter(|k| *k != "other")
        .collect();
    assert_eq!(kinds, ["boundary", "line", "white_out", "text"]);
    let line = got
        .specials
        .iter()
        .find(|s| s.id() == "LINE1")
        .expect("the line");
    assert_eq!(line.courses(), ["Short"]);
    let unknown: Vec<&String> = got
        .notes
        .iter()
        .filter_map(|n| match n {
            ImportNote::UnknownElement(w) => Some(w),
            _ => None,
        })
        .collect();
    assert!(unknown.is_empty(), "{:?}", got.notes);
    // The registration mark and the temporary construction are kept now (S3b).
    let kept: Vec<&str> = got
        .specials
        .iter()
        .map(SpecialObject::kind_name)
        .filter(|k| matches!(*k, "registration_mark" | "temporary_construction"))
        .collect();
    assert_eq!(kept, ["registration_mark", "temporary_construction"]);
    assert!(got.notes.is_empty(), "{:?}", got.notes);
}

#[test]
fn import_keeps_all_five_kinds_with_ids() {
    let got = import("s3b-all.ppen");
    valid_event(&got);
    let by_id = |id: &str| {
        got.specials
            .iter()
            .find(|s| s.id() == id)
            .unwrap_or_else(|| panic!("{id} in {:?}", got.specials))
    };
    let SpecialObject::RegistrationMark {
        ppen_id, courses, ..
    } = by_id("REGMARK1")
    else {
        panic!("not a registration mark");
    };
    assert_eq!((*ppen_id, courses.is_empty()), (Some(20), true));
    let SpecialObject::OptionalCrossing {
        ppen_id,
        orientation_deg,
        stretch,
        ..
    } = by_id("OPTCROSS1")
    else {
        panic!("not an optional crossing");
    };
    assert_eq!(
        (*ppen_id, *orientation_deg, *stretch),
        (Some(21), 30.0, Some(1.5))
    );
    let SpecialObject::TemporaryConstruction {
        ppen_id, polygon, ..
    } = by_id("TEMPCON1")
    else {
        panic!("not a temporary construction");
    };
    assert_eq!((*ppen_id, polygon.len()), (Some(22), 3));
    let SpecialObject::Image {
        ppen_id,
        from,
        to,
        format,
        data_base64,
        ..
    } = by_id("IMAGE1")
    else {
        panic!("not an image");
    };
    assert_eq!(
        (*ppen_id, format.as_str(), data_base64.as_str()),
        (Some(26), "png", "iVBORw0KGgo=")
    );
    // The corners are normalised: `from` is the top left in the map frame (y down).
    assert!(from.x < to.x && from.y < to.y, "{from:?} {to:?}");
    let SpecialObject::Descriptions {
        ppen_id, columns, ..
    } = by_id("DESCRIPTIONS1")
    else {
        panic!("not a descriptions box");
    };
    assert_eq!((*ppen_id, *columns), (Some(27), Some(2)));
    assert!(got.notes.is_empty(), "{:?}", got.notes);
}

#[test]
fn import_keeps_text_style_and_line_appearance() {
    use freemapper_courseplan_model::{LineKind, SpecialColor};
    let got = import("s3b-all.ppen");
    let text = got.specials.iter().find(|s| s.id() == "TEXT1").unwrap();
    let SpecialObject::Text { style, size_mm, .. } = text else {
        panic!("not a text");
    };
    assert_eq!(*size_mm, 4.5);
    assert!(style.bold && style.italic && !style.auto_size);
    assert_eq!(
        (style.box_width_mm, style.box_height_mm),
        (Some(60.0), Some(8.0))
    );
    assert_eq!(style.color, Some(SpecialColor::Cmyk([0.1, 0.2, 0.3, 0.4])));
    let line = got.specials.iter().find(|s| s.id() == "LINE1").unwrap();
    let SpecialObject::Line { appearance, .. } = line else {
        panic!("not a line");
    };
    let a = appearance.expect("the appearance of the line");
    assert_eq!(a.kind, LineKind::Double);
    assert_eq!(
        (a.color, a.width_mm, a.gap_mm, a.dash_mm),
        (SpecialColor::Black, 0.6, Some(0.4), None)
    );
    // A plain text and a line of the older fixture keep their look too.
    let old = import("specials.ppen");
    let SpecialObject::Line { appearance, .. } =
        old.specials.iter().find(|s| s.id() == "LINE1").unwrap()
    else {
        panic!("not a line");
    };
    assert_eq!(
        appearance.map(|a| (a.kind, a.width_mm)),
        Some((LineKind::Double, 0.6))
    );
}

#[test]
fn import_of_descriptions_special_gives_no_note() {
    let got = import("s3b-all.ppen");
    valid_event(&got);
    assert!(
        got.specials
            .iter()
            .any(|s| matches!(s, SpecialObject::Descriptions { .. })),
        "{:?}",
        got.specials
    );
    assert!(
        got.notes
            .iter()
            .all(|n| !matches!(n, ImportNote::UnknownElement(_))),
        "{:?}",
        got.notes
    );
}

#[test]
fn import_text_without_box_gives_a_note() {
    let file = String::from_utf8(bytes("s3b-all.ppen")).unwrap();
    // One location only: Purple Pen's text has two.
    let file = file.replace("    <location x=\"135\" y=\"37\" />\r\n", "");
    assert!(!file.contains("\"135\""));
    let file = file.into_bytes();
    let got = import_ppen(&file, &frame_map(&file)).unwrap();
    assert!(
        got.notes
            .contains(&ImportNote::SpecialWithoutBox { kind: "text" }),
        "{:?}",
        got.notes
    );
    assert!(got.specials.iter().all(|s| s.id() != "TEXT1"));
}

#[test]
fn import_of_a_file_without_the_new_kinds_is_unchanged() {
    let mut text = String::new();
    for name in [
        "lincoln-park.ppen",
        "overlapper.ppen",
        "sampleevent8.ppen",
        "course-data.ppen",
    ] {
        text.push_str(&format!("{name}: {:#?}\n", import(name).notes));
    }
    let path = format!(
        "{}/tests/snapshots/ppen_import_notes.txt",
        env!("CARGO_MANIFEST_DIR")
    );
    if std::env::var_os("SNAPSHOT_UPDATE").is_some() {
        std::fs::write(&path, &text).unwrap();
    }
    let want = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    assert_eq!(text, want);
}

#[test]
fn course_data_fixture_imports_every_value() {
    let got = import("course-data.ppen");
    valid_event(&got);
    let long = course(&got, "Long");
    assert_eq!(long.secondary_title.as_deref(), Some("Damen|Lang"));
    assert_eq!(long.length_override_m, Some(3200.0));
    assert_eq!(long.load, Some(120));
    assert!(long.hide_from_reports);
    assert_eq!(long.first_control_number, 5);
    let part = |kind, bend| Some(FlagPart { kind, bend });
    assert_eq!(long.start_flag_part, part(FlagKind::Beginning, 0));
    assert_eq!(long.start_bends.len(), 1);
    assert!((long.start_bends[0].x - 25.0).abs() < 1e-6);
    assert!((long.start_bends[0].y + 12.0).abs() < 1e-6);
    let ccs = course_controls(long);
    assert_eq!(ccs[0].flag_part, part(FlagKind::End, 0));
    assert!(ccs[1].taped && ccs[1].flag_part.is_none());
    assert_eq!(ccs[2].flag_part, part(FlagKind::Middle, 0));
}

#[test]
fn course_data_fixture_notes_are_empty_apart_from_unrelated_ones() {
    let got = import("course-data.ppen");
    // The file's course Short ends at a control, which no project course can.
    assert_eq!(
        got.notes,
        vec![ImportNote::Skipped {
            course: "Short".to_owned(),
            why: "no finish",
        }]
    );
}

#[test]
fn an_image_whose_bytes_are_not_its_format_is_left_out_and_noted() {
    let file = bytes("s3b-all.ppen");
    let text = String::from_utf8(file.clone()).unwrap();
    // The data is the PNG signature; the file calls it a JPEG.
    let wrong = text.replace("<image-data format=\"png\">", "<image-data format=\"jpg\">");
    assert_ne!(wrong, text);
    let map = frame_map(&file);
    let import = import_ppen(wrong.as_bytes(), &map).unwrap();
    assert!(
        !import
            .specials
            .iter()
            .any(|s| matches!(s, SpecialObject::Image { .. })),
        "the image stays"
    );
    assert!(
        import.notes.contains(&ImportNote::ImageFormatMismatch {
            format: "jpg".to_owned()
        }),
        "{:?}",
        import.notes
    );
    // The file as it is keeps its image.
    assert!(
        import_ppen(&file, &map)
            .unwrap()
            .specials
            .iter()
            .any(|s| matches!(s, SpecialObject::Image { .. }))
    );
}

#[test]
fn import_reads_rectangle_and_ellipse_with_their_look() {
    use freemapper_courseplan_model::{LineKind, SpecialColor};
    let got = import("s3b-shapes.ppen");
    valid_event(&got);
    let by_id = |id: &str| got.specials.iter().find(|s| s.id() == id).unwrap();
    let SpecialObject::Rectangle {
        ppen_id,
        from,
        to,
        corner_radius_mm,
        appearance,
        courses,
        ..
    } = by_id("RECT1")
    else {
        panic!("not a rectangle");
    };
    assert_eq!(*ppen_id, Some(28));
    assert_eq!(*corner_radius_mm, 2.0);
    assert!(courses.is_empty());
    // The corners are normalised: `from` is the top left in the map frame (y down).
    assert!(from.x < to.x && from.y < to.y, "{from:?} {to:?}");
    let a = appearance.expect("the look of the rectangle");
    assert_eq!(a.kind, LineKind::Dashed);
    assert_eq!(a.color, SpecialColor::Cmyk([0.0, 1.0, 1.0, 0.0]));
    assert_eq!(
        (a.width_mm, a.gap_mm, a.dash_mm),
        (0.6, Some(0.4), Some(1.5))
    );
    let SpecialObject::Ellipse {
        ppen_id,
        from,
        to,
        appearance,
        ..
    } = by_id("ELLIPSE1")
    else {
        panic!("not an ellipse");
    };
    assert_eq!(*ppen_id, Some(29));
    assert!(from.x < to.x && from.y < to.y);
    // No `appearance` in the file: no look of its own, Purple Pen's default applies.
    assert_eq!(*appearance, None);
    assert!(
        got.notes
            .iter()
            .all(|n| !matches!(n, ImportNote::UnknownElement(_))),
        "{:?}",
        got.notes
    );
}

#[test]
fn import_reads_sheet_texts_and_description_settings() {
    use freemapper_courseplan_model::DescriptionStandard;
    let got = import("sheet-texts.ppen");
    valid_event(&got);
    let flamingo = got.controls.iter().find(|c| c.code.0 == "31").unwrap();
    assert_eq!(
        flamingo.sheet.text.as_deref(),
        Some("Look for the flamingo")
    );
    assert_eq!(flamingo.sheet.before.as_deref(), Some("Above"));
    assert_eq!(flamingo.sheet.after.as_deref(), Some("Below & <fence>"));
    let plain = got.controls.iter().find(|c| c.code.0 == "32").unwrap();
    assert!(plain.sheet.is_empty());
    let sheet_of = |id: &str| match got.specials.iter().find(|s| s.id() == id).unwrap() {
        SpecialObject::Start { sheet, .. } | SpecialObject::Finish { sheet, .. } => sheet.clone(),
        other => panic!("{other:?}"),
    };
    assert_eq!(
        sheet_of("STA1").before.as_deref(),
        Some("Start in the yard")
    );
    assert_eq!(sheet_of("FIN1").after.as_deref(), Some("Run to the hall"));
    let visits = course_controls(course(&got, "Short"));
    assert_eq!(visits[0].sheet_before.as_deref(), Some("Take care"));
    assert_eq!(visits[0].sheet_after.as_deref(), Some("Two lines|apart"));
    assert_eq!(visits[1].sheet_before, None);

    let d = got.descriptions.as_ref().expect("description settings");
    assert_eq!(d.standard, Some(DescriptionStandard::Iof2018));
    assert_eq!(d.language.as_deref(), Some("de"));
    assert_eq!(d.symbols.len(), 2);
    assert_eq!(d.symbols[0].symbol, "6.2");
    assert!(d.symbols[0].show_key);
    assert_eq!(d.symbols[0].texts.len(), 3);
    assert!(d.symbols[0].texts[1].plural);
    assert_eq!(d.symbols[0].texts[2].gender, "n");
    assert_eq!(d.symbols[0].texts[2].case, "dative");
    assert_eq!(d.symbols[0].texts[2].modified_case, "genitive");
    assert_eq!(d.symbols[1].texts[0].text, "fence & <post>");
}

#[test]
fn a_file_without_texts_imports_none() {
    let got = import("lincoln-park.ppen");
    assert!(got.controls.iter().all(|c| c.sheet.is_empty()));
    assert!(
        course_controls(course(&got, "Short"))
            .iter()
            .all(|c| c.sheet_before.is_none() && c.sheet_after.is_none())
    );
    // The file names a language but no standard; the settings keep what the file says.
    let d = got.descriptions.expect("the file names a language");
    assert_eq!(d.language.as_deref(), Some("en"));
    assert_eq!(d.standard, None);
    assert!(d.symbols.is_empty());
}

#[test]
fn import_of_sampleevent8_reads_the_flamingo_text() {
    let got = import("sampleevent8.ppen");
    let d = got.descriptions.expect("a custom symbol text");
    assert_eq!(d.symbols.len(), 1);
    let s = &d.symbols[0];
    assert_eq!(s.symbol, "6.2");
    assert!(!s.show_key);
    assert_eq!(s.texts[0].text, "garden flamingo");
    assert!(s.texts[1].plural);
}

#[test]
fn import_of_sampleevent8_reads_the_punch_pattern_of_control_38() {
    let got = import("sampleevent8.ppen");
    let c = got.controls.iter().find(|c| c.code.0 == "38").unwrap();
    let p = c.punch.as_ref().expect("a punch pattern");
    assert_eq!(p.size(), 7);
    assert_eq!(
        p.rows(),
        [
            "0100010", "0000000", "0000000", "0010100", "0000000", "0000000", "0001000"
        ]
    );
    // Every control of that file has one.
    assert!(
        got.controls
            .iter()
            .filter(|c| c.kind == freemapper_courseplan_model::ControlKind::Control)
            .all(|c| c.punch.is_some())
    );
    let card = got.punch_card.expect("the file has a punch card");
    assert_eq!((card.rows, card.columns), (Some(3), Some(8)));
    assert_eq!(
        (card.left_to_right, card.top_to_bottom),
        (Some(true), Some(false))
    );
}

#[test]
fn a_file_without_punch_patterns_imports_none() {
    let got = import("lincoln-park.ppen");
    assert!(got.controls.iter().all(|c| c.punch.is_none()));
}

// ---- Appearance (ADR 0136) ----

#[test]
fn import_of_sampleevent8_reads_the_appearance_it_has() {
    use freemapper_courseplan_model::{Blend, ScaleSizes};
    let a = import("sampleevent8.ppen")
        .appearance
        .expect("the file has course-appearance");
    assert_eq!(a.scale_sizes, Some(ScaleSizes::None));
    assert_eq!(a.auto_leg_gap_mm, Some(3.5));
    assert_eq!(a.blend, Some(Blend::Off));
    assert_eq!(a.descriptions_purple, Some(false));
    assert_eq!(a.ocad_overprint, Some(false));
    // what the file leaves out stays out, so that Purple Pen keeps its default
    assert_eq!(a.circle_size_ratio, None);
    assert_eq!(a.number_font, None);
    assert_eq!(a.purple_cmyk, None);
}

#[test]
fn import_of_a_file_with_every_value_reads_every_value() {
    use freemapper_courseplan_model::{Appearance, Blend, ScaleSizes};
    let got = import("appearance.ppen");
    assert_eq!(
        got.appearance,
        Some(Appearance {
            circle_size_ratio: Some(1.5),
            line_width_ratio: Some(0.8),
            center_dot_mm: Some(0.4),
            number_size_ratio: Some(1.2),
            number_bold: Some(true),
            number_font: Some("Arial".into()),
            number_outline_mm: Some(0.25),
            auto_leg_gap_mm: Some(3.5),
            scale_sizes: Some(ScaleSizes::RelativeToMap),
            blend: Some(Blend::Layer { map_layer: 4 }),
            purple_cmyk: Some([0.1, 0.9, 0.2, 0.0]),
            descriptions_purple: Some(true),
            ocad_overprint: Some(true),
        })
    );
    assert!(got.notes.is_empty(), "{:?}", got.notes);
}

#[test]
fn a_file_with_an_empty_course_appearance_has_none() {
    let got = import("lincoln-park.ppen");
    assert_eq!(got.appearance, None);
}

#[test]
fn a_value_outside_the_range_is_left_out_and_noted_and_the_others_stay() {
    let file = String::from_utf8(bytes("appearance.ppen"))
        .unwrap()
        .replace(
            "control-circle-size-ratio=\"1.5\"",
            "control-circle-size-ratio=\"50\"",
        )
        .replace("number-font=\"Arial\"", "number-font=\"Papyrus\"")
        .replace("center-dot-diameter=\"0.4\"", "center-dot-diameter=\"-1\"");
    let got = import_ppen(file.as_bytes(), &frame_map(file.as_bytes())).unwrap();
    let a = got.appearance.expect("the other values stay");
    assert_eq!(a.circle_size_ratio, None);
    assert_eq!(a.number_font, None);
    assert_eq!(a.center_dot_mm, None);
    assert_eq!(a.line_width_ratio, Some(0.8));
    assert_eq!(a.number_bold, Some(true));
    let dropped: Vec<&str> = got
        .notes
        .iter()
        .filter_map(|n| match n {
            ImportNote::AppearanceValueDropped { what } => Some(*what),
            _ => None,
        })
        .collect();
    assert_eq!(
        dropped,
        ["circle_size_ratio", "center_dot_mm", "number_font"]
    );
}

#[test]
fn a_map_layer_outside_the_range_is_left_out_and_noted() {
    let file = String::from_utf8(bytes("appearance.ppen"))
        .unwrap()
        .replace("lower-purple-layer=\"4\"", "lower-purple-layer=\"5000\"");
    let got = import_ppen(file.as_bytes(), &frame_map(file.as_bytes())).unwrap();
    let a = got.appearance.expect("the other values stay");
    assert_eq!(a.blend, None);
    assert_eq!(a.line_width_ratio, Some(0.8));
    assert!(
        got.notes
            .iter()
            .any(|n| matches!(n, ImportNote::AppearanceValueDropped { what: "blend" })),
        "{:?}",
        got.notes
    );
}
