// SPDX-License-Identifier: AGPL-3.0-or-later

//! The course overlay: the course symbols in map millimetres, computed here and only drawn by the page
//! (ADR 0046, D12). Sizes grow from the print sizes of `numbers.rs` by `numbers::course_factor` (ADR 0058), the number
//! boxes come from the same placement code the checks use, and numbers without a stored placement sit where
//! `auto_place` would put them.

use freemapper_courseplan::check::drawn_part_between;
use freemapper_courseplan::course::{CourseError, control_numbers, course_legs};
use freemapper_courseplan::gaps::{cut_polyline, kept_arcs};
use freemapper_courseplan::map::{MapIndex, MapKind};
use freemapper_courseplan::numbers::{GapRange, auto_place, number_box_mm, number_centre};
use freemapper_courseplan_model::{
    CircleGap, ControlKind, Course, CourseKind, Event, FlagKind, ForkKind, ForkNode, ForkSplit,
    LegGap, MapPoint, NumberPlacement, ScoreControl, ScoreLink, SpecialObject,
};
use serde::Serialize;

use super::print_layer::course_symbol_sizes;

/// Rounds a JSON number to 0.001 mm.
pub(crate) fn r3(value: f64) -> f64 {
    let rounded = (value * 1000.0).round() / 1000.0;
    if rounded == 0.0 { 0.0 } else { rounded }
}

fn point(p: &MapPoint) -> MapPoint {
    MapPoint {
        x: r3(p.x),
        y: r3(p.y),
    }
}

fn points(list: &[MapPoint]) -> Vec<MapPoint> {
    list.iter().map(point).collect()
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct Sizes {
    pub circle_r: f64,
    pub line: f64,
    pub number_h: f64,
    /// Circumradius of the start triangle: where a leg leaves the start.
    pub start_r: f64,
    /// Radii of the two finish circles; a leg ends at the outer one.
    pub finish_inner_r: f64,
    pub finish_outer_r: f64,
    /// Length of a crossing point, as the print draws it.
    pub crossing: f64,
    /// Dash and gap of a marked (taped) leg.
    pub dash: f64,
    pub dash_gap: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct OverlayControl {
    pub code: String,
    pub kind: &'static str,
    pub at: MapPoint,
    /// Crossing points only: the direction of the way through, degrees as for a start (0 east, counter-clockwise
    /// on the paper). The print turns the symbol along the course.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub angle_deg: Option<f64>,
    /// Score courses only: the point value of the control in the course.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<u32>,
    /// Individual courses only: the stop index (0-based) of the first visit, which the gap edits address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub index: Option<usize>,
    /// The first visit is a map exchange at a normal control (ADR 0129).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub exchange: bool,
    /// The map exchange of the first visit turns the map over.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub flip: bool,
    /// The circle gaps of the first visit, `[start, end]` degrees; left out when there are none.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub gaps: Vec<[f64; 2]>,
    /// The arcs that stay drawn, `[start, end]` degrees; present whenever there are gaps, empty for a whole-circle gap.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arcs: Option<Vec<[f64; 2]>>,
    /// The map issue point before the start (ADR 0131): no stop of the course.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub lead: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct OverlayStart {
    pub id: String,
    pub at: MapPoint,
    /// Where the triangle points: degrees, 0 east, counter-clockwise on the paper (90 is up, -y).
    pub angle_deg: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct OverlayFinish {
    pub id: String,
    pub at: MapPoint,
    /// The circle gaps of the finish, as for a control.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub gaps: Vec<[f64; 2]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arcs: Option<Vec<[f64; 2]>>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct OverlayLeg {
    /// Number of course controls before the leg's origin: 0 is the leg from the start, n the leg leaving the
    /// n-th control (as `after` of the MCP tool `set_leg`).
    pub after: usize,
    pub points: Vec<MapPoint>,
    pub drawn: Vec<MapPoint>,
    /// The leg's bends in running order, as `{x, y}` like the `bends` argument of `set_leg`.
    pub bends: Vec<OverlayBend>,
    pub taped: bool,
    /// The partial flagging of the leg, or none; `taped` stands for the whole leg.
    pub flag: Option<FlagKind>,
    /// The bend of the partial flagging, an index into `bends` from 0.
    pub flag_bend: Option<u16>,
    /// Length of this leg alone on the ground, in metres (the course length is the sum over its legs).
    pub length_m: f64,
    /// The gaps of the leg, `[from, to]` map mm along it from the centre of its first control; left out when none.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub gaps: Vec<[f64; 2]>,
    /// The pieces that stay drawn once the gaps are cut out; present whenever there are gaps.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pieces: Option<Vec<Vec<MapPoint>>>,
}

/// A mandatory link of a score course: the straight line between the two controls, as a marked leg is drawn
/// (ADR 0069). It is no leg: nothing can be selected or bent on it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct OverlayLink {
    pub a: String,
    pub b: String,
    /// The line without the two circles.
    pub drawn: Vec<MapPoint>,
    /// The edge of a forked course: drawn as a plain leg, where a mandatory link is drawn as a marked one.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub plain: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct OverlayBend {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct OverlayNumber {
    /// Position in the course, counted from 1.
    pub index: usize,
    pub code: String,
    pub text: String,
    pub centre: MapPoint,
    pub w: f64,
    pub h: f64,
    /// Where the placement comes from: the course control, the control itself or the automatic placement.
    pub source: &'static str,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct OverlaySpecial {
    pub id: String,
    pub kind: &'static str,
    pub points: Vec<MapPoint>,
    /// The words of a text special object; its one point is the top-left corner of the box.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// The font height of a text on the map in millimetres. The renderer sizes a text by `size_mm` times the
    /// page millimetres per map millimetre, so on the map it is `size_mm` itself.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size_mm: Option<f64>,
    /// The look of a text, only the fields that are set (ADR 0116).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub style: Option<serde_json::Value>,
    /// The look of a line, a rectangle or an ellipse.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub appearance: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub orientation_deg: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stretch: Option<f64>,
    /// The file format of an image; its bytes stay out of the overlay (`api/image/<id>` serves them).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data_bytes: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data_hash: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub columns: Option<u32>,
    /// The corner radius of a rectangle in millimetres; absent for square corners.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub corner_radius_mm: Option<f64>,
}

/// The leg from a map issue point to the start, drawn as a marked route.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct OverlayIssue {
    /// The pieces from the map issue point to the start triangle, without the leg's gaps.
    pub pieces: Vec<Vec<MapPoint>>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct CourseOverlay {
    /// The marked leg from the map issue point before the start, when the course has one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub issue: Option<OverlayIssue>,
    pub sizes: Sizes,
    pub controls: Vec<OverlayControl>,
    pub starts: Vec<OverlayStart>,
    pub finishes: Vec<OverlayFinish>,
    pub legs: Vec<OverlayLeg>,
    /// The mandatory links of a score course; empty for every other overlay.
    pub links: Vec<OverlayLink>,
    pub numbers: Vec<OverlayNumber>,
    pub specials: Vec<OverlaySpecial>,
}

fn circle_gap_pairs(gaps: &[CircleGap]) -> Vec<[f64; 2]> {
    gaps.iter().map(|g| [r3(g.start), r3(g.end)]).collect()
}

fn arcs_of(gaps: &[CircleGap]) -> Option<Vec<[f64; 2]>> {
    (!gaps.is_empty()).then(|| {
        kept_arcs(gaps)
            .into_iter()
            .map(|(a, b)| [r3(a), r3(b)])
            .collect()
    })
}

fn control_kind(kind: &ControlKind) -> &'static str {
    match kind {
        ControlKind::Control => "control",
        ControlKind::CrossingPoint => "crossing_point",
        ControlKind::MapExchange => "map_exchange",
        ControlKind::MapIssue => "map_issue",
    }
}

/// The kind name and the points of a special object other than start and finish.
fn special_shape(special: &SpecialObject) -> Option<(&'static str, Vec<MapPoint>)> {
    Some(match special {
        SpecialObject::Start { .. } | SpecialObject::Finish { .. } => return None,
        SpecialObject::Boundary { points, .. } => ("boundary", points.clone()),
        SpecialObject::Line { points, .. } => ("line", points.clone()),
        SpecialObject::WhiteOut { polygon, .. } => ("white_out", polygon.clone()),
        SpecialObject::Text { map_mm, .. } => ("text", vec![map_mm.clone()]),
        SpecialObject::MarkedRoute { points, .. } => ("marked_route", points.clone()),
        SpecialObject::OutOfBoundsArea { polygon, .. } => ("out_of_bounds_area", polygon.clone()),
        SpecialObject::ForbiddenRoute { points, .. } => ("forbidden_route", points.clone()),
        SpecialObject::DangerousArea { polygon, .. } => ("dangerous_area", polygon.clone()),
        SpecialObject::FirstAid { map_mm, .. } => ("first_aid", vec![map_mm.clone()]),
        SpecialObject::Water { map_mm, .. } => ("water", vec![map_mm.clone()]),
        SpecialObject::RegistrationMark { map_mm, .. } => {
            ("registration_mark", vec![map_mm.clone()])
        }
        SpecialObject::OptionalCrossing { map_mm, .. } => {
            ("optional_crossing", vec![map_mm.clone()])
        }
        SpecialObject::TemporaryConstruction { polygon, .. } => {
            ("temporary_construction", polygon.clone())
        }
        SpecialObject::Image { from, to, .. } => ("image", vec![from.clone(), to.clone()]),
        SpecialObject::Rectangle { from, to, .. } => ("rectangle", vec![from.clone(), to.clone()]),
        SpecialObject::Ellipse { from, to, .. } => ("ellipse", vec![from.clone(), to.clone()]),
        SpecialObject::Descriptions { from, to, .. } => {
            ("descriptions", vec![from.clone(), to.clone()])
        }
    })
}

/// The overlay entry of a special object other than start and finish.
fn overlay_special(special: &SpecialObject) -> Option<OverlaySpecial> {
    let (kind, shape) = special_shape(special)?;
    let mut out = OverlaySpecial {
        id: special.id().to_owned(),
        kind,
        points: points(&shape),
        text: None,
        size_mm: None,
        style: None,
        appearance: None,
        orientation_deg: None,
        stretch: None,
        format: None,
        data_bytes: None,
        data_hash: None,
        columns: None,
        corner_radius_mm: None,
    };
    match special {
        SpecialObject::Text {
            text,
            size_mm,
            style,
            ..
        } => {
            out.text = Some(text.clone());
            out.size_mm = Some(*size_mm);
            out.style = (!style.is_default())
                .then(|| serde_json::to_value(style).ok())
                .flatten();
        }
        SpecialObject::Line { appearance, .. } | SpecialObject::Ellipse { appearance, .. } => {
            out.appearance = appearance.and_then(|a| serde_json::to_value(a).ok());
        }
        SpecialObject::Rectangle {
            appearance,
            corner_radius_mm,
            ..
        } => {
            out.appearance = appearance.and_then(|a| serde_json::to_value(a).ok());
            out.corner_radius_mm = (*corner_radius_mm > 0.0).then_some(*corner_radius_mm);
        }
        SpecialObject::OptionalCrossing {
            orientation_deg,
            stretch,
            ..
        } => {
            out.orientation_deg = Some(*orientation_deg);
            out.stretch = *stretch;
        }
        SpecialObject::Image {
            format,
            data_base64,
            ..
        } => {
            out.format = Some(format.clone());
            let (bytes, hash) = image_facts(data_base64);
            out.data_bytes = Some(bytes);
            out.data_hash = Some(hash);
        }
        SpecialObject::Descriptions { columns, .. } => out.columns = *columns,
        _ => {}
    }
    Some(out)
}

/// The size in bytes and a short hash of an image's base64 text, for the page to tell two images apart.
pub(crate) fn image_facts(data_base64: &str) -> (usize, String) {
    let bytes = freemapper_courseplan_model::base64::decode(data_base64).unwrap_or_default();
    (bytes.len(), crate::mcp::fnv_hex(&bytes))
}

fn sizes_at(kind: MapKind, factor: f64) -> Sizes {
    let print = course_symbol_sizes(kind);
    Sizes {
        circle_r: r3(print.circle_diameter_mm * factor / 2.0),
        line: r3(print.line_width_mm * factor),
        number_h: r3(print.number_height_mm * factor),
        start_r: r3(triangle_radius(print.start_side_mm * factor)),
        finish_inner_r: r3(print.finish_inner_mm * factor / 2.0),
        finish_outer_r: r3(print.finish_outer_mm * factor / 2.0),
        crossing: r3(print.crossing_point_mm * factor),
        dash: r3(print.marked_route_dash_mm * factor),
        dash_gap: r3(print.marked_route_gap_mm * factor),
    }
}

/// The direction the way through the crossing point at stop `stop` of the course runs, as the print turns the
/// symbol: from the point before it to the point after it, else along the one leg it has. Degrees, 0 east,
/// counter-clockwise on the paper.
fn crossing_angle(legs: &[freemapper_courseplan::course::LegGeometry], stop: usize) -> Option<f64> {
    let before = stop
        .checked_sub(1)
        .and_then(|i| legs.get(i))
        .and_then(|l| l.points.get(l.points.len().checked_sub(2)?));
    let after = legs.get(stop).and_then(|l| l.points.get(1));
    let (from, to) = match (before, after) {
        (Some(b), Some(a)) => (b, a),
        (Some(b), None) => (b, &legs.get(stop - 1)?.points.last()?.clone()),
        (None, Some(a)) => (&legs.get(stop)?.points.first()?.clone(), a),
        (None, None) => return None,
    };
    Some(r3((-(to.y - from.y)).atan2(to.x - from.x).to_degrees()))
}

/// Circumradius of an equilateral triangle of side `side`, as the renderer draws the start.
fn triangle_radius(side: f64) -> f64 {
    side / 3f64.sqrt()
}

/// The overlay of the named course, or of all controls and special objects of the event without a name.
///
/// # Errors
/// [`CourseError`] for an unknown course, a course kind that is not an individual course, and a course that
/// names a start, finish or control the event lacks.
pub(crate) fn overlay(
    event: &Event,
    course: Option<&str>,
    index: &MapIndex,
    map_scale: u32,
    kind: MapKind,
    gaps: GapRange,
) -> Result<CourseOverlay, CourseError> {
    let factor = super::print_layer::course_factor(kind, map_scale);
    let sizes = sizes_at(kind, factor);
    let Some(name) = course else {
        return Ok(all_controls(event, sizes));
    };
    let course = event
        .courses
        .iter()
        .find(|c| c.name == name)
        .ok_or_else(|| CourseError::UnknownCourse(name.to_owned()))?;
    if let CourseKind::Score {
        controls, links, ..
    } = &course.kind
    {
        return Ok(score_overlay(
            event, course, controls, links, kind, factor, sizes,
        ));
    }
    if let CourseKind::Forked { nodes, splits, .. } = &course.kind {
        return Ok(forked_overlay(
            event, course, nodes, splits, kind, factor, sizes,
        ));
    }
    let geometry = course_legs(event, course)?;
    let CourseKind::Individual { controls: stops } = &course.kind else {
        unreachable!("course_legs refuses other kinds");
    };
    let print = course_symbol_sizes(kind);
    let circle_r = print.circle_diameter_mm * factor / 2.0;
    // Where a leg leaves the symbol of stop `i` (0 is the start, the last is the finish): the start triangle's
    // corner, the circle line, the outer finish circle, or the centre of a crossing point.
    let radius_of = |i: usize| -> f64 {
        if i == 0 {
            return triangle_radius(print.start_side_mm * factor);
        }
        let Some(stop) = stops.get(i - 1) else {
            return print.finish_outer_mm * factor / 2.0;
        };
        let crossing = event
            .controls
            .iter()
            .any(|c| c.code == stop.code && c.kind.ends_no_leg());
        if crossing { 0.0 } else { circle_r }
    };

    let leg_gaps = |after: usize| -> &[LegGap] {
        match after.checked_sub(1) {
            None => &course.start_leg_gaps,
            Some(k) => stops.get(k).map_or(&[][..], |v| &v.leg_gaps[..]),
        }
    };
    let legs = geometry
        .iter()
        .enumerate()
        .map(|(after, leg)| OverlayLeg {
            after,
            points: points(&leg.points),
            drawn: points(&drawn_part_between(
                &leg.points,
                radius_of(after),
                radius_of(after + 1),
            )),
            gaps: leg_gaps(after)
                .iter()
                .map(|g| [r3(g.from), r3(g.to)])
                .collect(),
            pieces: (!leg_gaps(after).is_empty()).then(|| {
                cut_polyline(
                    &leg.points,
                    radius_of(after),
                    leg.length_mm - radius_of(after + 1),
                    leg_gaps(after),
                )
                .iter()
                .map(|piece| points(piece))
                .collect()
            }),
            bends: leg
                .points
                .iter()
                .skip(1)
                .take(leg.points.len().saturating_sub(2))
                .map(|b| OverlayBend {
                    x: r3(b.x),
                    y: r3(b.y),
                })
                .collect(),
            taped: leg.taped,
            flag: leg.flag_part.map(|p| p.kind),
            flag_bend: leg.flag_part.map(|p| p.bend),
            length_m: r3(leg.length_mm * f64::from(map_scale) / 1000.0),
        })
        .collect();

    let mut controls: Vec<OverlayControl> = Vec::new();
    for (k, stop) in stops.iter().enumerate() {
        let known = controls.iter().any(|c| c.code == stop.code.0);
        if let (false, Some(control)) = (known, event.controls.iter().find(|c| c.code == stop.code))
        {
            // The stop is number k + 1 of the course: the leg k arrives, the leg k + 1 leaves.
            let angle_deg = (control.kind == ControlKind::CrossingPoint)
                .then(|| crossing_angle(&geometry, k + 1))
                .flatten();
            controls.push(OverlayControl {
                code: control.code.0.clone(),
                kind: control_kind(&control.kind),
                at: point(&control.map_mm),
                angle_deg,
                value: None,
                index: Some(k),
                exchange: stop.exchange,
                flip: stop.flip,
                gaps: circle_gap_pairs(&stop.circle_gaps),
                arcs: arcs_of(&stop.circle_gaps),
                lead: false,
            });
        }
    }

    let angle_deg = geometry
        .first()
        .and_then(|leg| Some((leg.points.first()?, leg.points.get(1)?)))
        .map_or(90.0, |(a, b)| (-(b.y - a.y)).atan2(b.x - a.x).to_degrees());
    let starts = starts_of(event, course, angle_deg);
    let finishes = finishes_of(event, course);
    let specials = specials_of(event, course);

    let (lead, issue) = lead_of(event, course, print.start_side_mm * factor).unzip();
    controls.extend(lead);

    Ok(CourseOverlay {
        issue,
        sizes,
        controls,
        starts,
        finishes,
        legs,
        links: Vec::new(),
        numbers: numbers_of(event, course, index, map_scale, kind, gaps, factor)?,
        specials,
    })
}

fn starts_of(event: &Event, course: &Course, angle_deg: f64) -> Vec<OverlayStart> {
    event
        .specials
        .iter()
        .filter_map(|s| match s {
            SpecialObject::Start { id, map_mm, .. } if *id == course.start => Some(OverlayStart {
                id: id.clone(),
                at: point(map_mm),
                angle_deg: r3(angle_deg),
            }),
            _ => None,
        })
        .collect()
}

fn finishes_of(event: &Event, course: &Course) -> Vec<OverlayFinish> {
    event
        .specials
        .iter()
        .filter_map(|s| match s {
            SpecialObject::Finish { id, map_mm, .. } if *id == course.finish => {
                Some(OverlayFinish {
                    id: id.clone(),
                    at: point(map_mm),
                    gaps: circle_gap_pairs(&course.finish_circle_gaps),
                    arcs: arcs_of(&course.finish_circle_gaps),
                })
            }
            _ => None,
        })
        .collect()
}

/// The special objects of the course: those that name it and those that belong to every course.
fn specials_of(event: &Event, course: &Course) -> Vec<OverlaySpecial> {
    event
        .specials
        .iter()
        .filter(|s| s.courses().is_empty() || s.courses().contains(&course.name))
        .filter_map(overlay_special)
        .collect()
}

/// The overlay of a score course: its controls with their values, start and finish, and the mandatory links as
/// straight lines between two controls. There are no legs and no numbers, because a score course has no order
/// (ADR 0069). The start triangle points up.
fn score_overlay(
    event: &Event,
    course: &Course,
    scored: &[ScoreControl],
    links: &[ScoreLink],
    kind: MapKind,
    factor: f64,
    sizes: Sizes,
) -> CourseOverlay {
    let circle_r = course_symbol_sizes(kind).circle_diameter_mm * factor / 2.0;
    let find = |code: &freemapper_courseplan_model::ControlCode| {
        event.controls.iter().find(|c| c.code == *code)
    };
    let controls = scored
        .iter()
        .filter_map(|s| {
            find(&s.code).map(|c| OverlayControl {
                exchange: false,
                flip: false,
                code: c.code.0.clone(),
                kind: control_kind(&c.kind),
                at: point(&c.map_mm),
                angle_deg: None,
                value: Some(s.value),
                index: None,
                gaps: Vec::new(),
                arcs: None,
                lead: false,
            })
        })
        .collect::<Vec<_>>();
    let start_side = course_symbol_sizes(kind).start_side_mm * factor;
    let (lead, issue) = lead_of(event, course, start_side).unzip();
    let controls = controls.into_iter().chain(lead).collect();
    let links = links
        .iter()
        .filter_map(|l| {
            let (a, b) = (find(&l.a)?, find(&l.b)?);
            let line = [a.map_mm.clone(), b.map_mm.clone()];
            Some(OverlayLink {
                a: a.code.0.clone(),
                b: b.code.0.clone(),
                drawn: points(&drawn_part_between(&line, circle_r, circle_r)),
                plain: false,
            })
        })
        .collect();
    CourseOverlay {
        issue,
        sizes,
        controls,
        starts: starts_of(event, course, 90.0),
        finishes: finishes_of(event, course),
        legs: Vec::new(),
        links,
        numbers: Vec::new(),
        specials: specials_of(event, course),
    }
}

/// The edges of the graph of a forked course as pairs of node indices: every `next`, each further branch of a
/// fork from the node in front of its first one, and the body of a loop from the node that enters its exit.
fn fork_edges(nodes: &[ForkNode], splits: &[ForkSplit]) -> Vec<(usize, usize)> {
    let mut edges: Vec<(usize, usize)> = nodes
        .iter()
        .enumerate()
        .filter_map(|(i, n)| Some((i, n.next?)))
        .collect();
    for split in splits {
        match split.kind {
            ForkKind::Fork => {
                let Some(first) = split.members.first() else {
                    continue;
                };
                let from = nodes.iter().position(|n| n.next == Some(*first));
                if let Some(from) = from {
                    edges.extend(split.members.iter().skip(1).map(|&m| (from, m)));
                }
            }
            ForkKind::Loop => {
                let Some(&body) = split.members.get(1) else {
                    continue;
                };
                let mut in_body = vec![body];
                while let Some(next) = nodes[*in_body.last().unwrap_or(&body)].next {
                    if next == split.end || in_body.contains(&next) {
                        break;
                    }
                    in_body.push(next);
                }
                edges.extend(
                    (0..nodes.len())
                        .filter(|i| nodes[*i].next == Some(split.end) && !in_body.contains(i))
                        .map(|from| (from, body)),
                );
            }
        }
    }
    edges.sort_unstable();
    edges.dedup();
    edges
}

/// The overlay of a course with forks and loops: its controls, start and finish, and every edge of the graph as a
/// straight line without bends, gaps or numbers, like a mandatory link (ADR 0140). A node is a control, or the
/// start or finish object whose id it carries.
fn forked_overlay(
    event: &Event,
    course: &Course,
    nodes: &[ForkNode],
    splits: &[ForkSplit],
    kind: MapKind,
    factor: f64,
    sizes: Sizes,
) -> CourseOverlay {
    let print = course_symbol_sizes(kind);
    let circle_r = print.circle_diameter_mm * factor / 2.0;
    let start_r = triangle_radius(print.start_side_mm * factor);
    let finish_r = print.finish_outer_mm * factor / 2.0;
    // The place and the radius where a line leaves the symbol of a node.
    let place = |code: &str| -> Option<(MapPoint, f64)> {
        if code == course.start {
            return starts_of(event, course, 90.0).first().map(|s| {
                (
                    MapPoint {
                        x: s.at.x,
                        y: s.at.y,
                    },
                    start_r,
                )
            });
        }
        if code == course.finish {
            return finishes_of(event, course).first().map(|f| {
                (
                    MapPoint {
                        x: f.at.x,
                        y: f.at.y,
                    },
                    finish_r,
                )
            });
        }
        let control = event.controls.iter().find(|c| c.code.0 == code)?;
        let r = if control.kind.ends_no_leg() {
            0.0
        } else {
            circle_r
        };
        Some((control.map_mm.clone(), r))
    };
    let mut seen: Vec<&str> = Vec::new();
    let controls = nodes
        .iter()
        .filter(|n| {
            let fresh = !seen.contains(&n.control.0.as_str());
            seen.push(n.control.0.as_str());
            fresh
        })
        .filter_map(|n| event.controls.iter().find(|c| c.code == n.control))
        .map(|c| OverlayControl {
            exchange: false,
            flip: false,
            code: c.code.0.clone(),
            kind: control_kind(&c.kind),
            at: point(&c.map_mm),
            angle_deg: None,
            value: None,
            index: None,
            gaps: Vec::new(),
            arcs: None,
            lead: false,
        })
        .collect();
    let links = fork_edges(nodes, splits)
        .into_iter()
        .filter_map(|(from, to)| {
            let (a, b) = (&nodes[from].control.0, &nodes[to].control.0);
            let ((pa, ra), (pb, rb)) = (place(a)?, place(b)?);
            Some(OverlayLink {
                a: a.clone(),
                b: b.clone(),
                drawn: points(&drawn_part_between(&[pa, pb], ra, rb)),
                plain: true,
            })
        })
        .collect();
    CourseOverlay {
        issue: None,
        sizes,
        controls,
        starts: starts_of(event, course, 90.0),
        finishes: finishes_of(event, course),
        legs: Vec::new(),
        links,
        numbers: Vec::new(),
        specials: specials_of(event, course),
    }
}

/// The map issue point before the start of `course` and its leg to the start triangle of side `start_side`.
fn lead_of(
    event: &Event,
    course: &Course,
    start_side: f64,
) -> Option<(OverlayControl, OverlayIssue)> {
    let lead = course.map_issue.as_ref()?;
    let control = event.controls.iter().find(|c| c.code == lead.code)?;
    let start = event.specials.iter().find_map(|s| match s {
        SpecialObject::Start { id, map_mm, .. } if *id == course.start => Some(map_mm),
        _ => None,
    })?;
    let mut path = vec![control.map_mm.clone()];
    path.extend(lead.bends.iter().cloned());
    path.push(start.clone());
    let end = triangle_radius(start_side);
    let pieces = if lead.leg_gaps.is_empty() {
        vec![drawn_part_between(&path, 0.0, end)]
    } else {
        let length: f64 = path
            .windows(2)
            .map(|w| (w[1].x - w[0].x).hypot(w[1].y - w[0].y))
            .sum();
        cut_polyline(&path, 0.0, length - end, &lead.leg_gaps)
    };
    Some((
        OverlayControl {
            code: control.code.0.clone(),
            kind: control_kind(&control.kind),
            at: point(&control.map_mm),
            angle_deg: None,
            value: None,
            index: None,
            exchange: false,
            flip: false,
            gaps: Vec::new(),
            arcs: None,
            lead: true,
        },
        OverlayIssue {
            pieces: pieces.iter().map(|piece| points(piece)).collect(),
        },
    ))
}

/// The number boxes of the numbered controls of an individual course.
fn numbers_of(
    event: &Event,
    course: &Course,
    index: &MapIndex,
    map_scale: u32,
    kind: MapKind,
    gaps: GapRange,
    factor: f64,
) -> Result<Vec<OverlayNumber>, CourseError> {
    let CourseKind::Individual { controls: stops } = &course.kind else {
        return Ok(Vec::new());
    };
    // Kept placements come back unchanged, so this list holds every number's placement in order.
    let mut placed = auto_place(event, course, index, map_scale, kind, gaps, true)?.into_iter();
    let mut out = Vec::new();
    for (k, (stop, number)) in stops.iter().zip(control_numbers(event, course)).enumerate() {
        let (Some(number), Some(control)) =
            (number, event.controls.iter().find(|c| c.code == stop.code))
        else {
            continue;
        };
        let Some(placement) = placed.next() else {
            break;
        };
        let source = match (&control.number, &stop.number) {
            (_, Some(_)) => "course",
            (Some(_), None) => "central",
            (None, None) => "auto",
        };
        out.push(number_entry(
            k + 1,
            &control.code.0,
            number,
            &control.map_mm,
            &placement,
            kind,
            map_scale,
            factor,
            source,
        ));
    }
    Ok(out)
}

#[allow(clippy::too_many_arguments)]
fn number_entry(
    index: usize,
    code: &str,
    number: u32,
    at: &MapPoint,
    placement: &NumberPlacement,
    kind: MapKind,
    map_scale: u32,
    factor: f64,
    source: &'static str,
) -> OverlayNumber {
    let (w, h) = number_box_mm(kind, number);
    OverlayNumber {
        index,
        code: code.to_owned(),
        text: number.to_string(),
        centre: point(&number_centre(at, placement, number, kind, map_scale)),
        w: r3(w * factor),
        h: r3(h * factor),
        source,
    }
}

/// All controls of the event, its start and finish objects and the other special objects; no legs, no
/// numbers. The start triangles point up.
fn all_controls(event: &Event, sizes: Sizes) -> CourseOverlay {
    let mut starts = Vec::new();
    let mut finishes = Vec::new();
    let mut specials = Vec::new();
    for special in &event.specials {
        match special {
            SpecialObject::Start { id, map_mm, .. } => starts.push(OverlayStart {
                id: id.clone(),
                at: point(map_mm),
                angle_deg: 90.0,
            }),
            SpecialObject::Finish { id, map_mm, .. } => finishes.push(OverlayFinish {
                id: id.clone(),
                at: point(map_mm),
                gaps: Vec::new(),
                arcs: None,
            }),
            other => specials.extend(overlay_special(other)),
        }
    }
    CourseOverlay {
        issue: None,
        sizes,
        controls: event
            .controls
            .iter()
            .map(|c| OverlayControl {
                exchange: false,
                flip: false,
                code: c.code.0.clone(),
                kind: control_kind(&c.kind),
                at: point(&c.map_mm),
                angle_deg: None,
                value: None,
                index: None,
                gaps: Vec::new(),
                arcs: None,
                lead: false,
            })
            .collect(),
        starts,
        finishes,
        legs: Vec::new(),
        links: Vec::new(),
        numbers: Vec::new(),
        specials,
    }
}
