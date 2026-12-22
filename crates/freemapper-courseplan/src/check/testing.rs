// SPDX-License-Identifier: AGPL-3.0-or-later

//! Builders for check tests: a small event, a map without features or with given objects, and
//! hand-made rules and rule sets.

use std::collections::BTreeMap;

use freemapper_courseplan_model::{
    Class, Control, ControlCode, ControlDescription, ControlKind, Course, CourseControl,
    CourseKind, Discipline, Event, EventMeta, FORMAT_VERSION, MapPoint, Sources, SpecialObject,
};
use toml::Table;

use super::{CHECKS, CheckContext, CheckReport, Finding, LegEnd, LegSpan, Location, run_checks};
use crate::omap::{
    MapCoord, MapDocument, MapGeoref, MapObject, MapObjectKind, MapPart, SymbolSet, closed_ring,
};
use crate::rules::{Rule, RuleSet, SetRule, Severity, Source, SourceRef};
use crate::text::{Lang, parse_lang_arg};

/// An ISSprOM symbol set: by id, 113 point, 502 line, 520 area, 521 area, 505.1 line, 109 point,
/// 110 point, 5051 line (not a sub-code of 505), 518 line, 709 area, 708 line,
/// 101 line (contour), 601 line (magnetic north line), 714 area (closed area), 601.6 area (north lines
/// pattern).
const SYMBOLS: &str = r#"<map><georeferencing scale="4000"/><colors count="0"></colors><symbols count="15" id="ISSprOM 2019"><symbol type="1" id="0" code="113" name="pt"><point_symbol/></symbol><symbol type="2" id="1" code="502" name="ln"><line_symbol/></symbol><symbol type="4" id="2" code="520" name="ar"><area_symbol/></symbol><symbol type="4" id="3" code="521" name="building"><area_symbol/></symbol><symbol type="2" id="4" code="505.1" name="path"><line_symbol/></symbol><symbol type="1" id="5" code="109" name="knoll"><point_symbol/></symbol><symbol type="1" id="6" code="110" name="elongated knoll"><point_symbol/></symbol><symbol type="2" id="7" code="5051" name="other"><line_symbol/></symbol><symbol type="2" id="8" code="518" name="fence"><line_symbol/></symbol><symbol type="4" id="9" code="709" name="oob"><area_symbol/></symbol><symbol type="2" id="10" code="708" name="oob boundary"><line_symbol/></symbol><symbol type="2" id="11" code="101" name="contour"><line_symbol/></symbol><symbol type="2" id="12" code="601" name="magnetic north line"><line_symbol/></symbol><symbol type="4" id="13" code="714" name="closed area"><area_symbol/></symbol><symbol type="4" id="14" code="601.6" name="north lines pattern"><area_symbol/></symbol></symbols><view><grid/></view></map>"#;

/// Symbol ids of [`map`].
pub(crate) const POINT_113: u32 = 0;
pub(crate) const LINE_502: u32 = 1;
pub(crate) const AREA_520: u32 = 2;
pub(crate) const AREA_521: u32 = 3;
pub(crate) const LINE_505_1: u32 = 4;
pub(crate) const POINT_109: u32 = 5;
pub(crate) const POINT_110: u32 = 6;
pub(crate) const LINE_5051: u32 = 7;
pub(crate) const LINE_518: u32 = 8;
pub(crate) const AREA_709: u32 = 9;
pub(crate) const LINE_101: u32 = 11;
pub(crate) const LINE_601: u32 = 12;
pub(crate) const AREA_714: u32 = 13;
pub(crate) const AREA_601_6: u32 = 14;
pub(crate) const LINE_708: u32 = 10;

/// An ISOM symbol set: 711 line (id 0), 520 area (id 1).
const FOREST_SYMBOLS: &str = r#"<map><georeferencing scale="10000"/><colors count="0"></colors><symbols count="2" id="ISOM 2017-2"><symbol type="2" id="0" code="711" name="route"><line_symbol/></symbol><symbol type="4" id="1" code="520" name="ar"><area_symbol/></symbol></symbols><view><grid/></view></map>"#;

/// A map at `1:scale` with the given objects in one part. 1:4000 is a sprint map.
pub(crate) fn map(scale: u32, objects: Vec<MapObject>) -> MapDocument {
    map_with(SYMBOLS, scale, objects)
}

/// A forest map with the ISOM symbols at `1:scale` (above 1:5000).
pub(crate) fn forest_map(scale: u32, objects: Vec<MapObject>) -> MapDocument {
    map_with(FOREST_SYMBOLS, scale, objects)
}

fn coord(x: f64, y: f64) -> MapCoord {
    MapCoord::new((x * 1000.0).round() as i32, (y * 1000.0).round() as i32)
}

/// A point object at (x, y) map mm.
pub(crate) fn point_object(symbol_id: u32, x: f64, y: f64) -> MapObject {
    MapObject {
        symbol_id,
        kind: MapObjectKind::Point { rotation_rad: 0.0 },
        coords: vec![coord(x, y)],
        tags: vec![],
        pattern: None,
    }
}

/// An open line through the points.
pub(crate) fn line_object(symbol_id: u32, points: &[(f64, f64)]) -> MapObject {
    MapObject {
        symbol_id,
        kind: MapObjectKind::Path,
        coords: points.iter().map(|&(x, y)| coord(x, y)).collect(),
        tags: vec![],
        pattern: None,
    }
}

/// An area with one ring through the points.
pub(crate) fn area_object(symbol_id: u32, points: &[(f64, f64)]) -> MapObject {
    let ring: Vec<(i32, i32)> = points
        .iter()
        .map(|&(x, y)| ((x * 1000.0).round() as i32, (y * 1000.0).round() as i32))
        .collect();
    MapObject {
        symbol_id,
        kind: MapObjectKind::Path,
        coords: closed_ring(&ring),
        tags: vec![],
        pattern: None,
    }
}

/// An area with an outer ring and one hole, both through the points.
pub(crate) fn area_with_hole(
    symbol_id: u32,
    outer: &[(f64, f64)],
    hole: &[(f64, f64)],
) -> MapObject {
    use crate::omap::coord::FLAG_HOLE;
    let mut object = area_object(symbol_id, outer);
    if let Some(last) = object.coords.last_mut() {
        last.flags |= FLAG_HOLE;
    }
    object.coords.extend(area_object(symbol_id, hole).coords);
    object
}

/// The object tagged as content of the map sheet, which the map index leaves out.
pub(crate) fn sheet(object: MapObject) -> MapObject {
    furniture(object, "sheet")
}

/// The object tagged `freemapper:source=<source>` (`sheet`, `scale-bar` or `base`).
pub(crate) fn furniture(mut object: MapObject, source: &str) -> MapObject {
    object
        .tags
        .push(("freemapper:source".to_owned(), source.to_owned()));
    object
}

fn map_with(symbols: &str, scale: u32, objects: Vec<MapObject>) -> MapDocument {
    MapDocument {
        notes: String::new(),
        import_notes: Vec::new(),
        georef: MapGeoref {
            scale_denominator: scale,
            declination_deg: 0.0,
            grivation_deg: 0.0,
            ref_projected: None,
            crs_spec: None,
            combined_scale_factor: 1.0,
            map_ref_mm: (0.0, 0.0),
        },
        symbol_set: SymbolSet::from_omap_xml(symbols).expect("test symbols parse"),
        parts: vec![MapPart {
            name: "map".into(),
            objects,
        }],
        templates: vec![],
        unknown_objects: 0,
    }
}

pub(crate) fn code(s: &str) -> ControlCode {
    ControlCode(s.to_owned())
}

pub(crate) fn pt(x: f64, y: f64) -> MapPoint {
    MapPoint { x, y }
}

pub(crate) fn course_control(s: &str) -> CourseControl {
    CourseControl {
        exchange: false,
        flip: false,
        circle_gaps: Vec::new(),
        leg_gaps: Vec::new(),
        code: code(s),
        number: None,
        bends: vec![],
        taped: false,
        flag_part: None,
        sheet_after: None,
        sheet_before: None,
    }
}

/// An individual course from start S1 to finish F1 over `codes`.
pub(crate) fn course(name: &str, codes: &[&str]) -> Course {
    Course {
        start_leg_gaps: Vec::new(),
        finish_circle_gaps: Vec::new(),
        ppen_id: None,
        name: name.to_owned(),
        classes: vec![],
        start: "S1".to_owned(),
        finish: "F1".to_owned(),
        start_bends: vec![],
        start_taped: false,
        print_area: None,
        climb_m: None,
        planned_print_scale: None,
        kind: CourseKind::Individual {
            controls: codes.iter().map(|c| course_control(c)).collect(),
        },
        secondary_title: None,
        length_override_m: None,
        load: None,
        hide_from_reports: false,
        first_control_number: 1,
        score_column: Default::default(),
        start_flag_part: None,
        map_issue: None,
    }
}

/// An event with start S1 at (0, 0), finish F1 at (100, 0), the controls at their positions
/// in map mm, and the courses.
pub(crate) fn event(controls: &[(&str, f64, f64)], courses: Vec<Course>) -> Event {
    Event {
        punch_card: None,
        appearance: None,
        format: FORMAT_VERSION,
        event: EventMeta {
            title: "Test".to_owned(),
            date: None,
            organizer: None,
            discipline: Discipline::Sprint,
            rule_profile: "wkb-2026".to_owned(),
            rule_overlays: Vec::new(),
            start_window_min: None,
        },
        sources: Sources {
            ppen_course_data: false,
            map: "map.omap".into(),
            ppen: None,
            ppen_extras: 0,
        },
        classes: vec![Class {
            name: "H21".to_owned(),
            rule_category: None,
            expected_starters: None,
        }],
        controls: controls
            .iter()
            .map(|(c, x, y)| Control {
                issue_at: Default::default(),
                punch: None,
                ppen_id: None,
                code: code(c),
                kind: ControlKind::Control,
                map_mm: pt(*x, *y),
                description: ControlDescription::default(),
                number: None,
                sheet: Default::default(),
            })
            .collect(),
        specials: vec![
            SpecialObject::Start {
                id: "S1".to_owned(),
                ppen_id: None,
                map_mm: pt(0.0, 0.0),
                description: Default::default(),
                sheet: Default::default(),
            },
            SpecialObject::Finish {
                id: "F1".to_owned(),
                ppen_id: None,
                map_mm: pt(100.0, 0.0),
                description: Default::default(),
                sheet: Default::default(),
            },
        ],
        courses,
        accepted_findings: vec![],
        sync: None,
        score: None,
        rejected_sites: Vec::new(),
        descriptions: None,
    }
}

/// A rule without filters and values, citing section 1.2 of the document `TEST`.
pub(crate) fn rule(id: &str, key: &str, severity: Severity) -> Rule {
    Rule {
        id: id.to_owned(),
        key: key.to_owned(),
        severity,
        enabled: true,
        filters: BTreeMap::new(),
        values: Table::new(),
        source: SourceRef {
            doc: "TEST".to_owned(),
            section: "1.2".to_owned(),
        },
        note: None,
    }
}

/// A rule set of base profile `base` with the rules, each with the profile it came from.
pub(crate) fn rule_set(rules: Vec<(Rule, &str)>) -> RuleSet {
    let mut sources = BTreeMap::new();
    for (_, profile) in &rules {
        sources.insert(
            (*profile).to_owned(),
            BTreeMap::from([(
                "TEST".to_owned(),
                Source {
                    title: "Test rules".to_owned(),
                    url: None,
                },
            )]),
        );
    }
    RuleSet {
        base: "base".to_owned(),
        overlays: vec![],
        rules: rules
            .into_iter()
            .map(|(rule, profile)| SetRule {
                rule,
                profile: profile.to_owned(),
            })
            .collect(),
        switched_off: vec![],
        sources,
    }
}

/// The rule with the values written as TOML, such as `metres = 15.0`.
pub(crate) fn with_values(mut rule: Rule, values: &str) -> Rule {
    rule.values = values.parse().expect("test values parse");
    rule
}

/// A language by its code, such as `en`.
pub(crate) fn lang_of(code: &str) -> Lang {
    parse_lang_arg(code).unwrap()
}

/// The report of the rules, each from profile `base`, on the event and map.
pub(crate) fn report(event: &Event, map: &MapDocument, rules: Vec<Rule>) -> CheckReport {
    let rules = rule_set(rules.into_iter().map(|r| (r, "base")).collect());
    run_checks(&CheckContext::new(event, map), &rules, CHECKS)
}

/// The finding's text in English.
pub(crate) fn en(finding: &Finding) -> String {
    finding.text(&lang_of("en"))
}

/// The finding's text in German.
pub(crate) fn de(finding: &Finding) -> String {
    finding.text(&lang_of("de"))
}

/// The leg of `course` that leaves position `after`; it equals a [`Location::Leg`] of that
/// course and position, whatever its ends.
pub(crate) fn leg(course: &str, after: u32) -> LegAt {
    LegAt(course.to_owned(), after)
}

/// A leg by course and position, see [`leg`].
#[derive(Debug, PartialEq)]
pub(crate) struct LegAt(pub String, pub u32);

/// The course and position of a leg location.
pub(crate) fn leg_of(location: &Location) -> LegAt {
    match location {
        Location::Leg { course, leg } => LegAt(course.clone(), leg.after),
        other => panic!("not at a leg: {other:?}"),
    }
}

impl PartialEq<LegAt> for Location {
    fn eq(&self, other: &LegAt) -> bool {
        matches!(self, Location::Leg { course, leg } if *course == other.0 && leg.after == other.1)
    }
}

/// A leg span from its position and end ids; `S…` is a start, `F…` a finish.
pub(crate) fn span(after: u32, from: &str, to: &str) -> LegSpan {
    let end = |id: &str| match id.chars().next() {
        Some('S') => LegEnd::Start(id.to_owned()),
        Some('F') => LegEnd::Finish(id.to_owned()),
        _ => LegEnd::Control(id.to_owned()),
    };
    LegSpan {
        after,
        from: end(from),
        to: end(to),
    }
}

/// Makes the control a crossing point.
pub(crate) fn crossing(event: &mut Event, code: &str) {
    let control = event.controls.iter_mut().find(|c| c.code.0 == code);
    control.unwrap().kind = ControlKind::CrossingPoint;
}

/// Marks the leg after the course control at `index` (from 0) as taped.
pub(crate) fn taped_after(course: &mut Course, index: usize) {
    let CourseKind::Individual { controls } = &mut course.kind else {
        unreachable!()
    };
    controls[index].taped = true;
}

/// Adds a bend to the leg after the course control at `index` (from 0).
pub(crate) fn bend_after(course: &mut Course, index: usize, x: f64, y: f64) {
    let CourseKind::Individual { controls } = &mut course.kind else {
        unreachable!()
    };
    controls[index].bends.push(pt(x, y));
}
