// SPDX-License-Identifier: AGPL-3.0-or-later

//! A course with forks and loops (ADR 0138): the project file and the consistency rules.

use freemapper_courseplan_model::{CourseKind, Event, ForkKind, ModelError, validate};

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
code = "31"
map_mm = [10.0, 10.0]

[[controls]]
code = "32"
map_mm = [20.0, 10.0]

[[controls]]
code = "33"
map_mm = [30.0, 10.0]

[[courses]]
name = "Fork"
kind = "forked"
start = "S1"
finish = "F1"
variations = 2
{extra}
"#
    );
    toml::from_str(&text).unwrap()
}

/// A fork of two branches (32 and 33) that join at 31 again: node 0 is the fork's first member.
const GOOD: &str = r#"
[[courses.nodes]]
cc = 1
control = "32"
next = 2
split = 0

[[courses.nodes]]
cc = 2
control = "33"
next = 2
split = 0

[[courses.nodes]]
cc = 3
control = "31"

[[courses.splits]]
kind = "fork"
end = 2
members = [0, 1]
"#;

#[test]
fn a_fork_is_written_and_read_back() {
    let e = event(GOOD);
    assert!(validate(&e).is_empty(), "{:?}", validate(&e));
    let CourseKind::Forked {
        splits,
        nodes,
        variations,
    } = &e.courses[0].kind
    else {
        panic!("not a forked course");
    };
    assert_eq!((nodes.len(), splits.len(), *variations), (3, 1, 2));
    assert_eq!(splits[0].kind, ForkKind::Fork);
    let back: Event = toml::from_str(&toml::to_string(&e).unwrap()).unwrap();
    assert_eq!(back, e);
}

#[test]
fn an_index_outside_the_graph_is_refused() {
    let e = event(&GOOD.replace("members = [0, 1]", "members = [0, 7]"));
    assert!(
        matches!(
            validate(&e).as_slice(),
            [ModelError::ForkGraphIndex { course, .. }] if course == "Fork"
        ),
        "{:?}",
        validate(&e)
    );
}

#[test]
fn a_control_that_is_not_defined_is_refused() {
    let e = event(&GOOD.replace("control = \"33\"", "control = \"99\""));
    assert!(
        matches!(
            validate(&e).as_slice(),
            [ModelError::UnknownControl { code, .. }] if code.0 == "99"
        ),
        "{:?}",
        validate(&e)
    );
}
