// SPDX-License-Identifier: AGPL-3.0-or-later

//! Consistency checks on names, ids and geometry (final review of M2a, items 2, 3 and 13).

use freemapper_courseplan_model::{
    ControlCode, Course, CourseControl, CourseDataError, CourseKind, Event, FlagKind, FlagPart,
    FlagPartError, Flagging, IssueLead, LOAD_MAX, MAX_CODE_CHARS, MAX_NAME_CHARS, MapPoint,
    ModelError, SECONDARY_TITLE_MAX_CHARS, SECONDARY_TITLE_MAX_LINES, ScoreSettings,
    check_first_control_number, check_length_override, check_load, normalise_secondary_title,
    validate,
};

/// A consistent event with start S1, finish F1, controls 31 and 32, course A and class H21, plus
/// `extra` appended as more TOML.
fn event(extra: &str) -> Event {
    let text = format!(
        r#"
format = 1

[event]
title = "T"

[sources]
map = "m.omap"

[[classes]]
name = "H21"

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
classes = ["H21"]
start = "S1"
finish = "F1"
controls = [{{ code = 31 }}, {{ code = 32 }}]
{extra}"#
    );
    toml::from_str(&text).unwrap()
}

#[test]
fn the_base_event_is_consistent() {
    assert_eq!(validate(&event("")), vec![]);
}

fn blank(what: &'static str, value: &str) -> ModelError {
    ModelError::BlankName {
        what,
        value: value.to_owned(),
    }
}

#[test]
fn blank_or_padded_names_are_refused() {
    let mut e = event("");
    e.controls[0].code = ControlCode(String::new());
    e.controls[1].code = ControlCode(" 32".to_owned());
    e.specials[0] = freemapper_courseplan_model::SpecialObject::Start {
        id: "S1 ".to_owned(),
        ppen_id: None,
        map_mm: freemapper_courseplan_model::MapPoint { x: 0.0, y: 0.0 },
        description: Default::default(),
        sheet: Default::default(),
    };
    e.courses[0].name = "\t".to_owned();
    e.classes[0].name = String::new();
    let errors = validate(&e);
    for want in [
        blank("control code", ""),
        blank("control code", " 32"),
        blank("special object id", "S1 "),
        blank("course name", "\t"),
        blank("class name", ""),
    ] {
        assert!(errors.contains(&want), "missing {want:?} in {errors:?}");
    }
}

#[test]
fn a_control_code_may_not_be_a_special_id() {
    let mut e = event("");
    e.controls[1].code = ControlCode("F1".to_owned());
    if let freemapper_courseplan_model::CourseKind::Individual { controls } = &mut e.courses[0].kind
    {
        controls[1].code = ControlCode("F1".to_owned());
    }
    assert_eq!(
        validate(&e),
        vec![ModelError::CodeClashesWithSpecial(ControlCode(
            "F1".to_owned()
        ))]
    );
}

#[test]
fn a_course_listed_twice_in_a_special_is_refused() {
    let e = event(
        r#"
[[specials]]
kind = "water"
id = "W1"
map_mm = [5.0, 5.0]
courses = ["A", "A"]
"#,
    );
    assert_eq!(
        validate(&e),
        vec![ModelError::DuplicateCourseInSpecial {
            id: "W1".to_owned(),
            course: "A".to_owned(),
        }]
    );
}

#[test]
fn lines_need_two_points_areas_three_and_a_forbidden_route_one() {
    let e = event(
        r#"
[[specials]]
kind = "marked_route"
id = "M1"
points = [[1.0, 1.0]]

[[specials]]
kind = "forbidden_route"
id = "R1"
points = []

[[specials]]
kind = "out_of_bounds_area"
id = "O1"
polygon = [[1.0, 1.0], [2.0, 2.0]]

[[specials]]
kind = "dangerous_area"
id = "D1"
polygon = [[1.0, 1.0]]

[[specials]]
kind = "marked_route"
id = "M2"
points = [[1.0, 1.0], [2.0, 2.0]]

[[specials]]
kind = "dangerous_area"
id = "D2"
polygon = [[1.0, 1.0], [2.0, 2.0], [3.0, 1.0]]

[[specials]]
kind = "forbidden_route"
id = "R2"
points = [[1.0, 1.0]]
"#,
    );
    let few = |id: &str, kind: &'static str, needed: usize| ModelError::TooFewPoints {
        id: id.to_owned(),
        kind,
        needed,
    };
    assert_eq!(
        validate(&e),
        vec![
            few("M1", "marked route", 2),
            few("R1", "forbidden route", 1),
            few("O1", "out-of-bounds area", 3),
            few("D1", "dangerous area", 3),
        ]
    );
}

#[test]
fn new_errors_read_well_in_english() {
    assert_eq!(
        blank("course name", " A").to_string(),
        "course name \" A\" is empty or starts or ends with a space"
    );
    assert_eq!(
        ModelError::CodeClashesWithSpecial(ControlCode("S1".to_owned())).to_string(),
        "control code S1 is also the id of a special object"
    );
    assert_eq!(
        ModelError::DuplicateCourseInSpecial {
            id: "W1".to_owned(),
            course: "A".to_owned()
        }
        .to_string(),
        "special object W1 lists course A more than once"
    );
    assert_eq!(
        ModelError::TooFewPoints {
            id: "O1".to_owned(),
            kind: "out-of-bounds area",
            needed: 3
        }
        .to_string(),
        "out-of-bounds area O1 needs at least 3 points"
    );
    assert_eq!(
        ModelError::TooFewPoints {
            id: "R1".to_owned(),
            kind: "forbidden route",
            needed: 1
        }
        .to_string(),
        "forbidden route R1 needs at least 1 point"
    );
}

#[test]
fn a_blank_accepted_finding_note_is_refused() {
    for note in ["", "  \t"] {
        let e = event(&format!(
            "\n[[accepted_findings]]\nrule = \"r\"\nnote = {note:?}\n"
        ));
        assert_eq!(
            validate(&e),
            vec![ModelError::BlankNote {
                rule: "r".to_owned()
            }]
        );
    }
    let e = event("\n[[accepted_findings]]\nrule = \"r\"\nnote = \"ok\"\n");
    assert_eq!(validate(&e), vec![]);
}

#[test]
fn over_long_codes_names_and_notes_are_refused() {
    let mut e = event("");
    let code = "9".repeat(MAX_CODE_CHARS + 1);
    e.controls[0].code = ControlCode(code.clone());
    e.courses[0].name = "n".repeat(MAX_NAME_CHARS + 1);
    e.classes[0].name = "c".repeat(MAX_NAME_CHARS + 1);
    let errors = validate(&e);
    let too_long = |what: &'static str, limit: usize| ModelError::TooLong {
        what,
        limit,
        len: limit + 1,
    };
    assert!(errors.contains(&too_long("control code", MAX_CODE_CHARS)));
    assert!(errors.contains(&too_long("course name", MAX_NAME_CHARS)));
    assert!(errors.contains(&too_long("class name", MAX_NAME_CHARS)));

    let long_note = "x".repeat(MAX_NAME_CHARS + 1);
    let e = event(&format!(
        "\n[[accepted_findings]]\nrule = \"r\"\nnote = \"{long_note}\"\n"
    ));
    assert_eq!(
        validate(&e),
        vec![too_long("accepted finding note", MAX_NAME_CHARS)]
    );

    // The limits themselves are fine; characters are counted, not bytes.
    let mut e = event("");
    e.controls[0].code = ControlCode("9".repeat(MAX_CODE_CHARS));
    e.courses[0].name = "ä".repeat(MAX_NAME_CHARS);
    assert!(
        !validate(&e)
            .iter()
            .any(|error| matches!(error, ModelError::TooLong { .. }))
    );
}

#[test]
fn control_and_invisible_characters_in_names_are_refused() {
    for (bad, point) in [
        ("a\u{0}b", "U+0000"),
        ("a\u{b}b", "U+000B"),
        ("a\nb", "U+000A"),
        ("a\u{202e}b", "U+202E"),
        ("a\u{2066}b", "U+2066"),
        ("a\u{200b}b", "U+200B"),
        ("a\u{feff}b", "U+FEFF"),
    ] {
        let mut e = event("");
        e.controls[0].code = ControlCode(bad.to_owned());
        e.courses[0].name = bad.to_owned();
        e.classes[0].name = bad.to_owned();
        let errors = validate(&e);
        for what in ["control code", "course name", "class name"] {
            assert!(
                errors.contains(&ModelError::InvalidCharacter {
                    what,
                    point: point.to_owned()
                }),
                "{what} with {point}: {errors:?}"
            );
        }
    }
    // Ordinary text with accents, emoji and inner spaces stays fine.
    let mut e = event("");
    e.courses[0].name = "Lang B ä 🙂".to_owned();
    assert_eq!(validate(&e), vec![]);
}

fn score(links: &str) -> String {
    format!(
        r#"
[[controls]]
code = 33
map_mm = [30.0, 30.0]

[[controls]]
code = 34
map_mm = [35.0, 30.0]

[[courses]]
name = "S"
kind = "score"
start = "S1"
finish = "F1"
time_limit_min = 45
penalty_per_min = 5
controls = [{{ code = 31, value = 1 }}, {{ code = 32, value = 2 }}, {{ code = 33, value = 3 }}, {{ code = 34, value = 4 }}]
{links}
"#
    )
}

fn code(s: &str) -> ControlCode {
    ControlCode(s.to_owned())
}

#[test]
fn valid_links_are_consistent() {
    let ok = event(&score("links = [{ a = 31, b = 32 }, { a = 32, b = 33 }]"));
    assert_eq!(validate(&ok), vec![]);
}

#[test]
fn link_to_unknown_control_is_refused() {
    let errors = validate(&event(&score("links = [{ a = 31, b = 99 }]")));
    assert_eq!(
        errors,
        vec![ModelError::LinkToUnknownControl {
            course: "S".into(),
            a: code("31"),
            b: code("99"),
            code: code("99"),
        }]
    );
}

#[test]
fn link_to_itself_is_refused() {
    let errors = validate(&event(&score("links = [{ a = 31, b = 31 }]")));
    assert_eq!(
        errors,
        vec![ModelError::LinkToItself {
            course: "S".into(),
            code: code("31"),
        }]
    );
}

#[test]
fn duplicate_link_in_either_direction_is_refused() {
    let errors = validate(&event(&score(
        "links = [{ a = 31, b = 32 }, { a = 32, b = 31 }]",
    )));
    assert_eq!(
        errors,
        vec![ModelError::DuplicateLink {
            course: "S".into(),
            a: code("32"),
            b: code("31"),
        }]
    );
}

#[test]
fn link_chain_may_not_branch() {
    let errors = validate(&event(&score(
        "links = [{ a = 31, b = 32 }, { a = 31, b = 33 }, { a = 31, b = 34 }]",
    )));
    assert_eq!(
        errors,
        vec![ModelError::LinkBranches {
            course: "S".into(),
            code: code("31"),
        }]
    );
}

#[test]
fn settings_out_of_range_are_refused() {
    let bad = |settings: &str| validate(&event(&format!("\n[score]\n{settings}\n")));
    assert_eq!(validate(&event("\n[score]\n")), vec![]);
    for (settings, what) in [
        ("value_max = 0", "value_max"),
        ("value_max = 10", "value_max"),
        ("good_band_percent = [93, 87]", "good_band_percent"),
        (
            "very_good_band_percent = [95, 101]",
            "very_good_band_percent",
        ),
        ("band_tolerance_percent = 11", "band_tolerance_percent"),
        (
            "good_band_percent = [87, 93]\nvery_good_band_percent = [86, 100]",
            "very_good_band_percent",
        ),
        ("good_pace_s_per_km = 0", "good_pace_s_per_km"),
        ("very_good_pace_s_per_km = 0", "very_good_pace_s_per_km"),
        ("mix_hard_percent = 101", "mix_hard_percent"),
        ("value1_min_m = 0", "value1_min_m"),
        ("min_gap_m = 99", "min_gap_m"),
        ("max_reach_m = 0", "max_reach_m"),
        ("max_reach_m = 100", "max_reach_m"),
        ("high_value_gap_m = 99", "high_value_gap_m"),
        ("dead_end_max_m = 19", "dead_end_max_m"),
        ("dead_end_max_m = 301", "dead_end_max_m"),
        ("start_finish_max_m = 49", "start_finish_max_m"),
        ("start_finish_max_m = 2001", "start_finish_max_m"),
        ("map_margin_m = 201", "map_margin_m"),
    ] {
        let errors = bad(settings);
        assert_eq!(errors.len(), 1, "{settings}: {errors:?}");
        assert!(
            matches!(&errors[0], ModelError::ScoreSettingOutOfRange { what: w, .. } if *w == what),
            "{settings}: {errors:?}"
        );
    }
}

#[test]
fn the_practical_sprint_settings_have_their_ranges_and_defaults() {
    for ok in [
        "dead_end_max_m = 20",
        "dead_end_max_m = 300",
        "start_finish_max_m = 50",
        "start_finish_max_m = 2000",
        "map_margin_m = 0",
        "map_margin_m = 200",
    ] {
        let text = format!("\n[score]\n{ok}\n");
        assert_eq!(validate(&event(&text)), vec![], "{ok}");
    }
    let d = ScoreSettings::default();
    assert_eq!(
        (d.dead_end_max_m, d.start_finish_max_m, d.map_margin_m),
        (60, 400, 50)
    );
    // An event that gives none of them gets the defaults, with or without a [score] table.
    assert_eq!(event("").score_settings().dead_end_max_m, 60);
    assert_eq!(
        event("\n[score]\nseed = 2\n").score_settings().map_margin_m,
        50
    );
}

#[test]
fn the_band_tolerance_runs_from_0_to_10_and_defaults_to_3() {
    for ok in [0, 3, 10] {
        let text = format!("\n[score]\nband_tolerance_percent = {ok}\n");
        assert_eq!(validate(&event(&text)), vec![], "{ok}");
    }
    assert_eq!(ScoreSettings::default().band_tolerance_percent, 3);
    // A file that gives no tolerance gets the default, also when other settings are there.
    let e = event("\n[score]\nseed = 2\n");
    assert_eq!(e.score_settings().band_tolerance_percent, 3);
}

#[test]
fn links_sharing_a_control_without_branching_pass() {
    let ok = event(&score("links = [{ a = 31, b = 32 }, { a = 32, b = 33 }]"));
    assert_eq!(validate(&ok), vec![]);
}

#[test]
fn link_to_a_control_of_another_course_is_refused() {
    // 31 and 32 exist in the project; 35 exists but is not in course S.
    let extra = format!(
        "\n[[controls]]\ncode = 35\nmap_mm = [40.0, 30.0]\n{}",
        score("links = [{ a = 31, b = 35 }]")
    );
    assert_eq!(
        validate(&event(&extra)),
        vec![ModelError::LinkToUnknownControl {
            course: "S".into(),
            a: code("31"),
            b: code("35"),
            code: code("35"),
        }]
    );
}

#[test]
fn both_codes_unknown_gives_one_error() {
    let errors = validate(&event(&score("links = [{ a = 90, b = 91 }]")));
    assert_eq!(errors.len(), 1, "{errors:?}");
}

#[test]
fn a_closed_loop_of_links_is_refused() {
    let errors = validate(&event(&score(
        "links = [{ a = 31, b = 32 }, { a = 32, b = 33 }, { a = 33, b = 31 }]",
    )));
    assert_eq!(
        errors,
        vec![ModelError::LinkCycle {
            course: "S".into(),
            a: code("33"),
            b: code("31"),
        }]
    );
}

#[test]
fn very_good_pace_must_be_below_the_good_pace() {
    for settings in [
        "good_pace_s_per_km = 200",
        "very_good_pace_s_per_km = 250",
        "good_pace_s_per_km = 240\nvery_good_pace_s_per_km = 240",
    ] {
        let errors = validate(&event(&format!("\n[score]\n{settings}\n")));
        assert!(
            matches!(
                errors.as_slice(),
                [ModelError::ScoreSettingOutOfRange {
                    what: "very_good_pace_s_per_km",
                    ..
                }]
            ),
            "{settings}: {errors:?}"
        );
    }
    // A very good band that starts below the good band's top is fine.
    let ok = "\n[score]\ngood_band_percent = [87, 93]\nvery_good_band_percent = [90, 100]\n";
    assert_eq!(validate(&event(ok)), vec![]);
}

fn text_special(text: &str, size: &str) -> Event {
    event(&format!(
        "\n[[specials]]\nkind = \"text\"\nid = \"TEXT1\"\nmap_mm = [5.0, 5.0]\ntext = {text}\nsize_mm = {size}\n"
    ))
}

fn bad(id: &str, reason: &str) -> ModelError {
    ModelError::BadSpecial {
        id: id.to_owned(),
        reason: reason.to_owned(),
    }
}

#[test]
fn boundary_with_one_point_is_refused() {
    let e = event("\n[[specials]]\nkind = \"boundary\"\nid = \"B1\"\npoints = [[1.0, 1.0]]\n");
    assert_eq!(
        validate(&e),
        vec![ModelError::TooFewPoints {
            id: "B1".into(),
            kind: "boundary",
            needed: 2
        }]
    );
}

#[test]
fn line_with_two_points_is_valid() {
    let e =
        event("\n[[specials]]\nkind = \"line\"\nid = \"L1\"\npoints = [[1.0, 1.0], [2.0, 2.0]]\n");
    assert_eq!(validate(&e), vec![]);
}

#[test]
fn white_out_with_two_points_is_refused() {
    let e = event(
        "\n[[specials]]\nkind = \"white_out\"\nid = \"W1\"\npolygon = [[1.0, 1.0], [2.0, 2.0]]\n",
    );
    assert_eq!(
        validate(&e),
        vec![ModelError::TooFewPoints {
            id: "W1".into(),
            kind: "white-out",
            needed: 3
        }]
    );
}

#[test]
fn text_with_empty_text_is_refused() {
    assert_eq!(
        validate(&text_special("\"  \"", "3.0")),
        vec![bad("TEXT1", "the text is empty or blank")]
    );
}

#[test]
fn text_with_tab_is_refused() {
    let errors = validate(&text_special("\"a\\tb\"", "3.0"));
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(matches!(&errors[0], ModelError::BadSpecial { id, .. } if id == "TEXT1"));
}

#[test]
fn text_with_newline_is_valid() {
    assert_eq!(validate(&text_special("\"a\\nb\"", "3.0")), vec![]);
}

#[test]
fn text_over_200_characters_is_refused() {
    let long = format!("\"{}\"", "x".repeat(201));
    assert_eq!(validate(&text_special(&long, "3.0")).len(), 1);
    let ok = format!("\"{}\"", "x".repeat(200));
    assert_eq!(validate(&text_special(&ok, "3.0")), vec![]);
}

#[test]
fn text_size_zero_and_sixty_are_refused() {
    assert_eq!(validate(&text_special("\"a\"", "0.0")).len(), 1);
    assert_eq!(validate(&text_special("\"a\"", "60.0")).len(), 1);
    assert_eq!(validate(&text_special("\"a\"", "50.0")), vec![]);
}

#[test]
fn refused_special_names_its_id() {
    let e = validate(&text_special("\"\"", "3.0"));
    assert_eq!(
        e[0].to_string(),
        "special object TEXT1 is not valid: the text is empty or blank"
    );
}

#[test]
fn points_and_min_points_per_kind() {
    use freemapper_courseplan_model::{MapPoint, SpecialObject};
    let p = |x: f64| MapPoint { x, y: 0.0 };
    let mk = |kind: &str| -> SpecialObject {
        let body = match kind {
            "start" | "finish" | "first_aid" | "water" => "map_mm = [1.0, 0.0]".to_owned(),
            "text" => "map_mm = [1.0, 0.0]\ntext = \"a\"\nsize_mm = 3.0".to_owned(),
            "out_of_bounds_area" | "dangerous_area" | "white_out" => {
                "polygon = [[1.0, 0.0], [2.0, 0.0], [3.0, 0.0]]".to_owned()
            }
            _ => "points = [[1.0, 0.0], [2.0, 0.0]]".to_owned(),
        };
        toml::from_str(&format!("kind = \"{kind}\"\nid = \"X\"\n{body}")).unwrap()
    };
    let cases = [
        ("start", 1, 1),
        ("finish", 1, 1),
        ("first_aid", 1, 1),
        ("water", 1, 1),
        ("text", 1, 1),
        ("marked_route", 2, 2),
        ("forbidden_route", 1, 2),
        ("boundary", 2, 2),
        ("line", 2, 2),
        ("out_of_bounds_area", 3, 3),
        ("dangerous_area", 3, 3),
        ("white_out", 3, 3),
    ];
    for (kind, min, count) in cases {
        let mut s = mk(kind);
        assert_eq!(s.min_points(), min, "{kind}");
        assert_eq!(s.points().len(), count, "{kind}");
        assert_eq!(s.points_mut().len(), count, "{kind}");
        assert_eq!(*s.points()[0], p(1.0), "{kind}");
    }
}

#[test]
fn a_line_with_too_many_points_is_refused() {
    let points = vec!["[1.0, 1.0]"; freemapper_courseplan_model::MAX_SPECIAL_POINTS + 1].join(",");
    let e = event(&format!(
        "\n[[specials]]\nkind = \"line\"\nid = \"L1\"\npoints = [{points}]\n"
    ));
    assert_eq!(
        validate(&e),
        vec![ModelError::TooManyPoints {
            id: "L1".into(),
            kind: "line",
            limit: freemapper_courseplan_model::MAX_SPECIAL_POINTS
        }]
    );
}

/// The base event after `change` made course A hold some course data, as its errors.
fn course_data_errors(change: impl FnOnce(&mut Course)) -> Vec<ModelError> {
    let mut e = event("");
    change(&mut e.courses[0]);
    validate(&e)
}

fn bad_data(reason: CourseDataError) -> Vec<ModelError> {
    vec![ModelError::BadCourseData {
        course: "A".into(),
        reason: reason.to_string(),
    }]
}

#[test]
fn first_number_zero_is_refused() {
    assert_eq!(
        check_first_control_number(0),
        Err(CourseDataError::FirstNumberOutOfRange)
    );
    assert_eq!(
        course_data_errors(|c| c.first_control_number = 0),
        bad_data(CourseDataError::FirstNumberOutOfRange)
    );
}

#[test]
fn first_number_9999_is_valid_and_10000_is_refused() {
    assert_eq!(check_first_control_number(9999), Ok(9999));
    assert_eq!(course_data_errors(|c| c.first_control_number = 9999), []);
    assert_eq!(
        course_data_errors(|c| c.first_control_number = 10_000),
        bad_data(CourseDataError::FirstNumberOutOfRange)
    );
}

#[test]
fn load_zero_is_valid_and_over_limit_is_refused() {
    assert_eq!(check_load(0), Ok(0));
    assert_eq!(check_load(LOAD_MAX), Ok(LOAD_MAX));
    assert_eq!(course_data_errors(|c| c.load = Some(0)), []);
    assert_eq!(
        course_data_errors(|c| c.load = Some(LOAD_MAX + 1)),
        bad_data(CourseDataError::LoadTooLarge { max: 100_000 })
    );
}

#[test]
fn length_override_zero_nan_infinite_and_over_limit_are_refused() {
    for m in [0.0, 0.94, f64::NAN, f64::INFINITY, -5.0, 200_000.5] {
        assert_eq!(
            check_length_override(m),
            Err(CourseDataError::LengthOutOfRange),
            "{m}"
        );
        assert_eq!(
            course_data_errors(|c| c.length_override_m = Some(m)),
            bad_data(CourseDataError::LengthOutOfRange),
            "{m}"
        );
    }
    for m in [1.0, 200_000.0] {
        assert_eq!(course_data_errors(|c| c.length_override_m = Some(m)), []);
    }
}

#[test]
fn length_override_rounds_to_a_tenth() {
    assert_eq!(check_length_override(4100.04), Ok(4100.0));
    assert_eq!(check_length_override(4100.06), Ok(4100.1));
}

#[test]
fn secondary_title_trims_and_blank_is_none() {
    assert_eq!(
        normalise_secondary_title("  Elite | Final "),
        Ok(Some("Elite | Final".to_owned()))
    );
    assert_eq!(normalise_secondary_title(""), Ok(None));
    assert_eq!(normalise_secondary_title("   "), Ok(None));
}

#[test]
fn secondary_title_over_200_characters_is_refused() {
    let fits = "ä".repeat(SECONDARY_TITLE_MAX_CHARS);
    assert_eq!(normalise_secondary_title(&fits), Ok(Some(fits.clone())));
    let long = "a".repeat(SECONDARY_TITLE_MAX_CHARS + 1);
    let error = CourseDataError::TitleTooLong { max: 200 };
    assert_eq!(normalise_secondary_title(&long), Err(error.clone()));
    assert_eq!(
        course_data_errors(|c| c.secondary_title = Some(long)),
        bad_data(error)
    );
}

#[test]
fn secondary_title_with_tab_is_refused() {
    for text in ["a\tb", "a\nb"] {
        assert_eq!(
            normalise_secondary_title(text),
            Err(CourseDataError::TitleControlCharacter)
        );
    }
    assert_eq!(
        course_data_errors(|c| c.secondary_title = Some("a\tb".into())),
        bad_data(CourseDataError::TitleControlCharacter)
    );
}

#[test]
fn secondary_title_with_five_lines_is_refused() {
    assert_eq!(SECONDARY_TITLE_MAX_LINES, 4);
    assert!(normalise_secondary_title("a|b|c|d").is_ok());
    let error = CourseDataError::TitleTooManyLines { max: 4 };
    assert_eq!(normalise_secondary_title("a|b|c|d|e"), Err(error.clone()));
    assert_eq!(
        course_data_errors(|c| c.secondary_title = Some("a|b|c|d|e".into())),
        bad_data(error)
    );
}

#[test]
fn refused_course_data_names_the_course() {
    let errors = course_data_errors(|c| {
        c.load = Some(LOAD_MAX + 1);
        c.first_control_number = 0;
    });
    assert_eq!(errors.len(), 2, "{errors:?}");
    for error in errors {
        assert!(error.to_string().starts_with("course A "), "{error}");
    }
}

fn beginning(bend: u16) -> Option<FlagPart> {
    Some(FlagPart {
        kind: FlagKind::Beginning,
        bend,
    })
}

fn controls_of(course: &mut Course) -> &mut Vec<CourseControl> {
    let CourseKind::Individual { controls } = &mut course.kind else {
        panic!("not individual");
    };
    controls
}

/// The error of course A for a flag part on the leg after position `after`.
fn bad_flag(after: usize, reason: FlagPartError) -> ModelError {
    ModelError::BadFlagPart {
        course: "A".into(),
        after,
        reason: reason.to_string(),
    }
}

const BEND: MapPoint = MapPoint { x: 15.0, y: 15.0 };

#[test]
fn flag_part_bend_out_of_range_is_refused() {
    let errors = course_data_errors(|c| {
        let first = &mut controls_of(c)[0];
        first.bends = vec![BEND];
        first.flag_part = beginning(1);
    });
    assert_eq!(errors, [bad_flag(1, FlagPartError::NoSuchBend)]);
    let errors = course_data_errors(|c| controls_of(c)[1].flag_part = beginning(0));
    assert_eq!(errors, [bad_flag(2, FlagPartError::NoSuchBend)]);
    let errors = course_data_errors(|c| {
        let first = &mut controls_of(c)[0];
        first.bends = vec![BEND];
        first.flag_part = beginning(0);
    });
    assert_eq!(errors, []);
}

#[test]
fn flag_part_with_taped_is_refused_naming_course_and_leg() {
    let errors = course_data_errors(|c| {
        let second = &mut controls_of(c)[1];
        second.bends = vec![BEND];
        second.taped = true;
        second.flag_part = beginning(0);
    });
    assert_eq!(errors, [bad_flag(2, FlagPartError::WithTaped)]);
    let text = errors[0].to_string();
    assert!(
        text.contains("course A ") && text.contains("position 2"),
        "{text}"
    );
}

#[test]
fn flag_part_on_start_leg_is_checked_against_start_bends() {
    let errors = course_data_errors(|c| c.start_flag_part = beginning(0));
    assert_eq!(errors, [bad_flag(0, FlagPartError::NoSuchBend)]);
    let errors = course_data_errors(|c| {
        c.start_bends = vec![BEND];
        c.start_flag_part = beginning(0);
    });
    assert_eq!(errors, []);
    let errors = course_data_errors(|c| {
        c.start_bends = vec![BEND];
        c.start_taped = true;
        c.start_flag_part = beginning(0);
    });
    assert_eq!(errors, [bad_flag(0, FlagPartError::WithTaped)]);
}

#[test]
fn flagging_accessor_reads_all_part_and_none() {
    let mut e = event("");
    let course = &mut e.courses[0];
    assert_eq!(course.start_flagging(), Flagging::None);
    course.start_flag_part = beginning(0);
    assert_eq!(
        course.start_flagging(),
        Flagging::Part(beginning(0).unwrap())
    );
    course.start_taped = true;
    assert_eq!(course.start_flagging(), Flagging::All);

    let mut control = CourseControl::new(ControlCode("31".into()));
    assert_eq!(control.flagging(), Flagging::None);
    control.flag_part = beginning(2);
    assert_eq!(control.flagging(), Flagging::Part(beginning(2).unwrap()));
    control.taped = true;
    assert_eq!(control.flagging(), Flagging::All);
}

// ADR 0129: map exchange and map issue stops.

/// The base event with an exchange control `XCHG1` and the stops of course A given as `(code, exchange, flip)`.
fn with_exchange(stops: &[(&str, bool, bool)]) -> Event {
    let mut e =
        event("\n[[controls]]\ncode = \"XCHG1\"\nkind = \"map_exchange\"\nmap_mm = [15.0, 15.0]\n");
    let CourseKind::Individual { controls } = &mut e.courses[0].kind else {
        unreachable!()
    };
    *controls = stops
        .iter()
        .map(|&(c, exchange, flip)| CourseControl {
            exchange,
            flip,
            ..CourseControl::new(ControlCode(c.to_owned()))
        })
        .collect();
    e
}

#[test]
fn map_exchange_control_and_flip_validate() {
    let e = with_exchange(&[("31", true, true), ("XCHG1", false, true)]);
    assert_eq!(validate(&e), vec![]);
}

#[test]
fn exchange_flag_on_a_map_exchange_control_is_refused() {
    let e = with_exchange(&[("31", false, false), ("XCHG1", true, false)]);
    assert!(
        validate(&e)
            .iter()
            .any(|m| matches!(m, ModelError::BadExchange { code, .. } if code == "XCHG1"))
    );
}

#[test]
fn flip_without_exchange_is_refused() {
    let e = with_exchange(&[("31", false, true)]);
    assert!(
        validate(&e)
            .iter()
            .any(|m| matches!(m, ModelError::BadExchange { code, .. } if code == "31"))
    );
}

#[test]
fn a_course_without_the_new_keys_saves_without_them() {
    let e = event("");
    let text = toml::to_string(&e).unwrap();
    assert!(
        !text.contains("exchange") && !text.contains("flip"),
        "{text}"
    );
}

// ADR 0131: the map issue point before the start.

/// The base event with a map issue control `ISSUE1` as the lead of course A.
fn with_lead() -> Event {
    let mut e =
        event("\n[[controls]]\ncode = \"ISSUE1\"\nkind = \"map_issue\"\nmap_mm = [5.0, 5.0]\n");
    e.courses[0].map_issue = Some(IssueLead::new(ControlCode("ISSUE1".to_owned())));
    e
}

#[test]
fn a_map_issue_before_the_start_validates_and_round_trips() {
    let e = with_lead();
    assert_eq!(validate(&e), vec![]);
    let text = toml::to_string(&e).unwrap();
    let back: Event = toml::from_str(&text).unwrap();
    assert_eq!(back.courses[0].map_issue, e.courses[0].map_issue);
}

#[test]
fn a_lead_must_name_a_known_map_issue_control() {
    let mut e = with_lead();
    e.courses[0].map_issue = Some(IssueLead::new(ControlCode("31".to_owned())));
    assert!(
        validate(&e)
            .iter()
            .any(|m| matches!(m, ModelError::BadIssueLead { code, .. } if code == "31"))
    );
    e.courses[0].map_issue = Some(IssueLead::new(ControlCode("ISSUE9".to_owned())));
    assert!(
        validate(&e)
            .iter()
            .any(|m| matches!(m, ModelError::UnknownControl { code, .. } if code.0 == "ISSUE9"))
    );
}
