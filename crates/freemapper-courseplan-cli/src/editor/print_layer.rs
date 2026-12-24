// SPDX-License-Identifier: AGPL-3.0-or-later

//! The print preview: the course as `freemapper-render` draws it (ADR 0057, ADR 0046 D12/D13).
//!
//! The editor's own overlay (`overlay.rs`) is what the page edits; this module hands the same course to the
//! renderer's `overprint` and lets it paint the purple layers into the map image, read-only. Sizes and the
//! course factor are decided here, once: the renderer decides no scale policy (core ADR 0024).

use freemapper_course::{
    Control, ControlKind as FitKind, Course as FitCourse, CourseFilter,
    CourseKind as FitCourseKind, CourseSource, FittedEvent, Leg, LegFlagKind, LegFlagPart,
    SourceFormat, Special, Stop,
};
use freemapper_courseplan::course::{CourseError, course_legs};
use freemapper_courseplan::map::{MapIndex, MapKind};
use freemapper_courseplan::numbers::GapRange;
pub(super) use freemapper_courseplan::numbers::course_factor;
use freemapper_courseplan::omap::MapCoord;
use freemapper_courseplan_model::{
    CircleGap, ControlKind, Course, CourseKind, Event, FlagKind, MapPoint, SpecialObject,
};
use freemapper_printrules::scale::course_symbols;
use freemapper_render::overprint::{CourseSymbolSizes, WhiteOutClips, overprint, white_out_clips};
use freemapper_render::page::{Overprint, PaperBox};

use super::map_view::Affine;
use super::overlay::overlay;

/// The sizes of the course symbols in print mm at the base scale of `kind`: the `iof-print` values of
/// freemapper-printrules (ISSprOM 2019-2 section 4.7 for sprint and schoolyard maps, ISOM 2017-2 section 3.7 for
/// forest maps), the ones freemapper-print draws with. The checks and the overlay take circle, line and number
/// height from `numbers::overprint_sizes`; a test keeps the two equal.
pub(super) fn course_symbol_sizes(kind: MapKind) -> CourseSymbolSizes {
    course_symbols(kind, kind.base_scale()).0
}

fn coord(p: &MapPoint) -> MapCoord {
    let mm = |v: f64| (v * 1000.0).round() as i32;
    MapCoord::new(mm(p.x), mm(p.y))
}

fn coords(list: &[MapPoint]) -> Vec<MapCoord> {
    list.iter().map(coord).collect()
}

fn filter(courses: &[String]) -> CourseFilter {
    if courses.is_empty() {
        CourseFilter::All
    } else {
        CourseFilter::Only(courses.to_vec())
    }
}

/// The code the start and the finish of a course get as controls of the fitted event. It starts with a control
/// character, which no control code has, so it cannot clash with one.
fn terminal_code(role: &str, id: &str) -> String {
    format!("\u{1}{role}:{id}")
}

fn special(special: &SpecialObject) -> Option<Special<MapCoord>> {
    let id = None;
    Some(match special {
        SpecialObject::Start { .. } | SpecialObject::Finish { .. } => return None,
        // Drawn by task 7 of S3b (ADR 0116).
        SpecialObject::RegistrationMark { .. }
        | SpecialObject::OptionalCrossing { .. }
        | SpecialObject::TemporaryConstruction { .. }
        | SpecialObject::Image { .. }
        | SpecialObject::Descriptions { .. } => return None,
        SpecialObject::Rectangle {
            from,
            to,
            corner_radius_mm,
            courses,
            ..
        } => Special::Rectangle {
            id,
            from: coord(from),
            to: coord(to),
            corner_radius_mm: *corner_radius_mm,
            courses: filter(courses),
        },
        SpecialObject::Ellipse {
            from, to, courses, ..
        } => Special::Ellipse {
            id,
            from: coord(from),
            to: coord(to),
            courses: filter(courses),
        },
        SpecialObject::Boundary {
            points, courses, ..
        } => Special::Boundary {
            id,
            path: coords(points),
            courses: filter(courses),
        },
        SpecialObject::Line {
            points, courses, ..
        } => Special::Line {
            id,
            path: coords(points),
            courses: filter(courses),
        },
        // Core's overprint draws nothing for it; `white_out_masks` makes its mask for the preview.
        SpecialObject::WhiteOut {
            polygon, courses, ..
        } => Special::WhiteOut {
            id,
            rings: vec![coords(polygon)],
            courses: filter(courses),
        },
        SpecialObject::Text {
            map_mm,
            text,
            size_mm,
            courses,
            ..
        } => Special::Text {
            id,
            pt: coord(map_mm),
            text: text.clone(),
            size_mm: *size_mm,
            courses: filter(courses),
        },
        SpecialObject::MarkedRoute {
            points, courses, ..
        } => Special::MarkedRoute {
            id,
            path: coords(points),
            courses: filter(courses),
        },
        SpecialObject::OutOfBoundsArea {
            polygon, courses, ..
        } => Special::OutOfBounds {
            id,
            rings: vec![coords(polygon)],
            courses: filter(courses),
        },
        SpecialObject::ForbiddenRoute {
            points, courses, ..
        } => Special::ForbiddenRoute {
            id,
            path: coords(points),
            courses: filter(courses),
        },
        SpecialObject::DangerousArea {
            polygon, courses, ..
        } => Special::Dangerous {
            id,
            rings: vec![coords(polygon)],
            courses: filter(courses),
        },
        SpecialObject::FirstAid {
            map_mm, courses, ..
        } => Special::FirstAid {
            id,
            pt: coord(map_mm),
            courses: filter(courses),
        },
        SpecialObject::Water {
            map_mm, courses, ..
        } => Special::Water {
            id,
            pt: coord(map_mm),
            courses: filter(courses),
        },
    })
}

/// The event as the renderer takes it: the controls, the start and finish of `course` as controls of their own,
/// the course with its legs, and the special objects. Only individual courses; the caller has checked that with
/// `course_legs`.
fn fitted(
    event: &Event,
    course: &Course,
    legs: &[freemapper_courseplan::course::LegGeometry],
) -> FittedEvent {
    let CourseKind::Individual { controls: visits } = &course.kind else {
        unreachable!("course_legs refuses other kinds");
    };
    let at = |want_start: bool| {
        event.specials.iter().find_map(|s| match s {
            SpecialObject::Start { id, map_mm, .. } if want_start && *id == course.start => {
                Some(coord(map_mm))
            }
            SpecialObject::Finish { id, map_mm, .. } if !want_start && *id == course.finish => {
                Some(coord(map_mm))
            }
            _ => None,
        })
    };
    let (start, finish) = (
        terminal_code("start", &course.start),
        terminal_code("finish", &course.finish),
    );
    let mut controls: Vec<Control<MapCoord>> = event
        .controls
        .iter()
        .map(|c| Control {
            id: None,
            code: c.code.0.clone(),
            kind: match c.kind {
                ControlKind::Control => FitKind::Control,
                ControlKind::CrossingPoint | ControlKind::MapIssue => FitKind::CrossingPoint,
                ControlKind::MapExchange => FitKind::MapExchange,
            },
            position: Some(coord(&c.map_mm)),
            geo: None,
            map_issue: None,
            description: None,
        })
        .collect();
    for (code, kind, position) in [
        (&start, FitKind::Start, at(true)),
        (&finish, FitKind::Finish, at(false)),
    ] {
        controls.push(Control {
            id: None,
            code: code.clone(),
            kind,
            position,
            geo: None,
            map_issue: None,
            description: None,
        });
    }
    let stop = |code: &str, gaps: &[CircleGap]| Stop {
        control: code.to_owned(),
        kind: None,
        number: None,
        number_text_at: None,
        circle_gaps: gaps.iter().map(|g| (g.start, g.end)).collect(),
        map_flip: false,
        points: None,
    };
    // A map issue point before the start leads the stops, with its marked leg (ADR 0131).
    let lead = course
        .map_issue
        .as_ref()
        .filter(|l| event.controls.iter().any(|c| c.code == l.code));
    let lead_leg = lead.map(|l| Leg {
        bends: coords(&l.bends),
        gaps: l.leg_gaps.iter().map(|g| (g.from, g.to)).collect(),
        marked_route: true,
        flag_part: None,
    });
    let stops = lead
        .map(|l| stop(&l.code.0, &[]))
        .into_iter()
        .chain(std::iter::once(stop(&start, &[])))
        .chain(visits.iter().map(|v| stop(&v.code.0, &v.circle_gaps)))
        .chain(std::iter::once(stop(&finish, &course.finish_circle_gaps)))
        .collect();
    // The gaps of the leg `after` stops into the course: the start's, then those of the control that leaves.
    let leg_gaps = |after: usize| -> Vec<(f64, f64)> {
        let gaps = match after.checked_sub(1) {
            None => &course.start_leg_gaps[..],
            Some(k) => visits.get(k).map_or(&[][..], |v| &v.leg_gaps[..]),
        };
        gaps.iter().map(|g| (g.from, g.to)).collect()
    };
    let course_legs = legs.iter().enumerate().map(|(after, leg)| {
        let bends = coords(&leg.points[1..leg.points.len().saturating_sub(1).max(1)]);
        // The renderer draws no partial flagging; it is handed over with the course it belongs to.
        let flag_part = leg.flag_part.and_then(|part| {
            Some(LegFlagPart {
                kind: match part.kind {
                    FlagKind::Beginning => LegFlagKind::Beginning,
                    FlagKind::End => LegFlagKind::End,
                    FlagKind::Middle => LegFlagKind::IssuePointMiddle,
                },
                at: *bends.get(usize::from(part.bend))?,
            })
        });
        Leg {
            bends,
            gaps: leg_gaps(after),
            marked_route: leg.taped,
            flag_part,
        }
    });
    let fit_legs = lead_leg.into_iter().chain(course_legs).collect();
    let fit_course = FitCourse {
        id: None,
        name: course.name.clone(),
        family: None,
        kind: FitCourseKind::Normal,
        legs: fit_legs,
        stops,
        climb_m: None,
        length_m: None,
        print_scale_hint: None,
        course_obj_ratio: None,
        secondary_title: None,
        load: None,
        hide_from_reports: false,
        first_control_number: course.first_control_number,
        ..Default::default()
    };
    FittedEvent {
        controls,
        courses: vec![fit_course],
        specials: event.specials.iter().filter_map(special).collect(),
        source: CourseSource {
            format: SourceFormat::IofXml,
            event_name: None,
            map_scale: None,
            item_scaling: None,
            event_date: None,
            organiser: None,
        },
        notes: Vec::new(),
    }
}

/// The renderer's overprint of the named course in page mm, as `RenderedPage::overprint` takes it after
/// `overprint::on_map`. The number centres are those of the overlay, which come from the same placement code as
/// the checks.
///
/// # Errors
/// [`CourseError`] for an unknown course, a course kind that is not an individual course, and a course that
/// names a start, finish or control the event lacks.
pub(super) fn course_overprint(
    event: &Event,
    name: &str,
    index: &MapIndex,
    map_scale: u32,
    kind: MapKind,
    gaps: GapRange,
    mapping: Affine,
) -> Result<Overprint, CourseError> {
    let course = event
        .courses
        .iter()
        .find(|c| c.name == name)
        .ok_or_else(|| CourseError::UnknownCourse(name.to_owned()))?;
    let legs = course_legs(event, course)?;
    let numbers: Vec<(String, (f64, f64))> =
        overlay(event, Some(name), index, map_scale, kind, gaps)?
            .numbers
            .into_iter()
            .map(|n| (n.code, mapping.to_page(n.centre)))
            .collect();
    let fit = fitted(event, course, &legs);
    let to_page = |c: MapCoord| {
        mapping.to_page(MapPoint {
            x: f64::from(c.x) / 1000.0,
            y: f64::from(c.y) / 1000.0,
        })
    };
    Ok(overprint(
        &fit.courses[0],
        &fit,
        &numbers,
        to_page,
        &course_symbol_sizes(kind),
        course_factor(kind, map_scale),
    ))
}

/// The masks of the white-outs that apply to course `name`, for `RenderedPage::map_clips`: one clip per ring, so
/// that overlapping white-outs hide the union (core ADR 0054). Core's `overprint` draws nothing for a white-out,
/// because freemapper-print masks them by its own assignment; the preview does not, so it adds these.
///
/// # Errors
/// [`CourseError`] as for [`course_overprint`].
pub(super) fn white_out_masks(
    event: &Event,
    name: &str,
    mapping: Affine,
    frame: PaperBox,
) -> Result<WhiteOutClips, CourseError> {
    let course = event
        .courses
        .iter()
        .find(|c| c.name == name)
        .ok_or_else(|| CourseError::UnknownCourse(name.to_owned()))?;
    let legs = course_legs(event, course)?;
    let fit = fitted(event, course, &legs);
    let to_page = |c: MapCoord| {
        mapping.to_page(MapPoint {
            x: f64::from(c.x) / 1000.0,
            y: f64::from(c.y) / 1000.0,
        })
    };
    Ok(white_out_clips(name, &fit, to_page, frame))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editor::map_view::MapView;
    use crate::editor::overlay::CourseOverlay;
    use crate::editor::render_map::RenderMap;
    use freemapper_courseplan::omap::read::read_map_file;
    use freemapper_courseplan_model::{ControlCode, CourseControl, IssueLead, ProjectFile};
    use freemapper_render::overprint::number_size;
    use freemapper_render::page::Shape;

    const TOLERANCE_MM: f64 = 0.01;

    type Pt = (f64, f64);

    struct Setup {
        event: Event,
        index: MapIndex,
        map: RenderMap,
        scale: u32,
        kind: MapKind,
    }

    fn setup(change: impl FnOnce(&mut Event)) -> Setup {
        let project = format!(
            "{}/../../tests/fixtures/luebeck-sprint/luebeck-sprint.courseplan.toml",
            env!("CARGO_MANIFEST_DIR")
        );
        let file = ProjectFile::load(std::path::Path::new(&project)).unwrap();
        let doc = read_map_file(&file.map_path()).unwrap();
        let index = MapIndex::from_document(&doc);
        let kind = freemapper_courseplan::map::map_kind_for_file(&doc, &file.map_path());
        let mut event = file.event;
        change(&mut event);
        Setup {
            map: RenderMap::new(&doc, &index).unwrap(),
            scale: doc.georef.scale_denominator,
            event,
            index,
            kind,
        }
    }

    /// The richer event: a crossing point, bends, a marked leg and special objects.
    fn rich(event: &mut Event) {
        let p = |x: f64, y: f64| MapPoint { x, y };
        event.controls.push(freemapper_courseplan_model::Control {
            issue_at: Default::default(),
            punch: None,
            code: ControlCode("X1".into()),
            kind: ControlKind::CrossingPoint,
            map_mm: p(-40.0, -30.0),
            description: Default::default(),
            number: None,
            ppen_id: None,
            sheet: Default::default(),
        });
        let CourseKind::Individual { controls } = &mut event.courses[0].kind else {
            unreachable!()
        };
        controls.insert(
            1,
            CourseControl {
                exchange: false,
                flip: false,
                circle_gaps: Vec::new(),
                leg_gaps: Vec::new(),
                code: ControlCode("X1".into()),
                number: None,
                bends: vec![p(-45.0, -20.0)],
                taped: false,
                flag_part: None,
                sheet_after: None,
                sheet_before: None,
            },
        );
        controls[0].bends = vec![p(-60.0, -20.0), p(-55.0, -30.0)];
        controls[3].taped = true;
        controls[0].circle_gaps = vec![
            CircleGap {
                start: 30.0,
                end: 90.0,
            },
            CircleGap {
                start: 180.0,
                end: 200.0,
            },
        ];
        controls[0].leg_gaps = vec![freemapper_courseplan_model::LegGap {
            from: 8.0,
            to: 10.0,
        }];
        controls[2].circle_gaps = vec![CircleGap {
            start: 330.0,
            end: 390.0,
        }];
        event.courses[0].finish_circle_gaps = vec![CircleGap {
            start: 100.0,
            end: 150.0,
        }];
        event.courses[0].start_bends = vec![p(-80.0, 0.0)];
        for s in [
            SpecialObject::MarkedRoute {
                id: "M1".into(),
                ppen_id: None,
                points: vec![p(-30.0, 0.0), p(-20.0, 5.0)],
                courses: vec![],
            },
            SpecialObject::OutOfBoundsArea {
                id: "O1".into(),
                ppen_id: None,
                polygon: vec![p(-10.0, 20.0), p(0.0, 20.0), p(0.0, 30.0)],
                courses: vec!["A".into()],
            },
            SpecialObject::Water {
                id: "W1".into(),
                ppen_id: None,
                map_mm: p(-70.0, 20.0),
                courses: vec![],
            },
            SpecialObject::Boundary {
                id: "B1".into(),
                ppen_id: None,
                points: vec![p(-30.0, 40.0), p(-10.0, 45.0), p(0.0, 40.0)],
                courses: vec![],
            },
            SpecialObject::Line {
                id: "L1".into(),
                ppen_id: None,
                points: vec![p(10.0, 40.0), p(25.0, 50.0)],
                appearance: None,
                courses: vec!["A".into()],
            },
            SpecialObject::Text {
                id: "T1".into(),
                ppen_id: None,
                map_mm: p(-60.0, 50.0),
                text: "Wasser".into(),
                size_mm: 3.0,
                style: Default::default(),
                courses: vec![],
            },
        ] {
            event.specials.push(s);
        }
    }

    fn dist(a: Pt, b: Pt) -> f64 {
        (a.0 - b.0).hypot(a.1 - b.1)
    }

    fn mean(path: &[Pt]) -> Pt {
        let n = path.len() as f64;
        (
            path.iter().map(|p| p.0).sum::<f64>() / n,
            path.iter().map(|p| p.1).sum::<f64>() / n,
        )
    }

    struct Parts {
        /// Centre and radius of every closed stroke of more than three points.
        circles: Vec<(Pt, f64)>,
        /// Centre and first corner of every closed three-point stroke.
        triangles: Vec<(Pt, Pt)>,
        /// Every open stroke.
        lines: Vec<Vec<Pt>>,
        /// Text and centre of the number boxes.
        numbers: Vec<(String, Pt)>,
        /// Text, origin and font size of every text shape.
        texts: Vec<(String, Pt, f64)>,
    }

    fn parts(o: &Overprint, number_h: f64) -> Parts {
        let mut p = Parts {
            circles: vec![],
            triangles: vec![],
            lines: vec![],
            numbers: vec![],
            texts: vec![],
        };
        for shape in o.lower.iter().chain(&o.upper) {
            match shape {
                Shape::Stroke {
                    path, closed: true, ..
                } if path.len() == 3 => p.triangles.push((mean(path), path[0])),
                Shape::Stroke {
                    path, closed: true, ..
                } => {
                    let c = mean(path);
                    p.circles.push((c, dist(c, path[0])));
                }
                Shape::Stroke {
                    path,
                    closed: false,
                    ..
                } => p.lines.push(path.clone()),
                Shape::Text {
                    origin, text, size, ..
                } => {
                    p.texts.push((text.clone(), *origin, *size));
                    let (w, h) = number_size(text, number_h);
                    p.numbers
                        .push((text.clone(), (origin.0 + w / 2.0, origin.1 - h / 2.0)));
                }
                _ => {}
            }
        }
        p
    }

    fn path_length(path: &[Pt]) -> f64 {
        path.windows(2).map(|w| dist(w[0], w[1])).sum()
    }

    /// The point `along` mm from the start of `path`.
    fn point_at(path: &[Pt], along: f64) -> Pt {
        let mut left = along;
        for w in path.windows(2) {
            let seg = dist(w[0], w[1]);
            if left <= seg {
                let t = if seg == 0.0 { 0.0 } else { left / seg };
                return (
                    w[0].0 + t * (w[1].0 - w[0].0),
                    w[0].1 + t * (w[1].1 - w[0].1),
                );
            }
            left -= seg;
        }
        *path.last().unwrap()
    }

    fn on_path(p: Pt, path: &[Pt]) -> bool {
        path.windows(2).any(|w| {
            let (d, f) = (
                (w[1].0 - w[0].0, w[1].1 - w[0].1),
                (p.0 - w[0].0, p.1 - w[0].1),
            );
            let len2 = d.0 * d.0 + d.1 * d.1;
            let t = if len2 == 0.0 {
                0.0
            } else {
                ((f.0 * d.0 + f.1 * d.1) / len2).clamp(0.0, 1.0)
            };
            dist(p, (w[0].0 + t * d.0, w[0].1 + t * d.1)) <= TOLERANCE_MM
        })
    }

    fn near(a: Pt, b: Pt) -> bool {
        dist(a, b) <= TOLERANCE_MM
    }

    /// Each kept arc of a circle at `centre` with radius `r` is one open stroke that starts and ends where the
    /// overlay's arc does.
    fn arc_mismatches(
        lines: &[Vec<Pt>],
        centre: Pt,
        r: f64,
        arcs: &[[f64; 2]],
        miss: &mut impl FnMut(String),
    ) {
        let at = |deg: f64| {
            (
                centre.0 + r * deg.to_radians().cos(),
                centre.1 + r * deg.to_radians().sin(),
            )
        };
        for &[a, b] in arcs {
            let found = lines
                .iter()
                .any(|l| near(l[0], at(a)) && near(l[l.len() - 1], at(b)));
            if !found {
                miss(format!("no arc from {a} to {b} degrees at r {r:.3}"));
            }
        }
    }

    fn compare(s: &Setup, name: &str, mismatches: &mut Vec<String>) -> CourseOverlay {
        let map = s.map.mapping();
        let page = |p: &MapPoint| map.to_page(p.clone());
        let course = s.event.courses.iter().find(|c| c.name == name).unwrap();
        let overlay = overlay(
            &s.event,
            Some(name),
            &s.index,
            s.scale,
            s.kind,
            GapRange::DEFAULT,
        )
        .unwrap();
        let o = course_overprint(
            &s.event,
            name,
            &s.index,
            s.scale,
            s.kind,
            GapRange::DEFAULT,
            map,
        )
        .unwrap();
        let got = parts(&o, overlay.sizes.number_h);
        assert!(
            !overlay.controls.is_empty() && !overlay.legs.is_empty() && !overlay.numbers.is_empty(),
            "the course {name} has nothing to compare"
        );
        let mut miss = |what: String| mismatches.push(format!("{name}: {what}"));

        // Control circles: centre and radius.
        for c in overlay.controls.iter().filter(|c| c.kind == "control") {
            let at = page(&c.at);
            if let Some(arcs) = &c.arcs {
                arc_mismatches(&got.lines, at, overlay.sizes.circle_r, arcs, &mut |m| {
                    miss(format!("control {}: {m}", c.code));
                });
                continue;
            }
            match got.circles.iter().find(|(m, _)| near(*m, at)) {
                None => miss(format!("control {}: no circle at {at:?}", c.code)),
                Some((m, r)) => {
                    if (r - overlay.sizes.circle_r).abs() > TOLERANCE_MM {
                        miss(format!(
                            "control {}: circle radius {r:.3}, overlay {:.3} (centre {m:?})",
                            c.code, overlay.sizes.circle_r
                        ));
                    }
                }
            }
        }
        // Start: centre, circumradius, direction.
        for st in &overlay.starts {
            let at = page(&st.at);
            match got.triangles.iter().find(|(m, _)| near(*m, at)) {
                None => miss(format!("start {}: no triangle at {at:?}", st.id)),
                Some((m, corner)) => {
                    let r = dist(*m, *corner);
                    if (r - overlay.sizes.start_r).abs() > TOLERANCE_MM {
                        miss(format!(
                            "start {}: circumradius {r:.3}, overlay {:.3}",
                            st.id, overlay.sizes.start_r
                        ));
                    }
                    let angle = (-(corner.1 - m.1)).atan2(corner.0 - m.0).to_degrees();
                    if (angle - st.angle_deg).abs() > TOLERANCE_MM {
                        miss(format!(
                            "start {}: direction {angle:.3} deg, overlay {:.3}",
                            st.id, st.angle_deg
                        ));
                    }
                }
            }
        }
        // Finish: two circles at the centre.
        for f in &overlay.finishes {
            let at = page(&f.at);
            if let Some(arcs) = &f.arcs {
                for r in [overlay.sizes.finish_inner_r, overlay.sizes.finish_outer_r] {
                    arc_mismatches(&got.lines, at, r, arcs, &mut |m| {
                        miss(format!("finish {}: {m}", f.id));
                    });
                }
                continue;
            }
            let mut radii: Vec<f64> = got
                .circles
                .iter()
                .filter(|(m, _)| near(*m, at))
                .map(|c| c.1)
                .collect();
            radii.sort_by(f64::total_cmp);
            let want = [overlay.sizes.finish_inner_r, overlay.sizes.finish_outer_r];
            if radii.len() != 2
                || radii
                    .iter()
                    .zip(want)
                    .any(|(r, w)| (r - w).abs() > TOLERANCE_MM)
            {
                miss(format!(
                    "finish {}: radii {radii:?}, overlay {want:?}",
                    f.id
                ));
            }
        }
        // Legs: the drawn part. An unmarked leg is one open stroke whose points are the drawn part's; a marked leg is
        // dashes, the first of each period starting where the overlay's dashes start. Every leg is compared.
        for leg in &overlay.legs {
            // Core 0.45 draws a leg flagged in part (dashed part, solid rest); the editor preview does not yet, so
            // that one leg is left out of the comparison (ADR 0119).
            if leg.after == 0 && course.start_flag_part.is_some() {
                continue;
            }
            if let (Some(pieces), false) = (&leg.pieces, leg.taped) {
                if pieces.is_empty() {
                    miss(format!(
                        "leg after {}: the overlay draws no piece",
                        leg.after
                    ));
                }
                for piece in pieces {
                    let want: Vec<Pt> = piece.iter().map(page).collect();
                    let found = got.lines.iter().any(|l| {
                        l.len() == want.len() && l.iter().zip(&want).all(|(a, b)| near(*a, *b))
                    });
                    if !found {
                        miss(format!("leg after {}: piece {want:?} not drawn", leg.after));
                    }
                }
                continue;
            }
            let want: Vec<Pt> = leg.drawn.iter().map(page).collect();
            if want.len() < 2 {
                miss(format!(
                    "leg after {}: the overlay draws {want:?}",
                    leg.after
                ));
                continue;
            }
            if leg.taped {
                let (dash, gap) = (overlay.sizes.dash, overlay.sizes.dash_gap);
                let total = path_length(&want);
                let mut expected = 0;
                let mut start = 0.0;
                while start < total - 1e-9 {
                    expected += 1;
                    let at = point_at(&want, start);
                    let length = dash.min(total - start);
                    let found = got
                        .lines
                        .iter()
                        .any(|l| near(l[0], at) && (path_length(l) - length).abs() <= TOLERANCE_MM);
                    if !found {
                        miss(format!(
                            "taped leg after {}: no dash of {length:.3} at {at:?}",
                            leg.after
                        ));
                    }
                    start += dash + gap;
                }
                let dashes = got
                    .lines
                    .iter()
                    .filter(|l| path_length(l) <= dash + TOLERANCE_MM && on_path(l[0], &want))
                    .count();
                if dashes != expected {
                    miss(format!(
                        "taped leg after {}: {dashes} dashes, overlay {expected}",
                        leg.after
                    ));
                }
                continue;
            }
            let found = got
                .lines
                .iter()
                .find(|l| l.len() == want.len() && l.iter().zip(&want).all(|(a, b)| near(*a, *b)));
            if found.is_none() {
                let near_start = got.lines.iter().find(|l| near(l[0], want[0]));
                miss(format!(
                    "leg after {}: drawn part {want:?}, renderer {near_start:?}",
                    leg.after
                ));
            }
        }
        // Crossing points: the way through, the length of the symbol.
        for c in overlay
            .controls
            .iter()
            .filter(|c| c.kind == "crossing_point")
        {
            let at = page(&c.at);
            let strokes: Vec<&Vec<Pt>> = got
                .lines
                .iter()
                .filter(|l| l.len() > 3 && dist(mean(l), at) <= overlay.sizes.crossing / 2.0)
                .collect();
            if strokes.len() != 2 {
                miss(format!(
                    "crossing point {}: {} strokes",
                    c.code,
                    strokes.len()
                ));
                continue;
            }
            let angle = c.angle_deg.unwrap_or(f64::NAN);
            for l in strokes {
                let (first, last) = (l[0], l[l.len() - 1]);
                let chord = dist(first, last);
                let turned = (last.1 - first.1).atan2(last.0 - first.0).to_degrees();
                let off = ((turned + angle + 180.0).rem_euclid(360.0) - 180.0).abs();
                if (chord - overlay.sizes.crossing).abs() > TOLERANCE_MM || off > 0.1 {
                    miss(format!(
                        "crossing point {}: length {chord:.3} turned {turned:.2}, overlay {:.3} turned {:.2}",
                        c.code, overlay.sizes.crossing, -angle
                    ));
                }
            }
        }
        // Numbers: the centre and the size of the box. The renderer's size is the one the placement uses.
        for n in &overlay.numbers {
            let at = page(&MapPoint {
                x: n.centre.x,
                y: n.centre.y,
            });
            let found = got
                .numbers
                .iter()
                .any(|(t, c)| *t == n.text && near(*c, at));
            if !found {
                miss(format!(
                    "number {} ({}): no box centred at {at:?}",
                    n.index, n.text
                ));
            }
            let (w, h) = number_size(&n.text, overlay.sizes.number_h);
            if (w - n.w).abs() > TOLERANCE_MM || (h - n.h).abs() > TOLERANCE_MM {
                miss(format!(
                    "number {} ({}): overlay box {:.3} x {:.3}, renderer {w:.3} x {h:.3}",
                    n.index, n.text, n.w, n.h
                ));
            }
        }
        // Boundary and line: the renderer draws the points as one open stroke. Text: the first line starts at the
        // corner, its baseline one ascent below it, at the overlay's size.
        for sp in &overlay.specials {
            match sp.kind {
                "boundary" | "line" => {
                    let want: Vec<Pt> = sp.points.iter().map(page).collect();
                    let found = got.lines.iter().any(|l| {
                        l.len() == want.len() && l.iter().zip(&want).all(|(a, b)| near(*a, *b))
                    });
                    if !found {
                        miss(format!("{} {}: no stroke along {want:?}", sp.kind, sp.id));
                    }
                }
                "text" => {
                    let corner = page(&sp.points[0]);
                    let unit = dist(
                        page(&MapPoint { x: 0.0, y: 0.0 }),
                        page(&MapPoint { x: 1.0, y: 0.0 }),
                    );
                    let size = sp.size_mm.unwrap_or(f64::NAN) * unit;
                    let want = (corner.0, corner.1 + freemapper_render::fonts::ASCENT * size);
                    let found = got.texts.iter().any(|(t, at, sz)| {
                        Some(t) == sp.text.as_ref()
                            && near(*at, want)
                            && (sz - size).abs() <= TOLERANCE_MM
                    });
                    if !found {
                        miss(format!(
                            "text {}: no glyph run at {want:?}, size {size:.3}",
                            sp.id
                        ));
                    }
                }
                _ => {}
            }
        }
        let _ = course;
        overlay
    }

    /// The mismatches of every course of the example, as a map of `kind` at 1:`scale`. The map file is the
    /// sprint map of the example; only the kind and the scale the symbols are sized for change, which is what
    /// a forest or schoolyard project differs by in the overlay and the print layer.
    fn all_mismatches(change: impl FnOnce(&mut Event), kind: MapKind, scale: u32) -> Vec<String> {
        let mut s = setup(change);
        s.kind = kind;
        s.scale = scale;
        let mut out = Vec::new();
        let names: Vec<String> = s.event.courses.iter().map(|c| c.name.clone()).collect();
        for name in names {
            compare(&s, &name, &mut out);
        }
        out
    }

    const CASES: [(MapKind, u32); 5] = [
        (MapKind::Sprint, 4000),
        (MapKind::Sprint, 3000),
        (MapKind::Sprint, 5000),
        (MapKind::Schoolyard, 1000),
        (MapKind::Forest, 10000),
    ];

    #[test]
    fn the_leg_from_the_map_issue_point_is_printed_as_a_marked_route() {
        let dashes_of = |lead: bool| {
            let s = setup(|event| {
                if lead {
                    let start = event
                        .specials
                        .iter()
                        .find_map(|x| match x {
                            SpecialObject::Start { map_mm, .. } => Some(map_mm.clone()),
                            _ => None,
                        })
                        .unwrap();
                    event.controls.push(freemapper_courseplan_model::Control {
                        issue_at: Default::default(),
                        punch: None,
                        ppen_id: None,
                        code: ControlCode("ISSUE1".to_owned()),
                        kind: freemapper_courseplan_model::ControlKind::MapIssue,
                        map_mm: MapPoint {
                            x: start.x - 30.0,
                            y: start.y,
                        },
                        description: Default::default(),
                        number: None,
                        sheet: Default::default(),
                    });
                    event.courses[0].map_issue =
                        Some(IssueLead::new(ControlCode("ISSUE1".to_owned())));
                }
            });
            let name = s.event.courses[0].name.clone();
            let mapping = s.map.mapping();
            course_overprint(
                &s.event,
                &name,
                &s.index,
                s.scale,
                s.kind,
                GapRange::DEFAULT,
                mapping,
            )
            .unwrap()
            .upper
            .len()
        };
        // The dashes of the leg and nothing else move to the upper layer.
        assert!(dashes_of(true) > dashes_of(false) + 3);
    }

    #[test]
    fn overlay_matches_renderer_overprint() {
        for (kind, scale) in CASES {
            let out = all_mismatches(|_| {}, kind, scale);
            assert!(out.is_empty(), "{kind:?} 1:{scale}\n{}", out.join("\n"));
        }
    }

    /// Sprint at 1:5000 is no standard row: the sheet draws circles of 6.0 mm (diameter) there, so the overlay and
    /// the renderer both have a radius of 3.0 map mm, not 3.0 * 4000 / 5000 (ADR 0058).
    #[test]
    fn a_non_standard_scale_keeps_the_circles_at_the_sheets_6_mm() {
        let mut s = setup(|_| {});
        s.kind = MapKind::Sprint;
        s.scale = 5000;
        let (sheet, factor) = course_symbols(MapKind::Sprint, 5000);
        assert_eq!((sheet.circle_diameter_mm, factor), (6.0, 1.0));
        let mut out = Vec::new();
        let name = s.event.courses[0].name.clone();
        let o = compare(&s, &name, &mut out);
        assert!(out.is_empty(), "{}", out.join("\n"));
        assert!(
            (o.sizes.circle_r - 3.0).abs() < 1e-9,
            "{}",
            o.sizes.circle_r
        );
        let drawn = course_overprint(
            &s.event,
            &name,
            &s.index,
            5000,
            s.kind,
            GapRange::DEFAULT,
            s.map.mapping(),
        )
        .unwrap();
        let radii = parts(&drawn, o.sizes.number_h).circles;
        assert!(
            radii.iter().any(|(_, r)| (r - 3.0).abs() < 1e-3),
            "{radii:?}"
        );
        // 1:3000 is a standard row and grows by 4/3.
        s.scale = 3000;
        let mut out = Vec::new();
        let o = compare(&s, &name, &mut out);
        assert!(
            (o.sizes.circle_r - 4.0).abs() < 1e-9,
            "{}",
            o.sizes.circle_r
        );
    }

    #[test]
    fn overlay_matches_renderer_overprint_with_bends_crossing_points_and_specials() {
        for (kind, scale) in CASES {
            let out = all_mismatches(rich, kind, scale);
            assert!(out.is_empty(), "{kind:?} 1:{scale}\n{}", out.join("\n"));
        }
    }

    /// The renderer counts the numbers itself from the first control number, so it has to be told. A partial
    /// flagging is handed over too; core 0.45 draws it, the editor preview not yet (ADR 0119).
    #[test]
    fn print_layer_numbers_match_the_renderer_overprint_with_a_first_number_of_5() {
        let change = |event: &mut Event| {
            rich(event);
            event.courses[0].first_control_number = 5;
            event.courses[0].start_flag_part = Some(freemapper_courseplan_model::FlagPart {
                kind: freemapper_courseplan_model::FlagKind::End,
                bend: 0,
            });
        };
        for (kind, scale) in CASES {
            let out = all_mismatches(change, kind, scale);
            assert!(out.is_empty(), "{kind:?} 1:{scale}\n{}", out.join("\n"));
        }
        let s = setup(change);
        let course = &s.event.courses[0];
        let fit = fitted(&s.event, course, &course_legs(&s.event, course).unwrap());
        assert_eq!(fit.courses[0].first_control_number, 5);
        let part = fit.courses[0].legs[0]
            .flag_part
            .expect("the part is handed on");
        assert_eq!(part.kind, freemapper_course::LegFlagKind::End);
        assert_eq!(part.at, fit.courses[0].legs[0].bends[0]);
    }

    /// The test would pass trivially if the rich event lost its marked leg or its crossing point.
    #[test]
    fn the_rich_event_has_what_the_comparison_needs() {
        let s = setup(rich);
        let o = overlay(
            &s.event,
            Some("A"),
            &s.index,
            s.scale,
            s.kind,
            GapRange::DEFAULT,
        )
        .unwrap();
        assert!(o.legs.iter().any(|l| l.taped));
        assert!(o.controls.iter().any(|c| c.kind == "crossing_point"));
        assert!(
            o.controls
                .iter()
                .filter(|c| c.kind == "crossing_point")
                .all(|c| c.angle_deg.is_some())
        );
        assert!(o.legs.iter().all(|l| l.drawn.len() >= 2));
        assert!(o.controls.iter().any(|c| c.arcs.is_some()));
        assert!(o.finishes.iter().all(|f| f.arcs.is_some()));
        assert!(
            o.legs
                .iter()
                .any(|l| l.pieces.as_ref().is_some_and(|p| p.len() == 2))
        );
    }

    /// ADR 0057: the overlay cuts a leg at the start triangle's corner and the outer finish circle, the checks
    /// (ADR 0030) cut both ends at the circle radius. The two differ on purpose; this keeps the checks' cut where
    /// it is, so a later alignment of the overlay cannot move findings unnoticed.
    #[test]
    fn the_checks_cut_legs_at_the_circle_radius_the_overlay_does_not() {
        let s = setup(|_| {});
        let o = overlay(
            &s.event,
            Some("A"),
            &s.index,
            s.scale,
            s.kind,
            GapRange::DEFAULT,
        )
        .unwrap();
        let first = &o.legs[0];
        let start = first.points[0].clone();
        let by_checks = freemapper_courseplan::check::drawn_part(&first.points, o.sizes.circle_r);
        let at = |p: &MapPoint| (p.x - start.x).hypot(p.y - start.y);
        assert!((at(&by_checks[0]) - o.sizes.circle_r).abs() < 1e-6);
        assert!((at(&first.drawn[0]) - o.sizes.start_r).abs() < 2e-3);
        assert!(o.sizes.start_r > o.sizes.circle_r);
    }

    #[test]
    fn symbol_sizes_agree_with_the_numbers_module() {
        for kind in MapKind::ALL {
            let (sizes, base) = (
                course_symbol_sizes(kind),
                freemapper_courseplan::numbers::overprint_sizes(kind),
            );
            assert_eq!(sizes.circle_diameter_mm, base.circle_diameter_mm);
            assert_eq!(sizes.line_width_mm, base.line_width_mm);
            assert_eq!(sizes.number_height_mm, base.number_height_mm);
        }
    }

    #[test]
    fn a_map_without_scale_draws_at_base_size() {
        assert_eq!(course_factor(MapKind::Sprint, 0), 1.0);
        assert!((course_factor(MapKind::Sprint, 3000) - 4.0 / 3.0).abs() < 1e-12);
        // A scale inside the sprint range without a row of its own is enlarged like the map (core ADR 0051).
        assert_eq!(course_factor(MapKind::Sprint, 2000), 2.0);
        // Outside the range the base size stays (ADR 0058), not 4000 / 5000.
        assert_eq!(course_factor(MapKind::Sprint, 5000), 1.0);
    }

    /// Core's `overprint` draws nothing for a white-out (freemapper-print masks it by its own assignment). The
    /// print layer hands it over all the same; this pins that the overprint ignores it. The preview whitens the
    /// map by `white_out_masks`. When core starts to draw it in the overprint, this test fails: the mask would
    /// then be applied twice.
    #[test]
    fn white_out_is_handed_over_and_ignored_by_the_renderer() {
        let white_out = |event: &mut Event| {
            event.specials.push(SpecialObject::WhiteOut {
                id: "WO1".into(),
                ppen_id: None,
                polygon: vec![
                    MapPoint { x: -20.0, y: -20.0 },
                    MapPoint { x: 20.0, y: -20.0 },
                    MapPoint { x: 20.0, y: 20.0 },
                ],
                courses: vec![],
            });
        };
        let with = setup(white_out);
        let without = setup(|_| {});
        let handed: Vec<_> = with.event.specials.iter().filter_map(special).collect();
        assert!(
            handed
                .iter()
                .any(|s| matches!(s, Special::WhiteOut { rings, .. } if rings.len() == 1 && rings[0].len() == 3)),
            "the white-out is handed to the renderer"
        );
        let name = with.event.courses[0].name.clone();
        let draw = |s: &Setup| {
            course_overprint(
                &s.event,
                &name,
                &s.index,
                s.scale,
                s.kind,
                GapRange::DEFAULT,
                s.map.mapping(),
            )
            .unwrap()
        };
        assert_eq!(
            draw(&with),
            draw(&without),
            "core's overprint draws a white-out now; the preview masks it by `white_out_masks`, drop one of the two"
        );
    }

    fn shape(rectangle: bool, courses: &[&str]) -> SpecialObject {
        let (from, to) = (
            MapPoint { x: -60.0, y: -60.0 },
            MapPoint { x: -20.0, y: -35.0 },
        );
        let courses = courses.iter().map(|c| (*c).to_owned()).collect();
        if rectangle {
            SpecialObject::Rectangle {
                id: "RECT1".into(),
                ppen_id: None,
                from,
                to,
                corner_radius_mm: 2.0,
                appearance: None,
                courses,
            }
        } else {
            SpecialObject::Ellipse {
                id: "ELLIPSE1".into(),
                ppen_id: None,
                from,
                to,
                appearance: None,
                courses,
            }
        }
    }

    fn drawn_for(s: &Setup, course: &str) -> freemapper_render::page::Overprint {
        course_overprint(
            &s.event,
            course,
            &s.index,
            s.scale,
            s.kind,
            GapRange::DEFAULT,
            s.map.mapping(),
        )
        .unwrap()
    }

    #[test]
    fn a_rectangle_and_an_ellipse_are_drawn_in_the_preview_for_their_courses_only() {
        // The event gets a second course, a copy of the first under another name.
        let two_courses = |e: &mut Event| {
            let mut copy = e.courses[0].clone();
            copy.name = "Other".to_owned();
            e.courses.push(copy);
        };
        let plain = setup(two_courses);
        let name = plain.event.courses[0].name.clone();
        for rectangle in [true, false] {
            let all = setup(|e| {
                two_courses(e);
                e.specials.push(shape(rectangle, &[]));
            });
            assert_ne!(
                drawn_for(&all, &name),
                drawn_for(&plain, &name),
                "{rectangle}"
            );
            let one = setup(|e| {
                two_courses(e);
                e.specials.push(shape(rectangle, &[name.as_str()]));
            });
            assert_ne!(
                drawn_for(&one, &name),
                drawn_for(&plain, &name),
                "{rectangle}"
            );
            assert_eq!(
                drawn_for(&one, "Other"),
                drawn_for(&plain, "Other"),
                "{rectangle}"
            );
        }
    }

    fn white_out(id: &str, courses: &[&str], at: f64) -> SpecialObject {
        SpecialObject::WhiteOut {
            id: id.into(),
            ppen_id: None,
            polygon: vec![
                MapPoint { x: at, y: at },
                MapPoint {
                    x: at + 40.0,
                    y: at,
                },
                MapPoint {
                    x: at + 40.0,
                    y: at + 40.0,
                },
            ],
            courses: courses.iter().map(|c| (*c).to_owned()).collect(),
        }
    }

    fn masks(s: &Setup, course: &str) -> WhiteOutClips {
        white_out_masks(&s.event, course, s.map.mapping(), s.map.clip_box()).unwrap()
    }

    fn whole(s: &Setup) -> crate::editor::map_view::PageRect {
        s.map.page_box()
    }

    #[test]
    fn white_out_clips_are_appended_to_map_clips_for_the_course() {
        let s = setup(|e| e.specials.push(white_out("WO1", &[], -60.0)));
        let name = s.event.courses[0].name.clone();
        let m = masks(&s, &name);
        assert_eq!(m.clips.len(), 1);
        assert!(!m.cut);
    }

    #[test]
    fn white_out_for_another_course_adds_no_clip() {
        let s = setup(|e| e.specials.push(white_out("WO1", &["nope"], -60.0)));
        let name = s.event.courses[0].name.clone();
        assert!(masks(&s, &name).clips.is_empty());
    }

    #[test]
    fn two_overlapping_white_outs_give_one_clip_each() {
        let s = setup(|e| {
            e.specials.push(white_out("WO1", &[], -60.0));
            e.specials.push(white_out("WO2", &[], -50.0));
        });
        let name = s.event.courses[0].name.clone();
        assert_eq!(masks(&s, &name).clips.len(), 2);
    }

    #[test]
    fn more_than_256_white_outs_are_cut_by_core_and_the_preview_says_nothing_new() {
        let s = setup(|e| {
            for i in 0..300 {
                e.specials.push(white_out(&format!("WO{i}"), &[], -60.0));
            }
        });
        let name = s.event.courses[0].name.clone();
        let m = masks(&s, &name);
        assert_eq!(m.clips.len(), 256);
        assert!(m.cut);
        // The preview renders all the same, without a limit message of its own.
        let o = course_overprint(
            &s.event,
            &name,
            &s.index,
            s.scale,
            s.kind,
            GapRange::DEFAULT,
            s.map.mapping(),
        )
        .unwrap();
        assert!(s.map.svg_with_course(whole(&s), 1.0, o, m.clips).is_ok());
    }

    #[test]
    fn preview_with_a_white_out_has_no_map_primitive_inside_it() {
        let s = setup(|e| e.specials.push(white_out("WO1", &[], -60.0)));
        let name = s.event.courses[0].name.clone();
        let draw = |with_masks: bool| {
            let o = course_overprint(
                &s.event,
                &name,
                &s.index,
                s.scale,
                s.kind,
                GapRange::DEFAULT,
                s.map.mapping(),
            )
            .unwrap();
            let clips = if with_masks {
                masks(&s, &name).clips
            } else {
                Vec::new()
            };
            s.map.svg_with_course(whole(&s), 1.0, o, clips).unwrap()
        };
        let (plain, masked) = (draw(false), draw(true));
        let count = |svg: &str| svg.matches("<clipPath").count();
        assert_eq!(count(&masked), count(&plain) + 1, "one clip path more");
        assert_ne!(plain, masked);
    }

    #[test]
    fn layer_order_and_clip_depth_are_those_of_a_page_without_white_outs() {
        let s = setup(|e| e.specials.push(white_out("WO1", &[], -60.0)));
        let name = s.event.courses[0].name.clone();
        let layer = || {
            course_overprint(
                &s.event,
                &name,
                &s.index,
                s.scale,
                s.kind,
                GapRange::DEFAULT,
                s.map.mapping(),
            )
            .unwrap()
        };
        let before = s
            .map
            .svg_with_course(whole(&s), 1.0, layer(), Vec::new())
            .unwrap();
        let m = masks(&s, &name).clips;
        let masked = s.map.svg_with_course(whole(&s), 1.0, layer(), m).unwrap();
        // The masks leave the course layer alone and are taken off the page again.
        let after = s
            .map
            .svg_with_course(whole(&s), 1.0, layer(), Vec::new())
            .unwrap();
        assert_eq!(before, after, "no stale mask stays on the page");
        let tail = |svg: &str| svg[svg.rfind("</g>").unwrap_or(0)..].to_owned();
        assert_eq!(
            tail(&before),
            tail(&masked),
            "the end of the page is the same"
        );
    }

    #[test]
    fn the_print_layer_has_the_courses_symbols() {
        let s = setup(rich);
        let o = course_overprint(
            &s.event,
            "A",
            &s.index,
            s.scale,
            s.kind,
            GapRange::DEFAULT,
            s.map.mapping(),
        )
        .unwrap();
        assert!(!o.lower.is_empty() && !o.upper.is_empty());
        assert!(matches!(
            course_overprint(
                &s.event,
                "nope",
                &s.index,
                s.scale,
                s.kind,
                GapRange::DEFAULT,
                s.map.mapping()
            ),
            Err(CourseError::UnknownCourse(_))
        ));
    }
}
