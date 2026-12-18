// SPDX-License-Identifier: AGPL-3.0-or-later

//! Texts of the description sheet and the description settings of the event (ADR 0134): the project file and
//! the consistency rules.

use freemapper_courseplan_model::{
    DescriptionStandard, Event, ModelError, SheetText, SpecialObject, validate,
};

/// A consistent event with start S1, finish F1, controls 31 and 32 and course A, plus `extra` appended as
/// more TOML.
fn event(controls: &str, extra: &str) -> Event {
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
{controls}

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

#[test]
fn an_event_without_texts_has_none() {
    let e = event("", "");
    assert!(e.controls[0].sheet.is_empty());
    assert!(e.descriptions.is_none());
    assert!(validate(&e).is_empty());
    let out = toml::to_string(&e).unwrap();
    assert!(!out.contains("sheet"), "{out}");
    assert!(!out.contains("descriptions"), "{out}");
}

#[test]
fn texts_of_a_control_round_trip_through_the_file() {
    let e = event(
        "[controls.sheet]\ntext = \"Flamingo\"\nbefore = \"Careful\"\nafter = \"Mind the fence\"",
        "",
    );
    let sheet = &e.controls[0].sheet;
    assert_eq!(sheet.text.as_deref(), Some("Flamingo"));
    assert_eq!(sheet.before.as_deref(), Some("Careful"));
    assert_eq!(sheet.after.as_deref(), Some("Mind the fence"));
    let back: Event = toml::from_str(&toml::to_string(&e).unwrap()).unwrap();
    assert_eq!(back, e);
}

#[test]
fn the_start_and_a_visit_keep_their_lines() {
    let mut e = event("", "");
    if let SpecialObject::Start { sheet, .. } = &mut e.specials[0] {
        *sheet = SheetText {
            text: None,
            before: Some("Map issue here".into()),
            after: None,
        };
    }
    if let freemapper_courseplan_model::CourseKind::Individual { controls } = &mut e.courses[0].kind
    {
        controls[0].sheet_before = Some("Pass the gate".into());
        controls[1].sheet_after = Some("Water".into());
    }
    assert!(validate(&e).is_empty());
    let back: Event = toml::from_str(&toml::to_string(&e).unwrap()).unwrap();
    assert_eq!(back, e);
}

#[test]
fn a_text_that_is_empty_too_long_or_has_a_control_character_is_refused() {
    let long = "x".repeat(201);
    for (value, want) in [
        ("", "blank"),
        (long.as_str(), "long"),
        ("a\\u0007b", "character"),
    ] {
        let e = event(&format!("[controls.sheet]\nbefore = \"{value}\""), "");
        let errors = validate(&e);
        let got = match errors.as_slice() {
            [ModelError::BlankName { .. }] => "blank",
            [ModelError::TooLong { limit: 200, .. }] => "long",
            [ModelError::InvalidCharacter { .. }] => "character",
            other => panic!("{want}: {other:?}"),
        };
        assert_eq!(got, want);
    }
    // A line break and the bar are kept as given.
    let e = event("[controls.sheet]\ntext = \"a|b\\nc\"", "");
    assert!(validate(&e).is_empty());
}

#[test]
fn description_settings_round_trip_and_are_checked() {
    let e = event(
        "",
        r#"
[descriptions]
standard = "2004"
language = "de"

[[descriptions.symbols]]
symbol = "6.2"
show_key = true

[[descriptions.symbols.texts]]
lang = "en"
text = "Flamingo"

[[descriptions.symbols.texts]]
lang = "en"
plural = true
text = "Flamingos"
"#,
    );
    let d = e.descriptions.as_ref().unwrap();
    assert_eq!(d.standard, Some(DescriptionStandard::Iof2004));
    assert_eq!(d.language.as_deref(), Some("de"));
    assert_eq!(d.symbols[0].symbol, "6.2");
    assert!(d.symbols[0].show_key);
    assert_eq!(d.symbols[0].texts.len(), 2);
    assert!(validate(&e).is_empty());
    let back: Event = toml::from_str(&toml::to_string(&e).unwrap()).unwrap();
    assert_eq!(back, e);

    let mut bad = e.clone();
    bad.descriptions.as_mut().unwrap().symbols[0].texts[0].text = String::new();
    assert!(!validate(&bad).is_empty());
    let mut bad = e.clone();
    bad.descriptions.as_mut().unwrap().language = Some("de de".into());
    assert!(!validate(&bad).is_empty());
    let mut bad = e;
    let first = bad.descriptions.as_ref().unwrap().symbols[0].clone();
    bad.descriptions.as_mut().unwrap().symbols.push(first);
    assert!(!validate(&bad).is_empty(), "a symbol twice");
}
