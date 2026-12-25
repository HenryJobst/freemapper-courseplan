// SPDX-License-Identifier: AGPL-3.0-or-later

//! `freemapper-courseplan mcp`: the MCP server on stdio, so an AI assistant can set courses for a
//! user. The tools are thin wrappers over the library: each call loads the project, applies one
//! edit, saves on success and answers with compact JSON. Tool, parameter and field names stay
//! English; tool descriptions, parameter descriptions, the server instructions and the error
//! texts come from the catalog in the language chosen at start (ruling R1).

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use freemapper_courseplan::check::{
    ArgValue, Args, CheckReport, Finding, Location, check_event_as, source_text,
};
use freemapper_courseplan::course::{control_numbers, course_length_m, course_reported_length_m};
use freemapper_courseplan::edit::{self, Accepted, CircleSite, LegStart};
use freemapper_courseplan::fork_edit;
use freemapper_courseplan::init::{InitError, init_project};
use freemapper_courseplan::map::{FeatureGeometry, MapIndex, map_kind_for_file};
use freemapper_courseplan::numbers::{self, MAX_GAP_MM};
use freemapper_courseplan::omap::OmapError;
use freemapper_courseplan::omap::model::MapDocument;
use freemapper_courseplan::omap::read::read_map_file;
use freemapper_courseplan::report;
use freemapper_courseplan::rules::{
    PROPOSAL_DOC, RuleSet, SourceRef, load_rule_set, print_scale_of,
};
use freemapper_courseplan::text::{FluentValue, Lang, Localize, text};
use freemapper_courseplan_model::{
    AcceptedFinding, CircleGap, Class, Control, ControlCode, ControlDescription, ControlKind,
    Course, CourseControl, CourseKind, DescriptionStandard, Event, FlagKind, FlagPart, Flagging,
    LegGap, LegRef, LineAppearance, LineKind, MapPoint, NumberPlacement, ProjectError, ProjectFile,
    Punch, SpecialColor, SpecialObject, SymbolTextEntry, TextStyle,
};
use rmcp::handler::server::tool::ToolCallContext;
use rmcp::handler::server::{router::tool::ToolRouter, wrapper::Parameters};
use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, Implementation,
    ServerCapabilities, ServerConfig,
};
use rmcp::service::RequestContext;
use rmcp::{
    ErrorData as McpError, RoleServer, ServerHandler, ServiceExt, tool, tool_handler, tool_router,
};
use serde_json::{Map, Value, json};

use crate::edit_cmd;
use crate::report_json;
use crate::sync_cmd::{SyncCmdError, store_decision, sync_file, sync_json};
use crate::update::background::{CheckContext, check_for_server};
use crate::update::command::{check_for_mcp, install_for_mcp};
use crate::update::release_build;
use freemapper_courseplan::sync::decide::Take;

mod params;
mod score;
use params::*;

use freemapper_courseplan::edit::DEFAULT_TEXT_SIZE_MM;

/// Most features `map_features_near` returns, and the default.
const LIMIT_DEFAULT: usize = 20;
const LIMIT_MAX: usize = 200;

// ---------------------------------------------------------------------------------------------
// Results

type Answer = Result<Value, String>;

/// A tool result with one text block.
fn success(mut value: Value) -> Result<CallToolResult, McpError> {
    if let Value::Object(map) = &mut value {
        map.insert("ok".to_owned(), Value::Bool(true));
    }
    Ok(CallToolResult::success(vec![ContentBlock::text(
        value.to_string(),
    )]))
}

/// A tool error the assistant can relay to the user.
fn failure(message: String) -> Result<CallToolResult, McpError> {
    Ok(CallToolResult::error(vec![ContentBlock::text(message)]))
}

/// Runs a long operation off the server's thread, so other requests are not held up by it.
async fn blocking(
    lang: Lang,
    work: impl FnOnce() -> Answer + Send + 'static,
) -> Result<CallToolResult, McpError> {
    match tokio::task::spawn_blocking(work).await {
        Ok(answer) => reply(answer),
        Err(_) => failure(text(&lang, "mcp-error-interrupted", &[])),
    }
}

/// A tool result with plain text, for the update tools.
fn plain_text(message: String) -> Result<CallToolResult, McpError> {
    Ok(CallToolResult::success(vec![ContentBlock::text(message)]))
}

/// Runs an update tool (network and files) off the server's thread and answers with its text.
async fn update_result(
    lang: &Lang,
    work: impl FnOnce() -> Result<String, String> + Send + 'static,
) -> Result<CallToolResult, McpError> {
    match tokio::task::spawn_blocking(work).await {
        Ok(Ok(message)) => plain_text(message),
        Ok(Err(message)) => failure(message),
        Err(_) => failure(text(lang, "mcp-error-interrupted", &[])),
    }
}

fn reply(answer: Answer) -> Result<CallToolResult, McpError> {
    match answer {
        Ok(value) => success(value),
        Err(message) => failure(message),
    }
}

fn pt(p: &MapPoint) -> Value {
    json!({ "x": p.x, "y": p.y })
}

fn pts(points: &[MapPoint]) -> Value {
    Value::Array(points.iter().map(pt).collect())
}

fn placement(number: &Option<NumberPlacement>) -> Value {
    match number {
        Some(n) => json!({ "direction": n.direction, "gap_mm": n.gap_mm }),
        None => Value::Null,
    }
}

/// The code warnings as `[{code, rule}]`; the rules are `too_long`, `leading_zero` and `invertible`.
pub(crate) fn warnings_json(warnings: &[edit::CodeWarning]) -> Value {
    Value::Array(
        warnings
            .iter()
            .map(|w| json!({ "code": w.code.0, "rule": w.rule.as_str() }))
            .collect(),
    )
}

/// The legs that lost bends, flagging or gaps, as `[{course, after}]`; `after` counts from 1, and 0
/// is the leg from the start.
fn cleared_json(cleared: &[edit::ClearedLeg]) -> Value {
    Value::Array(
        cleared
            .iter()
            .map(|leg| json!({ "course": leg.course, "after": leg.after }))
            .collect(),
    )
}

/// The accepted findings an edit dropped because their leg is gone, as `[{course, after, from, to}]`
/// with the leg's old position.
fn dropped_json(dropped: &[freemapper_courseplan_model::LegRef]) -> Value {
    Value::Array(
        dropped
            .iter()
            .map(|l| json!({ "course": l.course, "after": l.after, "from": l.from, "to": l.to }))
            .collect(),
    )
}

/// The answer of the link tools: the two controls and all links the course has now.
fn link_answer(event: &Event, course: &str, a: &ControlCode, b: &ControlCode) -> Value {
    let links: Vec<Value> = event
        .courses
        .iter()
        .filter(|c| c.name == course)
        .flat_map(|c| match &c.kind {
            CourseKind::Score { links, .. } => links.as_slice(),
            _ => &[],
        })
        .map(|l| json!({ "a": l.a.0, "b": l.b.0 }))
        .collect();
    json!({ "name": course, "a": a.0, "b": b.0, "links": links })
}

/// The answer of the tools that change the time limit or the penalty of a score course.
fn limits_json(name: &str, limits: &edit::ScoreLimits) -> Value {
    json!({
        "name": name,
        "time_limit_min": limits.time_limit_min,
        "penalty_per_min": limits.penalty_per_min,
        "penalty_is_default": limits.penalty_is_default,
    })
}

fn round(x: f64, digits: i32) -> f64 {
    let f = 10f64.powi(digits);
    (x * f).round() / f
}

/// The texts of the description sheet that are set, as `text`, `line_before` and `line_after`.
fn sheet_json(sheet: &freemapper_courseplan_model::SheetText) -> Value {
    let mut out = Map::new();
    for (key, value) in [
        ("text", &sheet.text),
        ("line_before", &sheet.before),
        ("line_after", &sheet.after),
    ] {
        if let Some(value) = value {
            out.insert(key.to_owned(), json!(value));
        }
    }
    Value::Object(out)
}

fn control_json(c: &Control) -> Value {
    let mut out = json!({
        "code": c.code.0,
        "kind": match c.kind {
            ControlKind::Control => "control",
            ControlKind::CrossingPoint => "crossing_point",
            ControlKind::MapExchange => "map_exchange",
            ControlKind::MapIssue => "map_issue",
        },
        "map_mm": pt(&c.map_mm),
        "description": serde_json::to_value(&c.description).unwrap_or(Value::Null),
        "number": placement(&c.number),
    });
    if !c.sheet.is_empty() {
        out["texts"] = sheet_json(&c.sheet);
    }
    if let Some(p) = &c.punch {
        out["punch"] = json!(p.rows());
    }
    out
}

fn special_json(s: &SpecialObject) -> Value {
    let (kind, geometry) = match s {
        SpecialObject::Start { map_mm, .. } => ("start", ("at", pt(map_mm))),
        SpecialObject::Finish { map_mm, .. } => ("finish", ("at", pt(map_mm))),
        SpecialObject::FirstAid { map_mm, .. } => ("first_aid", ("at", pt(map_mm))),
        SpecialObject::Water { map_mm, .. } => ("water", ("at", pt(map_mm))),
        SpecialObject::MarkedRoute { points, .. } => ("marked_route", ("points", pts(points))),
        SpecialObject::ForbiddenRoute { points, .. } => {
            ("forbidden_route", ("points", pts(points)))
        }
        SpecialObject::OutOfBoundsArea { polygon, .. } => {
            ("out_of_bounds", ("points", pts(polygon)))
        }
        SpecialObject::DangerousArea { polygon, .. } => {
            ("dangerous_area", ("points", pts(polygon)))
        }
        SpecialObject::Boundary { points, .. } => ("boundary", ("points", pts(points))),
        SpecialObject::Line { points, .. } => ("line", ("points", pts(points))),
        SpecialObject::WhiteOut { polygon, .. } => ("white_out", ("points", pts(polygon))),
        SpecialObject::Text { map_mm, .. } => ("text", ("at", pt(map_mm))),
        SpecialObject::RegistrationMark { map_mm, .. } => ("registration_mark", ("at", pt(map_mm))),
        SpecialObject::OptionalCrossing { map_mm, .. } => ("optional_crossing", ("at", pt(map_mm))),
        SpecialObject::TemporaryConstruction { polygon, .. } => {
            ("temporary_construction", ("points", pts(polygon)))
        }
        SpecialObject::Image { from, to, .. } => {
            ("image", ("points", pts(&[from.clone(), to.clone()])))
        }
        SpecialObject::Rectangle { from, to, .. } => {
            ("rectangle", ("points", pts(&[from.clone(), to.clone()])))
        }
        SpecialObject::Ellipse { from, to, .. } => {
            ("ellipse", ("points", pts(&[from.clone(), to.clone()])))
        }
        SpecialObject::Descriptions { from, to, .. } => {
            ("descriptions", ("points", pts(&[from.clone(), to.clone()])))
        }
    };
    let mut out = Map::new();
    out.insert("id".to_owned(), json!(s.id()));
    out.insert("kind".to_owned(), json!(kind));
    out.insert(geometry.0.to_owned(), geometry.1);
    out.insert("courses".to_owned(), json!(s.courses()));
    if let SpecialObject::Text { text, size_mm, .. } = s {
        out.insert("text".to_owned(), json!(text));
        out.insert("size_mm".to_owned(), json!(size_mm));
    }
    match s {
        SpecialObject::Text { style, .. } if !style.is_default() => {
            out.insert("style".to_owned(), style_json(style));
        }
        SpecialObject::Line {
            appearance: Some(a),
            ..
        }
        | SpecialObject::Ellipse {
            appearance: Some(a),
            ..
        } => {
            out.insert("appearance".to_owned(), appearance_json(a));
        }
        SpecialObject::Rectangle {
            appearance,
            corner_radius_mm,
            ..
        } => {
            if let Some(a) = appearance {
                out.insert("appearance".to_owned(), appearance_json(a));
            }
            if *corner_radius_mm > 0.0 {
                out.insert("corner_radius_mm".to_owned(), json!(corner_radius_mm));
            }
        }
        SpecialObject::OptionalCrossing {
            orientation_deg,
            stretch,
            ..
        } => {
            out.insert("orientation_deg".to_owned(), json!(orientation_deg));
            if let Some(stretch) = stretch {
                out.insert("stretch".to_owned(), json!(stretch));
            }
        }
        SpecialObject::Image {
            format,
            data_base64,
            ..
        } => {
            // The data stays in the file: a list answer carries its size and a hash only.
            out.insert("format".to_owned(), json!(format));
            out.insert(
                "bytes".to_owned(),
                json!(freemapper_courseplan_model::base64::decode_len_ok(
                    data_base64
                )),
            );
            out.insert("hash".to_owned(), json!(fnv_hex(data_base64.as_bytes())));
        }
        SpecialObject::Descriptions {
            columns: Some(columns),
            ..
        } => {
            out.insert("columns".to_owned(), json!(columns));
        }
        _ => {}
    }
    if let Some(d) = s.description().filter(|d| !d.is_empty()) {
        out.insert(
            "description".to_owned(),
            serde_json::to_value(d).unwrap_or(Value::Null),
        );
    }
    if let SpecialObject::Start { sheet, .. } | SpecialObject::Finish { sheet, .. } = s
        && !sheet.is_empty()
    {
        out.insert("texts".to_owned(), sheet_json(sheet));
    }
    Value::Object(out)
}

/// The look of a text for the answers; only the fields that are set.
fn style_json(style: &TextStyle) -> Value {
    let mut out = Map::new();
    if let Some(font) = &style.font {
        out.insert("font".to_owned(), json!(font));
    }
    out.insert("bold".to_owned(), json!(style.bold));
    out.insert("italic".to_owned(), json!(style.italic));
    out.insert("auto_size".to_owned(), json!(style.auto_size));
    if let Some(w) = style.box_width_mm {
        out.insert("box_width_mm".to_owned(), json!(w));
    }
    if let Some(h) = style.box_height_mm {
        out.insert("box_height_mm".to_owned(), json!(h));
    }
    if let Some(color) = &style.color {
        out.insert(
            "color".to_owned(),
            serde_json::to_value(color).unwrap_or(Value::Null),
        );
    }
    Value::Object(out)
}

/// The look of a line for the answers.
fn appearance_json(a: &LineAppearance) -> Value {
    serde_json::to_value(a).unwrap_or(Value::Null)
}

/// A 64-bit FNV-1a hash as 16 hex digits: enough to tell two images apart in a list, no more.
pub(crate) fn fnv_hex(bytes: &[u8]) -> String {
    let hash = bytes.iter().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3)
    });
    format!("{hash:016x}")
}

/// One course for `event_info` and `list_courses`. Only individual courses are measured.
/// The code of the map issue point at `index` (from 0) of an individual course.
fn issue_code_at(
    event: &Event,
    course: &str,
    index: usize,
) -> Result<ControlCode, edit::EditError> {
    let found = event
        .courses
        .iter()
        .find(|c| c.name == course)
        .and_then(|c| match &c.kind {
            CourseKind::Individual { controls } => controls.get(index),
            _ => None,
        });
    // A missing course, course kind or position is left to the removal, which names it.
    let Some(found) = found else {
        return Ok(ControlCode(String::new()));
    };
    let is_issue = event
        .controls
        .iter()
        .any(|c| c.code == found.code && c.kind == ControlKind::MapIssue);
    if is_issue {
        Ok(found.code.clone())
    } else {
        Err(edit::EditError::BadStopKind {
            code: found.code.0.clone(),
        })
    }
}

/// The gaps of an individual course as `{ start_leg, finish_circle, stops }`, only the parts that have any.
fn gaps_json(course: &Course, controls: &[CourseControl]) -> Option<Value> {
    let pairs = |gaps: &mut dyn Iterator<Item = [f64; 2]>| gaps.collect::<Vec<_>>();
    let mut out = serde_json::Map::new();
    if !course.start_leg_gaps.is_empty() {
        out.insert(
            "start_leg".to_owned(),
            json!(pairs(
                &mut course.start_leg_gaps.iter().map(|g| [g.from, g.to])
            )),
        );
    }
    if !course.finish_circle_gaps.is_empty() {
        out.insert(
            "finish_circle".to_owned(),
            json!(pairs(
                &mut course.finish_circle_gaps.iter().map(|g| [g.start, g.end])
            )),
        );
    }
    let stops: Vec<Value> = controls
        .iter()
        .enumerate()
        .filter(|(_, c)| !c.circle_gaps.is_empty() || !c.leg_gaps.is_empty())
        .map(|(i, c)| {
            let mut stop = json!({ "after": i + 1, "code": c.code.0 });
            if !c.circle_gaps.is_empty() {
                stop["circle"] = json!(pairs(&mut c.circle_gaps.iter().map(|g| [g.start, g.end])));
            }
            if !c.leg_gaps.is_empty() {
                stop["leg"] = json!(pairs(&mut c.leg_gaps.iter().map(|g| [g.from, g.to])));
            }
            stop
        })
        .collect();
    if !stops.is_empty() {
        out.insert("stops".to_owned(), Value::Array(stops));
    }
    (!out.is_empty()).then_some(Value::Object(out))
}

fn course_json(event: &Event, course: &Course, map_scale: u32, lang: &Lang) -> Answer {
    let kind = match course.kind {
        CourseKind::Individual { .. } => "individual",
        CourseKind::Team { .. } => "team",
        CourseKind::Relay { .. } => "relay",
        CourseKind::Forked { .. } => "forked",
        CourseKind::Score { .. } => "score",
    };
    let mut out = json!({
        "name": course.name,
        "kind": kind,
        "start": course.start,
        "finish": course.finish,
        "classes": course.classes,
        "climb_m": course.climb_m,
        "print_scale": course.planned_print_scale,
        "controls": [],
        "control_count": 0,
        "numbers_set": 0,
        "length_km": Value::Null,
        "length_m": Value::Null,
        "measured_length_m": Value::Null,
        "legs": [],
    });
    if let Value::Object(values) = course_data_json(course) {
        for (key, value) in values {
            out[key] = value;
        }
    }
    if let Some(lead) = &course.map_issue {
        let mut issue = json!({ "code": lead.code.0 });
        if !lead.bends.is_empty() {
            let bends: Vec<[f64; 2]> = lead.bends.iter().map(|p| [p.x, p.y]).collect();
            issue["bends"] = json!(bends);
        }
        if !lead.leg_gaps.is_empty() {
            let gaps: Vec<[f64; 2]> = lead.leg_gaps.iter().map(|g| [g.from, g.to]).collect();
            issue["gaps"] = json!(gaps);
        }
        out["map_issue"] = issue;
    }
    if let CourseKind::Individual { controls } = &course.kind {
        let measured = course_length_m(event, course, map_scale).map_err(|e| e.localize(lang))?;
        let length =
            course_reported_length_m(event, course, map_scale).map_err(|e| e.localize(lang))?;
        let length = round(length, 1);
        out["measured_length_m"] = json!(round(measured, 1));
        out["length_m"] = json!(length);
        let legs = std::iter::once(course.start_flagging())
            .chain(controls.iter().map(CourseControl::flagging));
        out["legs"] = Value::Array(
            legs.enumerate()
                .map(|(after, flagging)| {
                    let mut leg = flagging_json(flagging);
                    leg["after"] = json!(after);
                    leg
                })
                .collect(),
        );
        out["controls"] = json!(controls.iter().map(|c| &c.code.0).collect::<Vec<_>>());
        out["control_count"] = json!(control_numbers(event, course).iter().flatten().count());
        out["numbers_set"] = json!(controls.iter().filter(|c| c.number.is_some()).count());
        out["length_km"] = json!(round(length / 1000.0, 3));
        if let Some(gaps) = gaps_json(course, controls) {
            out["gaps"] = gaps;
        }
        let visits: Vec<Value> = controls
            .iter()
            .enumerate()
            .filter(|(_, c)| c.sheet_before.is_some() || c.sheet_after.is_some())
            .map(|(i, c)| {
                json!({
                    "after": i + 1,
                    "line_before": c.sheet_before,
                    "line_after": c.sheet_after,
                })
            })
            .collect();
        if !visits.is_empty() {
            out["visit_texts"] = json!(visits);
        }
    }
    if let CourseKind::Forked {
        variations, splits, ..
    } = &course.kind
    {
        out["variations"] = json!(variations);
        out["splits"] = json!(splits.len());
        let (nodes, splits) = match &course.kind {
            CourseKind::Forked { nodes, splits, .. } => (nodes, splits),
            _ => unreachable!(),
        };
        out["forks"] = json!(
            fork_edit::split_views(nodes, splits)
                .into_iter()
                .enumerate()
                .map(|(i, s)| json!({
                    "split": i + 1,
                    "kind": s.kind,
                    "branches": s.branches
                        .iter()
                        .map(|b| b.iter().map(|c| c.0.clone()).collect::<Vec<_>>())
                        .collect::<Vec<_>>(),
                }))
                .collect::<Vec<_>>()
        );
    }
    if let CourseKind::Score {
        time_limit_min,
        penalty_per_min,
        controls,
        links,
    } = &course.kind
    {
        let penalty = freemapper_courseplan_model::score_penalty(
            *penalty_per_min,
            controls,
            &event.score_settings(),
        );
        out["controls"] = json!(controls.iter().map(|c| &c.code.0).collect::<Vec<_>>());
        out["control_count"] = json!(controls.len());
        out["score"] = json!({
            "time_limit_min": time_limit_min,
            "penalty_per_min": penalty,
            "penalty_is_default": penalty_per_min.is_none(),
            "column": course.score_column.name(),
            "controls": controls
                .iter()
                .map(|c| json!({ "code": c.code.0, "value": c.value }))
                .collect::<Vec<_>>(),
            "links": links.iter().map(|l| json!({ "a": l.a.0, "b": l.b.0 })).collect::<Vec<_>>(),
        });
    }
    Ok(out)
}

/// The course data every course shows, set or not.
pub(crate) fn course_data_json(course: &Course) -> Value {
    json!({
        "secondary_title": course.secondary_title,
        "length_override_m": course.length_override_m,
        "load": course.load,
        "hide_from_reports": course.hide_from_reports,
        "first_control_number": course.first_control_number,
    })
}

/// What is taped of a leg: `taped` for the whole leg, `flag` and `flag_bend` (counted from 1) for
/// a part.
fn flagging_json(flagging: Flagging) -> Value {
    let (taped, part) = match flagging {
        Flagging::None => (false, None),
        Flagging::All => (true, None),
        Flagging::Part(part) => (false, Some(part)),
    };
    json!({
        "taped": taped,
        "flag": part.map(|p| p.kind),
        "flag_bend": part.map(|p| u32::from(p.bend) + 1),
    })
}

/// A location as a tagged object: `{"kind": "event"}`, `{"kind": "course", "course"}`,
/// `{"kind": "control", "code"}`, `{"kind": "controls", "codes"}`,
/// `{"kind": "leg", "course", "after", "from", "to"}` (after is the position the leg leaves,
/// from 1; 0 is the leg from the start; from and to are the ids of its ends) or
/// `{"kind": "legs", "course", "afters", "legs"}` for two or more legs of one course, `legs`
/// holding after, from and to of each.
fn location_json(location: &Location) -> Value {
    match location {
        Location::Event => json!({ "kind": "event" }),
        Location::Course(name) => json!({ "kind": "course", "course": name }),
        Location::Control { code } => json!({ "kind": "control", "code": code.0 }),
        Location::Controls { codes } => json!({
            "kind": "controls",
            "codes": codes.iter().map(|c| &c.0).collect::<Vec<_>>(),
        }),
        Location::Leg { course, leg } => json!({
            "kind": "leg",
            "course": course,
            "after": leg.after,
            "from": leg.from.id(),
            "to": leg.to.id(),
        }),
        Location::Legs { course, legs } => json!({
            "kind": "legs",
            "course": course,
            "afters": legs.iter().map(|l| l.after).collect::<Vec<_>>(),
            "legs": legs
                .iter()
                .map(|l| json!({ "after": l.after, "from": l.from.id(), "to": l.to.id() }))
                .collect::<Vec<_>>(),
        }),
    }
}

fn args_json(args: &Args) -> Value {
    let map: Map<String, Value> = args
        .iter()
        .map(|(name, value)| {
            let value = match value {
                ArgValue::Text(s) => json!(s),
                ArgValue::Number(x) | ArgValue::Decimals(x, _) => json!(round(*x, 3)),
                ArgValue::Int(n) => json!(n),
                ArgValue::List(id, items) => json!(
                    items
                        .iter()
                        .map(|args| json!({ "message_id": id, "args": args_json(args) }))
                        .collect::<Vec<_>>()
                ),
            };
            ((*name).to_owned(), value)
        })
        .collect();
    Value::Object(map)
}

/// The document and section a rule cites, with the document's title and link from its profile.
/// A value this program proposes (doc `claude`) gets the localized title "proposal of
/// freemapper-courseplan" (ruling R27); doc and section stay as machine fields.
fn source_json(rules: &RuleSet, profile: &str, source: &SourceRef, lang: &Lang) -> Value {
    let doc = rules.sources.get(profile).and_then(|s| s.get(&source.doc));
    let title = if source.doc == PROPOSAL_DOC {
        Some(source_text(lang, source))
    } else {
        doc.map(|d| d.title.clone())
    };
    json!({
        "doc": source.doc,
        "section": source.section,
        "title": title,
        "url": doc.and_then(|d| d.url.as_deref()),
    })
}

/// The legs of an accepted finding with their stored ends.
fn legs_json(legs: &[LegRef]) -> Value {
    json!(
        legs.iter()
            .map(|l| json!({ "course": l.course, "after": l.after, "from": l.from, "to": l.to }))
            .collect::<Vec<_>>()
    )
}

/// An accepted finding as stored: rule, course, controls, legs with their ends, note.
fn accepted_json(accepted: &AcceptedFinding) -> Value {
    json!({
        "rule": accepted.rule,
        "course": accepted.course,
        "controls": accepted.controls.iter().map(|c| &c.0).collect::<Vec<_>>(),
        "legs": legs_json(&accepted.legs),
        "note": accepted.note,
    })
}

fn finding_json(rules: &RuleSet, finding: &Finding, lang: &Lang) -> Value {
    let note = rules
        .rule(&finding.rule)
        .and_then(|r| r.rule.note.as_ref())
        .map(|n| n.get(&lang.code()).to_owned());
    json!({
        "rule": finding.rule,
        "profile": finding.profile,
        "severity": finding.severity.as_str(),
        "location": location_json(&finding.location),
        "message_id": finding.message_id,
        "args": args_json(&finding.args),
        "source": source_json(rules, &finding.profile, &finding.source, lang),
        "rule_note": note,
        "text": finding.text(lang),
    })
}

/// The result of `check`: summary, findings, accepted findings with their notes and skipped
/// rules, each with machine fields and the text in the server's language.
pub(crate) fn report_json(
    rules: &RuleSet,
    event: &Event,
    report: &CheckReport,
    lang: &Lang,
) -> Value {
    use freemapper_courseplan::rules::Severity;
    let accepted: Vec<Value> = report
        .accepted
        .iter()
        .map(|(finding, note)| {
            let mut value = finding_json(rules, finding, lang);
            value["note"] = json!(note);
            value
        })
        .collect();
    let unmatched: Vec<Value> = report
        .unmatched
        .iter()
        .map(|a| {
            let location = Location::of_accepted(event, a);
            let mut value = accepted_json(a);
            value["location"] = location_json(&location);
            value["text"] = json!(location.text_in(lang, event));
            value
        })
        .collect();
    let skipped: Vec<Value> = report
        .skipped
        .iter()
        .map(|s| {
            json!({
                "rule": s.rule,
                "profile": s.profile,
                "location": location_json(&s.location),
                "reason_id": s.reason_id,
                "args": args_json(&s.args),
                "text": s.text(lang),
            })
        })
        .collect();
    json!({
        "rule_profile": rules.base,
        "rule_overlays": rules.overlays,
        "summary": {
            "errors": report.count(Severity::Error),
            "warnings": report.count(Severity::Warning),
            "hints": report.count(Severity::Hint),
            "accepted": report.accepted.len(),
            "unmatched": report.unmatched.len(),
            "skipped": report.skipped.len(),
        },
        "findings": report
            .findings
            .iter()
            .map(|f| finding_json(rules, f, lang))
            .collect::<Vec<_>>(),
        "accepted": accepted,
        "unmatched": unmatched,
        "skipped": skipped,
    })
}

/// The answer of `check` without `all`, as the command prints it without `--all`: the summary counts stay,
/// but accepted findings, acceptances that match no finding and the skipped rules (those of a rule; a
/// course that is not checked at all stays) are left out.
/// Adds the print layout notes (ADR 0123) as `print`, beside the findings and not counted in `summary`.
pub(crate) fn add_print_notes(answer: &mut Value, file: &ProjectFile, map_scale: u32, lang: &Lang) {
    let notes: Vec<Value> = crate::print::layout::layout_notes(file, map_scale)
        .iter()
        .map(|n| {
            json!({
                "course": n.course,
                "scale": n.scale,
                "text": crate::check_cmd::layout_note_text(lang, n),
                "source": crate::print::layout::LAYOUT_NOTE_SOURCE,
            })
        })
        .collect();
    answer["print"] = json!(notes);
}

pub(crate) fn short_check(answer: &mut Value) {
    answer["accepted"] = json!([]);
    answer["unmatched"] = json!([]);
    if let Some(Value::Array(skipped)) = answer.get_mut("skipped") {
        skipped.retain(|s| s["rule"].is_null());
    }
}

/// The answer of `export_iof_xml`.
pub(crate) fn export_iof_xml_json(
    target: &Path,
    report: &crate::export_cmd::ExportReport,
) -> Value {
    let skipped: Vec<Value> = report
        .skipped
        .iter()
        .map(|s| json!({ "name": s.name, "kind": s.kind }))
        .collect();
    json!({
        "path": target.display().to_string(),
        "courses": report.courses,
        "skipped": skipped,
        "geo_positions": report.geo_positions,
    })
}

/// The answer of `export_score_csv` and `export_score_sheet`.
pub(crate) fn export_score_json(target: &Path, course: &str, controls: usize) -> Value {
    json!({
        "path": target.display().to_string(),
        "course": course,
        "controls": controls,
    })
}

/// The answer of `export_ppen`.
pub(crate) fn export_ppen_json(
    target: &Path,
    report: &crate::export_cmd::PpenReport,
    lang: &Lang,
) -> Value {
    let skipped: Vec<Value> = report
        .skipped()
        .into_iter()
        .map(|(name, kind)| json!({ "name": name, "kind": kind }))
        .collect();
    let notes: Vec<String> = report.notes.iter().map(|n| n.localize(lang)).collect();
    json!({
        "path": target.display().to_string(),
        "courses": report.courses,
        "skipped": skipped,
        "notes": notes,
        "patched": report.patched,
        "ids_stored": report.ids_stored,
    })
}

/// The answer of `import_ppen`.
pub(crate) fn import_json(report: &crate::import_cmd::ImportReport, lang: &Lang) -> Value {
    let notes: Vec<String> = report.notes.iter().map(|n| n.localize(lang)).collect();
    json!({
        "controls": report.controls,
        "courses": report.courses,
        "notes": notes,
    })
}

/// The answer of `print_courses` for a finished run: an error with print's text and the PDFs written
/// before when print exited with other than 0.
pub(crate) fn print_answer(lang: &Lang, report: &crate::print::RunReport) -> Answer {
    let mut notes = report.stdout.clone();
    if !report.stderr.trim().is_empty() {
        notes.push('\n');
        notes.push_str(&report.stderr);
    }
    let pdfs: Vec<String> = report
        .pdfs
        .iter()
        .map(|p| p.display().to_string())
        .collect();
    if report.exit != 0 {
        let failed = text(
            lang,
            "print-failed",
            &[("exit", FluentValue::from(i64::from(report.exit)))],
        );
        return Err(format!("{failed}\n{}\n{}", notes.trim(), pdfs.join("\n"))
            .trim()
            .to_owned());
    }
    let skipped: Vec<Value> = report
        .skipped
        .iter()
        .map(|(course, kind)| json!({ "course": course, "kind": kind }))
        .collect();
    Ok(json!({
        "pdfs": pdfs,
        "out_dir": report.print_dir.join("out").display().to_string(),
        "exit": report.exit,
        "notes": notes.trim(),
        "skipped": skipped,
        "warnings": report.warnings,
    }))
}

/// The accepted finding a tool call names.
fn named_finding(
    rule: Name,
    controls: Option<Vec<Code>>,
    legs: Option<Vec<LegArg>>,
    course: Option<Name>,
    note: String,
) -> AcceptedFinding {
    AcceptedFinding {
        rule: rule.0,
        controls: code_list(controls.unwrap_or_default())
            .into_iter()
            .map(ControlCode)
            .collect(),
        course: course.map(|c| c.0).filter(|c| !c.is_empty()),
        legs: legs
            .unwrap_or_default()
            .into_iter()
            .map(|l| LegRef::at(l.course.0, l.after))
            .collect(),
        note,
    }
}

/// The paths: absolute, or `~/…` inside the home folder. Relative paths are refused because the
/// server's working folder is unknown to the assistant.
fn resolve(lang: &Lang, path: &str) -> Result<PathBuf, String> {
    let path = path.trim();
    let resolved = if path == "~" || path.starts_with("~/") || path.starts_with("~\\") {
        let home = dirs::home_dir().ok_or_else(|| text(lang, "mcp-error-no-home", &[]))?;
        home.join(path[1..].trim_start_matches(['/', '\\']))
    } else {
        PathBuf::from(path)
    };
    if !resolved.is_absolute() {
        return Err(text(
            lang,
            "mcp-error-relative-path",
            &[("path", FluentValue::from(path.to_owned()))],
        ));
    }
    Ok(resolved)
}

/// Whether `path` ends in one of `extensions`, ignoring case. The check is lexical: a symlink
/// named `*.toml` is not resolved. The second layer is that errors never quote file content.
fn has_extension(path: &std::path::Path, extensions: &[&str]) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| extensions.iter().any(|x| e.eq_ignore_ascii_case(x)))
}

/// A path the server opens: besides being absolute, it must carry one of `extensions`, so a
/// misled assistant cannot point the server at other files (keys, settings) and read them
/// through an error text (ruling R9).
fn resolve_kind(
    lang: &Lang,
    path: &str,
    extensions: &[&str],
    refusal: &str,
) -> Result<PathBuf, String> {
    let resolved = resolve(lang, path)?;
    if has_extension(&resolved, extensions) {
        Ok(resolved)
    } else {
        Err(text(
            lang,
            refusal,
            &[("path", FluentValue::from(path.trim().to_owned()))],
        ))
    }
}

fn resolve_project(lang: &Lang, path: &str) -> Result<PathBuf, String> {
    resolve_kind(lang, path, &["toml"], "mcp-error-not-toml")
}

fn resolve_xml(lang: &Lang, path: &str) -> Result<PathBuf, String> {
    resolve_kind(lang, path, &["xml"], "mcp-error-not-xml")
}

fn resolve_ppen(lang: &Lang, path: &str) -> Result<PathBuf, String> {
    resolve_kind(lang, path, &["ppen"], "mcp-error-not-ppen")
}

fn resolve_map(lang: &Lang, path: &str) -> Result<PathBuf, String> {
    resolve_kind(lang, path, &["omap", "xmap"], "mcp-error-not-map")
}

/// A project error as text for the assistant. Parser and schema errors can quote the file (a
/// source line, a value, a field name), so only the position stays, with a fixed reason from
/// the catalog. Read errors keep the OS text.
fn project_error(lang: &Lang, error: ProjectError) -> String {
    if matches!(
        error,
        ProjectError::Read { .. } | ProjectError::Write { .. }
    ) {
        IO_FAILED.with_borrow_mut(|failed| *failed = Some(error.localize(lang)));
    }
    let (path, message) = match error {
        ProjectError::Parse { path, message } => (path, message),
        ProjectError::ChangedMeanwhile { path } => {
            let path = FluentValue::from(path.display().to_string());
            return text(lang, "mcp-error-project-changed", &[("path", path)]);
        }
        // The detail lists keys, codes and names from the file: only for a courseplan project.
        ProjectError::Invalid { ref path, .. } if !is_courseplan_project(path) => {
            let path = FluentValue::from(path.display().to_string());
            return text(lang, "mcp-error-project-parse-nopos", &[("path", path)]);
        }
        other => return other.localize(lang),
    };
    let path = FluentValue::from(path.display().to_string());
    match error_position(&message) {
        Some((line, column)) => text(
            lang,
            "mcp-error-project-parse",
            &[
                ("path", path),
                ("line", FluentValue::from(line)),
                ("column", FluentValue::from(column)),
            ],
        ),
        None => text(lang, "mcp-error-project-parse-nopos", &[("path", path)]),
    }
}

/// Whether the file has a top-level integer `format` and an `[event]` table.
fn is_courseplan_project(path: &std::path::Path) -> bool {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|t| t.parse::<toml::Table>().ok())
        .is_some_and(|t| {
            t.get("format").is_some_and(toml::Value::is_integer)
                && t.get("event").is_some_and(toml::Value::is_table)
        })
}

/// An init error as text for the assistant, with the same redaction as the other tools.
fn init_error(lang: &Lang, error: InitError) -> String {
    match error {
        InitError::Map { path, source } => map_error(lang, &path, source),
        InitError::Project(e) => project_error(lang, e),
        other => other.localize(lang),
    }
}

/// "line N, column M" of a toml_edit error text.
fn error_position(message: &str) -> Option<(u64, u64)> {
    let rest = &message[message.find("line ")? + 5..];
    let (line, rest) = rest.split_once(", column ")?;
    let column: String = rest.chars().take_while(char::is_ascii_digit).collect();
    Some((line.parse().ok()?, column.parse().ok()?))
}

/// A map error as text for the assistant: read errors keep the OS text, format errors get a
/// fixed reason, because XML errors can quote the file.
fn map_error(lang: &Lang, path: &std::path::Path, error: OmapError) -> String {
    /// The fixed refusal text of `omap/read.rs` for the old binary format. It reveals only that
    /// the file starts with `OMAP`.
    const BINARY_FORMAT_MESSAGE: &str = "This file is in the old binary format of OpenOrienteering Mapper, which this program cannot read. Open it in Mapper and save it again as a current .omap or .xmap file.";
    let source = match &error {
        OmapError::Io(_) | OmapError::MissingElement(_) => error.localize(lang),
        OmapError::Unsupported(m) if m == BINARY_FORMAT_MESSAGE => error.localize(lang),
        _ => text(
            lang,
            "mcp-error-map-invalid",
            &[("path", FluentValue::from(path.display().to_string()))],
        ),
    };
    text(
        lang,
        "error-init-map",
        &[
            ("path", FluentValue::from(path.display().to_string())),
            ("source", FluentValue::from(source)),
        ],
    )
}

/// The appearance as the tools take it, with every value present and `null` where it is not set.
fn event_appearance_json(appearance: Option<&freemapper_courseplan_model::Appearance>) -> Value {
    use freemapper_courseplan_model::Blend;
    let none = freemapper_courseplan_model::Appearance::default();
    let a = appearance.unwrap_or(&none);
    let (blend, layer) = match a.blend {
        None => (Value::Null, Value::Null),
        Some(Blend::Off) => (json!("off"), Value::Null),
        Some(Blend::Blend) => (json!("blend"), Value::Null),
        Some(Blend::Layer { map_layer }) => (json!("layer"), json!(map_layer)),
    };
    json!({
        "circle_size_ratio": a.circle_size_ratio,
        "line_width_ratio": a.line_width_ratio,
        "center_dot_mm": a.center_dot_mm,
        "number_size_ratio": a.number_size_ratio,
        "number_bold": a.number_bold,
        "number_font": a.number_font,
        "number_outline_mm": a.number_outline_mm,
        "auto_leg_gap_mm": a.auto_leg_gap_mm,
        "scale_sizes": a.scale_sizes.map(|s| s.as_str()),
        "blend": blend,
        "layer": layer,
        "purple_cmyk": a.purple_cmyk,
        "descriptions_purple": a.descriptions_purple,
        "ocad_overprint": a.ocad_overprint,
    })
}

fn flag(value: Option<bool>) -> bool {
    value.unwrap_or(false)
}

/// The answer of the tools that set the texts of a control, a start or a finish.
fn sheet_answer(key: &str, owner: &str, sheet: &freemapper_courseplan_model::SheetText) -> Value {
    json!({
        key: owner,
        "text": sheet.text,
        "line_before": sheet.before,
        "line_after": sheet.after,
    })
}

// ---------------------------------------------------------------------------------------------
// The server

/// The note about a newer version for the person (ADR 0076): the daily check sets it, and one tool
/// result of the server process carries it.
#[derive(Default)]
enum UpdateNote {
    /// The check has not found a newer version (yet).
    #[default]
    Unknown,
    Known(String),
    /// An update tool runs; no result carries the note meanwhile, also not during a long install.
    /// What the check finds waits here.
    Held(Option<String>),
    /// A tool result carried it, or an update tool gave the news itself.
    Given,
}

impl UpdateNote {
    fn know(&mut self, note: String) {
        match self {
            UpdateNote::Unknown => *self = UpdateNote::Known(note),
            UpdateNote::Held(held @ None) => *held = Some(note),
            _ => {}
        }
    }

    /// The note, the first time it is asked for after it became known.
    fn take(&mut self) -> Option<String> {
        if !matches!(self, UpdateNote::Known(_)) {
            return None;
        }
        match std::mem::replace(self, UpdateNote::Given) {
            UpdateNote::Known(note) => Some(note),
            _ => None,
        }
    }

    /// An update tool starts.
    fn hold(&mut self) {
        match self {
            UpdateNote::Unknown => *self = UpdateNote::Held(None),
            UpdateNote::Known(note) => {
                let note = std::mem::take(note);
                *self = UpdateNote::Held(Some(note));
            }
            UpdateNote::Held(_) | UpdateNote::Given => {}
        }
    }

    /// An update tool ended. Its answer gave the news, unless it failed: then the state is the one
    /// before the tool, plus what the check found meanwhile.
    fn release(&mut self, failed: bool) {
        if !failed {
            *self = UpdateNote::Given;
        } else if let UpdateNote::Held(held) = self {
            let held = held.take();
            *self = held.map_or(UpdateNote::Unknown, UpdateNote::Known);
        }
    }
}

#[derive(Clone)]
pub struct CoursePlanServer {
    tool_router: ToolRouter<Self>,
    lang: Lang,
    update_note: Arc<Mutex<UpdateNote>>,
}

#[tool_router]
impl CoursePlanServer {
    pub fn new(lang: Lang) -> Self {
        let mut tool_router = Self::tool_router();
        // `#[tool(description = ...)]` takes a static string, so the macro holds an English
        // placeholder and the catalog text replaces it here, for every tool and parameter.
        for (name, route) in &mut tool_router.map {
            let id = name.replace('_', "-");
            route.attr.description = Some(text(&lang, &format!("mcp-tool-{id}"), &[]).into());
            let mut schema = Value::Object((*route.attr.input_schema).clone());
            localize_schema(&mut schema, &lang, &id);
            if let Value::Object(map) = schema {
                route.attr.input_schema = Arc::new(map);
            }
        }
        Self {
            tool_router,
            lang,
            update_note: Arc::default(),
        }
    }

    /// Starts the daily check of the server; what it finds waits for the next tool result.
    fn start_update_check(&self) {
        let note = Arc::clone(&self.update_note);
        check_for_server(&CheckContext::of_command(), move |text| {
            note.lock().unwrap_or_else(|e| e.into_inner()).know(text);
        });
    }

    fn update_note(&self) -> std::sync::MutexGuard<'_, UpdateNote> {
        self.update_note.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn load(&self, project: &str) -> Result<ProjectFile, String> {
        let path = resolve_project(&self.lang, project)?;
        ProjectFile::load(&path).map_err(|e| project_error(&self.lang, e))
    }

    /// The project's map, if it is an OOM file.
    fn read_map(&self, file: &ProjectFile) -> Result<MapDocument, String> {
        let path = file.map_path();
        if !has_extension(&path, &["omap", "xmap"]) {
            return Err(text(
                &self.lang,
                "mcp-error-not-map",
                &[("path", FluentValue::from(path.display().to_string()))],
            ));
        }
        read_map_file(&path).map_err(|e| map_error(&self.lang, &path, e))
    }

    /// Loads the project, applies `change`, and saves when it succeeded.
    ///
    /// Single flight: the handlers contain no `.await` and the server runs on a current-thread
    /// runtime, so one call finishes before the next starts and load, apply and save are atomic
    /// within this process. Two processes editing the same file can still race.
    fn edit<T>(
        &self,
        project: &str,
        change: impl FnOnce(&mut ProjectFile) -> Result<T, String>,
    ) -> Result<T, String> {
        let mut file = self.load(project)?;
        let out = change(&mut file)?;
        crate::edit_cmd::test_touch_project(&file.path);
        file.save().map_err(|e| project_error(&self.lang, e))?;
        Ok(out)
    }

    /// Like [`Self::edit`], but a dry run only reads: the file is not written, not even with the same bytes.
    fn edit_or_preview<T>(
        &self,
        project: &str,
        dry_run: bool,
        change: impl FnOnce(&mut ProjectFile) -> Result<T, String>,
    ) -> Result<T, String> {
        if dry_run {
            let mut file = self.load(project)?;
            return change(&mut file);
        }
        self.edit(project, change)
    }

    /// A sync error as text for the assistant, with the same redaction as the other tools.
    fn sync_failed(&self, e: SyncCmdError) -> String {
        use freemapper_courseplan::sync::SyncError;
        // Parser errors and the lists of an invalid merge quote the Purple Pen file: fixed texts only.
        if let SyncCmdError::Sync(path, error) = &e {
            match error.as_ref() {
                SyncError::Theirs(_) | SyncError::Base(_) | SyncError::Export(_) => {
                    return text(
                        &self.lang,
                        "mcp-error-sync-ppen-invalid",
                        &[("path", FluentValue::from(path.display().to_string()))],
                    );
                }
                SyncError::Invalid(_) => {
                    return text(&self.lang, "mcp-error-sync-invalid", &[]);
                }
                _ => {}
            }
        }
        e.message_with(&self.lang, &|e| project_error(&self.lang, e), &|p, e| {
            map_error(&self.lang, p, e)
        })
    }

    /// The project path of a sync call, after checking the link `sources.ppen` as `resolve_ppen` checks the
    /// files the other tools open: it must end in `.ppen` and must not be a symbolic link.
    fn sync_project(&self, project: &str) -> Result<PathBuf, String> {
        let path = resolve_project(&self.lang, project)?;
        let file = self.load(project)?;
        if let Some(link) = &file.event.sources.ppen {
            let folder = path.parent().unwrap_or_else(|| std::path::Path::new(""));
            let target = folder.join(link);
            let shown = target.display().to_string();
            resolve_ppen(&self.lang, &shown)?;
            if std::fs::symlink_metadata(&target).is_ok_and(|m| m.file_type().is_symlink()) {
                return Err(text(
                    &self.lang,
                    "mcp-error-ppen-symlink",
                    &[("path", FluentValue::from(shown))],
                ));
            }
        }
        Ok(path)
    }

    fn refused(&self, e: edit::EditError) -> String {
        e.localize(&self.lang)
    }

    /// The refusal for two parameters that exclude each other.
    fn conflicting(&self, first: &str, second: &str) -> String {
        text(
            &self.lang,
            "mcp-error-both-given",
            &[("first", first.into()), ("second", second.into())],
        )
    }

    /// The rule set the event names.
    fn rule_set(&self, event: &Event) -> Result<RuleSet, String> {
        load_rule_set(&event.event.rule_profile, &event.event.rule_overlays)
            .map_err(|e| e.localize(&self.lang))
    }

    /// A number placement from `direction` and `gap_mm`, or none with `clear`. The direction is
    /// brought into [0, 360); the gap must be more than 0 and at most [`MAX_GAP_MM`] print mm.
    fn number_arg(
        &self,
        direction: Option<f64>,
        gap_mm: Option<f64>,
        clear: Option<bool>,
    ) -> Result<Option<NumberPlacement>, String> {
        match (direction, gap_mm, flag(clear)) {
            (Some(direction), Some(gap_mm), false) => {
                if !numbers::gap_in_range(gap_mm) {
                    return Err(text(
                        &self.lang,
                        "mcp-error-bad-gap",
                        &[
                            ("value", FluentValue::from(gap_mm.to_string())),
                            ("max", FluentValue::from(MAX_GAP_MM.to_string())),
                        ],
                    ));
                }
                Ok(Some(NumberPlacement {
                    direction: numbers::normalize_direction(direction),
                    gap_mm,
                }))
            }
            (None, None, true) => Ok(None),
            _ => Err(text(&self.lang, "mcp-error-number-args", &[])),
        }
    }

    fn extent(&self, file: &ProjectFile) -> Result<Option<(MapPoint, MapPoint)>, String> {
        Ok(MapIndex::from_document(&self.read_map(file)?).extent())
    }

    #[tool(description = "Summary of the event")]
    async fn event_info(
        &self,
        Parameters(req): Parameters<ProjectOnly>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.event_info_op(req))
    }

    #[tool(description = "Summarize the courses")]
    async fn report_courses(
        &self,
        Parameters(req): Parameters<ProjectOnly>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.report_courses_op(req))
    }

    #[tool(description = "Which course visits which control")]
    async fn report_cross_reference(
        &self,
        Parameters(req): Parameters<ProjectOnly>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.report_cross_reference_op(req))
    }

    #[tool(description = "Measure the legs")]
    async fn report_leg_lengths(
        &self,
        Parameters(req): Parameters<ProjectOnly>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.report_leg_lengths_op(req))
    }

    #[tool(description = "Load of controls and legs")]
    async fn report_load(
        &self,
        Parameters(req): Parameters<ProjectOnly>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.report_load_op(req))
    }

    #[tool(description = "List the controls")]
    async fn list_controls(
        &self,
        Parameters(req): Parameters<ProjectOnly>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.list_controls_op(req))
    }

    #[tool(description = "List the courses")]
    async fn list_courses(
        &self,
        Parameters(req): Parameters<ProjectOnly>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.list_courses_op(req))
    }

    #[tool(description = "List the special objects")]
    async fn list_specials(
        &self,
        Parameters(req): Parameters<ProjectOnly>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.list_specials_op(req))
    }

    #[tool(description = "List the classes")]
    async fn list_classes(
        &self,
        Parameters(req): Parameters<ProjectOnly>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.list_classes_op(req))
    }

    #[tool(description = "Add a control")]
    async fn add_control(
        &self,
        Parameters(req): Parameters<AddControl>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.add_control_op(req))
    }

    #[tool(description = "Move a control")]
    async fn move_control(
        &self,
        Parameters(req): Parameters<MoveControl>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.move_control_op(req))
    }

    #[tool(description = "Remove a control")]
    async fn remove_control(
        &self,
        Parameters(req): Parameters<ControlRef>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.remove_control_op(req))
    }

    #[tool(description = "Change the code of a control")]
    async fn set_control_code(
        &self,
        Parameters(req): Parameters<SetControlCode>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.set_control_code_op(req))
    }

    #[tool(description = "Remove the controls no course uses")]
    async fn remove_unused_controls(
        &self,
        Parameters(req): Parameters<RemoveUnusedControls>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.remove_unused_controls_op(req))
    }

    #[tool(description = "Number the controls automatically")]
    async fn renumber_controls(
        &self,
        Parameters(req): Parameters<RenumberControls>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.renumber_controls_op(req))
    }

    #[tool(description = "Copy a course under a new name")]
    async fn duplicate_course(
        &self,
        Parameters(req): Parameters<DuplicateCourse>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.duplicate_course_op(req))
    }

    #[tool(description = "Rename a course")]
    async fn rename_course(
        &self,
        Parameters(req): Parameters<RenameCourse>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.rename_course_op(req))
    }

    #[tool(description = "Describe a control")]
    async fn describe_control(
        &self,
        Parameters(req): Parameters<DescribeControl>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.describe_control_op(req))
    }

    #[tool(description = "Describe a start or finish")]
    async fn describe_special(
        &self,
        Parameters(req): Parameters<DescribeSpecial>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.describe_special_op(req))
    }

    #[tool(description = "Set the number placement of a control")]
    async fn set_control_number(
        &self,
        Parameters(req): Parameters<SetControlNumber>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.set_control_number_op(req))
    }

    #[tool(description = "Add a special object")]
    async fn add_special(
        &self,
        Parameters(req): Parameters<AddSpecial>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.add_special_op(req))
    }

    #[tool(description = "Remove a special object")]
    async fn remove_special(
        &self,
        Parameters(req): Parameters<RemoveSpecial>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.remove_special_op(req))
    }

    #[tool(description = "Set the courses of a special object")]
    async fn set_special_courses(
        &self,
        Parameters(req): Parameters<SetSpecialCourses>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.set_special_courses_op(req))
    }

    #[tool(
        description = "Set or clear the own text of a control on the description sheet and the lines above and below its row"
    )]
    async fn set_control_text(
        &self,
        Parameters(req): Parameters<SetControlText>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.set_control_text_op(req))
    }

    #[tool(description = "Set or clear the punch pattern of a control")]
    async fn set_punch_pattern(
        &self,
        Parameters(req): Parameters<SetPunchPattern>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.set_punch_pattern_op(req))
    }

    #[tool(description = "Set or remove the punch card of the event")]
    async fn set_punch_card(
        &self,
        Parameters(req): Parameters<SetPunchCard>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.set_punch_card_op(req))
    }

    #[tool(description = "Set or reset the appearance of the event")]
    async fn set_appearance(
        &self,
        Parameters(req): Parameters<SetAppearance>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.set_appearance_op(req))
    }

    #[tool(
        description = "Set or clear the own text of a start or finish on the description sheet and the lines above and below its row"
    )]
    async fn set_special_text_lines(
        &self,
        Parameters(req): Parameters<SetSpecialTextLines>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.set_special_text_lines_op(req))
    }

    #[tool(
        description = "Set or clear the lines above and below the row of one visit of a control in an individual course"
    )]
    async fn set_visit_text(
        &self,
        Parameters(req): Parameters<SetVisitText>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.set_visit_text_op(req))
    }

    #[tool(
        description = "Set or clear the description standard (2004 or 2018) and the description language of the event"
    )]
    async fn set_description_settings(
        &self,
        Parameters(req): Parameters<SetDescriptionSettings>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.set_description_settings_op(req))
    }

    #[tool(
        description = "Set or remove the custom description text of a symbol in one language, or whether the key of the sheet shows it"
    )]
    async fn set_symbol_text(
        &self,
        Parameters(req): Parameters<SetSymbolText>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.set_symbol_text_op(req))
    }

    #[tool(description = "Change the text or the size of a text special object")]
    async fn set_special_text(
        &self,
        Parameters(req): Parameters<SetSpecialText>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.set_special_text_op(req))
    }

    #[tool(description = "Change the look of a text special object")]
    async fn set_text_style(
        &self,
        Parameters(req): Parameters<SetTextStyle>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.set_text_style_op(req))
    }

    #[tool(description = "Change the look of a line special object")]
    async fn set_line_appearance(
        &self,
        Parameters(req): Parameters<SetLineAppearance>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.set_line_appearance_op(req))
    }

    #[tool(description = "Move a special object")]
    async fn move_special(
        &self,
        Parameters(req): Parameters<MoveSpecial>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.move_special_op(req))
    }

    #[tool(description = "Move a special object in the layer order")]
    async fn order_special(
        &self,
        Parameters(req): Parameters<OrderSpecial>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.order_special_op(req))
    }

    #[tool(description = "Rotate a special object")]
    async fn rotate_special(
        &self,
        Parameters(req): Parameters<RotateSpecial>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.rotate_special_op(req))
    }

    #[tool(description = "Stretch a special object")]
    async fn stretch_special(
        &self,
        Parameters(req): Parameters<StretchSpecial>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.stretch_special_op(req))
    }

    #[tool(description = "Add a class")]
    async fn add_class(
        &self,
        Parameters(req): Parameters<AddClass>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.add_class_op(req))
    }

    #[tool(description = "Change the rule category or expected starters of a class")]
    async fn set_class(
        &self,
        Parameters(req): Parameters<SetClass>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.set_class_op(req))
    }

    #[tool(description = "Remove a class")]
    async fn remove_class(
        &self,
        Parameters(req): Parameters<RemoveClass>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.remove_class_op(req))
    }

    #[tool(description = "Add an individual course")]
    async fn add_course(
        &self,
        Parameters(req): Parameters<AddCourse>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.add_course_op(req))
    }

    #[tool(description = "Remove a course")]
    async fn remove_course(
        &self,
        Parameters(req): Parameters<CourseRef>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.remove_course_op(req))
    }

    #[tool(description = "Replace the controls of a course")]
    async fn set_course_controls(
        &self,
        Parameters(req): Parameters<SetCourseControls>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.set_course_controls_op(req))
    }

    #[tool(description = "Set the bends and the flagging of one leg")]
    async fn set_leg(
        &self,
        Parameters(req): Parameters<SetLeg>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.set_leg_op(req))
    }

    #[tool(description = "Set the circle gaps of a control or the finish of a course")]
    async fn set_circle_gaps(
        &self,
        Parameters(req): Parameters<SetCircleGaps>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.set_circle_gaps_op(req))
    }

    #[tool(description = "Set the gaps of one leg of a course")]
    async fn set_leg_gaps(
        &self,
        Parameters(req): Parameters<SetLegGaps>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.set_leg_gaps_op(req))
    }

    #[tool(description = "Change the course data of a course")]
    async fn set_course_details(
        &self,
        Parameters(req): Parameters<SetCourseDetails>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.set_course_details_op(req))
    }

    #[tool(description = "Add a score course")]
    async fn add_score_course(
        &self,
        Parameters(req): Parameters<AddScoreCourse>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.add_score_course_op(req))
    }

    #[tool(description = "Replace the controls of a score course")]
    async fn set_score_controls(
        &self,
        Parameters(req): Parameters<SetScoreControls>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.set_score_controls_op(req))
    }

    #[tool(description = "Set the value of a control of a score course")]
    async fn set_control_value(
        &self,
        Parameters(req): Parameters<SetControlValue>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.set_control_value_op(req))
    }

    #[tool(description = "Add a mandatory link to a score course")]
    async fn add_score_link(
        &self,
        Parameters(req): Parameters<ScoreLinkParams>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.add_score_link_op(req))
    }

    #[tool(description = "Remove a mandatory link from a score course")]
    async fn remove_score_link(
        &self,
        Parameters(req): Parameters<ScoreLinkParams>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.remove_score_link_op(req))
    }

    #[tool(description = "Change the score settings of the event")]
    async fn set_score_settings(
        &self,
        Parameters(req): Parameters<SetScoreSettings>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.set_score_settings_op(req))
    }

    #[tool(description = "Change the time limit or the penalty of a score course")]
    async fn set_score_course_details(
        &self,
        Parameters(req): Parameters<SetScoreCourseDetails>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.set_score_course_details_op(req))
    }

    #[tool(
        description = "Reject a candidate site so that score_suggest and score_draft leave it out"
    )]
    async fn reject_site(
        &self,
        Parameters(req): Parameters<SitePosition>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.reject_site_op(req))
    }

    #[tool(description = "Take back the rejection of a candidate site")]
    async fn unreject_site(
        &self,
        Parameters(req): Parameters<SitePosition>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.unreject_site_op(req))
    }

    #[tool(description = "Suggest control sites for a score course")]
    async fn score_suggest(
        &self,
        Parameters(req): Parameters<ScoreSuggest>,
    ) -> Result<CallToolResult, McpError> {
        let server = self.clone();
        blocking(self.lang.clone(), move || server.score_suggest_op(req)).await
    }

    #[tool(description = "Draft a score course")]
    async fn score_draft(
        &self,
        Parameters(req): Parameters<ScoreDraft>,
    ) -> Result<CallToolResult, McpError> {
        let server = self.clone();
        blocking(self.lang.clone(), move || server.score_draft_op(req)).await
    }

    #[tool(description = "Analyse the length of a score course")]
    async fn score_length(
        &self,
        Parameters(req): Parameters<CourseRef>,
    ) -> Result<CallToolResult, McpError> {
        let server = self.clone();
        blocking(self.lang.clone(), move || server.score_length_op(req)).await
    }

    #[tool(description = "Place the control numbers of a course")]
    async fn place_numbers(
        &self,
        Parameters(req): Parameters<PlaceNumbers>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.place_numbers_op(req))
    }

    #[tool(description = "Set the number placement of a control in a course")]
    async fn set_course_number(
        &self,
        Parameters(req): Parameters<SetCourseNumber>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.set_course_number_op(req))
    }

    #[tool(description = "Map objects near a position")]
    async fn map_features_near(
        &self,
        Parameters(req): Parameters<FeaturesNear>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.map_features_near_op(req))
    }

    #[tool(description = "Extent of the map")]
    async fn map_extent(
        &self,
        Parameters(req): Parameters<ProjectOnly>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.map_extent_op(req))
    }

    #[tool(description = "Check the courses")]
    async fn check(
        &self,
        Parameters(req): Parameters<CheckCourses>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.check_op(req))
    }

    #[tool(description = "Print the courses as PDF through freemapper-print")]
    async fn print_courses(
        &self,
        Parameters(req): Parameters<PrintCourses>,
    ) -> Result<CallToolResult, McpError> {
        let server = self.clone();
        blocking(self.lang.clone(), move || server.print_courses_op(req)).await
    }

    #[tool(description = "Export the courses as IOF XML 3.0")]
    async fn export_iof_xml(
        &self,
        Parameters(req): Parameters<ExportIofXml>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.export_iof_xml_op(req))
    }

    #[tool(description = "Write the controls of a score course as CSV")]
    async fn export_score_csv(
        &self,
        Parameters(req): Parameters<ExportScore>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.export_score_csv_op(req))
    }

    #[tool(description = "Write the evaluation sheet of a score course")]
    async fn export_score_sheet(
        &self,
        Parameters(req): Parameters<ExportScore>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.export_score_sheet_op(req))
    }

    #[tool(description = "Export the courses to a Purple Pen event")]
    async fn export_ppen(
        &self,
        Parameters(req): Parameters<ExportPpen>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.export_ppen_op(req))
    }

    #[tool(description = "Import a Purple Pen event")]
    async fn import_ppen(
        &self,
        Parameters(req): Parameters<ImportPpen>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.import_ppen_op(req))
    }

    #[tool(description = "Sync the project with its linked Purple Pen file")]
    async fn sync_ppen(
        &self,
        Parameters(req): Parameters<SyncPpen>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.sync_ppen_op(req))
    }

    #[tool(description = "Store the answer to one sync conflict")]
    async fn resolve_sync_conflict(
        &self,
        Parameters(req): Parameters<ResolveSyncConflict>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.resolve_sync_conflict_op(req))
    }

    #[tool(description = "Accept a finding")]
    async fn accept_finding(
        &self,
        Parameters(req): Parameters<AcceptFinding>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.accept_finding_op(req))
    }

    #[tool(description = "Remove an accepted finding")]
    async fn remove_accepted_finding(
        &self,
        Parameters(req): Parameters<RemoveAcceptedFinding>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.remove_accepted_finding_op(req))
    }

    #[tool(description = "Set the rule profile")]
    async fn set_rule_profile(
        &self,
        Parameters(req): Parameters<SetRuleProfile>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.set_rule_profile_op(req))
    }

    #[tool(description = "Whether a newer release exists")]
    async fn check_update(&self) -> Result<CallToolResult, McpError> {
        if !release_build() {
            return plain_text(text(&self.lang, "update-source-build", &[]));
        }
        update_result(&self.lang, check_for_mcp).await
    }

    #[tool(description = "Install the newest release")]
    async fn install_update(
        &self,
        Parameters(req): Parameters<InstallUpdate>,
    ) -> Result<CallToolResult, McpError> {
        if !release_build() {
            return plain_text(text(&self.lang, "update-source-build", &[]));
        }
        if !req.confirm {
            return failure(text(&self.lang, "update-mcp-needs-confirm", &[]));
        }
        update_result(&self.lang, install_for_mcp).await
    }

    #[tool(description = "Set the start window")]
    async fn set_start_window(
        &self,
        Parameters(req): Parameters<SetStartWindow>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.set_start_window_op(req))
    }

    #[tool(description = "Add, mark or remove a map exchange of a course")]
    async fn set_map_exchange(
        &self,
        Parameters(req): Parameters<SetMapExchange>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.set_map_exchange_op(req))
    }

    #[tool(description = "Add or remove a map issue point of a course")]
    async fn set_map_issue(
        &self,
        Parameters(req): Parameters<SetMapIssue>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.set_map_issue_op(req))
    }

    #[tool(description = "Add a fork to a course")]
    async fn add_fork(
        &self,
        Parameters(req): Parameters<AddFork>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.add_fork_op(req))
    }

    #[tool(description = "Add a loop to a course")]
    async fn add_loop(
        &self,
        Parameters(req): Parameters<AddLoop>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.add_loop_op(req))
    }

    #[tool(description = "Replace the controls of one branch of a fork or loop")]
    async fn set_branch(
        &self,
        Parameters(req): Parameters<SetBranch>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.set_branch_op(req))
    }

    #[tool(description = "Remove a fork or loop from a course")]
    async fn remove_split(
        &self,
        Parameters(req): Parameters<RemoveSplit>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.remove_split_op(req))
    }

    #[tool(description = "Move, scale and rotate the whole event")]
    async fn transform_event(
        &self,
        Parameters(req): Parameters<TransformEvent>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.transform_event_op(req))
    }

    #[tool(description = "Point the event at another map file")]
    async fn set_event_map(
        &self,
        Parameters(req): Parameters<SetEventMap>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.set_event_map_op(req))
    }

    #[tool(description = "Set the date and the organizer")]
    async fn set_event_details(
        &self,
        Parameters(req): Parameters<SetEventDetails>,
    ) -> Result<CallToolResult, McpError> {
        reply(self.set_event_details_op(req))
    }

    #[tool(
        description = "Start an event from an OOM map, optionally from a Purple Pen event, and print it"
    )]
    async fn init_event(
        &self,
        Parameters(req): Parameters<InitEvent>,
    ) -> Result<CallToolResult, McpError> {
        let server = self.clone();
        blocking(self.lang.clone(), move || server.init_event_op(req)).await
    }
}

/// The tool bodies as plain operations: the `#[tool]` methods above and the editor call them.
impl CoursePlanServer {
    fn event_info_op(&self, req: ProjectOnly) -> Answer {
        {
            let file = self.load(&req.project)?;
            let doc = self.read_map(&file)?;
            let scale = doc.georef.scale_denominator;
            let extent = MapIndex::from_document(&doc).extent();
            let event = &file.event;
            let courses = event
                .courses
                .iter()
                .map(|c| course_json(event, c, scale, &self.lang))
                .collect::<Result<Vec<_>, _>>()?;
            let mut answer = json!({
                "title": event.event.title,
                "date": event.event.date.as_ref().map(ToString::to_string),
                "organizer": event.event.organizer,
                "map": event.sources.map.display().to_string(),
                "map_kind": map_kind_for_file(&doc, &file.map_path()).name(),
                "scale": scale,
                "rule_profile": event.event.rule_profile,
                "rule_overlays": event.event.rule_overlays,
                "extent": extent_json(extent),
                "counts": {
                    "controls": event.controls.len(),
                    "specials": event.specials.len(),
                    "classes": event.classes.len(),
                    "courses": event.courses.len(),
                },
                "courses": courses,
            });
            if let Some(d) = &event.descriptions {
                answer["descriptions"] = json!({
                    "standard": d.standard.map(DescriptionStandard::as_str),
                    "language": d.language,
                    "symbols": d.symbols.iter().map(|s| json!({
                        "symbol": s.symbol,
                        "show_key": s.show_key,
                        "texts": s.texts.iter().map(|t| json!({
                            "lang": t.lang,
                            "plural": t.plural,
                            "gender": t.gender,
                            "case": t.case,
                            "modified_case": t.modified_case,
                            "text": t.text,
                        })).collect::<Vec<_>>(),
                    })).collect::<Vec<_>>(),
                });
            }
            if event.appearance.is_some() {
                answer["appearance"] = event_appearance_json(event.appearance.as_ref());
            }
            if let Some(c) = &event.punch_card {
                answer["punch_card"] = json!({
                    "rows": c.rows,
                    "columns": c.columns,
                    "left_to_right": c.left_to_right,
                    "top_to_bottom": c.top_to_bottom,
                });
            }
            Ok(answer)
        }
    }

    fn report_courses_op(&self, req: ProjectOnly) -> Answer {
        let file = self.load(&req.project)?;
        let scale = self.read_map(&file)?.georef.scale_denominator;
        Ok(report_json::courses(&report::course_summary(
            &file.event,
            scale,
        )))
    }

    fn report_cross_reference_op(&self, req: ProjectOnly) -> Answer {
        self.load(&req.project)
            .map(|file| report_json::cross_reference(&report::cross_reference(&file.event)))
    }

    fn report_leg_lengths_op(&self, req: ProjectOnly) -> Answer {
        let file = self.load(&req.project)?;
        let scale = self.read_map(&file)?.georef.scale_denominator;
        Ok(report_json::leg_lengths(&report::leg_lengths(
            &file.event,
            scale,
        )))
    }

    fn report_load_op(&self, req: ProjectOnly) -> Answer {
        self.load(&req.project)
            .map(|file| report_json::load(&report::load_report(&file.event)))
    }

    fn list_controls_op(&self, req: ProjectOnly) -> Answer {
        self.load(&req.project).map(|file| {
            json!({ "controls": file.event.controls.iter().map(control_json).collect::<Vec<_>>() })
        })
    }

    fn list_courses_op(&self, req: ProjectOnly) -> Answer {
        {
            let file = self.load(&req.project)?;
            let doc = self.read_map(&file)?;
            let scale = doc.georef.scale_denominator;
            let courses = file
                .event
                .courses
                .iter()
                .map(|c| course_json(&file.event, c, scale, &self.lang))
                .collect::<Result<Vec<_>, _>>()?;
            Ok(json!({ "courses": courses }))
        }
    }

    fn list_specials_op(&self, req: ProjectOnly) -> Answer {
        self.load(&req.project).map(|file| {
            json!({ "specials": file.event.specials.iter().map(special_json).collect::<Vec<_>>() })
        })
    }

    fn list_classes_op(&self, req: ProjectOnly) -> Answer {
        self.load(&req.project).map(|file| {
            let classes: Vec<Value> = file
                .event
                .classes
                .iter()
                .map(|c| {
                    json!({
                        "name": c.name,
                        "rule_category": c.rule_category,
                        "expected_starters": c.expected_starters,
                    })
                })
                .collect();
            json!({ "classes": classes })
        })
    }

    fn add_control_op(&self, req: AddControl) -> Answer {
        self.edit(&req.project, |file| {
            let extent = self.extent(file)?;
            let kind = if flag(req.crossing_point) {
                ControlKind::CrossingPoint
            } else {
                ControlKind::Control
            };
            let code = edit::add_control(
                &mut file.event,
                extent,
                req.at.map_point(),
                req.code.map(|c| ControlCode(c.0)),
                kind,
            )
            .map_err(|e| self.refused(e))?;
            let warnings = edit::code_warnings(&code);
            Ok(json!({ "code": code.0, "warnings": warnings_json(&warnings) }))
        })
    }

    fn move_control_op(&self, req: MoveControl) -> Answer {
        self.edit(&req.project, |file| {
            let extent = self.extent(file)?;
            let scope = match req.course {
                Some(name) => edit::MoveScope::Course {
                    name,
                    new_code: req.new_code.map(|c| ControlCode(c.0)),
                },
                None => edit::MoveScope::Everywhere,
            };
            let moved = edit::move_control(
                &mut file.event,
                extent,
                &ControlCode(req.code.0.clone()),
                req.at.map_point(),
                scope,
            )
            .map_err(|e| self.refused(e))?;
            Ok(json!({
                "code": moved.code.0,
                "split": moved.split,
                "cleared_legs": cleared_json(&moved.cleared),
                "dropped_acceptances": dropped_json(&moved.dropped),
            }))
        })
    }

    fn set_control_code_op(&self, req: SetControlCode) -> Answer {
        self.edit(&req.project, |file| {
            let change = edit::change_code(
                &mut file.event,
                &ControlCode(req.from.0.clone()),
                &ControlCode(req.to.0.clone()),
                flag(req.swap),
            )
            .map_err(|e| self.refused(e))?;
            let mut answer = json!({
                "from": req.from.0,
                "code": req.to.0,
                "warnings": warnings_json(&change.warnings),
            });
            if let Some(other) = change.swapped_with {
                answer["swapped_with"] = json!(other.0);
            }
            Ok(answer)
        })
    }

    fn remove_unused_controls_op(&self, req: RemoveUnusedControls) -> Answer {
        let dry_run = flag(req.dry_run);
        let run = |file: &mut ProjectFile| {
            let removed = edit::remove_unused_controls(&mut file.event, dry_run)
                .map_err(|e| self.refused(e))?;
            let codes: Vec<&str> = removed.iter().map(|c| c.0.as_str()).collect();
            Ok(json!({ "dry_run": dry_run, "removed": codes }))
        };
        self.edit_or_preview(&req.project, dry_run, run)
    }

    fn renumber_controls_op(&self, req: RenumberControls) -> Answer {
        let dry_run = flag(req.dry_run);
        let run = |file: &mut ProjectFile| {
            let changes = edit::renumber_controls(
                &mut file.event,
                u64::from(req.start.unwrap_or(31)),
                flag(req.keep_invertible),
                dry_run,
            )
            .map_err(|e| self.refused(e))?;
            let changes: Vec<Value> = changes
                .iter()
                .map(|c| json!({ "from": c.from.0, "to": c.to.0 }))
                .collect();
            Ok(json!({ "dry_run": dry_run, "changes": changes }))
        };
        self.edit_or_preview(&req.project, dry_run, run)
    }

    fn rename_course_op(&self, req: RenameCourse) -> Answer {
        self.edit(&req.project, |file| {
            edit::change_course_name(&mut file.event, &req.from.0, &req.to.0)
                .map_err(|e| self.refused(e))?;
            Ok(json!({ "from": req.from.0, "name": req.to.0 }))
        })
    }

    fn duplicate_course_op(&self, req: DuplicateCourse) -> Answer {
        self.edit(&req.project, |file| {
            edit::duplicate_course(&mut file.event, &req.from.0, &req.to.0)
                .map_err(|e| self.refused(e))?;
            Ok(json!({ "from": req.from.0, "name": req.to.0 }))
        })
    }

    fn remove_control_op(&self, req: ControlRef) -> Answer {
        self.edit(&req.project, |file| {
            let removed = edit::remove_control(&mut file.event, &ControlCode(req.code.0.clone()))
                .map_err(|e| self.refused(e))?;
            Ok(json!({
                "code": req.code.0,
                "left_courses": removed.courses,
                "cleared_legs": cleared_json(&removed.cleared),
                "dropped_acceptances": dropped_json(&removed.dropped),
            }))
        })
    }

    fn describe_control_op(&self, req: DescribeControl) -> Answer {
        self.edit(&req.project, |file| {
            let key = ControlCode(req.code.0.clone());
            // An unknown code is reported by the edit operation below.
            let current = file
                .event
                .controls
                .iter()
                .find(|c| c.code == key)
                .map(|c| c.description.clone());
            let mut description = if flag(req.clear) {
                ControlDescription::default()
            } else {
                current.unwrap_or_default()
            };
            for (slot, new) in [
                (&mut description.c, req.c),
                (&mut description.d, req.d),
                (&mut description.e, req.e),
                (&mut description.f, req.f),
                (&mut description.g, req.g),
                (&mut description.h, req.h),
            ] {
                if new.is_some() {
                    *slot = new;
                }
            }
            if let Some(text) = req.f_text {
                description.f_text = Some(text);
            }
            edit::describe_control(&mut file.event, &key, description.clone())
                .map_err(|e| self.refused(e))?;
            // The answer shows what is stored: the library trims the text and drops an empty one.
            let description = file
                .event
                .controls
                .iter()
                .find(|c| c.code == key)
                .map_or(description, |c| c.description.clone());
            Ok(json!({
                "code": req.code.0,
                "description": serde_json::to_value(&description).unwrap_or(Value::Null),
            }))
        })
    }

    fn describe_special_op(&self, req: DescribeSpecial) -> Answer {
        self.edit(&req.project, |file| {
            let id = req.id.0.clone();
            // An unknown id, or an object without a description, is reported by the edit operation below.
            let current = file
                .event
                .specials
                .iter()
                .find(|s| s.id() == id)
                .and_then(|s| s.description().cloned());
            let mut description = if flag(req.clear) {
                ControlDescription::default()
            } else {
                current.unwrap_or_default()
            };
            for (slot, new) in [
                (&mut description.c, req.c),
                (&mut description.d, req.d),
                (&mut description.e, req.e),
                (&mut description.f, req.f),
                (&mut description.g, req.g),
                (&mut description.h, req.h),
            ] {
                if new.is_some() {
                    *slot = new;
                }
            }
            if let Some(text) = req.f_text {
                description.f_text = Some(text);
            }
            edit::describe_special(&mut file.event, &id, description.clone())
                .map_err(|e| self.refused(e))?;
            // The answer shows what is stored: the library trims the text and drops an empty one.
            let description = file
                .event
                .specials
                .iter()
                .find(|s| s.id() == id)
                .and_then(|s| s.description().cloned())
                .unwrap_or(description);
            Ok(json!({
                "id": id,
                "description": serde_json::to_value(&description).unwrap_or(Value::Null),
            }))
        })
    }

    fn set_control_number_op(&self, req: SetControlNumber) -> Answer {
        self.edit(&req.project, |file| {
            let number = self.number_arg(req.direction, req.gap_mm, req.clear)?;
            edit::set_central_number(
                &mut file.event,
                &ControlCode(req.code.0.clone()),
                number.clone(),
            )
            .map_err(|e| self.refused(e))?;
            Ok(json!({ "code": req.code.0, "number": placement(&number) }))
        })
    }

    fn add_special_op(&self, req: AddSpecial) -> Answer {
        self.edit(&req.project, |file| {
            let kind = req.kind;
            let wrong = |id: &str| {
                text(
                    &self.lang,
                    id,
                    &[(
                        "kind",
                        FluentValue::from(text(&self.lang, kind.word_id(), &[])),
                    )],
                )
            };
            let points = req.points.unwrap_or_default();
            let courses = name_list(req.courses.unwrap_or_default());
            let is_box = kind.is_box();
            if kind.is_point() && (req.at.is_none() || !points.is_empty()) {
                return Err(wrong("mcp-error-kind-needs-at"));
            }
            if is_box
                && (req.from.is_none()
                    || req.to.is_none()
                    || req.at.is_some()
                    || !points.is_empty())
            {
                return Err(wrong("mcp-error-kind-needs-corners"));
            }
            if !kind.is_point() && !is_box && (req.at.is_some() || points.is_empty()) {
                return Err(wrong("mcp-error-kind-needs-points"));
            }
            if !is_box && (req.from.is_some() || req.to.is_some()) {
                return Err(wrong("mcp-error-corners-only-for-boxes"));
            }
            if !matches!(kind, SpecialKindArg::Rectangle) && req.corner_radius_mm.is_some() {
                return Err(wrong("mcp-error-corner-radius-only-for-rectangle"));
            }
            if matches!(kind, SpecialKindArg::Start | SpecialKindArg::Finish) && !courses.is_empty()
            {
                return Err(wrong("mcp-error-no-courses-for-kind"));
            }
            let is_text = matches!(kind, SpecialKindArg::Text);
            if is_text && req.text.is_none() {
                return Err(wrong("mcp-error-text-needs-text"));
            }
            if !is_text && (req.text.is_some() || req.size_mm.is_some()) {
                return Err(wrong("mcp-error-text-only-for-text"));
            }
            let is_image = matches!(kind, SpecialKindArg::Image);
            if is_image && req.file.is_none() {
                return Err(wrong("mcp-error-image-needs-file"));
            }
            if !is_image && req.file.is_some() {
                return Err(wrong("mcp-error-file-only-for-image"));
            }
            let is_crossing = matches!(kind, SpecialKindArg::OptionalCrossing);
            if !is_crossing && (req.orientation_deg.is_some() || req.stretch.is_some()) {
                return Err(wrong("mcp-error-turn-only-for-optional-crossing"));
            }
            if !matches!(kind, SpecialKindArg::Descriptions) && req.columns.is_some() {
                return Err(wrong("mcp-error-columns-only-for-descriptions"));
            }
            let image = match (&req.file, is_image) {
                (Some(path), true) => Some(self.read_image(path)?),
                _ => None,
            };
            let id = match &req.id {
                Some(id) => id.0.clone(),
                None => edit::next_special_id(&file.event, kind.id_prefix()),
            };
            let at = || {
                req.at
                    .map(Point::map_point)
                    .unwrap_or(MapPoint { x: 0.0, y: 0.0 })
            };
            let corner = |p: Option<Point>| p.map_or(MapPoint { x: 0.0, y: 0.0 }, Point::map_point);
            // A shape keeps its corners as top left and bottom right, as the import does.
            let ordered = {
                let (f, t) = (corner(req.from), corner(req.to));
                (
                    MapPoint {
                        x: f.x.min(t.x),
                        y: f.y.min(t.y),
                    },
                    MapPoint {
                        x: f.x.max(t.x),
                        y: f.y.max(t.y),
                    },
                )
            };
            let points = map_points(points);
            let special = match kind {
                SpecialKindArg::Start => SpecialObject::Start {
                    id,
                    ppen_id: None,
                    map_mm: at(),
                    description: Default::default(),
                    sheet: Default::default(),
                },
                SpecialKindArg::Finish => SpecialObject::Finish {
                    id,
                    ppen_id: None,
                    map_mm: at(),
                    description: Default::default(),
                    sheet: Default::default(),
                },
                SpecialKindArg::FirstAid => SpecialObject::FirstAid {
                    id,
                    ppen_id: None,
                    map_mm: at(),
                    courses,
                },
                SpecialKindArg::Water => SpecialObject::Water {
                    id,
                    ppen_id: None,
                    map_mm: at(),
                    courses,
                },
                SpecialKindArg::MarkedRoute => SpecialObject::MarkedRoute {
                    id,
                    ppen_id: None,
                    points,
                    courses,
                },
                SpecialKindArg::ForbiddenRoute => SpecialObject::ForbiddenRoute {
                    id,
                    ppen_id: None,
                    points,
                    courses,
                },
                SpecialKindArg::OutOfBounds => SpecialObject::OutOfBoundsArea {
                    id,
                    ppen_id: None,
                    polygon: points,
                    courses,
                },
                SpecialKindArg::DangerousArea => SpecialObject::DangerousArea {
                    id,
                    ppen_id: None,
                    polygon: points,
                    courses,
                },
                SpecialKindArg::Boundary => SpecialObject::Boundary {
                    id,
                    ppen_id: None,
                    points,
                    courses,
                },
                SpecialKindArg::Line => SpecialObject::Line {
                    id,
                    ppen_id: None,
                    points,
                    appearance: None,
                    courses,
                },
                SpecialKindArg::WhiteOut => SpecialObject::WhiteOut {
                    id,
                    ppen_id: None,
                    polygon: points,
                    courses,
                },
                SpecialKindArg::Text => SpecialObject::Text {
                    id,
                    ppen_id: None,
                    map_mm: at(),
                    text: req.text.unwrap_or_default(),
                    size_mm: req.size_mm.unwrap_or(DEFAULT_TEXT_SIZE_MM),
                    style: TextStyle::default(),
                    courses,
                },
                SpecialKindArg::RegistrationMark => SpecialObject::RegistrationMark {
                    id,
                    ppen_id: None,
                    map_mm: at(),
                    courses,
                },
                SpecialKindArg::OptionalCrossing => SpecialObject::OptionalCrossing {
                    id,
                    ppen_id: None,
                    map_mm: at(),
                    orientation_deg: req.orientation_deg.unwrap_or(0.0),
                    stretch: req.stretch,
                    courses,
                },
                SpecialKindArg::TemporaryConstruction => SpecialObject::TemporaryConstruction {
                    id,
                    ppen_id: None,
                    polygon: points,
                    courses,
                },
                SpecialKindArg::Image => {
                    let (format, data_base64) = image.unwrap_or_default();
                    SpecialObject::Image {
                        id,
                        ppen_id: None,
                        from: corner(req.from),
                        to: corner(req.to),
                        format: format.to_owned(),
                        data_base64,
                        courses,
                    }
                }
                SpecialKindArg::Rectangle => SpecialObject::Rectangle {
                    id,
                    ppen_id: None,
                    from: ordered.0,
                    to: ordered.1,
                    corner_radius_mm: req.corner_radius_mm.unwrap_or(0.0),
                    appearance: None,
                    courses,
                },
                SpecialKindArg::Ellipse => SpecialObject::Ellipse {
                    id,
                    ppen_id: None,
                    from: ordered.0,
                    to: ordered.1,
                    appearance: None,
                    courses,
                },
                SpecialKindArg::Descriptions => SpecialObject::Descriptions {
                    id,
                    ppen_id: None,
                    from: corner(req.from),
                    to: corner(req.to),
                    columns: req.columns,
                    courses,
                },
            };
            let new_id = special.id().to_owned();
            let extent = self.extent(file)?;
            edit::add_special(&mut file.event, extent, special).map_err(|e| self.refused(e))?;
            Ok(json!({ "id": new_id }))
        })
    }

    fn set_control_text_op(&self, req: SetControlText) -> Answer {
        self.edit(&req.project, |file| {
            let code = ControlCode(req.code.0.clone());
            let patch = edit::SheetPatch {
                text: req.text,
                before: req.line_before,
                after: req.line_after,
                clear: flag(req.clear),
            };
            edit::set_control_text(&mut file.event, &code, &patch).map_err(|e| self.refused(e))?;
            let sheet = file
                .event
                .controls
                .iter()
                .find(|c| c.code == code)
                .map(|c| c.sheet.clone())
                .unwrap_or_default();
            Ok(sheet_answer("code", &req.code.0, &sheet))
        })
    }

    fn set_punch_pattern_op(&self, req: SetPunchPattern) -> Answer {
        self.edit(&req.project, |file| {
            let code = ControlCode(req.code.0.clone());
            let punch = match (req.rows, flag(req.clear)) {
                (Some(_), true) => return Err(self.conflicting("rows", "clear")),
                (None, false) => {
                    return Err(self.refused(edit::EditError::NothingToChange));
                }
                (Some(rows), false) => Some(
                    Punch::from_rows(rows)
                        .map_err(|e| self.refused(edit::EditError::BadPunch(e)))?,
                ),
                (None, true) => None,
            };
            edit::set_punch_pattern(&mut file.event, &code, punch).map_err(|e| self.refused(e))?;
            let punch = file
                .event
                .controls
                .iter()
                .find(|c| c.code == code)
                .and_then(|c| c.punch.clone());
            Ok(json!({
                "code": req.code.0,
                "size": punch.as_ref().map(Punch::size),
                "rows": punch.as_ref().map(Punch::rows),
            }))
        })
    }

    fn set_punch_card_op(&self, req: SetPunchCard) -> Answer {
        self.edit(&req.project, |file| {
            let change = edit::PunchCardChange {
                rows: req.rows,
                columns: req.columns,
                left_to_right: req.left_to_right,
                top_to_bottom: req.top_to_bottom,
            };
            if flag(req.none) {
                if change != edit::PunchCardChange::default() {
                    return Err(self.conflicting("none", "rows"));
                }
                edit::clear_punch_card(&mut file.event);
            } else {
                edit::set_punch_card(&mut file.event, &change).map_err(|e| self.refused(e))?;
            }
            Ok(match &file.event.punch_card {
                Some(c) => json!({
                    "rows": c.rows,
                    "columns": c.columns,
                    "left_to_right": c.left_to_right,
                    "top_to_bottom": c.top_to_bottom,
                }),
                None => json!({
                    "rows": null,
                    "columns": null,
                    "left_to_right": null,
                    "top_to_bottom": null,
                }),
            })
        })
    }

    fn set_appearance_op(&self, req: SetAppearance) -> Answer {
        self.edit(&req.project, |file| {
            let purple_cmyk = match req.purple_cmyk.as_deref() {
                None => None,
                Some(&[c, m, y, k]) => Some([c, m, y, k]),
                Some(other) => {
                    return Err(text(
                        &self.lang,
                        "mcp-error-purple-needs-four",
                        &[("count", other.len().into())],
                    ));
                }
            };
            let change = edit::AppearanceChange {
                circle_size_ratio: req.circle_size_ratio,
                line_width_ratio: req.line_width_ratio,
                center_dot_mm: req.center_dot_mm,
                number_size_ratio: req.number_size_ratio,
                number_bold: req.number_bold,
                number_font: req.number_font,
                number_outline_mm: req.number_outline_mm,
                auto_leg_gap_mm: req.auto_leg_gap_mm,
                scale_sizes: req
                    .scale_sizes
                    .as_deref()
                    .map(edit::parse_scale_sizes)
                    .transpose()
                    .map_err(|e| self.refused(e))?,
                blend: edit::parse_blend(req.blend.as_deref(), req.layer)
                    .map_err(|e| self.refused(e))?,
                purple_cmyk,
                default_purple: flag(req.default_purple),
                descriptions_purple: req.descriptions_purple,
                ocad_overprint: req.ocad_overprint,
                unset: edit::parse_unset(req.unset.as_deref().unwrap_or_default())
                    .map_err(|e| self.refused(e))?,
            };
            if flag(req.reset) {
                if change != edit::AppearanceChange::default() {
                    return Err(self.conflicting("reset", "circle_size_ratio"));
                }
                edit::clear_appearance(&mut file.event);
            } else {
                edit::set_appearance(&mut file.event, &change).map_err(|e| self.refused(e))?;
            }
            Ok(event_appearance_json(file.event.appearance.as_ref()))
        })
    }

    fn set_special_text_lines_op(&self, req: SetSpecialTextLines) -> Answer {
        self.edit(&req.project, |file| {
            let patch = edit::SheetPatch {
                text: req.text,
                before: req.line_before,
                after: req.line_after,
                clear: flag(req.clear),
            };
            edit::set_special_text_lines(&mut file.event, &req.id.0, &patch)
                .map_err(|e| self.refused(e))?;
            let sheet = file
                .event
                .specials
                .iter()
                .find_map(|s| match s {
                    SpecialObject::Start { id, sheet, .. }
                    | SpecialObject::Finish { id, sheet, .. }
                        if *id == req.id.0 =>
                    {
                        Some(sheet.clone())
                    }
                    _ => None,
                })
                .unwrap_or_default();
            Ok(sheet_answer("id", &req.id.0, &sheet))
        })
    }

    fn set_visit_text_op(&self, req: SetVisitText) -> Answer {
        self.edit(&req.project, |file| {
            // The assistant counts from 1 as on the map; the library counts from 0.
            let bad_index = || {
                self.refused(edit::EditError::BadIndex {
                    course: req.name.0.clone(),
                    index: req.after as usize,
                })
            };
            if req.after == 0 {
                return Err(bad_index());
            }
            let patch = edit::SheetPatch {
                text: None,
                before: req.line_before,
                after: req.line_after,
                clear: flag(req.clear),
            };
            edit::set_visit_text(&mut file.event, &req.name.0, req.after as usize - 1, &patch)
                .map_err(|e| match e {
                    edit::EditError::BadIndex { .. } => bad_index(),
                    other => self.refused(other),
                })?;
            let visit = file.event.courses.iter().find_map(|c| match &c.kind {
                CourseKind::Individual { controls } if c.name == req.name.0 => {
                    controls.get(req.after as usize - 1)
                }
                _ => None,
            });
            Ok(json!({
                "name": req.name.0,
                "after": req.after,
                "line_before": visit.and_then(|v| v.sheet_before.clone()),
                "line_after": visit.and_then(|v| v.sheet_after.clone()),
            }))
        })
    }

    fn set_description_settings_op(&self, req: SetDescriptionSettings) -> Answer {
        self.edit(&req.project, |file| {
            let standard = match (&req.standard, flag(req.no_standard)) {
                (Some(_), true) => return Err(self.conflicting("standard", "no_standard")),
                (Some(s), false) => Some(Some(DescriptionStandard::parse(s).ok_or_else(|| {
                    self.refused(edit::EditError::BadDescriptionSetting {
                        what: "description standard",
                        value: s.clone(),
                    })
                })?)),
                (None, true) => Some(None),
                (None, false) => None,
            };
            let language = match (&req.language, flag(req.no_language)) {
                (Some(_), true) => return Err(self.conflicting("language", "no_language")),
                (Some(l), false) => Some(Some(l.clone())),
                (None, true) => Some(None),
                (None, false) => None,
            };
            let change = edit::DescriptionChange { standard, language };
            edit::set_description_settings(&mut file.event, &change)
                .map_err(|e| self.refused(e))?;
            let settings = file.event.descriptions.clone().unwrap_or_default();
            Ok(json!({
                "standard": settings.standard.map(DescriptionStandard::as_str),
                "language": settings.language,
            }))
        })
    }

    fn set_symbol_text_op(&self, req: SetSymbolText) -> Answer {
        self.edit(&req.project, |file| {
            let symbol = req.symbol.0.clone();
            if flag(req.remove) {
                if req.text.is_some() || req.show_key.is_some() {
                    return Err(self.conflicting("remove", "text"));
                }
                let exact = req.plural.is_some()
                    || req.gender.is_some()
                    || req.case.is_some()
                    || req.modified_case.is_some();
                match (&req.lang, exact) {
                    // With a form, only the text of exactly that form goes.
                    (Some(lang), true) => edit::remove_symbol_entry(
                        &mut file.event,
                        &symbol,
                        &SymbolTextEntry {
                            lang: lang.clone(),
                            plural: flag(req.plural),
                            gender: req.gender.clone().unwrap_or_default(),
                            case: req.case.clone().unwrap_or_default(),
                            modified_case: req.modified_case.clone().unwrap_or_default(),
                            text: String::new(),
                        },
                    ),
                    (None, true) => return Err(self.conflicting("remove", "plural")),
                    (_, false) => {
                        edit::remove_symbol_text(&mut file.event, &symbol, req.lang.as_deref())
                    }
                }
                .map_err(|e| self.refused(e))?;
                return Ok(json!({ "symbol": symbol, "removed": true }));
            }
            let entry = match (&req.lang, &req.text) {
                (Some(lang), Some(text)) => Some(SymbolTextEntry {
                    lang: lang.clone(),
                    plural: flag(req.plural),
                    gender: req.gender.clone().unwrap_or_default(),
                    case: req.case.clone().unwrap_or_default(),
                    modified_case: req.modified_case.clone().unwrap_or_default(),
                    text: text.clone(),
                }),
                (None, None) => None,
                _ => return Err(self.conflicting("lang", "text")),
            };
            edit::set_symbol_text(&mut file.event, &symbol, entry, req.show_key)
                .map_err(|e| self.refused(e))?;
            let stored = file
                .event
                .descriptions
                .as_ref()
                .and_then(|d| d.symbols.iter().find(|s| s.symbol == symbol));
            Ok(json!({
                "symbol": symbol,
                "show_key": stored.is_some_and(|s| s.show_key),
                "texts": stored.map_or(0, |s| s.texts.len()),
            }))
        })
    }

    fn set_special_text_op(&self, req: SetSpecialText) -> Answer {
        self.edit(&req.project, |file| {
            edit::set_special_text(&mut file.event, &req.id.0, req.text, req.size_mm)
                .map_err(|e| self.refused(e))?;
            let stored = file.event.specials.iter().find(|s| s.id() == req.id.0);
            Ok(match stored {
                Some(SpecialObject::Text { text, size_mm, .. }) => {
                    json!({ "id": req.id.0, "text": text, "size_mm": size_mm })
                }
                _ => json!({ "id": req.id.0 }),
            })
        })
    }

    /// The format and the base64 text of the image file `path`. The path must be absolute and end
    /// in an image extension, so a misled assistant cannot make the server read other files into
    /// the project (ruling R9); an unreadable file is named by its path.
    fn read_image(&self, path: &str) -> Result<(&'static str, String), String> {
        let resolved = resolve_kind(
            &self.lang,
            path,
            &["png", "jpg", "jpeg", "gif", "bmp"],
            "mcp-error-not-image",
        )?;
        if !resolved.is_file() || std::fs::File::open(&resolved).is_err() {
            return Err(text(
                &self.lang,
                "mcp-error-image-unreadable",
                &[("path", FluentValue::from(path.trim().to_owned()))],
            ));
        }
        edit::image_from_file(&resolved).map_err(|e| self.refused(e))
    }

    fn set_text_style_op(&self, req: SetTextStyle) -> Answer {
        self.edit(&req.project, |file| {
            let color = req
                .color
                .as_deref()
                .map(|c| self.color_arg(c))
                .transpose()?;
            if color.is_some() && flag(req.no_color) {
                return Err(text(&self.lang, "mcp-error-color-and-no-color", &[]));
            }
            let patch = edit::TextStylePatch {
                font: req.font,
                bold: req.bold,
                italic: req.italic,
                auto_size: req.auto_size,
                box_width_mm: req.box_width_mm,
                box_height_mm: req.box_height_mm,
                no_box: flag(req.no_box),
                color,
                no_color: flag(req.no_color),
            };
            edit::set_text_style(&mut file.event, &req.id.0, patch).map_err(|e| self.refused(e))?;
            let style = file.event.specials.iter().find_map(|s| match s {
                SpecialObject::Text { id, style, .. } if *id == req.id.0 => Some(style),
                _ => None,
            });
            Ok(json!({ "id": req.id.0, "style": style.map(style_json) }))
        })
    }

    fn set_line_appearance_op(&self, req: SetLineAppearance) -> Answer {
        self.edit(&req.project, |file| {
            let color = req
                .color
                .as_deref()
                .map(|c| self.color_arg(c))
                .transpose()?;
            let kind = req
                .kind
                .as_deref()
                .map(|k| match k.trim() {
                    "single" => Ok(LineKind::Single),
                    "double" => Ok(LineKind::Double),
                    "dashed" => Ok(LineKind::Dashed),
                    other => Err(text(
                        &self.lang,
                        "mcp-error-bad-line-kind",
                        &[("value", FluentValue::from(other.to_owned()))],
                    )),
                })
                .transpose()?;
            let patch = edit::LineAppearancePatch {
                kind,
                color,
                width_mm: req.width_mm,
                gap_mm: req.gap_mm,
                dash_mm: req.dash_mm,
                corner_radius_mm: req.corner_radius_mm,
                no_appearance: flag(req.no_appearance),
            };
            edit::set_line_appearance(&mut file.event, &req.id.0, patch)
                .map_err(|e| self.refused(e))?;
            let appearance = file.event.specials.iter().find_map(|s| match s {
                SpecialObject::Line { id, appearance, .. }
                | SpecialObject::Rectangle { id, appearance, .. }
                | SpecialObject::Ellipse { id, appearance, .. }
                    if *id == req.id.0 =>
                {
                    Some(*appearance)
                }
                _ => None,
            });
            let mut answer = json!({
                "id": req.id.0,
                "appearance": appearance.flatten().map(|a| appearance_json(&a)),
            });
            if let Some(SpecialObject::Rectangle {
                corner_radius_mm, ..
            }) = file.event.specials.iter().find(|s| s.id() == req.id.0)
            {
                answer["corner_radius_mm"] = json!(corner_radius_mm);
            }
            Ok(answer)
        })
    }

    /// A colour as the assistant writes it: `black`, `purple`, `lower_purple` or
    /// `cmyk:C,M,Y,K` with four numbers from 0 to 1.
    fn color_arg(&self, value: &str) -> Result<SpecialColor, String> {
        let bad = || {
            text(
                &self.lang,
                "mcp-error-bad-color",
                &[("value", FluentValue::from(value.trim().to_owned()))],
            )
        };
        match value.trim() {
            "black" => Ok(SpecialColor::Black),
            "purple" => Ok(SpecialColor::Purple),
            "lower_purple" => Ok(SpecialColor::LowerPurple),
            other => {
                let parts: Vec<f64> = other
                    .strip_prefix("cmyk:")
                    .ok_or_else(bad)?
                    .split(',')
                    .map(|p| p.trim().parse::<f64>().map_err(|_| bad()))
                    .collect::<Result<_, _>>()?;
                let cmyk: [f64; 4] = parts.try_into().map_err(|_| bad())?;
                if cmyk.iter().all(|c| (0.0..=1.0).contains(c)) {
                    Ok(SpecialColor::Cmyk(cmyk))
                } else {
                    Err(bad())
                }
            }
        }
    }

    /// The answer of the three transforms: the id, the points now stored and, for a text, its
    /// text and size.
    fn transform_answer(file: &ProjectFile, id: &str) -> Value {
        let Some(special) = file.event.specials.iter().find(|s| s.id() == id) else {
            return json!({ "id": id });
        };
        let points: Vec<MapPoint> = special.points().into_iter().cloned().collect();
        let mut answer = json!({ "id": id, "points": pts(&points) });
        if let SpecialObject::Text { text, size_mm, .. } = special {
            answer["text"] = json!(text);
            answer["size_mm"] = json!(size_mm);
        }
        answer
    }

    fn move_special_op(&self, req: MoveSpecial) -> Answer {
        self.edit(&req.project, |file| {
            let extent = self.extent(file)?;
            edit::move_special(&mut file.event, extent, &req.id.0, req.dx, req.dy)
                .map_err(|e| self.refused(e))?;
            Ok(Self::transform_answer(file, &req.id.0))
        })
    }

    /// The editor's move of a selection: all or nothing, one write (ADR 0130).
    fn move_specials_op(&self, req: MoveSpecials) -> Answer {
        let ids: Vec<String> = req.ids.into_iter().map(|n| n.0).collect();
        self.edit(&req.project, |file| {
            let extent = self.extent(file)?;
            edit::move_specials(&mut file.event, extent, &ids, req.dx, req.dy)
                .map_err(|e| self.refused(e))?;
            Ok(json!({ "ids": ids }))
        })
    }

    /// The editor's delete of a selection: all or nothing, one write (ADR 0130).
    fn remove_specials_op(&self, req: RemoveSpecials) -> Answer {
        let ids: Vec<String> = req.ids.into_iter().map(|n| n.0).collect();
        self.edit(&req.project, |file| {
            edit::remove_specials(&mut file.event, &ids).map_err(|e| self.refused(e))?;
            Ok(json!({ "ids": ids }))
        })
    }

    fn order_special_op(&self, req: OrderSpecial) -> Answer {
        let order = match (flag(req.front), flag(req.back), req.to) {
            (true, false, None) => edit::SpecialOrder::Front,
            (false, true, None) => edit::SpecialOrder::Back,
            (false, false, Some(n)) => edit::SpecialOrder::To(n),
            _ => return Err(text(&self.lang, "mcp-error-order-special-args", &[])),
        };
        self.edit(&req.project, |file| {
            let answer = edit::order_special(&mut file.event, &req.id.0, order)
                .map_err(|e| self.refused(e))?;
            Ok(json!({ "id": req.id.0, "position": answer.position, "count": answer.count }))
        })
    }

    fn rotate_special_op(&self, req: RotateSpecial) -> Answer {
        self.edit(&req.project, |file| {
            let extent = self.extent(file)?;
            edit::rotate_special(
                &mut file.event,
                extent,
                &req.id.0,
                req.degrees,
                req.pivot.map(Point::map_point),
            )
            .map_err(|e| self.refused(e))?;
            Ok(Self::transform_answer(file, &req.id.0))
        })
    }

    fn stretch_special_op(&self, req: StretchSpecial) -> Answer {
        self.edit(&req.project, |file| {
            let (fx, fy) = match (req.factor, req.factor_x, req.factor_y) {
                (Some(f), None, None) => (f, f),
                (None, None, None) => {
                    return Err(text(&self.lang, "mcp-error-stretch-factors", &[]));
                }
                (None, x, y) => (x.unwrap_or(1.0), y.unwrap_or(1.0)),
                _ => return Err(text(&self.lang, "mcp-error-stretch-factors", &[])),
            };
            let extent = self.extent(file)?;
            edit::stretch_special(
                &mut file.event,
                extent,
                &req.id.0,
                fx,
                fy,
                req.pivot.map(Point::map_point),
            )
            .map_err(|e| self.refused(e))?;
            Ok(Self::transform_answer(file, &req.id.0))
        })
    }

    fn remove_special_op(&self, req: RemoveSpecial) -> Answer {
        self.edit(&req.project, |file| {
            edit::remove_special(&mut file.event, &req.id.0).map_err(|e| self.refused(e))?;
            Ok(json!({ "id": req.id.0 }))
        })
    }

    fn set_special_courses_op(&self, req: SetSpecialCourses) -> Answer {
        self.edit(&req.project, |file| {
            let courses = match (req.courses, flag(req.all)) {
                (Some(list), false) => {
                    let names = name_list(list);
                    if names.is_empty() {
                        return Err(text(&self.lang, "mcp-error-special-courses-args", &[]));
                    }
                    names
                }
                (None, true) => Vec::new(),
                _ => return Err(text(&self.lang, "mcp-error-special-courses-args", &[])),
            };
            edit::set_special_courses(&mut file.event, &req.id.0, courses.clone())
                .map_err(|e| self.refused(e))?;
            Ok(json!({ "id": req.id.0, "courses": courses }))
        })
    }

    fn add_class_op(&self, req: AddClass) -> Answer {
        self.edit(&req.project, |file| {
            let class = Class {
                name: req.name.0.clone(),
                rule_category: req.rule_category,
                expected_starters: req.expected_starters,
            };
            edit::add_class(&mut file.event, class).map_err(|e| self.refused(e))?;
            Ok(json!({ "name": req.name.0 }))
        })
    }

    fn set_class_op(&self, req: SetClass) -> Answer {
        self.edit(&req.project, |file| {
            let conflict = |arg: &str, other: &str| {
                text(
                    &self.lang,
                    "cli-parse-argument-conflict",
                    &[
                        ("arg", FluentValue::from(arg.to_owned())),
                        ("other", FluentValue::from(other.to_owned())),
                    ],
                )
            };
            if req.rule_category.is_some() && flag(req.no_rule_category) {
                return Err(conflict("rule_category", "no_rule_category"));
            }
            if req.expected_starters.is_some() && flag(req.no_expected_starters) {
                return Err(conflict("expected_starters", "no_expected_starters"));
            }
            let category = match (req.rule_category, flag(req.no_rule_category)) {
                (Some(c), _) => Some(Some(c)),
                (None, true) => Some(None),
                (None, false) => None,
            };
            let starters = match (req.expected_starters, flag(req.no_expected_starters)) {
                (Some(n), _) => Some(Some(n)),
                (None, true) => Some(None),
                (None, false) => None,
            };
            if category.is_none() && starters.is_none() {
                return Err(text(&self.lang, "mcp-error-no-class-change", &[]));
            }
            edit::set_class(&mut file.event, &req.name.0, category, starters)
                .map_err(|e| self.refused(e))?;
            let class = file
                .event
                .classes
                .iter()
                .find(|c| c.name == req.name.0)
                .expect("just changed");
            Ok(json!({
                "name": class.name,
                "rule_category": class.rule_category,
                "expected_starters": class.expected_starters,
            }))
        })
    }

    fn remove_class_op(&self, req: RemoveClass) -> Answer {
        self.edit(&req.project, |file| {
            edit::remove_class(&mut file.event, &req.name.0).map_err(|e| self.refused(e))?;
            Ok(json!({ "name": req.name.0 }))
        })
    }

    fn add_course_op(&self, req: AddCourse) -> Answer {
        self.edit(&req.project, |file| {
            let controls = code_list(req.controls.unwrap_or_default())
                .into_iter()
                .map(edit_cmd::course_control)
                .collect();
            let course = Course {
                start_leg_gaps: Vec::new(),
                finish_circle_gaps: Vec::new(),
                ppen_id: None,
                name: req.name.0.clone(),
                classes: name_list(req.classes.unwrap_or_default()),
                start: req.start.0,
                finish: req.finish.0,
                start_bends: vec![],
                start_taped: false,
                print_area: None,
                climb_m: req.climb_m,
                planned_print_scale: req.print_scale,
                kind: CourseKind::Individual { controls },
                secondary_title: None,
                length_override_m: None,
                load: None,
                hide_from_reports: false,
                first_control_number: 1,
                score_column: Default::default(),
                start_flag_part: None,
                map_issue: None,
            };
            edit::add_course(&mut file.event, course).map_err(|e| self.refused(e))?;
            Ok(json!({ "name": req.name.0 }))
        })
    }

    fn remove_course_op(&self, req: CourseRef) -> Answer {
        self.edit(&req.project, |file| {
            edit::remove_course(&mut file.event, &req.name.0).map_err(|e| self.refused(e))?;
            Ok(json!({ "name": req.name.0 }))
        })
    }

    fn set_course_controls_op(&self, req: SetCourseControls) -> Answer {
        self.edit(&req.project, |file| {
            let codes = code_list(req.codes);
            let sequence: Vec<ControlCode> = codes.iter().cloned().map(ControlCode).collect();
            let stops = edit::set_course_controls(&mut file.event, &req.name.0, &sequence)
                .map_err(|e| self.refused(e))?;
            Ok(json!({
                "name": req.name.0,
                "controls": codes,
                "cleared_legs": cleared_json(&stops.cleared),
                "dropped_acceptances": dropped_json(&stops.dropped),
            }))
        })
    }

    /// The stop a call names: `after` counts from 1 as on the map, and `from_start` names the leg from the
    /// start (the 0-based index of the library, `None`, for the start itself).
    fn exchange_place(
        &self,
        course: &str,
        from_start: Option<bool>,
        after: Option<u32>,
    ) -> Result<Option<usize>, String> {
        match (flag(from_start), after) {
            (true, None) => Ok(None),
            (false, Some(n)) if n >= 1 => Ok(Some(n as usize - 1)),
            (false, Some(n)) => Err(self.refused(edit::EditError::BadIndex {
                course: course.to_owned(),
                index: n as usize,
            })),
            _ => Err(text(&self.lang, "mcp-error-leg-target", &[])),
        }
    }

    fn set_map_exchange_op(&self, req: SetMapExchange) -> Answer {
        self.edit(&req.project, |file| {
            let name = &req.name.0;
            let place = self.exchange_place(name, req.from_start, req.after)?;
            let (unmark, remove) = (flag(req.unmark), flag(req.remove));
            if req.at.is_some() as u8 + u8::from(unmark) + u8::from(remove) > 1 {
                return Err(text(&self.lang, "mcp-error-exchange-mode", &[]));
            }
            let bad_index = |e: edit::EditError| match e {
                edit::EditError::BadIndex { .. } => self.refused(edit::EditError::BadIndex {
                    course: name.clone(),
                    index: req.after.unwrap_or(0) as usize,
                }),
                other => self.refused(other),
            };
            let mut answer = json!({ "name": name, "after": req.after.unwrap_or(0) });
            match (req.at, place) {
                (Some(at), place) => {
                    let leg = place.map_or(LegStart::Start, LegStart::After);
                    let extent = self.extent(file)?;
                    let added = edit::add_passage(
                        &mut file.event,
                        extent,
                        name,
                        leg,
                        ControlKind::MapExchange,
                        at.map_point(),
                        flag(req.flip),
                    )
                    .map_err(bad_index)?;
                    answer["action"] = json!("added");
                    answer["code"] = json!(added.code.0);
                    answer["flip"] = json!(flag(req.flip));
                    answer["gaps_dropped"] = json!(added.gaps_dropped);
                }
                (None, Some(index)) if remove => {
                    edit::remove_passage(&mut file.event, name, index).map_err(bad_index)?;
                    answer["action"] = json!("removed");
                }
                (None, Some(index)) => {
                    let mark = (!unmark).then_some(flag(req.flip));
                    edit::set_stop_exchange(&mut file.event, name, index, mark)
                        .map_err(bad_index)?;
                    answer["action"] = json!(if unmark { "unmarked" } else { "marked" });
                    answer["flip"] = json!(mark == Some(true));
                }
                (None, None) => return Err(text(&self.lang, "mcp-error-exchange-place", &[])),
            }
            Ok(answer)
        })
    }

    fn set_map_issue_op(&self, req: SetMapIssue) -> Answer {
        self.edit(&req.project, |file| {
            let name = &req.name.0;
            let (before, after_start) = (flag(req.before_start), flag(req.after_start));
            if u8::from(before) + u8::from(after_start) + u8::from(req.after.is_some()) != 1 {
                return Err(text(&self.lang, "mcp-error-issue-place", &[]));
            }
            let remove = flag(req.remove);
            if req.at.is_some() == remove {
                return Err(text(&self.lang, "mcp-error-issue-mode", &[]));
            }
            // The position of the point after the start or further back, counted from 0 as the library does.
            let index = match req.after {
                Some(n) => self.exchange_place(name, None, Some(n))?,
                None => None,
            };
            let refused = |e: edit::EditError| match e {
                edit::EditError::BadIndex { .. } => self.refused(edit::EditError::BadIndex {
                    course: name.clone(),
                    index: req.after.unwrap_or(1) as usize,
                }),
                other => self.refused(other),
            };
            let place = if before {
                "before_start"
            } else if after_start {
                "after_start"
            } else {
                "after"
            };
            let mut answer = json!({ "name": name, "place": place });
            if let Some(n) = req.after {
                answer["after"] = json!(n);
            }
            if let Some(at) = req.at {
                let extent = self.extent(file)?;
                answer["action"] = json!("added");
                let code = if before {
                    edit::add_issue_lead(&mut file.event, extent, name, at.map_point())
                        .map_err(refused)?
                } else {
                    let leg = index.map_or(LegStart::Start, LegStart::After);
                    let added = edit::add_passage(
                        &mut file.event,
                        extent,
                        name,
                        leg,
                        ControlKind::MapIssue,
                        at.map_point(),
                        false,
                    )
                    .map_err(refused)?;
                    answer["gaps_dropped"] = json!(added.gaps_dropped);
                    added.code
                };
                answer["code"] = json!(code.0);
            } else {
                answer["action"] = json!("removed");
                let code = if before {
                    edit::remove_issue_lead(&mut file.event, name).map_err(refused)?
                } else {
                    let index = index.unwrap_or(0);
                    let code = issue_code_at(&file.event, name, index).map_err(refused)?;
                    edit::remove_passage(&mut file.event, name, index).map_err(refused)?;
                    code
                };
                answer["code"] = json!(code.0);
            }
            Ok(answer)
        })
    }

    /// The library's position for `from_start` or `after` (counted from 1 as on the map): 0 behind the start.
    fn fork_place(
        &self,
        course: &str,
        from_start: Option<bool>,
        after: Option<u32>,
    ) -> Result<usize, String> {
        Ok(self
            .exchange_place(course, from_start, after)?
            .map_or(0, |index| index + 1))
    }

    /// A refusal of a fork operation; the numbers of forks and branches count from 1 for the person.
    fn fork_refused(&self, e: edit::EditError) -> String {
        self.refused(match e {
            edit::EditError::NoSuchSplit { course, split } => edit::EditError::NoSuchSplit {
                course,
                split: split + 1,
            },
            edit::EditError::NoSuchBranch {
                course,
                split,
                branch,
            } => edit::EditError::NoSuchBranch {
                course,
                split: split + 1,
                branch: branch + 1,
            },
            other => other,
        })
    }

    fn fork_answer(name: &str, change: fork_edit::ForkChange) -> Value {
        json!({
            "name": name,
            "kind": change.kind,
            "variations": change.variations,
            "splits": change.splits,
            "stop_data_dropped": change.stop_data_dropped,
        })
    }

    /// A number the person counts from 1, as the library's index from 0. A 0 becomes an index no course
    /// has, so that the library names it.
    fn from_one(n: u32) -> usize {
        (n as usize).checked_sub(1).unwrap_or(usize::MAX)
    }

    fn add_fork_op(&self, req: AddFork) -> Answer {
        self.edit(&req.project, |file| {
            let after = self.fork_place(&req.name.0, req.from_start, req.after)?;
            let branches = req
                .branches
                .into_iter()
                .map(|b| code_list(b).into_iter().map(ControlCode).collect())
                .collect();
            let change = fork_edit::fork_add(&mut file.event, &req.name.0, after, branches)
                .map_err(|e| self.fork_refused(e))?;
            Ok(Self::fork_answer(&req.name.0, change))
        })
    }

    fn add_loop_op(&self, req: AddLoop) -> Answer {
        self.edit(&req.project, |file| {
            let after = self.fork_place(&req.name.0, req.from_start, req.after)?;
            let body = code_list(req.body).into_iter().map(ControlCode).collect();
            let change = fork_edit::loop_add(&mut file.event, &req.name.0, after, body)
                .map_err(|e| self.fork_refused(e))?;
            Ok(Self::fork_answer(&req.name.0, change))
        })
    }

    fn set_branch_op(&self, req: SetBranch) -> Answer {
        self.edit(&req.project, |file| {
            let controls = code_list(req.controls)
                .into_iter()
                .map(ControlCode)
                .collect();
            let change = fork_edit::branch_set(
                &mut file.event,
                &req.name.0,
                Self::from_one(req.split),
                Self::from_one(req.branch),
                controls,
            )
            .map_err(|e| self.fork_refused(e))?;
            Ok(Self::fork_answer(&req.name.0, change))
        })
    }

    fn remove_split_op(&self, req: RemoveSplit) -> Answer {
        self.edit(&req.project, |file| {
            let change =
                fork_edit::split_remove(&mut file.event, &req.name.0, Self::from_one(req.split))
                    .map_err(|e| self.fork_refused(e))?;
            Ok(Self::fork_answer(&req.name.0, change))
        })
    }

    fn set_leg_op(&self, req: SetLeg) -> Answer {
        self.edit(&req.project, |file| {
            // The assistant counts from 1 as on the map; the library counts from 0.
            let bad_index = |index: u32| {
                self.refused(edit::EditError::BadIndex {
                    course: req.name.0.clone(),
                    index: index as usize,
                })
            };
            let leg = match (flag(req.from_start), req.after) {
                (true, None) => LegStart::Start,
                (false, Some(0)) => return Err(bad_index(0)),
                (false, Some(n)) => LegStart::After(n as usize - 1),
                _ => return Err(text(&self.lang, "mcp-error-leg-target", &[])),
            };
            let bends = map_points(req.bends.unwrap_or_default());
            let count = bends.len();
            let part = match (req.flag, req.flag_bend) {
                (None, None) => None,
                (Some(_), _) if flag(req.taped) => {
                    return Err(text(&self.lang, "mcp-error-flag-and-taped", &[]));
                }
                (Some(kind), Some(bend)) => Some(self.flag_part(&req.name.0, kind, bend, count)?),
                _ => return Err(text(&self.lang, "mcp-error-flag-pair", &[])),
            };
            let extent = if bends.is_empty() {
                None
            } else {
                self.extent(file)?
            };
            let had_part = matches!(
                edit::leg_flagging(&file.event, &req.name.0, leg),
                Flagging::Part(_)
            );
            let name = &req.name.0;
            let set = match (part, req.taped) {
                (Some(part), _) => {
                    let flagging = Flagging::Part(part);
                    edit::set_leg(&mut file.event, extent, name, leg, bends, flagging)
                }
                (None, Some(taped)) => {
                    let flagging = if taped { Flagging::All } else { Flagging::None };
                    edit::set_leg(&mut file.event, extent, name, leg, bends, flagging)
                }
                (None, None) => edit::set_leg_bends(&mut file.event, extent, name, leg, bends),
            };
            set.map_err(|e| match e {
                edit::EditError::BadIndex { .. } => bad_index(req.after.unwrap_or(0)),
                other => self.refused(other),
            })?;
            let stored = edit::leg_flagging(&file.event, &req.name.0, leg);
            let mut answer = flagging_json(stored);
            answer["name"] = json!(req.name.0);
            answer["bends"] = json!(count);
            answer["flag_removed"] =
                json!(had_part && !flag(req.taped) && !matches!(stored, Flagging::Part(_)));
            Ok(answer)
        })
    }

    /// The partial flagging a call names; `bend` counts from 1 as on the map.
    fn flag_part(
        &self,
        course: &str,
        kind: FlagKindArg,
        bend: u32,
        bends: usize,
    ) -> Result<FlagPart, String> {
        let index = bend.checked_sub(1).and_then(|i| u16::try_from(i).ok());
        let Some(index) = index else {
            // No index can say this, so the sentence of the library is built here.
            return Err(text(
                &self.lang,
                "error-flag-bend-out-of-range",
                &[
                    ("course", FluentValue::from(course.to_owned())),
                    ("bend", FluentValue::from(bend)),
                    ("bends", FluentValue::from(bends)),
                ],
            ));
        };
        let kind = match kind {
            FlagKindArg::Beginning => FlagKind::Beginning,
            FlagKindArg::End => FlagKind::End,
            FlagKindArg::Middle => FlagKind::Middle,
        };
        Ok(FlagPart { kind, bend: index })
    }

    fn set_circle_gaps_op(&self, req: SetCircleGaps) -> Answer {
        self.edit(&req.project, |file| {
            // The assistant counts from 1 as on the map; the library counts from 0.
            let bad_index = |index: u32| {
                self.refused(edit::EditError::BadIndex {
                    course: req.name.0.clone(),
                    index: index as usize,
                })
            };
            let site = match (req.control, flag(req.finish)) {
                (Some(0), false) => return Err(bad_index(0)),
                (Some(n), false) => CircleSite::Control(n as usize - 1),
                (None, true) => CircleSite::Finish,
                _ => return Err(text(&self.lang, "mcp-error-gap-target", &[])),
            };
            let scale = self.read_map(file)?.georef.scale_denominator;
            let gaps: Vec<CircleGap> = req
                .gaps
                .iter()
                .map(|g| CircleGap {
                    start: g.start,
                    end: g.end,
                })
                .collect();
            let same_scale = req.same_scale.unwrap_or(true);
            let others = if same_scale {
                edit::same_scale_courses(&file.event, scale, &req.name.0, site).unwrap_or_default()
            } else {
                Vec::new()
            };
            edit::set_circle_gaps(&mut file.event, scale, &req.name.0, site, gaps, same_scale)
                .map_err(|e| match e {
                    edit::EditError::BadIndex { .. } => bad_index(req.control.unwrap_or(0)),
                    other => self.refused(other),
                })?;
            let stored = match (
                &file.event.courses.iter().find(|c| c.name == req.name.0),
                site,
            ) {
                (Some(course), CircleSite::Finish) => course.finish_circle_gaps.len(),
                (Some(course), CircleSite::Control(i)) => match &course.kind {
                    CourseKind::Individual { controls } => {
                        controls.get(i).map_or(0, |c| c.circle_gaps.len())
                    }
                    _ => 0,
                },
                _ => 0,
            };
            Ok(json!({
                "name": req.name.0,
                "gaps": stored,
                "same_scale_courses": others,
            }))
        })
    }

    fn set_leg_gaps_op(&self, req: SetLegGaps) -> Answer {
        self.edit(&req.project, |file| {
            let bad_index = |index: u32| {
                self.refused(edit::EditError::BadIndex {
                    course: req.name.0.clone(),
                    index: index as usize,
                })
            };
            let leg = match (flag(req.from_start), req.after) {
                (true, None) => LegStart::Start,
                (false, Some(0)) => return Err(bad_index(0)),
                (false, Some(n)) => LegStart::After(n as usize - 1),
                _ => return Err(text(&self.lang, "mcp-error-leg-target", &[])),
            };
            let gaps: Vec<LegGap> = req
                .gaps
                .iter()
                .map(|g| LegGap {
                    from: g.from,
                    to: g.to,
                })
                .collect();
            edit::set_leg_gaps(&mut file.event, &req.name.0, leg, gaps).map_err(|e| match e {
                edit::EditError::BadIndex { .. } => bad_index(req.after.unwrap_or(0)),
                other => self.refused(other),
            })?;
            let course = file.event.courses.iter().find(|c| c.name == req.name.0);
            let stored = match (course, leg) {
                (Some(course), LegStart::Start) => course.start_leg_gaps.len(),
                (Some(course), LegStart::After(i)) => match &course.kind {
                    CourseKind::Individual { controls } => {
                        controls.get(i).map_or(0, |c| c.leg_gaps.len())
                    }
                    _ => 0,
                },
                _ => 0,
            };
            Ok(json!({ "name": req.name.0, "gaps": stored }))
        })
    }

    fn set_course_details_op(&self, req: SetCourseDetails) -> Answer {
        self.edit(&req.project, |file| {
            let climb = match (req.climb_m, flag(req.no_climb)) {
                (Some(c), _) => Some(Some(c)),
                (None, true) => Some(None),
                (None, false) => None,
            };
            let scale = match (req.print_scale, flag(req.no_print_scale)) {
                (Some(s), _) => Some(Some(s)),
                (None, true) => Some(None),
                (None, false) => None,
            };
            let title = self.value_or_clear(
                req.secondary_title,
                req.no_secondary_title,
                ("secondary_title", "no_secondary_title"),
            )?;
            let length = self.value_or_clear(
                req.length_override_m,
                req.no_length_override,
                ("length_override_m", "no_length_override"),
            )?;
            let load = self.value_or_clear(req.load, req.no_load, ("load", "no_load"))?;
            // Below 0 or above u32 is as far out of range as 0, which the library refuses
            // after the course checks.
            let first = req
                .first_control_number
                .map(|n| u32::try_from(n).unwrap_or(0));
            let change = edit::CourseDetails {
                classes: req.classes.map(name_list),
                climb_m: climb,
                planned_print_scale: scale,
                secondary_title: title,
                length_override_m: length,
                load,
                hide_from_reports: req.hide_from_reports,
                first_control_number: first,
            };
            if change == edit::CourseDetails::default() {
                return Err(text(&self.lang, "mcp-error-no-change", &[]));
            }
            edit::set_course_details(&mut file.event, &req.name.0, change)
                .map_err(|e| self.refused(e))?;
            let course = file.event.courses.iter().find(|c| c.name == req.name.0);
            let mut answer = course.map_or_else(|| json!({}), course_data_json);
            if let Some(course) = course {
                answer["classes"] = json!(course.classes);
                answer["climb_m"] = json!(course.climb_m);
                answer["print_scale"] = json!(course.planned_print_scale);
            }
            answer["name"] = json!(req.name.0);
            Ok(answer)
        })
    }

    /// A value and the switch that takes it back: at most one of the two.
    fn value_or_clear<T>(
        &self,
        value: Option<T>,
        clear: Option<bool>,
        (given, cleared): (&str, &str),
    ) -> Result<Option<Option<T>>, String> {
        match (value, flag(clear)) {
            (Some(_), true) => Err(text(
                &self.lang,
                "mcp-error-value-and-clear",
                &[
                    ("value", FluentValue::from(given.to_owned())),
                    ("clear", FluentValue::from(cleared.to_owned())),
                ],
            )),
            (Some(value), false) => Ok(Some(Some(value))),
            (None, true) => Ok(Some(None)),
            (None, false) => Ok(None),
        }
    }

    fn add_score_course_op(&self, req: AddScoreCourse) -> Answer {
        self.edit(&req.project, |file| {
            let limits = edit::add_score_course(
                &mut file.event,
                &req.name.0,
                &req.start.0,
                &req.finish.0,
                req.time_limit_min,
                req.penalty_per_min,
            )
            .map_err(|e| self.refused(e))?;
            Ok(limits_json(&req.name.0, &limits))
        })
    }

    fn set_score_controls_op(&self, req: SetScoreControls) -> Answer {
        self.edit(&req.project, |file| {
            let controls: Vec<edit::ScoreControlInput> = req
                .controls
                .into_iter()
                .map(|c| edit::ScoreControlInput {
                    code: ControlCode(c.code.0),
                    value: c.value,
                })
                .collect();
            if controls.iter().any(|c| c.code.0.is_empty()) {
                return Err(text(&self.lang, "mcp-error-score-code-empty", &[]));
            }
            let stored = edit::set_score_controls(&mut file.event, &req.name.0, &controls)
                .map_err(|e| self.refused(e))?;
            Ok(json!({
                "name": req.name.0,
                "controls": stored
                    .controls
                    .iter()
                    .map(|c| json!({ "code": c.code.0, "value": c.value }))
                    .collect::<Vec<_>>(),
                "penalty_per_min": stored.limits.penalty_per_min,
                "penalty_is_default": stored.limits.penalty_is_default,
            }))
        })
    }

    fn set_control_value_op(&self, req: SetControlValue) -> Answer {
        self.edit(&req.project, |file| {
            let code = ControlCode(req.code.0);
            edit::set_control_value(&mut file.event, &req.name.0, &code, req.value)
                .map_err(|e| self.refused(e))?;
            Ok(json!({ "name": req.name.0, "code": code.0, "value": req.value }))
        })
    }

    fn add_score_link_op(&self, req: ScoreLinkParams) -> Answer {
        self.edit(&req.project, |file| {
            let (a, b) = (ControlCode(req.a.0), ControlCode(req.b.0));
            edit::add_score_link(&mut file.event, &req.name.0, &a, &b)
                .map_err(|e| self.refused(e))?;
            Ok(link_answer(&file.event, &req.name.0, &a, &b))
        })
    }

    fn remove_score_link_op(&self, req: ScoreLinkParams) -> Answer {
        self.edit(&req.project, |file| {
            let (a, b) = (ControlCode(req.a.0), ControlCode(req.b.0));
            edit::remove_score_link(&mut file.event, &req.name.0, &a, &b)
                .map_err(|e| self.refused(e))?;
            Ok(link_answer(&file.event, &req.name.0, &a, &b))
        })
    }

    fn set_score_settings_op(&self, req: SetScoreSettings) -> Answer {
        self.edit(&req.project, |file| {
            let change = edit::ScoreSettingsChange {
                value_max: req.value_max,
                good_pace_s_per_km: req.good_pace_s_per_km,
                very_good_pace_s_per_km: req.very_good_pace_s_per_km,
                good_band_percent: req.good_band_percent.map(|b| (b[0], b[1])),
                very_good_band_percent: req.very_good_band_percent.map(|b| (b[0], b[1])),
                band_tolerance_percent: req.band_tolerance_percent,
                mix_hard_percent: req.mix_hard_percent,
                seed: req.seed,
                value1_min_m: req.value1_min_m,
                min_gap_m: req.min_gap_m,
                max_reach_m: if flag(req.auto_reach) {
                    Some(None)
                } else {
                    req.max_reach_m.map(Some)
                },
                high_value_gap_m: req.high_value_gap_m,
                dead_end_max_m: req.dead_end_max_m,
                start_finish_max_m: req.start_finish_max_m,
                map_margin_m: req.map_margin_m,
            };
            if flag(req.auto_reach) && req.max_reach_m.is_some() {
                return Err(text(
                    &self.lang,
                    "cli-parse-argument-conflict",
                    &[
                        ("arg", FluentValue::from("max_reach_m".to_owned())),
                        ("other", FluentValue::from("auto_reach".to_owned())),
                    ],
                ));
            }
            if change.is_empty() {
                return Err(text(&self.lang, "mcp-error-no-score-settings-change", &[]));
            }
            let settings =
                edit::set_score_settings(&mut file.event, &change).map_err(|e| self.refused(e))?;
            Ok(serde_json::to_value(settings).unwrap_or(Value::Null))
        })
    }

    fn set_score_course_details_op(&self, req: SetScoreCourseDetails) -> Answer {
        self.edit(&req.project, |file| {
            if req.penalty_per_min.is_some() && flag(req.no_penalty) {
                return Err(text(
                    &self.lang,
                    "cli-parse-argument-conflict",
                    &[
                        ("arg", FluentValue::from("penalty_per_min".to_owned())),
                        ("other", FluentValue::from("no_penalty".to_owned())),
                    ],
                ));
            }
            let penalty = match (req.penalty_per_min, flag(req.no_penalty)) {
                (Some(p), _) => edit::PenaltyChange::Set(p),
                (None, true) => edit::PenaltyChange::Default,
                (None, false) => edit::PenaltyChange::Keep,
            };
            let column = match req.score_column.as_deref() {
                None => None,
                Some(word) => Some(
                    freemapper_courseplan_model::ScoreColumn::parse(word).ok_or_else(|| {
                        text(
                            &self.lang,
                            "mcp-error-bad-score-column",
                            &[("value", FluentValue::from(word.to_owned()))],
                        )
                    })?,
                ),
            };
            if req.time_limit_min.is_none()
                && penalty == edit::PenaltyChange::Keep
                && column.is_none()
            {
                return Err(text(&self.lang, "mcp-error-no-score-course-change", &[]));
            }
            let limits = edit::set_score_course_details(
                &mut file.event,
                &req.name.0,
                req.time_limit_min,
                penalty,
                column,
            )
            .map_err(|e| self.refused(e))?;
            Ok(limits_json(&req.name.0, &limits))
        })
    }

    fn place_numbers_op(&self, req: PlaceNumbers) -> Answer {
        self.edit(&req.project, |file| {
            let doc = self.read_map(file)?;
            // The course must exist first; an unknown name keeps the not-found error of the edit.
            let gaps = match file.event.courses.iter().find(|c| c.name == req.name.0) {
                Some(course) => {
                    let rules = self.rule_set(&file.event)?;
                    numbers::gap_range(
                        &rules,
                        map_kind_for_file(&doc, &file.map_path()),
                        file.event.event.discipline,
                        print_scale_of(course, doc.georef.scale_denominator),
                    )
                }
                None => numbers::GapRange::DEFAULT,
            };
            let kind = map_kind_for_file(&doc, &file.map_path());
            let placed = numbers::place_numbers(
                &mut file.event,
                &req.name.0,
                &MapIndex::from_document(&doc),
                doc.georef.scale_denominator,
                kind,
                gaps,
                flag(req.overwrite),
            )
            .map_err(|e| self.refused(e))?;
            Ok(json!({ "name": req.name.0, "placed": placed }))
        })
    }

    fn set_course_number_op(&self, req: SetCourseNumber) -> Answer {
        self.edit(&req.project, |file| {
            let number = self.number_arg(req.direction, req.gap_mm, req.clear)?;
            // The assistant counts from 1 as on the map; the library counts from 0.
            let bad_index = || {
                self.refused(edit::EditError::BadIndex {
                    course: req.name.0.clone(),
                    index: req.after as usize,
                })
            };
            if req.after == 0 {
                return Err(bad_index());
            }
            edit::set_course_number(
                &mut file.event,
                &req.name.0,
                req.after as usize - 1,
                number.clone(),
            )
            .map_err(|e| match e {
                edit::EditError::BadIndex { .. } => bad_index(),
                other => self.refused(other),
            })?;
            Ok(json!({ "name": req.name.0, "after": req.after, "number": placement(&number) }))
        })
    }

    fn map_features_near_op(&self, req: FeaturesNear) -> Answer {
        let file = self.load(&req.project)?;
        let doc = self.read_map(&file)?;
        let index = MapIndex::from_document(&doc);
        Ok(features_near_json(
            &index,
            MapPoint { x: req.x, y: req.y },
            req.radius_mm,
            req.limit,
        ))
    }

    fn map_extent_op(&self, req: ProjectOnly) -> Answer {
        {
            let file = self.load(&req.project)?;
            let doc = self.read_map(&file)?;
            Ok(json!({
                "extent": extent_json(MapIndex::from_document(&doc).extent()),
                "scale": doc.georef.scale_denominator,
                "map_kind": map_kind_for_file(&doc, &file.map_path()).name(),
            }))
        }
    }

    fn check_op(&self, req: CheckCourses) -> Answer {
        {
            let file = self.load(&req.project)?;
            let rules = self.rule_set(&file.event)?;
            let doc = self.read_map(&file)?;
            let report = check_event_as(
                &file.event,
                &doc,
                map_kind_for_file(&doc, &file.map_path()),
                &rules,
            );
            let mut answer = report_json(&rules, &file.event, &report, &self.lang);
            if !flag(req.all) {
                short_check(&mut answer);
            }
            add_print_notes(&mut answer, &file, doc.georef.scale_denominator, &self.lang);
            Ok(answer)
        }
    }

    /// Prints through the installed freemapper-print. A run that print ends with exit 1 or 2 is an
    /// error result, but it names the PDFs that were written before and print's own text.
    fn print_courses_op(&self, req: PrintCourses) -> Answer {
        let project = resolve_project(&self.lang, &req.project)?;
        self.print_project(
            &project,
            req.course.map(|n| n.0),
            req.reset_layout.unwrap_or(false),
            req.yes.unwrap_or(false),
            req.open.unwrap_or(false),
        )
    }

    /// Prints `project` through freemapper-print: the body of `print_courses` and of `init_event` with `print`.
    fn print_project(
        &self,
        project: &Path,
        course: Option<String>,
        reset_layout: bool,
        yes: bool,
        open: bool,
    ) -> Answer {
        let program =
            crate::print::locate::find_program(None).map_err(|e| e.message(&self.lang))?;
        let worded = |e: crate::print::PrintError| {
            e.message_with(
                &self.lang,
                |e| project_error(&self.lang, e),
                |p, e| map_error(&self.lang, p, e),
            )
        };
        let report = crate::print::run(&crate::print::PrintOptions {
            project: project.to_path_buf(),
            course,
            program,
            lang: self.lang.clone(),
            reset_layout,
            yes,
        })
        .map_err(worded)?;
        if open && !report.pdfs.is_empty() {
            crate::print_cmd::open_folder(&report.print_dir.join("out"));
        }
        print_answer(&self.lang, &report)
    }

    fn export_iof_xml_op(&self, req: ExportIofXml) -> Answer {
        {
            let project = resolve_project(&self.lang, &req.project)?;
            let target = resolve_xml(&self.lang, &req.path)?;
            let report = crate::export_cmd::export_iof_xml_file(
                &project,
                &target,
                &crate::export_cmd::now_iso(),
            )
            .map_err(|e| {
                e.message(
                    &self.lang,
                    |e| project_error(&self.lang, e),
                    |p, e| map_error(&self.lang, p, e),
                )
            })?;
            Ok(export_iof_xml_json(&target, &report))
        }
    }

    fn export_score_csv_op(&self, req: ExportScore) -> Answer {
        self.export_score_op(req, crate::export_cmd::ScoreFile::Csv)
    }

    fn export_score_sheet_op(&self, req: ExportScore) -> Answer {
        self.export_score_op(req, crate::export_cmd::ScoreFile::Sheet)
    }

    fn export_score_op(&self, req: ExportScore, kind: crate::export_cmd::ScoreFile) -> Answer {
        let project = resolve_project(&self.lang, &req.project)?;
        let (extension, refusal) = match kind {
            crate::export_cmd::ScoreFile::Csv => ("csv", "mcp-error-not-csv"),
            crate::export_cmd::ScoreFile::Sheet => ("md", "mcp-error-not-md"),
        };
        let target = resolve_kind(&self.lang, &req.path, &[extension], refusal)?;
        let course = req.course.0.clone();
        let controls =
            crate::export_cmd::export_score_file(&project, &target, &course, kind, &self.lang)
                .map_err(|e| {
                    e.message(
                        &self.lang,
                        |e| project_error(&self.lang, e),
                        |p, e| map_error(&self.lang, p, e),
                    )
                })?;
        Ok(export_score_json(&target, &course, controls))
    }

    fn export_ppen_op(&self, req: ExportPpen) -> Answer {
        {
            let project = resolve_project(&self.lang, &req.project)?;
            let target = resolve_ppen(&self.lang, &req.path)?;
            let report =
                crate::export_cmd::export_ppen_file(&project, &target, flag(req.new), &self.lang)
                    .map_err(|e| {
                    e.message(
                        &self.lang,
                        |e| project_error(&self.lang, e),
                        |p, e| map_error(&self.lang, p, e),
                    )
                })?;
            Ok(export_ppen_json(&target, &report, &self.lang))
        }
    }

    fn import_ppen_op(&self, req: ImportPpen) -> Answer {
        {
            let project = resolve_project(&self.lang, &req.project)?;
            let ppen = resolve_ppen(&self.lang, &req.path)?;
            let report = crate::import_cmd::import_ppen_file(&project, &ppen, flag(req.replace))
                .map_err(|e| {
                    e.message(
                        &self.lang,
                        |e| project_error(&self.lang, e),
                        |p, e| map_error(&self.lang, p, e),
                    )
                })?;
            Ok(import_json(&report, &self.lang))
        }
    }

    fn sync_ppen_op(&self, req: SyncPpen) -> Answer {
        {
            let project = self.sync_project(&req.project)?;
            let take: Vec<Take> = req
                .take
                .map(|side| Take::All(side.into()))
                .into_iter()
                .collect();
            let outcome =
                sync_file(&project, flag(req.dry_run), &take).map_err(|e| self.sync_failed(e))?;
            Ok(sync_json(&outcome, &self.lang))
        }
    }

    fn resolve_sync_conflict_op(&self, req: ResolveSyncConflict) -> Answer {
        {
            let project = self.sync_project(&req.project)?;
            store_decision(&project, &req.key, req.take.into()).map_err(|e| self.sync_failed(e))?;
            let outcome = sync_file(&project, true, &[]).map_err(|e| self.sync_failed(e))?;
            Ok(sync_json(&outcome, &self.lang))
        }
    }

    fn accept_finding_op(&self, req: AcceptFinding) -> Answer {
        self.edit(&req.project, |file| {
            let rules = self.rule_set(&file.event)?;
            let finding = named_finding(req.rule, req.controls, req.legs, req.course, req.note);
            // The stored entry carries the leg ends `accept_finding` took from the course.
            let (done, stored) = edit::accept_finding(&mut file.event, &rules, finding)
                .map_err(|e| self.refused(e))?;
            let mut value = accepted_json(&stored);
            value["replaced"] = json!(done == Accepted::NoteReplaced);
            Ok(value)
        })
    }

    fn remove_accepted_finding_op(&self, req: RemoveAcceptedFinding) -> Answer {
        self.edit(&req.project, |file| {
            let finding =
                named_finding(req.rule, req.controls, req.legs, req.course, String::new());
            let removed = edit::remove_accepted_finding(&mut file.event, &finding.key())
                .map_err(|e| self.refused(e))?;
            Ok(json!({
                "rule": finding.rule,
                "removed": removed.iter().map(accepted_json).collect::<Vec<_>>(),
            }))
        })
    }

    fn set_rule_profile_op(&self, req: SetRuleProfile) -> Answer {
        self.edit(&req.project, |file| {
            let overlays = name_list(req.overlays.unwrap_or_default());
            let set = edit::set_rule_profile(&mut file.event, &req.base.0, &overlays)
                .map_err(|e| self.refused(e))?;
            Ok(json!({
                "rule_profile": set.base,
                "rule_overlays": set.overlays,
                "rules": set.rules.len(),
            }))
        })
    }

    fn set_event_details_op(&self, req: SetEventDetails) -> Answer {
        let (no_date, no_organizer) = (flag(req.no_date), flag(req.no_organizer));
        let none_given = req.date.is_none() && req.organizer.is_none() && !no_date && !no_organizer;
        if none_given
            || (req.date.is_some() && no_date)
            || (req.organizer.is_some() && no_organizer)
        {
            return Err(text(&self.lang, "mcp-error-event-details-choice", &[]));
        }
        self.edit(&req.project, |file| {
            if req.date.is_some() || no_date {
                edit::set_event_date(&mut file.event, req.date.as_deref())
                    .map_err(|e| self.refused(e))?;
            }
            if req.organizer.is_some() || no_organizer {
                edit::set_organizer(&mut file.event, req.organizer.as_deref())
                    .map_err(|e| self.refused(e))?;
            }
            Ok(json!({
                "date": file.event.event.date.as_ref().map(ToString::to_string),
                "organizer": file.event.event.organizer,
            }))
        })
    }

    fn set_start_window_op(&self, req: SetStartWindow) -> Answer {
        self.edit(&req.project, |file| {
            match (req.minutes, flag(req.no_start_window)) {
                (Some(minutes), false) => {
                    edit::set_start_window(&mut file.event, minutes)
                        .map_err(|e| self.refused(e))?;
                    Ok(json!({ "start_window_min": minutes }))
                }
                (None, true) => {
                    edit::clear_start_window(&mut file.event).map_err(|e| self.refused(e))?;
                    Ok(json!({ "start_window_min": Value::Null }))
                }
                _ => Err(text(&self.lang, "mcp-error-start-window-choice", &[])),
            }
        })
    }

    fn transform_event_op(&self, req: TransformEvent) -> Answer {
        let dry_run = flag(req.dry_run);
        let run = |file: &mut ProjectFile| {
            let extent = self.extent(file)?;
            let t = freemapper_courseplan::event_transform::EventTransform {
                dx: req.dx.unwrap_or(0.0),
                dy: req.dy.unwrap_or(0.0),
                scale: req.scale.unwrap_or(1.0),
                rotate_deg: req.rotate_deg.unwrap_or(0.0),
                pivot: req.pivot.map(Point::map_point),
            };
            let summary = freemapper_courseplan::event_transform::transform_event(
                &mut file.event,
                extent,
                &t,
            )
            .map_err(|e| self.refused(e))?;
            Ok(json!({
                "dry_run": dry_run,
                "controls": summary.controls,
                "specials": summary.specials,
                "extent": extent_json(summary.extent),
            }))
        };
        self.edit_or_preview(&req.project, dry_run, run)
    }

    fn set_event_map_op(&self, req: SetEventMap) -> Answer {
        let map = resolve_map(&self.lang, &req.map)?;
        self.edit(&req.project, |file| {
            use freemapper_courseplan::event_map::{MapInfo, set_event_map};
            let info = |doc: &MapDocument| MapInfo {
                scale_denominator: doc.georef.scale_denominator,
                extent: MapIndex::from_document(doc).extent(),
            };
            let old = info(&self.read_map(file)?);
            let new_doc = read_map_file(&map).map_err(|e| map_error(&self.lang, &map, e))?;
            freemapper_courseplan::init::check_forest_support(&new_doc, &map)
                .map_err(|e| init_error(&self.lang, e))?;
            let stored = freemapper_courseplan::init::link_from_project(&file.path, &map)
                .unwrap_or_else(|| map.clone());
            set_event_map(&mut file.event, &old, &info(&new_doc), stored.clone())
                .map_err(|e| self.refused(e))?;
            Ok(json!({ "map": stored.display().to_string() }))
        })
    }

    fn init_event_op(&self, req: InitEvent) -> Answer {
        let map = resolve_map(&self.lang, &req.map)?;
        let project = match &req.project {
            Some(p) => resolve_project(&self.lang, p)?,
            None => crate::default_project_path(&map),
        };
        let mut answer = match &req.ppen {
            None => {
                let created = init_project(&map, &project, req.title.clone())
                    .map_err(|e| init_error(&self.lang, e))?;
                json!({ "project": created.path.display().to_string() })
            }
            Some(ppen) => {
                let ppen = resolve_ppen(&self.lang, ppen)?;
                let (created, report) =
                    crate::import_cmd::init_from_ppen(&map, &project, req.title.clone(), &ppen)
                        .map_err(|e| {
                            e.message(
                                &self.lang,
                                |e| project_error(&self.lang, e),
                                |p, e| map_error(&self.lang, p, e),
                            )
                        })?;
                let mut answer = import_json(&report, &self.lang);
                answer["project"] = json!(created.path.display().to_string());
                answer
            }
        };
        if flag(req.print) {
            let path = PathBuf::from(answer["project"].as_str().unwrap_or_default());
            // An event without a printable course is no failure: `print` is null and the project stays.
            answer["print"] = if crate::print_cmd::has_printable_course(&path) {
                self.print_project(&path, None, false, false, flag(req.open))?
            } else {
                Value::Null
            };
        }
        Ok(answer)
    }
}

/// Tools the browser editor may run as operations: they edit the project and take only plain
/// arguments besides the project.
pub(crate) const EDITOR_TOOLS: &[&str] = &[
    "move_special",
    "order_special",
    "rotate_special",
    "stretch_special",
    "set_circle_gaps",
    "set_leg_gaps",
    "add_control",
    "move_control",
    "remove_control",
    "set_control_code",
    "remove_unused_controls",
    "renumber_controls",
    "describe_control",
    "describe_special",
    "set_control_number",
    "add_special",
    "remove_special",
    "set_special_courses",
    "set_special_text",
    "set_control_text",
    "set_special_text_lines",
    "set_punch_pattern",
    "set_punch_card",
    "set_appearance",
    "set_visit_text",
    "set_description_settings",
    "set_symbol_text",
    "set_text_style",
    "set_line_appearance",
    "add_class",
    "set_class",
    "remove_class",
    "add_course",
    "remove_course",
    "rename_course",
    "duplicate_course",
    "set_course_controls",
    "set_leg",
    "set_map_exchange",
    "set_map_issue",
    "set_course_details",
    "add_score_course",
    "set_score_controls",
    "set_control_value",
    "add_score_link",
    "remove_score_link",
    "set_score_settings",
    "set_score_course_details",
    "reject_site",
    "unreject_site",
    "score_draft",
    "place_numbers",
    "set_course_number",
    "accept_finding",
    "remove_accepted_finding",
    "set_rule_profile",
    "set_start_window",
    "transform_event",
    "set_event_details",
    "resolve_sync_conflict",
];

/// The names of all MCP tools, sorted (for the parity tests).
#[cfg(test)]
pub(crate) fn tool_names() -> Vec<String> {
    let lang = freemapper_courseplan::text::available()
        .into_iter()
        .next()
        .expect("a language");
    let mut names: Vec<String> = CoursePlanServer::new(lang)
        .tool_router
        .list_all()
        .iter()
        .map(|t| t.name.to_string())
        .collect();
    names.sort();
    names
}

/// Operations only the editor runs: they are no MCP tools and no CLI commands (ADR 0069).
pub(crate) const EDITOR_ONLY: &[&str] = &["score_apply_draft", "move_specials", "remove_specials"];

/// The report tools by the name the editor's dialog asks for (`GET api/report/{kind}`).
pub(crate) const EDITOR_REPORTS: [(&str, &str); 4] = [
    ("courses", "report_courses"),
    ("cross-reference", "report_cross_reference"),
    ("leg-lengths", "report_leg_lengths"),
    ("load", "report_load"),
];

/// Tools the editor does not run as operations: they take file paths, or they are reads served
/// by dedicated routes. A new MCP tool must join one of the two lists, or [`EDITOR_REPORTS`] (a test
/// enforces it).
///
/// `set_control_value` is in [`EDITOR_TOOLS`] for the dispatch but has no control in the page on purpose: it is a
/// repair tool, because the value of a score control follows its code; to change a value, the page changes the code.
///
/// `set_event_map` is not in the editor: it takes a file path, which a browser page cannot give, and the person rarely
/// changes the map (ADR 0128).
#[cfg(test)]
pub(crate) const EDITOR_EXCLUDED: &[&str] = &[
    "check_update",
    "install_update",
    "init_event",
    "print_courses",
    "export_iof_xml",
    "export_score_csv",
    "export_score_sheet",
    "export_ppen",
    "import_ppen",
    "sync_ppen",
    "event_info",
    "list_controls",
    "list_courses",
    "list_specials",
    "list_classes",
    "map_features_near",
    "map_extent",
    "score_suggest",
    "score_length",
    "check",
    "set_event_map",
    // The editor draws forks in step 2c (ADR 0139); until then the four fork tools are for CLI and MCP.
    "add_fork",
    "add_loop",
    "set_branch",
    "remove_split",
];

thread_local! {
    /// Set when a project file could not be read or written; `call_json` turns it into [`OpError::Io`].
    static IO_FAILED: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}

/// Why `call_json` did not run a tool.
#[derive(Debug, PartialEq)]
pub(crate) enum OpError {
    UnknownTool,
    BadArgs(String),
    /// The project file could not be read or written: a problem of the machine, not of the request.
    /// The text names the file and is for the person at the command line.
    Io(String),
    /// The tool refused; the text is the redacted message the MCP tool returns.
    Refused(String),
}

impl CoursePlanServer {
    /// Runs one tool by name on `project` with JSON arguments, as the MCP tool would. `args`
    /// must not carry `project`; unknown fields are refused by the tool's parameter type.
    pub(crate) fn call_json(
        &self,
        project: &std::path::Path,
        tool: &str,
        args: Value,
    ) -> Result<Value, OpError> {
        let Value::Object(mut map) = args else {
            return Err(OpError::BadArgs("arguments must be an object".to_owned()));
        };
        if map.contains_key("project") {
            return Err(OpError::BadArgs(
                "arguments must not carry `project`".to_owned(),
            ));
        }
        map.insert(
            "project".to_owned(),
            Value::String(project.to_string_lossy().into_owned()),
        );
        macro_rules! run {
            ($ty:ty, $op:ident) => {{
                let req: $ty = serde_json::from_value(Value::Object(map))
                    .map_err(|e| OpError::BadArgs(e.to_string()))?;
                IO_FAILED.take();
                self.$op(req).map_err(|message| match IO_FAILED.take() {
                    Some(failure) => OpError::Io(failure),
                    None => OpError::Refused(message),
                })
            }};
        }
        match tool {
            "event_info" => run!(ProjectOnly, event_info_op),
            "list_controls" => run!(ProjectOnly, list_controls_op),
            "list_courses" => run!(ProjectOnly, list_courses_op),
            "list_specials" => run!(ProjectOnly, list_specials_op),
            "list_classes" => run!(ProjectOnly, list_classes_op),
            "report_courses" => run!(ProjectOnly, report_courses_op),
            "report_cross_reference" => run!(ProjectOnly, report_cross_reference_op),
            "report_leg_lengths" => run!(ProjectOnly, report_leg_lengths_op),
            "report_load" => run!(ProjectOnly, report_load_op),
            "add_control" => run!(AddControl, add_control_op),
            "move_control" => run!(MoveControl, move_control_op),
            "remove_control" => run!(ControlRef, remove_control_op),
            "set_control_code" => run!(SetControlCode, set_control_code_op),
            "remove_unused_controls" => run!(RemoveUnusedControls, remove_unused_controls_op),
            "renumber_controls" => run!(RenumberControls, renumber_controls_op),
            "rename_course" => run!(RenameCourse, rename_course_op),
            "duplicate_course" => run!(DuplicateCourse, duplicate_course_op),
            "describe_control" => run!(DescribeControl, describe_control_op),
            "describe_special" => run!(DescribeSpecial, describe_special_op),
            "set_control_number" => run!(SetControlNumber, set_control_number_op),
            "add_special" => run!(AddSpecial, add_special_op),
            "remove_special" => run!(RemoveSpecial, remove_special_op),
            "set_special_courses" => run!(SetSpecialCourses, set_special_courses_op),
            "set_special_text" => run!(SetSpecialText, set_special_text_op),
            "set_control_text" => run!(SetControlText, set_control_text_op),
            "set_special_text_lines" => run!(SetSpecialTextLines, set_special_text_lines_op),
            "set_punch_pattern" => run!(SetPunchPattern, set_punch_pattern_op),
            "set_punch_card" => run!(SetPunchCard, set_punch_card_op),
            "set_appearance" => run!(SetAppearance, set_appearance_op),
            "set_visit_text" => run!(SetVisitText, set_visit_text_op),
            "set_description_settings" => {
                run!(SetDescriptionSettings, set_description_settings_op)
            }
            "set_symbol_text" => run!(SetSymbolText, set_symbol_text_op),
            "set_text_style" => run!(SetTextStyle, set_text_style_op),
            "set_line_appearance" => run!(SetLineAppearance, set_line_appearance_op),
            "move_special" => run!(MoveSpecial, move_special_op),
            "order_special" => run!(OrderSpecial, order_special_op),
            "move_specials" => run!(MoveSpecials, move_specials_op),
            "remove_specials" => run!(RemoveSpecials, remove_specials_op),
            "rotate_special" => run!(RotateSpecial, rotate_special_op),
            "stretch_special" => run!(StretchSpecial, stretch_special_op),
            "add_class" => run!(AddClass, add_class_op),
            "set_class" => run!(SetClass, set_class_op),
            "remove_class" => run!(RemoveClass, remove_class_op),
            "add_course" => run!(AddCourse, add_course_op),
            "remove_course" => run!(CourseRef, remove_course_op),
            "set_course_controls" => run!(SetCourseControls, set_course_controls_op),
            "set_leg" => run!(SetLeg, set_leg_op),
            "set_map_exchange" => run!(SetMapExchange, set_map_exchange_op),
            "set_map_issue" => run!(SetMapIssue, set_map_issue_op),
            "add_fork" => run!(AddFork, add_fork_op),
            "add_loop" => run!(AddLoop, add_loop_op),
            "set_branch" => run!(SetBranch, set_branch_op),
            "remove_split" => run!(RemoveSplit, remove_split_op),
            "set_circle_gaps" => run!(SetCircleGaps, set_circle_gaps_op),
            "set_leg_gaps" => run!(SetLegGaps, set_leg_gaps_op),
            "set_course_details" => run!(SetCourseDetails, set_course_details_op),
            "add_score_course" => run!(AddScoreCourse, add_score_course_op),
            "set_score_controls" => run!(SetScoreControls, set_score_controls_op),
            "set_control_value" => run!(SetControlValue, set_control_value_op),
            "add_score_link" => run!(ScoreLinkParams, add_score_link_op),
            "remove_score_link" => run!(ScoreLinkParams, remove_score_link_op),
            "reject_site" => run!(SitePosition, reject_site_op),
            "unreject_site" => run!(SitePosition, unreject_site_op),
            "set_score_settings" => run!(SetScoreSettings, set_score_settings_op),
            "set_score_course_details" => run!(SetScoreCourseDetails, set_score_course_details_op),
            "place_numbers" => run!(PlaceNumbers, place_numbers_op),
            "set_course_number" => run!(SetCourseNumber, set_course_number_op),
            "score_suggest" => run!(ScoreSuggest, score_suggest_op),
            "score_draft" => run!(ScoreDraft, score_draft_op),
            "score_apply_draft" => run!(ScoreApplyDraft, score_apply_draft_op),
            "score_length" => run!(CourseRef, score_length_op),
            "map_features_near" => run!(FeaturesNear, map_features_near_op),
            "map_extent" => run!(ProjectOnly, map_extent_op),
            "check" => run!(CheckCourses, check_op),
            "export_iof_xml" => run!(ExportIofXml, export_iof_xml_op),
            "export_score_csv" => run!(ExportScore, export_score_csv_op),
            "export_score_sheet" => run!(ExportScore, export_score_sheet_op),
            "export_ppen" => run!(ExportPpen, export_ppen_op),
            "import_ppen" => run!(ImportPpen, import_ppen_op),
            "sync_ppen" => run!(SyncPpen, sync_ppen_op),
            "resolve_sync_conflict" => run!(ResolveSyncConflict, resolve_sync_conflict_op),
            "accept_finding" => run!(AcceptFinding, accept_finding_op),
            "remove_accepted_finding" => run!(RemoveAcceptedFinding, remove_accepted_finding_op),
            "set_rule_profile" => run!(SetRuleProfile, set_rule_profile_op),
            "set_start_window" => run!(SetStartWindow, set_start_window_op),
            "transform_event" => run!(TransformEvent, transform_event_op),
            "set_event_map" => run!(SetEventMap, set_event_map_op),
            "set_event_details" => run!(SetEventDetails, set_event_details_op),
            "init_event" => run!(InitEvent, init_event_op),
            _ => Err(OpError::UnknownTool),
        }
    }
}

/// The map objects within `radius_mm` of `at`, nearest first: the answer of `map_features_near`, which the
/// editor's `api/map/near` serves from its cached index (ADR 0047).
pub(crate) fn features_near_json(
    index: &MapIndex,
    at: MapPoint,
    radius_mm: f64,
    limit: Option<u32>,
) -> Value {
    let limit = limit
        .map_or(LIMIT_DEFAULT, |l| l as usize)
        .clamp(1, LIMIT_MAX);
    let near = index.features_near(at, radius_mm);
    let total = near.len();
    let features: Vec<Value> = near
        .into_iter()
        .take(limit)
        .map(|(f, distance)| {
            json!({
                "symbol_code": f.symbol_code,
                "kind": match f.geometry {
                    FeatureGeometry::Point(_) => "point",
                    FeatureGeometry::Line(_) => "line",
                    FeatureGeometry::Area(_) => "area",
                },
                "distance_mm": round(distance, 2),
                "part": f.part,
            })
        })
        .collect();
    json!({ "features": features, "total": total })
}

fn extent_json(extent: Option<(MapPoint, MapPoint)>) -> Value {
    match extent {
        Some((min, max)) => json!({ "min": pt(&min), "max": pt(&max) }),
        None => Value::Null,
    }
}

/// Sets the catalog description on every property of a tool's input schema, including the
/// properties of types it refers to (`Point`). A parameter has its own text under
/// `mcp-param-<tool>-<name>`, else the shared one under `mcp-param-<name>`.
fn localize_schema(schema: &mut Value, lang: &Lang, tool: &str) {
    match schema {
        Value::Object(map) => {
            if let Some(Value::Object(properties)) = map.get_mut("properties") {
                for (name, property) in properties.iter_mut() {
                    let name = name.replace('_', "-");
                    let own = text(lang, &format!("mcp-param-{tool}-{name}"), &[]);
                    let shared = text(lang, &format!("mcp-param-{name}"), &[]);
                    let description = if !own.starts_with("mcp-param-") {
                        own
                    } else if !shared.starts_with("mcp-param-") {
                        shared
                    } else {
                        continue;
                    };
                    if let Value::Object(property) = property {
                        property.insert("description".to_owned(), Value::String(description));
                    }
                }
            }
            map.values_mut()
                .for_each(|v| localize_schema(v, lang, tool));
        }
        Value::Array(items) => items
            .iter_mut()
            .for_each(|v| localize_schema(v, lang, tool)),
        _ => {}
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for CoursePlanServer {
    /// The router's call, plus the note about a newer version on the one result that carries it.
    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, McpError> {
        let update_tool = matches!(request.name.as_ref(), "check_update" | "install_update");
        if update_tool {
            self.update_note().hold();
        }
        let response = self
            .tool_router
            .call(ToolCallContext::new(self, request, context))
            .await;
        if update_tool {
            let failed = match &response {
                Ok(CallToolResponse::Complete(result)) => result.is_error == Some(true),
                Ok(_) => false,
                Err(_) => true,
            };
            self.update_note().release(failed);
        }
        let mut response = response?;
        if !update_tool
            && let CallToolResponse::Complete(result) = &mut response
            && let Some(note) = self.update_note().take()
        {
            result.content.push(ContentBlock::text(note));
        }
        Ok(response)
    }

    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new(
                "freemapper-courseplan",
                env!("CARGO_PKG_VERSION"),
            ))
            .with_instructions(text(&self.lang, "mcp-instructions", &[]))
    }
}

/// Serves MCP on stdin and stdout until the client disconnects. The current-thread runtime is
/// part of the single-flight rule described at `CoursePlanServer::edit`.
pub fn run(lang: Lang) -> Result<(), String> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| e.to_string())?;
    runtime.block_on(async {
        let server = CoursePlanServer::new(lang);
        server.start_update_check();
        let service = server
            .serve(rmcp::transport::stdio())
            .await
            .map_err(|e| e.to_string())?;
        service.waiting().await.map_err(|e| e.to_string())?;
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use freemapper_courseplan::check::{LegEnd, LegSpan};
    use freemapper_courseplan::text::available;

    fn test_project(dir: &std::path::Path) -> std::path::PathBuf {
        use freemapper_courseplan_model::{EventMeta, FORMAT_VERSION, Sources};
        std::fs::copy(
            concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../tests/fixtures/maps/forest-sample.omap"
            ),
            dir.join("map.omap"),
        )
        .unwrap();
        let path = dir.join("event.courseplan.toml");
        let event = Event {
            punch_card: None,
            appearance: None,
            format: FORMAT_VERSION,
            event: EventMeta {
                title: "T".to_owned(),
                date: None,
                organizer: None,
                discipline: Default::default(),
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
            classes: vec![],
            controls: vec![],
            specials: vec![],
            courses: vec![],
            accepted_findings: vec![],
            sync: None,
            score: None,
            rejected_sites: Vec::new(),
            descriptions: None,
        };
        ProjectFile::create(&path, event).unwrap();
        path
    }

    fn server() -> CoursePlanServer {
        CoursePlanServer::new(available().into_iter().next().unwrap())
    }

    /// A position inside the map.
    fn inside(server: &CoursePlanServer, project: &std::path::Path) -> Value {
        let info = server
            .map_extent_op(ProjectOnly {
                project: project.display().to_string(),
            })
            .unwrap();
        let (min, max) = (&info["extent"]["min"], &info["extent"]["max"]);
        json!({
            "x": (min["x"].as_f64().unwrap() + max["x"].as_f64().unwrap()) / 2.0,
            "y": (min["y"].as_f64().unwrap() + max["y"].as_f64().unwrap()) / 2.0,
        })
    }

    #[test]
    fn every_tool_is_editor_or_excluded() {
        let server = server();
        let mut router: Vec<String> = server
            .tool_router
            .list_all()
            .iter()
            .map(|t| t.name.to_string())
            .collect();
        router.sort();
        let mut listed: Vec<String> = EDITOR_TOOLS
            .iter()
            .chain(EDITOR_EXCLUDED)
            .copied()
            .chain(EDITOR_REPORTS.iter().map(|(_, tool)| *tool))
            .map(str::to_owned)
            .collect();
        listed.sort();
        let before = listed.len();
        listed.dedup();
        assert_eq!(before, listed.len(), "a tool is in both lists or twice");
        assert_eq!(router, listed);
    }

    #[test]
    fn call_json_matches_the_tool() {
        let server = server();
        let (a, b) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let (pa, pb) = (test_project(a.path()), test_project(b.path()));
        let at = inside(&server, &pa);
        let via_json = server
            .call_json(&pa, "add_control", json!({ "at": at }))
            .unwrap();
        let runtime = tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap();
        let result = runtime
            .block_on(server.add_control(Parameters(AddControl {
                project: pb.display().to_string(),
                at: serde_json::from_value(at).unwrap(),
                code: None,
                crossing_point: None,
            })))
            .unwrap();
        assert_eq!(result.is_error, Some(false));
        let text = result.content[0].as_text().unwrap().text.clone();
        let mut via_tool: Value = serde_json::from_str(&text).unwrap();
        via_tool.as_object_mut().unwrap().remove("ok");
        assert_eq!(via_json, via_tool);
        assert_eq!(
            std::fs::read_to_string(&pa).unwrap(),
            std::fs::read_to_string(&pb).unwrap()
        );
    }

    #[test]
    fn call_json_refuses_project_in_args() {
        let server = server();
        let dir = tempfile::tempdir().unwrap();
        let path = test_project(dir.path());
        let at = inside(&server, &path);
        let result = server.call_json(&path, "add_control", json!({ "at": at, "project": "x" }));
        assert!(matches!(result, Err(OpError::BadArgs(_))), "{result:?}");
    }

    #[test]
    fn call_json_refuses_unknown_field() {
        let server = server();
        let dir = tempfile::tempdir().unwrap();
        let path = test_project(dir.path());
        let at = inside(&server, &path);
        let result = server.call_json(&path, "add_control", json!({ "at": at, "nope": 1 }));
        assert!(matches!(result, Err(OpError::BadArgs(_))), "{result:?}");
        let result = server.call_json(&path, "no_such_tool", json!({}));
        assert_eq!(result, Err(OpError::UnknownTool));
    }

    #[test]
    fn call_json_reports_a_refused_edit_and_keeps_the_file() {
        let server = server();
        let dir = tempfile::tempdir().unwrap();
        let path = test_project(dir.path());
        let before = std::fs::read_to_string(&path).unwrap();
        let result = server.call_json(
            &path,
            "add_control",
            json!({ "at": { "x": 1.0e9, "y": 1.0e9 } }),
        );
        assert!(matches!(result, Err(OpError::Refused(_))), "{result:?}");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), before);
    }

    #[test]
    fn a_finding_at_two_legs_names_both_positions() {
        let span = |after, from: LegEnd, to: &str| LegSpan {
            after,
            from,
            to: LegEnd::Control(to.to_owned()),
        };
        let legs = Location::Legs {
            course: "A".to_owned(),
            legs: vec![
                span(0, LegEnd::Start("S1".to_owned()), "31"),
                span(4, LegEnd::Control("34".to_owned()), "35"),
            ],
        };
        assert_eq!(
            location_json(&legs),
            json!({
                "kind": "legs",
                "course": "A",
                "afters": [0, 4],
                "legs": [
                    { "after": 0, "from": "S1", "to": "31" },
                    { "after": 4, "from": "34", "to": "35" },
                ],
            })
        );
    }

    #[test]
    fn check_json_has_machine_fields_and_localized_texts() {
        use freemapper_courseplan::check::{SKIP_CLIMB_MISSING, SKIP_PRINT_SCALE, Skipped};
        use freemapper_courseplan::rules::Severity;
        let rules = load_rule_set("wkb-2026", &[]).unwrap();
        let finding = Finding {
            rule: "wkb2026.distance.min".to_owned(),
            profile: "wkb-2026".to_owned(),
            severity: Severity::Error,
            location: Location::Leg {
                course: "A".to_owned(),
                leg: LegSpan {
                    after: 3,
                    from: LegEnd::Control("33".to_owned()),
                    to: LegEnd::Control("34".to_owned()),
                },
            },
            message_id: SKIP_PRINT_SCALE,
            args: vec![
                ("scale", ArgValue::Int(2500)),
                ("metres", ArgValue::Number(12.3456)),
                ("name", ArgValue::Text("H21".to_owned())),
            ],
            source: SourceRef {
                doc: "WKB26".to_owned(),
                section: "B 7.2.1".to_owned(),
            },
        };
        let accepted = Finding {
            location: Location::Controls {
                codes: vec![ControlCode("31".to_owned()), ControlCode("32".to_owned())],
            },
            ..finding.clone()
        };
        let report = CheckReport {
            findings: vec![finding],
            accepted: vec![(accepted, "on purpose".to_owned())],
            unmatched: vec![AcceptedFinding {
                rule: "wkb2026.leg.acute_angle".to_owned(),
                controls: vec![],
                course: None,
                legs: vec![LegRef {
                    course: "Z".to_owned(),
                    after: 1,
                    from: "31".to_owned(),
                    to: "32".to_owned(),
                }],
                note: "gone".to_owned(),
            }],
            skipped: vec![Skipped {
                rule: Some("wkb2026.code.range".to_owned()),
                profile: Some("wkb-2026".to_owned()),
                location: Location::Event,
                reason_id: SKIP_CLIMB_MISSING,
                args: vec![],
            }],
        };
        let de = available().into_iter().find(|l| l.code() == "de").unwrap();
        let event: Event =
            toml::from_str("format = 1\n[event]\ntitle = \"T\"\n[sources]\nmap = \"m.omap\"\n")
                .unwrap();
        let json = report_json(&rules, &event, &report, &de);
        assert_eq!(json["rule_profile"], "wkb-2026");
        assert_eq!(json["rule_overlays"], json!([]));
        assert_eq!(
            json["summary"],
            json!({
                "errors": 1,
                "warnings": 0,
                "hints": 0,
                "accepted": 1,
                "unmatched": 1,
                "skipped": 1
            })
        );
        let f = &json["findings"][0];
        assert_eq!(f["rule"], "wkb2026.distance.min");
        assert_eq!(f["profile"], "wkb-2026");
        assert_eq!(f["severity"], "error");
        assert_eq!(
            f["location"],
            json!({ "kind": "leg", "course": "A", "after": 3, "from": "33", "to": "34" })
        );
        assert_eq!(f["message_id"], "check-skip-print-scale");
        assert_eq!(
            f["args"],
            json!({ "scale": 2500, "metres": 12.346, "name": "H21" })
        );
        assert_eq!(f["source"]["doc"], "WKB26");
        assert_eq!(f["source"]["section"], "B 7.2.1");
        assert!(
            f["source"]["title"].as_str().unwrap().contains("Wettkampf"),
            "{f}"
        );
        assert_eq!(
            f["text"],
            "Keine Prüfregel dieser Art für den Druckmaßstab 1:2500"
        );
        let a = &json["accepted"][0];
        assert_eq!(
            a["location"],
            json!({ "kind": "controls", "codes": ["31", "32"] })
        );
        assert_eq!(a["note"], "on purpose");
        let s = &json["skipped"][0];
        assert_eq!(s["rule"], "wkb2026.code.range");
        assert_eq!(s["location"], json!({ "kind": "event" }));
        assert_eq!(s["reason_id"], "check-skip-climb-missing");
        assert_eq!(s["text"], "Für die Bahn ist kein Anstieg angegeben");
        let u = &json["unmatched"][0];
        assert_eq!(u["rule"], "wkb2026.leg.acute_angle");
        assert_eq!(
            u["legs"],
            json!([{ "course": "Z", "after": 1, "from": "31", "to": "32" }])
        );
        assert_eq!(u["note"], "gone");
        assert_eq!(u["text"], "Bahn Z, Strecke 31–32");
    }

    #[test]
    fn a_proposed_value_gets_a_localized_source_title() {
        let rules = load_rule_set("wkb-2026", &[]).unwrap();
        let de = available().into_iter().find(|l| l.code() == "de").unwrap();
        let source = SourceRef {
            doc: "claude".to_owned(),
            section: "M2b plan, Task 5".to_owned(),
        };
        let json = source_json(&rules, "wkb-2026", &source, &de);
        assert_eq!(json["doc"], "claude");
        assert_eq!(json["section"], "M2b plan, Task 5");
        assert_eq!(json["title"], "Vorschlag von freemapper-courseplan");
    }

    #[test]
    fn the_update_note_is_given_once() {
        let mut note = UpdateNote::default();
        assert_eq!(note.take(), None);
        note.know("newer".into());
        assert_eq!(note.take(), Some("newer".into()));
        assert_eq!(note.take(), None);
        // Once given, a later check adds nothing.
        note.know("again".into());
        assert_eq!(note.take(), None);
    }

    #[test]
    fn an_update_tool_holds_the_note_and_gives_it_back_when_it_fails() {
        // Known before a failed update tool: known after it.
        let mut note = UpdateNote::Known("newer".into());
        note.hold();
        assert_eq!(note.take(), None);
        note.release(true);
        assert_eq!(note.take(), Some("newer".into()));
        // Unknown before, found while the tool ran, the tool failed: known now.
        let mut note = UpdateNote::default();
        note.hold();
        note.know("found".into());
        assert_eq!(note.take(), None);
        note.release(true);
        assert_eq!(note.take(), Some("found".into()));
        // Unknown before and after a failed tool: still waiting for the check.
        let mut note = UpdateNote::default();
        note.hold();
        note.release(true);
        note.know("later".into());
        assert_eq!(note.take(), Some("later".into()));
        // An update tool that answered gave the news: no note follows.
        let mut note = UpdateNote::Known("newer".into());
        note.hold();
        note.release(false);
        note.know("again".into());
        assert_eq!(note.take(), None);
    }

    #[test]
    fn paths_must_be_absolute_or_home() {
        let lang = Lang::english();
        let refused = resolve(&lang, "projects/x.toml").unwrap_err();
        assert!(refused.contains("absolute path"), "{refused}");
        let home = dirs::home_dir().unwrap();
        assert_eq!(resolve(&lang, "~/maps/x").unwrap(), home.join("maps/x"));
        assert_eq!(resolve(&lang, "~\\maps").unwrap(), home.join("maps"));
        let absolute = std::env::temp_dir().join("x");
        assert_eq!(
            resolve(&lang, absolute.to_str().unwrap()).unwrap(),
            absolute
        );
    }

    /// Every tool and every parameter, nested ones included, has a catalog text in every
    /// language, and no English placeholder is left.
    #[test]
    fn every_tool_and_parameter_has_a_catalog_text() {
        fn check(value: &Value, path: &str, seen: &mut usize) {
            match value {
                Value::Object(map) => {
                    if let Some(Value::Object(properties)) = map.get("properties") {
                        for (name, property) in properties {
                            let description = property["description"].as_str().unwrap_or_default();
                            assert!(
                                description.len() > 8 && !description.starts_with("mcp-"),
                                "{path}.{name}: {description:?}"
                            );
                            *seen += 1;
                        }
                    }
                    map.iter()
                        .for_each(|(k, v)| check(v, &format!("{path}/{k}"), seen));
                }
                Value::Array(items) => items.iter().for_each(|v| check(v, path, seen)),
                _ => {}
            }
        }
        for lang in available() {
            let server = CoursePlanServer::new(lang.clone());
            let tools = server.tool_router.list_all();
            assert_eq!(tools.len(), 89);
            let mut seen = 0;
            for tool in &tools {
                let id = format!("mcp-tool-{}", tool.name.replace('_', "-"));
                let expected = text(&lang, &id, &[]);
                assert_ne!(expected, id, "{}: {id} is missing", lang.code());
                assert_eq!(tool.description.as_deref(), Some(expected.as_str()));
                let schema = Value::Object((*tool.input_schema).clone());
                check(
                    &schema,
                    &format!("{}/{}", lang.code(), tool.name),
                    &mut seen,
                );
            }
            assert!(seen > 60, "only {seen} parameters");
        }
    }
}
