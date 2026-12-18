// SPDX-License-Identifier: AGPL-3.0-or-later

//! The five special kinds of S3b, the look of texts and the look of lines (ADR 0116): the project file and
//! the consistency rules.

use freemapper_courseplan_model::{
    Event, LineAppearance, LineKind, ModelError, SpecialColor, SpecialObject, TextStyle, validate,
};

/// A consistent event with start S1, finish F1, controls 31 and 32 and course A, plus `extra` appended as
/// more TOML (special objects).
fn event(extra: &str) -> Event {
    let text = format!(
        r#"
format = 1

[event]
title = "T"

[sources]
map = "m.omap"

[[specials]]
kind = "start"
id = "S1"
map_mm = [0.0, 0.0]

[[specials]]
kind = "finish"
id = "F1"
map_mm = [50.0, 50.0]

[[controls]]
code = 31
map_mm = [10.0, 10.0]

[[controls]]
code = 32
map_mm = [20.0, 30.0]

[[courses]]
name = "A"
kind = "individual"
start = "S1"
finish = "F1"
controls = [{{ code = 31 }}, {{ code = 32 }}]
{extra}"#
    );
    toml::from_str(&text).unwrap()
}

/// The reasons of the `BadSpecial` errors of object `id`.
fn reasons(e: &Event, id: &str) -> Vec<String> {
    validate(e)
        .into_iter()
        .filter_map(|m| match m {
            ModelError::BadSpecial { id: i, reason } if i == id => Some(reason),
            _ => None,
        })
        .collect()
}

fn refused(extra: &str, id: &str, word: &str) {
    let got = reasons(&event(extra), id);
    assert!(
        got.iter().any(|r| r.contains(word)),
        "{id}: no reason with {word:?} in {got:?}"
    );
}

const ALL_KINDS: &str = r#"
[[specials]]
kind = "registration_mark"
id = "REGMARK1"
map_mm = [5.0, 6.0]

[[specials]]
kind = "optional_crossing"
id = "OPTCROSS1"
map_mm = [7.0, 8.0]
orientation_deg = 30.0
stretch = 1.5
courses = ["A"]

[[specials]]
kind = "temporary_construction"
id = "TEMPCON1"
polygon = [[1.0, 1.0], [5.0, 1.0], [5.0, 5.0]]

[[specials]]
kind = "image"
id = "IMAGE1"
from = [10.0, 10.0]
to = [20.0, 20.0]
format = "png"
data_base64 = "AAECAw=="

[[specials]]
kind = "descriptions"
id = "DESCRIPTIONS1"
from = [30.0, 30.0]
to = [35.0, 40.0]
columns = 2

[[specials]]
kind = "text"
id = "TEXT1"
map_mm = [15.0, 15.0]
text = "Hello"
size_mm = 4.5

[specials.style]
font = "Verdana"
bold = true
italic = true
box_width_mm = 25.0
box_height_mm = 8.0
color = { cmyk = [0.1, 0.2, 0.3, 0.4] }

[[specials]]
kind = "line"
id = "LINE1"
points = [[1.0, 2.0], [3.0, 4.0]]

[specials.appearance]
kind = "double"
color = "black"
width_mm = 0.6
gap_mm = 0.2
"#;

#[test]
fn new_kinds_round_trip_through_toml() {
    let e = event(ALL_KINDS);
    assert_eq!(validate(&e), vec![]);
    let kinds: Vec<&str> = e.specials.iter().map(SpecialObject::kind_name).collect();
    assert_eq!(
        kinds,
        [
            "start",
            "finish",
            "registration_mark",
            "optional_crossing",
            "temporary_construction",
            "image",
            "descriptions",
            "text",
            "line"
        ]
    );
    let text = toml::to_string(&e).unwrap();
    let back: Event = toml::from_str(&text).unwrap();
    assert_eq!(back, e);
    let SpecialObject::Text { style, .. } = &e.specials[7] else {
        panic!("text");
    };
    assert_eq!(
        style,
        &TextStyle {
            font: Some("Verdana".to_owned()),
            bold: true,
            italic: true,
            auto_size: false,
            box_width_mm: Some(25.0),
            box_height_mm: Some(8.0),
            color: Some(SpecialColor::Cmyk([0.1, 0.2, 0.3, 0.4])),
        }
    );
    let SpecialObject::Line { appearance, .. } = &e.specials[8] else {
        panic!("line");
    };
    assert_eq!(
        appearance,
        &Some(LineAppearance {
            kind: LineKind::Double,
            color: SpecialColor::Black,
            width_mm: 0.6,
            gap_mm: Some(0.2),
            dash_mm: None,
        })
    );
}

#[test]
fn project_without_styles_serialises_unchanged() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/luebeck-sprint/luebeck-sprint.courseplan.toml"
    );
    let text = std::fs::read_to_string(path).unwrap();
    let e: Event = toml::from_str(&text).unwrap();
    let out = toml::to_string(&e).unwrap();
    assert!(
        !out.contains("style") && !out.contains("appearance"),
        "{out}"
    );
    let back: Event = toml::from_str(&out).unwrap();
    assert_eq!(back, e);
}

#[test]
fn text_style_default_is_skipped_in_the_file() {
    let e = event(
        r#"
[[specials]]
kind = "text"
id = "TEXT1"
map_mm = [15.0, 15.0]
text = "Hello"
size_mm = 4.5
"#,
    );
    let out = toml::to_string(&e).unwrap();
    assert!(!out.contains("style"), "{out}");
}

#[test]
fn line_appearance_none_is_skipped() {
    let e = event(
        r#"
[[specials]]
kind = "line"
id = "LINE1"
points = [[1.0, 2.0], [3.0, 4.0]]
"#,
    );
    let out = toml::to_string(&e).unwrap();
    assert!(!out.contains("appearance"), "{out}");
}

#[test]
fn registration_mark_needs_a_point_on_the_map() {
    for (extra, id) in [
        (
            "[[specials]]\nkind = \"registration_mark\"\nid = \"R\"\nmap_mm = [1e9, 0.0]\n",
            "R",
        ),
        (
            "[[specials]]\nkind = \"optional_crossing\"\nid = \"O\"\nmap_mm = [0.0, nan]\n",
            "O",
        ),
        (
            "[[specials]]\nkind = \"temporary_construction\"\nid = \"T\"\npolygon = [[0.0, 0.0], [1.0, 0.0], [-1e9, 3.0]]\n",
            "T",
        ),
        (
            "[[specials]]\nkind = \"image\"\nid = \"I\"\nfrom = [0.0, 0.0]\nto = [1e9, 5.0]\nformat = \"png\"\ndata_base64 = \"AAECAw==\"\n",
            "I",
        ),
        (
            "[[specials]]\nkind = \"descriptions\"\nid = \"D\"\nfrom = [0.0, 0.0]\nto = [5.0, inf]\n",
            "D",
        ),
    ] {
        refused(extra, id, "point");
    }
}

#[test]
fn temporary_construction_needs_three_points() {
    let e = event(
        "[[specials]]\nkind = \"temporary_construction\"\nid = \"T\"\npolygon = [[0.0, 0.0], [1.0, 0.0]]\n",
    );
    assert!(validate(&e).iter().any(|m| matches!(
        m,
        ModelError::TooFewPoints { id, needed: 3, .. } if id == "T"
    )));
}

const IMAGE: &str =
    "[[specials]]\nkind = \"image\"\nid = \"I\"\nfrom = [0.0, 0.0]\nto = [5.0, 5.0]\n";

#[test]
fn image_rejects_unknown_format() {
    refused(
        &format!("{IMAGE}format = \"tiff\"\ndata_base64 = \"AAECAw==\"\n"),
        "I",
        "format",
    );
}

#[test]
fn image_rejects_data_that_is_not_base64() {
    refused(
        &format!("{IMAGE}format = \"png\"\ndata_base64 = \"not base64!\"\n"),
        "I",
        "base64",
    );
}

#[test]
fn image_rejects_more_than_eight_mib() {
    let data = "AAAA".repeat(2 * 1024 * 1024 + 1);
    let e = event(&format!(
        "{IMAGE}format = \"png\"\ndata_base64 = \"{data}\"\n"
    ));
    let got = reasons(&e, "I");
    assert!(got.iter().any(|r| r.contains("8 MiB")), "{got:?}");
    assert!(
        got.iter().all(|r| !r.contains("AAAA")),
        "the data must not reach an error text"
    );
    // The limit itself passes.
    let data = "AAAA".repeat(2 * 1024 * 1024);
    let e = event(&format!(
        "{IMAGE}format = \"png\"\ndata_base64 = \"{data}\"\n"
    ));
    assert_eq!(reasons(&e, "I"), Vec::<String>::new());
}

#[test]
fn image_corners_must_differ() {
    refused(
        "[[specials]]\nkind = \"image\"\nid = \"I\"\nfrom = [4.0, 4.0]\nto = [4.0, 9.0]\nformat = \"png\"\ndata_base64 = \"AAECAw==\"\n",
        "I",
        "corners",
    );
    refused(
        "[[specials]]\nkind = \"descriptions\"\nid = \"D\"\nfrom = [4.0, 4.0]\nto = [4.0, 4.0]\n",
        "D",
        "corners",
    );
}

fn text_with(style: &str) -> String {
    format!(
        "[[specials]]\nkind = \"text\"\nid = \"T\"\nmap_mm = [15.0, 15.0]\ntext = \"Hi\"\nsize_mm = 4.0\n[specials.style]\n{style}\n"
    )
}

#[test]
fn text_box_width_without_height_is_refused() {
    refused(&text_with("box_width_mm = 20.0"), "T", "box");
    refused(&text_with("box_height_mm = 20.0"), "T", "box");
    refused(
        &text_with("box_width_mm = 2000.0\nbox_height_mm = 5.0"),
        "T",
        "box",
    );
    assert_eq!(
        reasons(
            &event(&text_with("box_width_mm = 20.0\nbox_height_mm = 5.0")),
            "T"
        ),
        Vec::<String>::new()
    );
}

#[test]
fn text_font_with_control_character_is_refused() {
    refused(&text_with("font = \"Ari\\u0007al\""), "T", "font");
    refused(&text_with("font = \"\""), "T", "font");
    let long = "A".repeat(101);
    refused(&text_with(&format!("font = \"{long}\"")), "T", "font");
}

fn line_with(appearance: &str) -> String {
    format!(
        "[[specials]]\nkind = \"line\"\nid = \"L\"\npoints = [[1.0, 2.0], [3.0, 4.0]]\n[specials.appearance]\n{appearance}\n"
    )
}

#[test]
fn line_gap_only_for_double_and_dashed() {
    let single = "kind = \"single\"\ncolor = \"purple\"\nwidth_mm = 0.35\n";
    refused(&line_with(&format!("{single}gap_mm = 0.2")), "L", "single");
    refused(&line_with(&format!("{single}dash_mm = 1.0")), "L", "single");
    let double = "kind = \"double\"\ncolor = \"purple\"\nwidth_mm = 0.35\n";
    assert_eq!(
        reasons(&event(&line_with(&format!("{double}gap_mm = 0.2"))), "L"),
        Vec::<String>::new()
    );
    refused(&line_with(&format!("{double}dash_mm = 1.0")), "L", "double");
    refused(&line_with(&format!("{double}gap_mm = 0.01")), "L", "gap");
    refused(&line_with(&format!("{double}gap_mm = 21.0")), "L", "gap");
    let dashed = "kind = \"dashed\"\ncolor = \"purple\"\nwidth_mm = 0.35\n";
    assert_eq!(
        reasons(
            &event(&line_with(&format!("{dashed}gap_mm = 0.2\ndash_mm = 1.0"))),
            "L"
        ),
        Vec::<String>::new()
    );
}

#[test]
fn line_width_above_ten_is_refused() {
    refused(
        &line_with("kind = \"single\"\ncolor = \"purple\"\nwidth_mm = 11.0"),
        "L",
        "width",
    );
    refused(
        &line_with("kind = \"single\"\ncolor = \"purple\"\nwidth_mm = -1.0"),
        "L",
        "width",
    );
}

#[test]
fn cmyk_outside_zero_to_one_is_refused() {
    refused(
        &text_with("color = { cmyk = [0.1, 0.2, 1.5, 0.0] }"),
        "T",
        "CMYK",
    );
    refused(
        &line_with("kind = \"single\"\ncolor = { cmyk = [-0.1, 0.0, 0.0, 0.0] }\nwidth_mm = 0.35"),
        "L",
        "CMYK",
    );
}

#[test]
fn course_list_of_new_kinds_must_name_existing_courses() {
    for body in [
        "kind = \"registration_mark\"\nid = \"X\"\nmap_mm = [1.0, 1.0]",
        "kind = \"optional_crossing\"\nid = \"X\"\nmap_mm = [1.0, 1.0]",
        "kind = \"temporary_construction\"\nid = \"X\"\npolygon = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0]]",
        "kind = \"image\"\nid = \"X\"\nfrom = [0.0, 0.0]\nto = [5.0, 5.0]\nformat = \"png\"\ndata_base64 = \"AAECAw==\"",
        "kind = \"descriptions\"\nid = \"X\"\nfrom = [0.0, 0.0]\nto = [5.0, 5.0]",
    ] {
        let e = event(&format!("[[specials]]\n{body}\ncourses = [\"Nope\"]\n"));
        assert!(
            validate(&e).iter().any(|m| matches!(
                m,
                ModelError::UnknownCourseInSpecial { id, course } if id == "X" && course == "Nope"
            )),
            "{body}"
        );
    }
}

const SHAPES: &str = r#"
[[specials]]
kind = "rectangle"
id = "RECT1"
from = [10.0, 10.0]
to = [30.0, 20.0]
corner_radius_mm = 2.0
courses = ["A"]

[specials.appearance]
kind = "dashed"
color = { cmyk = [0.0, 1.0, 1.0, 0.0] }
width_mm = 0.6
gap_mm = 0.4
dash_mm = 1.5

[[specials]]
kind = "ellipse"
id = "ELLIPSE1"
from = [12.0, 14.0]
to = [40.0, 30.0]
"#;

#[test]
fn rectangle_and_ellipse_round_trip_through_toml() {
    let e = event(SHAPES);
    assert_eq!(validate(&e), vec![]);
    let kinds: Vec<&str> = e.specials.iter().map(SpecialObject::kind_name).collect();
    assert_eq!(&kinds[2..], ["rectangle", "ellipse"]);
    assert_eq!(e.specials[2].min_points(), 2);
    assert_eq!(e.specials[3].points().len(), 2);
    assert_eq!(e.specials[2].courses(), ["A".to_owned()]);
    let text = toml::to_string(&e).unwrap();
    let back: Event = toml::from_str(&text).unwrap();
    assert_eq!(back, e);
    let SpecialObject::Rectangle {
        corner_radius_mm,
        appearance,
        ..
    } = &e.specials[2]
    else {
        panic!("rectangle");
    };
    assert_eq!(*corner_radius_mm, 2.0);
    assert_eq!(appearance.unwrap().kind, LineKind::Dashed);
}

#[test]
fn square_corners_and_no_look_are_skipped_in_the_file() {
    let e = event(
        "[[specials]]\nkind = \"rectangle\"\nid = \"R\"\nfrom = [1.0, 1.0]\nto = [5.0, 5.0]\n",
    );
    let out = toml::to_string(&e).unwrap();
    assert!(
        !out.contains("corner_radius") && !out.contains("appearance"),
        "{out}"
    );
}

#[test]
fn shapes_need_two_different_corners_on_the_sheet() {
    for (extra, id, word) in [
        (
            "kind = \"rectangle\"\nid = \"R\"\nfrom = [1.0, 1.0]\nto = [1.0, 5.0]\n",
            "R",
            "corners",
        ),
        (
            "kind = \"ellipse\"\nid = \"E\"\nfrom = [1.0, 1.0]\nto = [5.0, 1.0]\n",
            "E",
            "corners",
        ),
        (
            "kind = \"ellipse\"\nid = \"E\"\nfrom = [1.0, 1.0]\nto = [1e9, 5.0]\n",
            "E",
            "point",
        ),
        (
            "kind = \"rectangle\"\nid = \"R\"\nfrom = [1.0, 1.0]\nto = [5.0, 5.0]\ncorner_radius_mm = 51.0\n",
            "R",
            "corner radius",
        ),
        (
            "kind = \"rectangle\"\nid = \"R\"\nfrom = [1.0, 1.0]\nto = [5.0, 5.0]\ncorner_radius_mm = -1.0\n",
            "R",
            "corner radius",
        ),
        (
            "kind = \"rectangle\"\nid = \"R\"\nfrom = [1.0, 1.0]\nto = [5.0, 5.0]\n[specials.appearance]\nkind = \"single\"\ncolor = \"black\"\nwidth_mm = 11.0\n",
            "R",
            "width",
        ),
        (
            "kind = \"ellipse\"\nid = \"E\"\nfrom = [1.0, 1.0]\nto = [5.0, 5.0]\n[specials.appearance]\nkind = \"single\"\ncolor = \"black\"\nwidth_mm = 0.3\ngap_mm = 0.3\n",
            "E",
            "gap",
        ),
    ] {
        refused(&format!("[[specials]]\n{extra}"), id, word);
    }
}
