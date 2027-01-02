// SPDX-License-Identifier: AGPL-3.0-or-later

//! The overlay of a patch: the base file's own values wherever the project still equals what the import
//! made of them.
//!
//! The import rounds every point to the map's µm, a number offset to a placement of 0.01° and 0.01 mm, and
//! the climb to whole metres, and it leaves out what the model cannot hold. Mapping the project back
//! therefore never gives the base file's values exactly, and the core writer, which compares exactly, would
//! rewrite every object. So the base file is imported onto the same map as the project, and each project
//! object is compared with the import's object it pairs with: by Purple Pen id when the base is the
//! project's linked file, else by code, name or special object id. Where the two are equal, the base file's
//! object goes into the event as the reader read it, and the writer keeps its bytes. Where they differ, the
//! object is the project's, and the fields the project does not hold, or holds as it was imported, come
//! from the paired base object:
//!
//! - Controls: the position if it did not move, the description if it did not change.
//! - Map issue points before a start are taken off the base courses first and put back at the end, the
//!   base file's stop and leg where the project did not change them (ADR 0131).
//! - Starts and finishes: the position if it did not move, the description if it did not change.
//! - Courses: the family; secondary title, course length, load, hiding from reports and the first control
//!   number each if it is the imported one; the print scale and `CourseObjRatio`, and with
//!   them each number offset whose placement and sequence number did not change, when the planned print
//!   scale is the imported one; the climb if it is the imported one. A leg whose bends, tape and flag
//!   part did not change is the base file's, with its gaps. A leg whose bends did not change but whose
//!   tape, flag part or gaps did keeps the base leg and takes the project's: what changed comes from the project, what did not, from the file.
//! - Circle gaps belong to a control and a scale in Purple Pen, shared by every course. A stop whose gaps
//!   are the ones the import made of its visit gets the base file's gaps of its control at the scale its
//!   course uses them at; a stop whose gaps the project changed (also to none) keeps the project's; a stop
//!   with no imported counterpart keeps its own gaps, and when it has none it takes the base file's, so a
//!   new course next to a gapped one does not disagree with it. A control that is cleared in one course
//!   and not in another then shows as the writer's shared-gaps error. They are angles around the circle,
//!   so they stay when the control moves *(Claude's call)*.
//! - Special objects: the base file's when the geometry and course list are unchanged (the look of a
//!   text or line is handed to the writer separately, by `styles_to_raw`, and the writer rewrites only the
//!   parts of it that differ).
//!
//! A map exchange or map issue stop is a stop of the project like any other (ADR 0129), so its control and its
//! kind, flip and legs come from the project.

use std::collections::HashMap;

use freemapper_course::{
    Control as PControl, Course as PCourse, ItemScaling, Leg, LegFlagPart, RawEvent, RawPoint,
    Special, Stop,
};
use freemapper_courseplan_model::{
    CircleGap, Control, ControlCode, ControlKind, Course, CourseControl, CourseKind, Event,
    FlagPart, LegGap, MapPoint, NumberPlacement, SpecialObject, normalise_circle_gaps,
    normalise_leg_gaps,
};

use freemapper_course::CourseKind as PCourseKind;
use freemapper_course::model::MAX_TOTAL_POINTS;

use super::{
    PpenExportError, PrintScale, ToRaw, file_circle_gaps, leg_lengths, raw_course,
    share_circle_gaps_with_score_courses,
};
use crate::course::number_controls;
use crate::map::MapKind;
use crate::numbers::number_box_mm;
use crate::ppen_import::PpenImport;

/// The print scale Purple Pen assumes for a course without one (its `CourseView` default).
const DEFAULT_PRINT_SCALE: u32 = 15000;

/// The scale whose circle gaps a course of print scale `print` uses in `base` (Purple Pen's
/// `CourseView.CircleGapScale`, as the reader keys them): the print scale for item scaling none, else the
/// map scale or 1:15000.
fn gap_key(base: &RawEvent, print: Option<u32>) -> u32 {
    match base.source.item_scaling.unwrap_or_default() {
        ItemScaling::None => print.unwrap_or(DEFAULT_PRINT_SCALE),
        ItemScaling::RelativeToMap => base.source.map_scale.unwrap_or(0),
        ItemScaling::RelativeTo15000 => DEFAULT_PRINT_SCALE,
    }
}

/// Where an object of the written event comes from.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Origin {
    /// A control of the project.
    Control(ControlCode),
    /// A start or finish of the project, by its id.
    Special(String),
}

/// The project's event on the base file, with the origin of each control, course and special object.
pub(super) struct Overlaid {
    pub event: RawEvent,
    pub controls: Vec<Origin>,
    /// Project course names.
    pub courses: Vec<String>,
    /// Project special object ids.
    pub specials: Vec<String>,
}

/// What the overlay needs of the export beside the objects.
pub(super) struct Frame {
    pub kind: MapKind,
    pub linked: bool,
    /// The item scaling of the written file differs from the base file's (ADR 0136): the number offsets of the
    /// base are in another unit, so the project's own are written.
    pub rescaled: bool,
}

/// The origins of the objects `to_raw` mapped, before any overlay: starts and finishes, then the
/// project's controls; the written individual courses; the written special objects.
pub(super) fn origins(project: &Event, mapped: &ToRaw) -> (Vec<Origin>, Vec<String>, Vec<String>) {
    let mut controls: Vec<Origin> = project
        .specials
        .iter()
        .filter(|s| is_start_or_finish(s))
        .map(|s| Origin::Special(s.id().to_owned()))
        .collect();
    controls.extend(
        project
            .controls
            .iter()
            .map(|c| Origin::Control(c.code.clone())),
    );
    let courses = mapped
        .event
        .courses
        .iter()
        .map(|c| c.name.clone())
        .collect();
    let specials = mapped
        .specials_from
        .iter()
        .map(|&i| project.specials[i].id().to_owned())
        .collect();
    (controls, courses, specials)
}

fn is_start_or_finish(s: &SpecialObject) -> bool {
    matches!(
        s,
        SpecialObject::Start { .. } | SpecialObject::Finish { .. }
    )
}

/// First index per key.
fn index<'a, K: std::hash::Hash + Eq>(
    keys: impl Iterator<Item = Option<K>> + 'a,
) -> HashMap<K, usize> {
    let mut map = HashMap::new();
    for (i, k) in keys.enumerate() {
        if let Some(k) = k {
            map.entry(k).or_insert(i);
        }
    }
    map
}

/// The base file as the reader read it and as the import made it, indexed.
struct Sides<'a> {
    base: &'a RawEvent,
    import: &'a PpenImport,
    linked: bool,
    base_control_by_id: HashMap<u32, usize>,
    base_control_by_code: HashMap<&'a str, usize>,
    base_course_by_id: HashMap<u32, usize>,
    base_course_by_name: HashMap<&'a str, usize>,
    base_special_by_id: HashMap<u32, usize>,
    import_control_by_id: HashMap<u32, usize>,
    import_control_by_code: HashMap<&'a str, usize>,
    /// Starts and finishes have the ids of controls, the others those of special objects: keyed by
    /// whether the object is a start or finish, and the id.
    import_special_by_id: HashMap<(bool, u32), usize>,
    import_special_by_name: HashMap<&'a str, usize>,
    import_course_by_id: HashMap<u32, usize>,
    import_course_by_name: HashMap<&'a str, usize>,
}

impl<'a> Sides<'a> {
    fn new(base: &'a RawEvent, import: &'a PpenImport, linked: bool) -> Sides<'a> {
        Sides {
            base,
            import,
            linked,
            base_control_by_id: index(base.controls.iter().map(|c| c.id)),
            base_control_by_code: index(base.controls.iter().map(|c| Some(c.code.as_str()))),
            base_course_by_id: index(base.courses.iter().map(|c| c.id)),
            base_course_by_name: index(base.courses.iter().map(|c| Some(c.name.as_str()))),
            base_special_by_id: index(base.specials.iter().map(Special::id)),
            import_control_by_id: index(import.controls.iter().map(|c| c.ppen_id)),
            import_control_by_code: index(import.controls.iter().map(|c| Some(c.code.0.as_str()))),
            import_special_by_id: index(
                import
                    .specials
                    .iter()
                    .map(|s| s.ppen_id().map(|id| (is_start_or_finish(s), id))),
            ),
            import_special_by_name: index(import.specials.iter().map(|s| Some(s.id()))),
            import_course_by_id: index(import.courses.iter().map(|c| c.ppen_id)),
            import_course_by_name: index(import.courses.iter().map(|c| Some(c.name.as_str()))),
        }
    }

    /// The import's object a project object pairs with: by Purple Pen id for the linked file, else (or
    /// when the id is not there) by `key`.
    fn pair(
        &self,
        ppen_id: Option<u32>,
        by_id: &HashMap<u32, usize>,
        key: &str,
        by_key: &HashMap<&str, usize>,
    ) -> Option<usize> {
        ppen_id
            .filter(|_| self.linked)
            .and_then(|id| by_id.get(&id))
            .or_else(|| by_key.get(key))
            .copied()
    }

    fn import_control(&self, c: &Control) -> Option<&'a Control> {
        let i = self.pair(
            c.ppen_id,
            &self.import_control_by_id,
            &c.code.0,
            &self.import_control_by_code,
        )?;
        Some(&self.import.controls[i])
    }

    fn import_special(&self, s: &SpecialObject) -> Option<usize> {
        let i = s
            .ppen_id()
            .filter(|_| self.linked)
            .and_then(|id| self.import_special_by_id.get(&(is_start_or_finish(s), id)))
            .or_else(|| self.import_special_by_name.get(s.id()))
            .copied()?;
        let same_kind =
            std::mem::discriminant(s) == std::mem::discriminant(&self.import.specials[i]);
        same_kind.then_some(i)
    }

    fn import_course(&self, c: &Course) -> Option<&'a Course> {
        let i = self.pair(
            c.ppen_id,
            &self.import_course_by_id,
            &c.name,
            &self.import_course_by_name,
        )?;
        Some(&self.import.courses[i])
    }

    /// The base control an imported control, start or finish came from.
    fn base_control(&self, ppen_id: Option<u32>, code: &str) -> Option<&'a PControl<RawPoint>> {
        let i = match ppen_id {
            Some(id) => self.base_control_by_id.get(&id),
            None => self.base_control_by_code.get(code),
        }?;
        Some(&self.base.controls[*i])
    }

    fn base_course(&self, imported: &Course) -> Option<usize> {
        match imported.ppen_id {
            Some(id) => self.base_course_by_id.get(&id),
            None => self.base_course_by_name.get(imported.name.as_str()),
        }
        .copied()
    }
}

/// One leg of an imported course in the base file: the bends and tape the import gave it, and the base
/// file's legs and the map exchange stops between them.
struct Segment<'a> {
    bends: &'a [MapPoint],
    taped: bool,
    flag_part: Option<FlagPart>,
    gaps: &'a [LegGap],
    legs: &'a [Leg<RawPoint>],
    inner: &'a [Stop],
}

/// What the project holds of one leg: bends, tape, flag part and gaps.
type LegData<'a> = (&'a [MapPoint], bool, Option<FlagPart>, &'a [LegGap]);

/// Leg `k` of `course`, whose controls are `ccs`.
fn leg_of<'a>(course: &'a Course, ccs: &'a [CourseControl], k: usize) -> LegData<'a> {
    match k.checked_sub(1) {
        None => (
            &course.start_bends,
            course.start_taped,
            course.start_flag_part,
            &course.start_leg_gaps,
        ),
        Some(i) => (
            &ccs[i].bends,
            ccs[i].taped,
            ccs[i].flag_part,
            &ccs[i].leg_gaps,
        ),
    }
}

/// The legs of an imported course, by pair of stops, as the base course `b` has them; empty when the
/// two do not line up.
fn segments<'a>(
    imported: &'a Course,
    b: &'a PCourse<RawPoint>,
) -> Vec<(String, String, Segment<'a>)> {
    let CourseKind::Individual { controls: ccs } = &imported.kind else {
        return Vec::new();
    };
    let at: Vec<usize> = (0..b.stops.len()).collect();
    let codes: Vec<&str> = std::iter::once(imported.start.as_str())
        .chain(ccs.iter().map(|c| c.code.0.as_str()))
        .chain(std::iter::once(imported.finish.as_str()))
        .collect();
    let lines_up = at.len() == codes.len()
        && at
            .iter()
            .zip(&codes)
            .all(|(&i, c)| b.stops[i].control == *c)
        && b.legs.len() + 1 >= b.stops.len();
    if !lines_up {
        return Vec::new();
    }
    let mut out = Vec::with_capacity(codes.len().saturating_sub(1));
    for k in 0..codes.len() - 1 {
        let (bends, taped, flag_part, gaps) = leg_of(imported, ccs, k);
        let (from, to) = (at[k], at[k + 1]);
        out.push((
            codes[k].to_owned(),
            codes[k + 1].to_owned(),
            Segment {
                bends,
                taped,
                flag_part,
                gaps,
                legs: &b.legs[from..to],
                inner: &b.stops[from + 1..to],
            },
        ));
    }
    out
}

/// Placement, sequence number and box size of a number.
type ShownNumber = (Option<NumberPlacement>, u32, (f64, f64));

/// The number placement each control of a course shows, with its sequence number; `None` for a
/// crossing point (which has no number) and for a control `controls` does not know. The box is that of
/// the number printed there, which the offset in the file depends on.
fn shown_numbers(
    course: &Course,
    controls: &HashMap<&str, &Control>,
    kind: MapKind,
) -> Vec<Option<ShownNumber>> {
    let CourseKind::Individual { controls: ccs } = &course.kind else {
        return Vec::new();
    };
    let numbers = number_controls(course.first_control_number, ccs, |code| {
        !controls
            .get(code.0.as_str())
            .is_some_and(|c| c.kind == ControlKind::Control)
    });
    let mut sequence = 0;
    ccs.iter()
        .zip(numbers)
        .map(|(cc, number)| {
            let number = number?;
            let control = controls.get(cc.code.0.as_str())?;
            sequence += 1;
            Some((
                cc.number.clone().or(control.number.clone()),
                sequence,
                number_box_mm(kind, number),
            ))
        })
        .collect()
}

/// The base course with the number offsets and the ratio of `mapped`, the project's course written in the new
/// item scaling. The base's offsets are measured in its own scaling, so they cannot stay.
fn rescaled_copy(base: &PCourse<RawPoint>, mapped: &PCourse<RawPoint>) -> PCourse<RawPoint> {
    let mut course = base.clone();
    course.course_obj_ratio = mapped.course_obj_ratio;
    for (stop, own) in course.stops.iter_mut().zip(&mapped.stops) {
        stop.number_text_at = own.number_text_at;
    }
    course
}

/// The project course equals the imported one in everything the file holds: stops, bends, tape, flag
/// parts, climb, print scale, course data and the number each stop shows.
fn same_course(
    p: &Course,
    i: &Course,
    p_controls: &HashMap<&str, &Control>,
    i_controls: &HashMap<&str, &Control>,
    kind: MapKind,
) -> bool {
    // A score course holds in a `.ppen` its stops and the values of the controls; its time limit, penalty and
    // links are the project's alone (ADR 0118).
    if let (CourseKind::Score { controls: a, .. }, CourseKind::Score { controls: b, .. }) =
        (&p.kind, &i.kind)
    {
        return p.name == i.name
            && p.start == i.start
            && p.finish == i.finish
            && p.secondary_title == i.secondary_title
            && p.load == i.load
            && p.hide_from_reports == i.hide_from_reports
            && p.planned_print_scale == i.planned_print_scale
            && p.score_column == i.score_column
            && a == b;
    }
    let (CourseKind::Individual { controls: a }, CourseKind::Individual { controls: b }) =
        (&p.kind, &i.kind)
    else {
        return false;
    };
    p.name == i.name
        && p.start == i.start
        && p.finish == i.finish
        && p.start_bends == i.start_bends
        && p.start_taped == i.start_taped
        && p.start_flag_part == i.start_flag_part
        && p.secondary_title == i.secondary_title
        && p.length_override_m == i.length_override_m
        && p.load == i.load
        && p.hide_from_reports == i.hide_from_reports
        && p.first_control_number == i.first_control_number
        && same_leg_gaps(&p.start_leg_gaps, &i.start_leg_gaps)
        && same_circle_gaps(&p.finish_circle_gaps, &i.finish_circle_gaps)
        && p.climb_m == i.climb_m
        && p.planned_print_scale == i.planned_print_scale
        && a.len() == b.len()
        && a.iter().zip(b).all(|(x, y)| {
            x.code == y.code
                && x.exchange == y.exchange
                && x.flip == y.flip
                && x.bends == y.bends
                && x.taped == y.taped
                && x.flag_part == y.flag_part
                && same_leg_gaps(&x.leg_gaps, &y.leg_gaps)
                && same_circle_gaps(&x.circle_gaps, &y.circle_gaps)
        })
        && shown_numbers(p, p_controls, kind) == shown_numbers(i, i_controls, kind)
}

/// Two lists of circle gaps are the same gaps, whatever order or overlap they are written in.
fn same_circle_gaps(a: &[CircleGap], b: &[CircleGap]) -> bool {
    normalise_circle_gaps(a).unwrap_or_else(|_| a.to_vec())
        == normalise_circle_gaps(b).unwrap_or_else(|_| b.to_vec())
}

/// As [`same_circle_gaps`] for leg gaps.
fn same_leg_gaps(a: &[LegGap], b: &[LegGap]) -> bool {
    normalise_leg_gaps(a, None).unwrap_or_else(|_| a.to_vec())
        == normalise_leg_gaps(b, None).unwrap_or_else(|_| b.to_vec())
}

/// The geometry and course list of two special objects of the same kind are equal; ids aside.
fn same_special(a: &SpecialObject, b: &SpecialObject) -> bool {
    use SpecialObject as S;
    let shape = match (a, b) {
        (S::ForbiddenRoute { points: p, .. }, S::ForbiddenRoute { points: q, .. })
        | (S::MarkedRoute { points: p, .. }, S::MarkedRoute { points: q, .. })
        | (S::OutOfBoundsArea { polygon: p, .. }, S::OutOfBoundsArea { polygon: q, .. })
        | (S::DangerousArea { polygon: p, .. }, S::DangerousArea { polygon: q, .. })
        | (S::Boundary { points: p, .. }, S::Boundary { points: q, .. })
        | (S::Line { points: p, .. }, S::Line { points: q, .. })
        | (S::WhiteOut { polygon: p, .. }, S::WhiteOut { polygon: q, .. }) => p == q,
        (
            S::Text {
                map_mm: p,
                text: t,
                size_mm: z,
                ..
            },
            S::Text {
                map_mm: q,
                text: u,
                size_mm: y,
                ..
            },
        ) => p == q && t == u && z == y,
        (S::RegistrationMark { map_mm: p, .. }, S::RegistrationMark { map_mm: q, .. }) => p == q,
        (
            S::OptionalCrossing {
                map_mm: p,
                orientation_deg: o,
                stretch: z,
                ..
            },
            S::OptionalCrossing {
                map_mm: q,
                orientation_deg: n,
                stretch: y,
                ..
            },
        ) => p == q && o == n && z == y,
        (
            S::TemporaryConstruction { polygon: p, .. },
            S::TemporaryConstruction { polygon: q, .. },
        ) => p == q,
        (
            S::Image {
                from: f,
                to: t,
                format: a,
                data_base64: d,
                ..
            },
            S::Image {
                from: g,
                to: u,
                format: b,
                data_base64: e,
                ..
            },
        ) => f == g && t == u && a == b && d == e,
        (
            S::Rectangle {
                from: f,
                to: t,
                corner_radius_mm: r,
                ..
            },
            S::Rectangle {
                from: g,
                to: u,
                corner_radius_mm: q,
                ..
            },
        ) => f == g && t == u && r == q,
        (S::Ellipse { from: f, to: t, .. }, S::Ellipse { from: g, to: u, .. }) => f == g && t == u,
        (
            S::Descriptions {
                from: f,
                to: t,
                columns: a,
                ..
            },
            S::Descriptions {
                from: g,
                to: u,
                columns: b,
                ..
            },
        ) => f == g && t == u && a == b,
        (S::FirstAid { map_mm: p, .. }, S::FirstAid { map_mm: q, .. })
        | (S::Water { map_mm: p, .. }, S::Water { map_mm: q, .. })
        | (S::Start { map_mm: p, .. }, S::Start { map_mm: q, .. })
        | (S::Finish { map_mm: p, .. }, S::Finish { map_mm: q, .. }) => p == q,
        _ => false,
    };
    shape && a.courses() == b.courses()
}

/// Puts the base file's values into `mapped`, the project as `to_raw` mapped it in the base file's
/// standard and item scaling. See the module for the rules.
///
/// # Errors
/// [`PpenExportError::CircleGapLimit`] when the stops would copy more circle gaps than
/// `MAX_TOTAL_POINTS`.
pub(super) fn overlay(
    mapped: ToRaw,
    project: &Event,
    base: &RawEvent,
    import: &PpenImport,
    frame: &Frame,
) -> Result<Overlaid, PpenExportError> {
    let (stripped, leads) = without_leads(base, &Sides::new(base, import, frame.linked));
    let base = &stripped;
    let sides = Sides::new(base, import, frame.linked);
    let (origins, course_names, special_ids) = origins(project, &mapped);
    let mut event = mapped.event;

    // Controls, starts and finishes.
    let starts_finishes: Vec<&SpecialObject> = project
        .specials
        .iter()
        .filter(|s| is_start_or_finish(s))
        .collect();
    for (k, out) in event.controls.iter_mut().enumerate() {
        if let Some(s) = starts_finishes.get(k) {
            let mapped_description = out.description.clone();
            let Some(i) = sides.import_special(s) else {
                continue;
            };
            let imported = &import.specials[i];
            let Some(b) = sides.base_control(imported.ppen_id(), imported.id()) else {
                continue;
            };
            if let (Some(p_at), Some(i_at)) = (start_at(s), start_at(imported)) {
                *out = start_or_finish(out, b, s.id() == imported.id(), p_at, i_at);
                if s.description() != imported.description() {
                    out.description = mapped_description.clone();
                }
            }
            continue;
        }
        let c = &project.controls[k - starts_finishes.len()];
        let Some(imported) = sides.import_control(c) else {
            continue;
        };
        let Some(b) = sides.base_control(imported.ppen_id, &imported.code.0) else {
            continue;
        };
        *out = control(out, b, c, imported);
    }

    // Courses.
    let p_controls: HashMap<&str, &Control> = project
        .controls
        .iter()
        .map(|c| (c.code.0.as_str(), c))
        .collect();
    let i_controls: HashMap<&str, &Control> = import
        .controls
        .iter()
        .map(|c| (c.code.0.as_str(), c))
        .collect();
    let mut circle_gaps: HashMap<(&str, u32), &[(f64, f64)]> = HashMap::new();
    for c in &base.courses {
        let scale = gap_key(base, c.print_scale_hint);
        for s in &c.stops {
            circle_gaps
                .entry((s.control.as_str(), scale))
                .or_insert(&s.circle_gaps);
        }
    }
    // The legs of every imported course without a map exchange between their stops: Purple Pen keeps
    // one leg per pair of controls.
    let mut direct: HashMap<(String, String), Segment<'_>> = HashMap::new();
    for imported in &import.courses {
        let Some(bi) = sides.base_course(imported) else {
            continue;
        };
        for (from, to, seg) in segments(imported, &base.courses[bi]) {
            if seg.inner.is_empty() {
                direct.entry((from, to)).or_insert(seg);
            }
        }
    }
    let by_name: HashMap<&str, &Course> = project
        .courses
        .iter()
        .map(|c| (c.name.as_str(), c))
        .collect();
    for (ci, out) in event.courses.iter_mut().enumerate() {
        let p = by_name[course_names[ci].as_str()];
        let Some(imported) = sides.import_course(p) else {
            share_legs(out, p, &direct);
            continue;
        };
        let Some(bi) = sides.base_course(imported) else {
            share_legs(out, p, &direct);
            continue;
        };
        let b = &base.courses[bi];
        if same_course(p, imported, &p_controls, &i_controls, frame.kind) {
            *out = if frame.rescaled {
                rescaled_copy(b, out)
            } else {
                b.clone()
            };
            continue;
        }
        // A course can visit a pair of controls more than once, through a map exchange on one visit
        // and straight on another: every visit is kept, and each project leg picks the one it equals.
        let mut own: HashMap<(String, String), Vec<Segment<'_>>> = HashMap::new();
        for (f, t, s) in segments(imported, b) {
            own.entry((f, t)).or_default().push(s);
        }
        let course = Changed {
            project,
            p,
            imported,
            b,
            p_controls: &p_controls,
            i_controls: &i_controls,
            own: &own,
            direct: &direct,
            frame,
        };
        *out = course.write(out);
    }
    // Circle gaps: a stop whose project value is the one the import made of it gets the base file's gaps of
    // its control at its scale; a stop the project changed keeps the project's value, also when that is none,
    // and a stop with no imported counterpart does when it has gaps of its own. Every other stop copies the
    // base file's gaps, so the copies are counted against the reader's budget before they are made: the
    // reader charged the base file's stops, not the project's visits.
    let mut copied = 0usize;
    for (ci, out) in event.courses.iter_mut().enumerate() {
        if out.kind == PCourseKind::Score {
            // A score course has no gaps of its own; it follows the individual courses below.
            continue;
        }
        let p = by_name[course_names[ci].as_str()];
        let imported = sides.import_course(p);
        let scale = gap_key(base, out.print_scale_hint);
        let mine = visits(p);
        let theirs = imported.map(visits);
        let last = out.stops.len().saturating_sub(1);
        let mut seen: HashMap<String, usize> = HashMap::new();
        for (j, s) in out.stops.iter_mut().enumerate() {
            let visit = {
                let count = seen.entry(s.control.clone()).or_insert(0);
                *count += 1;
                *count - 1
            };
            let at = |list: &HashMap<&str, Vec<&CourseControl>>| {
                list.get(s.control.as_str())
                    .and_then(|v| v.get(visit))
                    .map(|cc| cc.circle_gaps.clone())
            };
            let (own, was) = match j {
                0 => (None, None),
                j if j == last => (
                    Some(p.finish_circle_gaps.clone()),
                    imported.map(|i| i.finish_circle_gaps.clone()),
                ),
                _ => (at(&mine), theirs.as_ref().and_then(at)),
            };
            let keep_own = match (&own, &was) {
                (Some(o), Some(w)) => !same_circle_gaps(o, w),
                (Some(o), None) => !o.is_empty(),
                (None, _) => false,
            };
            if keep_own {
                s.circle_gaps = file_circle_gaps(own.as_deref().unwrap_or_default());
            } else if let Some(g) = circle_gaps.get(&(s.control.as_str(), scale)) {
                copied = copied.saturating_add(g.len());
                if copied > MAX_TOTAL_POINTS {
                    return Err(PpenExportError::CircleGapLimit {
                        limit: MAX_TOTAL_POINTS,
                    });
                }
                s.circle_gaps = g.to_vec();
            }
        }
    }
    share_circle_gaps_with_score_courses(&mut event.courses);

    // Special objects. The reader gives an area of a .ppen one ring, which the import makes one
    // project object.
    let project_special: HashMap<&str, usize> = project
        .specials
        .iter()
        .enumerate()
        .map(|(i, s)| (s.id(), i))
        .collect();
    for (r, out) in event.specials.iter_mut().enumerate() {
        let s = &project.specials[project_special[special_ids[r].as_str()]];
        let Some(i) = sides.import_special(s) else {
            continue;
        };
        let imported = &import.specials[i];
        let Some(&bi) = imported
            .ppen_id()
            .and_then(|id| sides.base_special_by_id.get(&id))
        else {
            continue;
        };
        let b = &base.specials[bi];
        let one_ring = match b {
            Special::OutOfBounds { rings, .. }
            | Special::Dangerous { rings, .. }
            | Special::TemporaryConstruction { rings, .. }
            | Special::WhiteOut { rings, .. } => rings.len() == 1,
            _ => true,
        };
        if one_ring && same_special(s, imported) {
            *out = b.clone();
        }
    }

    // The map issue points before the start go back in front of their courses (ADR 0131).
    let mut shared: HashMap<(&str, &str), &Lead> = HashMap::new();
    for imported in &import.courses {
        if let Some(lead) = &imported.map_issue
            && let Some(base) = sides.base_course(imported).and_then(|bi| leads.get(&bi))
        {
            shared
                .entry((lead.code.0.as_str(), imported.start.as_str()))
                .or_insert(base);
        }
    }
    for (ci, out) in event.courses.iter_mut().enumerate() {
        let p = by_name[course_names[ci].as_str()];
        let imported = sides.import_course(p);
        let base = imported
            .and_then(|i| sides.base_course(i))
            .and_then(|bi| leads.get(&bi));
        if let Some(lead) = lead_of(project, p, imported, base, &shared) {
            out.stops.insert(0, lead.stop);
            out.legs.insert(0, lead.leg);
        }
    }

    Ok(Overlaid {
        event,
        controls: origins,
        courses: course_names,
        specials: special_ids,
    })
}

/// The base leg of `seg` under the same bends, with the project's tape, flag part and gaps where they
/// differ from the import's. The flag point is the base leg's own bend: the project's is rounded to the
/// map's µm, and the writer drops a point that is no bend of the leg.
fn changed_leg(
    seg: &Segment<'_>,
    mapped: &Leg<RawPoint>,
    flag_part: Option<FlagPart>,
    gaps: &[LegGap],
) -> Leg<RawPoint> {
    let mut leg = seg.legs[0].clone();
    leg.marked_route = mapped.marked_route;
    if seg.flag_part != flag_part {
        leg.flag_part = mapped.flag_part.zip(flag_part).and_then(|(part, project)| {
            let at = *leg.bends.get(usize::from(project.bend))?;
            Some(LegFlagPart {
                kind: part.kind,
                at,
            })
        });
    }
    if !same_leg_gaps(seg.gaps, gaps) {
        leg.gaps = mapped.gaps.clone();
    }
    leg
}

/// A course with no counterpart in the base file draws the legs that another course already draws between the
/// same controls exactly as the base file has them: Purple Pen keeps one leg per pair of controls, and the
/// writer refuses two courses that differ in it, also by the rounding of a number.
fn share_legs(
    out: &mut PCourse<RawPoint>,
    p: &Course,
    direct: &HashMap<(String, String), Segment<'_>>,
) {
    let CourseKind::Individual { controls: ccs } = &p.kind else {
        return;
    };
    for k in 0..out.legs.len().min(out.stops.len().saturating_sub(1)) {
        let (bends, taped, flag_part, gaps) = leg_of(p, ccs, k);
        let key = (
            out.stops[k].control.clone(),
            out.stops[k + 1].control.clone(),
        );
        if let Some(seg) = direct.get(&key)
            && seg.bends == bends
        {
            let same =
                seg.taped == taped && seg.flag_part == flag_part && same_leg_gaps(seg.gaps, gaps);
            out.legs[k] = if same {
                seg.legs[0].clone()
            } else {
                changed_leg(seg, &out.legs[k], flag_part, gaps)
            };
        }
    }
}

/// The stop of a map issue point before the start and the leg from it (ADR 0131).
#[derive(Clone)]
struct Lead {
    stop: Stop,
    leg: Leg<RawPoint>,
}

/// The base event with the map issue points before the start taken off their courses, and what was taken
/// off, by the index of the base course. The rest of the overlay works on courses that begin at their start.
fn without_leads(base: &RawEvent, sides: &Sides<'_>) -> (RawEvent, HashMap<usize, Lead>) {
    let mut out = base.clone();
    let mut leads = HashMap::new();
    for imported in &sides.import.courses {
        let Some(lead) = &imported.map_issue else {
            continue;
        };
        let Some(bi) = sides.base_course(imported) else {
            continue;
        };
        let course = &mut out.courses[bi];
        let first = course.stops.first().map(|s| s.control.as_str());
        if first == Some(lead.code.0.as_str()) && !course.legs.is_empty() {
            let stop = course.stops.remove(0);
            let leg = course.legs.remove(0);
            leads.insert(bi, Lead { stop, leg });
        }
    }
    (out, leads)
}

/// The position of a start or a map issue point of the project.
fn position_of<'a>(project: &'a Event, id: &str) -> Option<&'a MapPoint> {
    project
        .specials
        .iter()
        .find(|s| s.id() == id)
        .and_then(start_at)
        .or_else(|| {
            project
                .controls
                .iter()
                .find(|c| c.code.0 == id)
                .map(|c| &c.map_mm)
        })
}

/// The stop and leg of the project course's map issue point before the start: the base file's where the
/// project holds what the import made of them.
fn lead_of(
    project: &Event,
    p: &Course,
    imported: Option<&Course>,
    base: Option<&Lead>,
    shared: &HashMap<(&str, &str), &Lead>,
) -> Option<Lead> {
    let lead = p.map_issue.as_ref()?;
    let base = base.filter(|b| b.stop.control == lead.code.0).or_else(|| {
        shared
            .get(&(lead.code.0.as_str(), p.start.as_str()))
            .copied()
    });
    let was = imported.and_then(|i| i.map_issue.as_ref());
    let same_bends = was.is_some_and(|w| w.bends == lead.bends);
    if let (Some(base), Some(was)) = (base, was)
        && same_bends
        && same_leg_gaps(&was.leg_gaps, &lead.leg_gaps)
    {
        return Some(base.clone());
    }
    let mut path: Vec<MapPoint> = Vec::new();
    path.extend(position_of(project, &lead.code.0).cloned());
    path.extend(lead.bends.iter().cloned());
    path.extend(position_of(project, &p.start).cloned());
    let length = path
        .windows(2)
        .map(|w| (w[1].x - w[0].x).hypot(w[1].y - w[0].y))
        .sum();
    let mut leg = Leg {
        bends: super::raw_points(&lead.bends),
        gaps: super::file_leg_gaps(&lead.leg_gaps, Some(length)),
        marked_route: true,
        flag_part: None,
    };
    // The base file's own bend points where the bends did not move.
    if let Some(base) = base.filter(|_| same_bends) {
        leg.bends.clone_from(&base.leg.bends);
    }
    let stop = base.map_or_else(
        || Stop {
            control: lead.code.0.clone(),
            kind: None,
            number: None,
            number_text_at: None,
            circle_gaps: Vec::new(),
            map_flip: false,
            points: None,
        },
        |b| b.stop.clone(),
    );
    Some(Lead { stop, leg })
}

/// Puts the map issue point before the start on the courses of a raw event made from `project` without a base
/// file (ADR 0137). A patch does this itself, from the base file's stops.
pub(super) fn add_leads(project: &Event, raw: &mut RawEvent) {
    let by_name: HashMap<&str, &Course> = project
        .courses
        .iter()
        .map(|c| (c.name.as_str(), c))
        .collect();
    let shared = HashMap::new();
    for out in &mut raw.courses {
        let Some(p) = by_name.get(out.name.as_str()) else {
            continue;
        };
        if let Some(lead) = lead_of(project, p, None, None, &shared) {
            out.stops.insert(0, lead.stop);
            out.legs.insert(0, lead.leg);
        }
    }
}

/// The course controls of an individual course by code, every visit in course order.
fn visits(course: &Course) -> HashMap<&str, Vec<&CourseControl>> {
    let mut out: HashMap<&str, Vec<&CourseControl>> = HashMap::new();
    if let CourseKind::Individual { controls } = &course.kind {
        for cc in controls {
            out.entry(cc.code.0.as_str()).or_default().push(cc);
        }
    }
    out
}

/// A start or finish: the base file's when unchanged, else the base control with the project's code and
/// position (its description is the project's if that changed, see the caller).
fn start_or_finish(
    out: &PControl<RawPoint>,
    b: &PControl<RawPoint>,
    same_code: bool,
    p_at: &MapPoint,
    i_at: &MapPoint,
) -> PControl<RawPoint> {
    let mut c = b.clone();
    if !same_code {
        c.code = out.code.clone();
    }
    c.position = position(out.position, b.position, p_at, i_at);
    c
}

fn start_at(s: &SpecialObject) -> Option<&MapPoint> {
    match s {
        SpecialObject::Start { map_mm, .. } | SpecialObject::Finish { map_mm, .. } => Some(map_mm),
        _ => None,
    }
}

/// The position to write: per coordinate the base file's where the project's equals the import's, so
/// that a control moved along one axis keeps the other coordinate's bytes.
fn position(
    out: Option<RawPoint>,
    base: Option<RawPoint>,
    p: &MapPoint,
    imported: &MapPoint,
) -> Option<RawPoint> {
    match (out, base) {
        (Some(o), Some(b)) => Some(RawPoint {
            x_mm: if p.x == imported.x { b.x_mm } else { o.x_mm },
            y_mm: if p.y == imported.y { b.y_mm } else { o.y_mm },
        }),
        (out, _) => out,
    }
}

/// A control: the base file's when unchanged, else the base control with what changed.
fn control(
    out: &PControl<RawPoint>,
    b: &PControl<RawPoint>,
    p: &Control,
    imported: &Control,
) -> PControl<RawPoint> {
    let mut c = b.clone();
    if p.code != imported.code {
        c.code = out.code.clone();
    }
    c.position = position(out.position, b.position, &p.map_mm, &imported.map_mm);
    if p.kind != imported.kind {
        c.kind = out.kind;
    }
    if p.description != imported.description || p.kind != imported.kind {
        // The project holds the text of column F itself, so the exported description carries it.
        c.description = out.description.clone();
    }
    c
}

/// A course that differs from the import, with the base file's values for what did not change.
struct Changed<'a, 'b> {
    project: &'b Event,
    p: &'a Course,
    imported: &'a Course,
    b: &'a PCourse<RawPoint>,
    p_controls: &'b HashMap<&'a str, &'a Control>,
    i_controls: &'b HashMap<&'a str, &'a Control>,
    /// The legs of the imported course by pair of stops, every visit in course order.
    own: &'b HashMap<(String, String), Vec<Segment<'a>>>,
    direct: &'b HashMap<(String, String), Segment<'a>>,
    frame: &'b Frame,
}

impl Changed<'_, '_> {
    fn write(&self, mapped: &PCourse<RawPoint>) -> PCourse<RawPoint> {
        let (p, imported, b) = (self.p, self.imported, self.b);
        // A score course has no legs, bends or numbers to keep: the export of the project is the answer.
        if matches!(p.kind, CourseKind::Score { .. }) {
            return mapped.clone();
        }
        // The print scale as imported: the base file's, with its ratio.
        let base_print = PrintScale {
            hint: b.print_scale_hint,
            ratio: if self.frame.rescaled {
                mapped.course_obj_ratio.unwrap_or(1.0)
            } else {
                b.course_obj_ratio.unwrap_or(1.0)
            },
        };
        let same_print = p.planned_print_scale == imported.planned_print_scale;
        let mapped = if same_print {
            raw_course(
                self.p_controls,
                p,
                self.frame.kind,
                base_print,
                mapped.id,
                &leg_lengths(self.project, p),
            )
        } else {
            mapped.clone()
        };

        let CourseKind::Individual { controls: ccs } = &p.kind else {
            return mapped;
        };
        let codes: Vec<&str> = mapped.stops.iter().map(|s| s.control.as_str()).collect();
        let p_numbers = shown_numbers(p, self.p_controls, self.frame.kind);
        let i_numbers = shown_numbers(imported, self.i_controls, self.frame.kind);
        let i_codes: Vec<&str> = match &imported.kind {
            CourseKind::Individual { controls } => {
                controls.iter().map(|c| c.code.0.as_str()).collect()
            }
            _ => Vec::new(),
        };

        // Stops: per visit of a control, the base stop of the same visit.
        let mut seen: HashMap<&str, usize> = HashMap::new();
        let mut stops = Vec::with_capacity(mapped.stops.len());
        for (j, stop) in mapped.stops.iter().enumerate() {
            let visit = seen.entry(stop.control.as_str()).or_insert(0);
            *visit += 1;
            let mut s = stop.clone();
            let base_stop = b
                .stops
                .iter()
                .filter(|x| x.control == stop.control)
                .nth(*visit - 1);
            if let Some(bs) = base_stop {
                s.number = bs.number;
                // A control of the course (not the start or finish): keep the base offset when the
                // number shows as imported, at the same sequence number and print scale.
                if same_print && !self.frame.rescaled && j > 0 && j <= ccs.len() {
                    let mine = p_numbers.get(j - 1).cloned().flatten();
                    let theirs = i_codes
                        .iter()
                        .enumerate()
                        .filter(|(_, c)| **c == stop.control)
                        .nth(*visit - 1)
                        .and_then(|(i, _)| i_numbers.get(i).cloned().flatten());
                    if mine.is_some() && mine == theirs {
                        s.number_text_at = bs.number_text_at;
                    }
                }
            }
            stops.push(s);
        }

        // Legs: the base file's where bends, tape and flag part are as imported.
        let mut out_stops = Vec::with_capacity(stops.len());
        let mut legs = Vec::with_capacity(mapped.legs.len());
        let mut stops = stops.into_iter();
        if let Some(first) = stops.next() {
            out_stops.push(first);
        }
        for (k, stop) in stops.enumerate() {
            let (bends, taped, flag_part, gaps) = leg_of(p, ccs, k);
            let key = (codes[k].to_owned(), codes[k + 1].to_owned());
            let mapped_leg = &mapped.legs[k];
            // The course's own visits of the pair, else the leg another course draws between them.
            let candidates: Vec<&Segment<'_>> = match self.own.get(&key) {
                Some(visits) if !visits.is_empty() => visits.iter().collect(),
                _ => self.direct.get(&key).into_iter().collect(),
            };
            let exact = candidates.iter().find(|seg| {
                seg.bends == bends
                    && seg.taped == taped
                    && seg.flag_part == flag_part
                    && same_leg_gaps(seg.gaps, gaps)
            });
            let retaped = candidates
                .iter()
                .find(|seg| seg.bends == bends && seg.inner.is_empty());
            match (exact, retaped) {
                (Some(seg), _) => {
                    for (i, leg) in seg.legs.iter().enumerate() {
                        legs.push(leg.clone());
                        if let Some(inner) = seg.inner.get(i) {
                            out_stops.push(inner.clone());
                        }
                    }
                }
                (None, Some(seg)) => legs.push(changed_leg(seg, mapped_leg, flag_part, gaps)),
                (None, None) => legs.push(mapped_leg.clone()),
            }
            out_stops.push(stop);
        }

        // A value of the course data is the base file's when the project holds what the import made of it.
        PCourse {
            id: b.id,
            name: mapped.name.clone(),
            family: b.family.clone(),
            part: None,
            kind: b.kind,
            legs,
            stops: out_stops,
            climb_m: if p.climb_m == imported.climb_m {
                b.climb_m
            } else {
                mapped.climb_m
            },
            length_m: if p.length_override_m == imported.length_override_m {
                b.length_m
            } else {
                mapped.length_m
            },
            print_scale_hint: mapped.print_scale_hint,
            course_obj_ratio: mapped.course_obj_ratio,
            secondary_title: if p.secondary_title == imported.secondary_title {
                b.secondary_title.clone()
            } else {
                mapped.secondary_title.clone()
            },
            load: if p.load == imported.load {
                b.load
            } else {
                mapped.load
            },
            hide_from_reports: if p.hide_from_reports == imported.hide_from_reports {
                b.hide_from_reports
            } else {
                mapped.hide_from_reports
            },
            first_control_number: if p.first_control_number == imported.first_control_number {
                b.first_control_number
            } else {
                mapped.first_control_number
            },
            score_column: b.score_column,
        }
    }
}
