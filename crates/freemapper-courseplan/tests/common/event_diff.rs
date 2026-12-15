// SPDX-License-Identifier: AGPL-3.0-or-later

//! Field-by-field comparison of two core `RawEvent`s for the loss audit (ADR 0117).
//!
//! Controls are matched by code, courses by name and special objects by kind and number within the kind, so a reordering is no difference. Purple Pen's own ids of controls and courses are not
//! compared: they belong to a file, not to the event. Numbers compare within 0.0025 mm.

use std::fmt::Debug;

use freemapper_course::{RawEvent, Special, SpecialStyles};

/// Largest difference of two numbers that still counts as equal, in mm. A number box offset moves by about
/// 2 micrometres when the project stores it in whole micrometres of the map, which is no loss.
const TOLERANCE: f64 = 0.0025;

/// Splits a `Debug` text into numbers and the text between them.
fn tokens(text: &str) -> Vec<(bool, String)> {
    let chars: Vec<char> = text.chars().collect();
    let mut out: Vec<(bool, String)> = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let starts = (c.is_ascii_digit()
            || (c == '-' && chars.get(i + 1).is_some_and(char::is_ascii_digit)))
            && (i == 0 || !(chars[i - 1].is_alphanumeric() || chars[i - 1] == '_'));
        if starts {
            let mut j = i + 1;
            while j < chars.len()
                && (chars[j].is_ascii_digit()
                    || chars[j] == '.'
                    || ((chars[j] == 'e' || chars[j] == '-')
                        && chars
                            .get(j + 1)
                            .is_some_and(|d| d.is_ascii_digit() || *d == '-')
                        && chars[j - 1].is_ascii_digit()))
            {
                j += 1;
            }
            out.push((true, chars[i..j].iter().collect()));
            i = j;
        } else {
            match out.last_mut() {
                Some((false, s)) => s.push(c),
                _ => out.push((false, c.to_string())),
            }
            i += 1;
        }
    }
    out
}

/// Whether two `Debug` texts are equal, numbers within the tolerance.
fn same_text(a: &str, b: &str) -> bool {
    let (ta, tb) = (tokens(a), tokens(b));
    ta.len() == tb.len()
        && ta.iter().zip(&tb).all(|((na, x), (nb, y))| {
            na == nb
                && if *na {
                    match (x.parse::<f64>(), y.parse::<f64>()) {
                        (Ok(p), Ok(q)) => (p - q).abs() <= TOLERANCE,
                        _ => x == y,
                    }
                } else {
                    x == y
                }
        })
}

fn same<T: Debug>(a: &T, b: &T) -> bool {
    same_text(&format!("{a:?}"), &format!("{b:?}"))
}

/// The `Debug` text of a special object without its Purple Pen id. Every variant is a struct variant whose
/// first field is `id`, so the text reads `Name { id: Some(3), ...`; anything else stops the audit.
fn without_id(special: &Special<freemapper_course::RawPoint>) -> String {
    let text = format!("{special:?}");
    let (head, rest) = text
        .split_once(" { id: ")
        .unwrap_or_else(|| panic!("no leading id field: {text}"));
    let (_, rest) = rest
        .split_once(", ")
        .unwrap_or_else(|| panic!("no field after the id: {text}"));
    format!("{head} {{ {rest}")
}

fn variant(special: &Special<freemapper_course::RawPoint>) -> String {
    format!("{special:?}")
        .split([' ', '{', '('])
        .next()
        .unwrap_or_default()
        .to_owned()
}

/// A key for each special object: its kind and its number among the objects of that kind, because a new file
/// numbers the objects again.
fn special_keys(specials: &[Special<freemapper_course::RawPoint>]) -> Vec<String> {
    let mut seen: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    specials
        .iter()
        .map(|s| {
            let v = variant(s);
            let n = seen.entry(v.clone()).or_insert(0);
            *n += 1;
            format!("special {v} {n}")
        })
        .collect()
}

fn check<T: Debug>(out: &mut Vec<String>, scope: &str, field: &str, a: &T, b: &T) {
    if !same(a, b) {
        out.push(format!("{scope}.{field}"));
    }
}

/// The fields in which `a` and `b` differ, as `"<scope>.<field>"`, and the objects only one of them has as
/// `"<scope> missing"` (in `a`, not in `b`) or `"<scope> extra"` (in `b`, not in `a`). Empty means equal.
pub fn diff_events(a: &RawEvent, b: &RawEvent) -> Vec<String> {
    let mut out = Vec::new();
    check(
        &mut out,
        "source",
        "format",
        &a.source.format,
        &b.source.format,
    );
    check(
        &mut out,
        "source",
        "event_name",
        &a.source.event_name,
        &b.source.event_name,
    );
    check(
        &mut out,
        "source",
        "event_date",
        &a.source.event_date,
        &b.source.event_date,
    );
    check(
        &mut out,
        "source",
        "organiser",
        &a.source.organiser,
        &b.source.organiser,
    );
    check(
        &mut out,
        "source",
        "map_scale",
        &a.source.map_scale,
        &b.source.map_scale,
    );
    check(
        &mut out,
        "source",
        "item_scaling",
        &a.source.item_scaling,
        &b.source.item_scaling,
    );

    for ca in &a.controls {
        let scope = format!("control {}", ca.code);
        match b.controls.iter().find(|c| c.code == ca.code) {
            None => out.push(format!("{scope} missing")),
            Some(cb) => {
                check(&mut out, &scope, "kind", &ca.kind, &cb.kind);
                check(&mut out, &scope, "position", &ca.position, &cb.position);
                check(&mut out, &scope, "geo", &ca.geo, &cb.geo);
                check(
                    &mut out,
                    &scope,
                    "description",
                    &ca.description,
                    &cb.description,
                );
            }
        }
    }
    for cb in &b.controls {
        if !a.controls.iter().any(|c| c.code == cb.code) {
            out.push(format!("control {} extra", cb.code));
        }
    }

    for ca in &a.courses {
        let scope = format!("course {}", ca.name);
        match b.courses.iter().find(|c| c.name == ca.name) {
            None => out.push(format!("{scope} missing")),
            Some(cb) => {
                check(&mut out, &scope, "family", &ca.family, &cb.family);
                check(&mut out, &scope, "kind", &ca.kind, &cb.kind);
                check(&mut out, &scope, "legs", &ca.legs, &cb.legs);
                check(&mut out, &scope, "stops", &ca.stops, &cb.stops);
                check(&mut out, &scope, "climb_m", &ca.climb_m, &cb.climb_m);
                check(&mut out, &scope, "length_m", &ca.length_m, &cb.length_m);
                check(
                    &mut out,
                    &scope,
                    "print_scale_hint",
                    &ca.print_scale_hint,
                    &cb.print_scale_hint,
                );
                check(
                    &mut out,
                    &scope,
                    "course_obj_ratio",
                    &ca.course_obj_ratio,
                    &cb.course_obj_ratio,
                );
                check(
                    &mut out,
                    &scope,
                    "secondary_title",
                    &ca.secondary_title,
                    &cb.secondary_title,
                );
                check(&mut out, &scope, "load", &ca.load, &cb.load);
                check(
                    &mut out,
                    &scope,
                    "hide_from_reports",
                    &ca.hide_from_reports,
                    &cb.hide_from_reports,
                );
                check(
                    &mut out,
                    &scope,
                    "first_control_number",
                    &ca.first_control_number,
                    &cb.first_control_number,
                );
            }
        }
    }
    for cb in &b.courses {
        if !a.courses.iter().any(|c| c.name == cb.name) {
            out.push(format!("course {} extra", cb.name));
        }
    }

    let (ka, kb) = (special_keys(&a.specials), special_keys(&b.specials));
    for (scope, sa) in ka.iter().zip(&a.specials) {
        match kb.iter().position(|k| k == scope) {
            None => out.push(format!("{scope} missing")),
            Some(j) => {
                if !same_text(&without_id(sa), &without_id(&b.specials[j])) {
                    out.push(format!("{scope}.data"));
                }
            }
        }
    }
    for scope in &kb {
        if !ka.contains(scope) {
            out.push(format!("{scope} extra"));
        }
    }
    out
}

/// The text and line looks that differ, keyed as the special objects are, `"special <kind> <n>.text_style"` and
/// `"special <kind> <n>.line_appearance"`.
pub fn diff_styles(a: (&RawEvent, &SpecialStyles), b: (&RawEvent, &SpecialStyles)) -> Vec<String> {
    let id = |ev: &RawEvent, i: usize| special_keys(&ev.specials)[i].clone();
    let named = |(ev, st): (&RawEvent, &SpecialStyles)| {
        let texts: Vec<_> = st
            .texts
            .iter()
            .map(|(i, t)| (id(ev, *i), format!("{t:?}")))
            .collect();
        let lines: Vec<_> = st
            .lines
            .iter()
            .map(|(i, l)| (id(ev, *i), format!("{l:?}")))
            .collect();
        (texts, lines)
    };
    let (ta, la) = named(a);
    let (tb, lb) = named(b);
    let mut out = Vec::new();
    for (kind, xs, ys) in [("text_style", ta, tb), ("line_appearance", la, lb)] {
        for (k, v) in &xs {
            match ys.iter().find(|(k2, _)| k2 == k) {
                Some((_, v2)) if same_text(v, v2) => {}
                _ => out.push(format!("{k}.{kind}")),
            }
        }
        for (k, _) in &ys {
            if !xs.iter().any(|(k2, _)| k2 == k) {
                out.push(format!("{k}.{kind}"));
            }
        }
    }
    out
}
