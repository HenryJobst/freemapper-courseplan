// SPDX-License-Identifier: AGPL-3.0-or-later

//! The JSON of the report tools, which `report --json` prints unchanged. The library has no serde,
//! so the structs are mapped here, with their field names; lengths are whole metres.

use freemapper_courseplan::report::{
    ControlLoad, CourseLegRows, CourseRow, CrossReference, LegLoad, LoadReport,
};
use serde_json::{Value, json};

fn metres(length: f64) -> Value {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let whole = length.round() as u64;
    json!(whole)
}

fn course_row(row: &CourseRow) -> Value {
    json!({
        "name": row.name,
        "score": row.score,
        "controls": row.controls,
        "length_m": row.length_m.map(metres),
        "climb_m": row.climb_m,
        "load": row.load,
        "classes": row.classes,
    })
}

pub fn courses(rows: &[CourseRow]) -> Value {
    json!({ "courses": rows.iter().map(course_row).collect::<Vec<_>>() })
}

pub fn cross_reference(report: &CrossReference) -> Value {
    let rows: Vec<Value> = report
        .rows
        .iter()
        .map(|row| json!({ "code": row.code, "visits": row.visits }))
        .collect();
    json!({ "courses": report.courses, "rows": rows })
}

fn course_legs(course: &CourseLegRows) -> Value {
    let legs: Vec<Value> = course
        .legs
        .iter()
        .map(|leg| json!({ "from": leg.from, "to": leg.to, "length_m": metres(leg.length_m) }))
        .collect();
    json!({
        "course": course.course,
        "legs": legs,
        "min_m": course.min_m.map(metres),
        "max_m": course.max_m.map(metres),
        "mean_m": course.mean_m.map(metres),
    })
}

pub fn leg_lengths(courses: &[CourseLegRows]) -> Value {
    json!({ "courses": courses.iter().map(course_legs).collect::<Vec<_>>() })
}

fn control_load(load: &ControlLoad) -> Value {
    json!({
        "code": load.code,
        "courses": load.courses,
        "load": load.load,
        "courses_without_load": load.courses_without_load,
    })
}

fn leg_load(load: &LegLoad) -> Value {
    json!({
        "from": load.from,
        "to": load.to,
        "courses": load.courses,
        "load": load.load,
        "courses_without_load": load.courses_without_load,
    })
}

pub fn load(report: &LoadReport) -> Value {
    json!({
        "controls": report.controls.iter().map(control_load).collect::<Vec<_>>(),
        "legs": report.legs.iter().map(leg_load).collect::<Vec<_>>(),
    })
}
