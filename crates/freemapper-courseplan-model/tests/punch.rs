// SPDX-License-Identifier: AGPL-3.0-or-later

//! Punch patterns and the punch card (ADR 0135): the project file and the consistency rules.

use freemapper_courseplan_model::{Event, ModelError, Punch, PunchCard, PunchError, validate};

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

[[courses]]
name = "A"
kind = "individual"
start = "S1"
finish = "F1"
controls = [{{ code = 31 }}]
{extra}"#
    );
    toml::from_str(&text).unwrap()
}

#[test]
fn an_event_without_punch_has_none() {
    let e = event("", "");
    assert!(e.controls[0].punch.is_none());
    assert!(e.punch_card.is_none());
    let out = toml::to_string(&e).unwrap();
    assert!(!out.contains("punch"), "{out}");
}

#[test]
fn a_pattern_is_stored_as_rows_of_zeros_and_ones() {
    let e = event(r#"punch = ["010", "101", "010"]"#, "");
    let p = e.controls[0].punch.as_ref().unwrap();
    assert_eq!(p.size(), 3);
    assert_eq!(
        p.dots(),
        [false, true, false, true, false, true, false, true, false]
    );
    assert!(validate(&e).is_empty());
    let out = toml::to_string(&e).unwrap();
    assert!(out.contains(r#"punch = ["#), "{out}");
    assert_eq!(toml::from_str::<Event>(&out).unwrap(), e);
}

#[test]
fn ragged_and_non_square_rows_are_refused() {
    assert!(matches!(
        Punch::from_rows(["010", "10"].map(String::from)),
        Err(PunchError::NotSquare)
    ));
    assert!(matches!(
        Punch::from_rows(["01", "10", "01"].map(String::from)),
        Err(PunchError::NotSquare)
    ));
    assert!(matches!(
        Punch::from_rows(["0a", "10"].map(String::from)),
        Err(PunchError::BadCharacter)
    ));
    assert!(matches!(
        Punch::from_rows(Vec::<String>::new()),
        Err(PunchError::Empty)
    ));
    let big = vec!["0".repeat(33); 33];
    assert!(matches!(Punch::from_rows(big), Err(PunchError::TooBig { .. })));
    // a file that holds one is found by validate
    let e = event(r#"punch = ["010", "10"]"#, "");
    assert!(matches!(
        validate(&e).as_slice(),
        [ModelError::BadPunch { .. }]
    ));
}

#[test]
fn a_pattern_comes_from_dots_and_a_row_list() {
    let p = Punch::from_dots(2, &[true, false, false, true]).unwrap();
    assert_eq!(p.rows(), ["10", "01"]);
    assert!(Punch::from_dots(2, &[true]).is_err());
    assert_eq!(Punch::parse_list("10,01").unwrap(), p);
}

#[test]
fn the_card_keeps_absent_values_absent() {
    let e = event("", "[punch_card]\nrows = 5");
    let c = e.punch_card.as_ref().unwrap();
    assert_eq!(c.rows, Some(5));
    assert_eq!(c.columns, None);
    assert!(validate(&e).is_empty());
    let out = toml::to_string(&e).unwrap();
    assert!(!out.contains("columns"), "{out}");
}

#[test]
fn a_card_out_of_range_is_refused() {
    for card in [
        "[punch_card]\nrows = 0",
        "[punch_card]\ncolumns = 17",
    ] {
        let e = event("", card);
        assert!(
            matches!(validate(&e).as_slice(), [ModelError::BadPunchCard { .. }]),
            "{card}"
        );
    }
    let _ = PunchCard::default();
}
