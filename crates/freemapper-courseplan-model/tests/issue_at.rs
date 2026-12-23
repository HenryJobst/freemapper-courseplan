// SPDX-License-Identifier: AGPL-3.0-or-later

//! Where a map issue point sits in a leg (ADR 0137): the project file and the consistency rule.

use freemapper_courseplan_model::{Event, IssueAt, ModelError, validate};

fn event(control: &str) -> Event {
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
code = "ISSUE1"
map_mm = [10.0, 10.0]
{control}

[[courses]]
name = "A"
kind = "individual"
start = "S1"
finish = "F1"
controls = []
"#
    );
    toml::from_str(&text).unwrap()
}

#[test]
fn the_default_place_is_the_beginning_and_stays_out_of_the_file() {
    let e = event("kind = \"map_issue\"");
    assert_eq!(e.controls[0].issue_at, IssueAt::Beginning);
    let out = toml::to_string(&e).unwrap();
    assert!(!out.contains("issue_at"), "{out}");
}

#[test]
fn a_middle_place_is_written_and_read_back() {
    let e = event("kind = \"map_issue\"\nissue_at = \"middle\"");
    assert_eq!(e.controls[0].issue_at, IssueAt::Middle);
    assert!(validate(&e).is_empty());
    let out = toml::to_string(&e).unwrap();
    assert!(out.contains("issue_at = \"middle\""), "{out}");
    let back: Event = toml::from_str(&out).unwrap();
    assert_eq!(back.controls[0].issue_at, IssueAt::Middle);
}

#[test]
fn a_place_on_another_kind_of_control_is_refused() {
    let e = event("issue_at = \"end\"");
    assert!(
        matches!(
            validate(&e).as_slice(),
            [ModelError::BadIssueAt { code }] if code == "ISSUE1"
        ),
        "{:?}",
        validate(&e)
    );
}
