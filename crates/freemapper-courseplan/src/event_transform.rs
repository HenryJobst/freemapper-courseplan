// SPDX-License-Identifier: AGPL-3.0-or-later

//! Moves, scales and rotates every position of an event at once (ADR 0127).
//!
//! One similarity maps every point: scale about the pivot, rotate about the pivot, then move. The
//! angle and length fields that depend on the map follow: circle gaps and the direction of a
//! number placement turn with the rotation, leg gaps and text sizes grow with the scale. A result
//! that leaves the map changes nothing.

use freemapper_courseplan_model::{
    CircleGap, CourseControl, CourseKind, Event, LegGap, MapPoint, RelayPart,
};

use crate::edit::{EditError, Extra, apply, apply_extra, check_inside};
use crate::transform::{
    ANGLE_RANGE, FACTOR_RANGE, TransformError, bbox_centre, rotate_point, round_mm, scale_point,
};

/// What `transform_event` does to every position: scale about the pivot, rotate about the pivot
/// (clockwise on the paper, degrees), then move by `(dx, dy)` map millimetres, y down.
#[derive(Debug, Clone, PartialEq)]
pub struct EventTransform {
    pub dx: f64,
    pub dy: f64,
    /// One factor for both axes, 0.01 to 100.
    pub scale: f64,
    pub rotate_deg: f64,
    /// `None`: the centre of the bounding box of all controls and special objects.
    pub pivot: Option<MapPoint>,
}

impl Default for EventTransform {
    fn default() -> Self {
        Self {
            dx: 0.0,
            dy: 0.0,
            scale: 1.0,
            rotate_deg: 0.0,
            pivot: None,
        }
    }
}

/// What a transform changed.
#[derive(Debug, Clone, PartialEq)]
pub struct TransformSummary {
    pub controls: usize,
    pub specials: usize,
    /// The bounding box of all controls and special objects afterwards.
    pub extent: Option<(MapPoint, MapPoint)>,
}

/// Applies `t` to every position of the event. Nothing changes when any result is refused.
pub fn transform_event(
    event: &mut Event,
    extent: Option<(MapPoint, MapPoint)>,
    t: &EventTransform,
) -> Result<TransformSummary, EditError> {
    let numbers = [t.dx, t.dy, t.scale, t.rotate_deg];
    let pivot_numbers = t.pivot.iter().flat_map(|p| [p.x, p.y]);
    if !numbers
        .iter()
        .copied()
        .chain(pivot_numbers)
        .all(f64::is_finite)
    {
        return Err(EditError::BadTransform(TransformError::NotFinite));
    }
    if !FACTOR_RANGE.contains(&t.scale) {
        return Err(EditError::BadTransform(TransformError::FactorOutOfRange));
    }
    if !ANGLE_RANGE.contains(&t.rotate_deg) {
        return Err(EditError::BadTransform(TransformError::AngleOutOfRange));
    }
    if t.dx == 0.0 && t.dy == 0.0 && t.scale == 1.0 && t.rotate_deg == 0.0 {
        return Err(EditError::NothingToChange);
    }
    if event.controls.is_empty() && event.specials.is_empty() {
        return Err(EditError::NothingToTransform);
    }
    if t.rotate_deg != 0.0 {
        for s in &event.specials {
            if crate::edit::is_axis_aligned_box(s) {
                return Err(EditError::NotRotatable {
                    id: s.id().to_owned(),
                    kind: s.kind_name(),
                });
            }
        }
    }
    let pivot = match &t.pivot {
        Some(p) => p.clone(),
        None => {
            let mut points: Vec<&MapPoint> = event.controls.iter().map(|c| &c.map_mm).collect();
            points.extend(event.specials.iter().flat_map(|s| s.points()));
            bbox_centre(&points).ok_or(EditError::NothingToTransform)?
        }
    };
    let map =
        |p: &MapPoint, extent: &Option<(MapPoint, MapPoint)>| -> Result<MapPoint, EditError> {
            let q = scale_point(p.clone(), pivot.clone(), t.scale, t.scale);
            let q = rotate_point(q, pivot.clone(), t.rotate_deg);
            let q = MapPoint {
                x: q.x + t.dx,
                y: q.y + t.dy,
            };
            // Check before rounding: `round_mm` multiplies by 1000 and would overflow to infinity.
            check_inside(extent, &q)?;
            let q = MapPoint {
                x: round_mm(q.x),
                y: round_mm(q.y),
            };
            check_inside(extent, &q)?;
            Ok(q)
        };
    let move_all = |points: &mut [MapPoint], extent: &Option<(MapPoint, MapPoint)>| {
        for p in points.iter_mut() {
            *p = map(p, extent)?;
        }
        Ok::<(), EditError>(())
    };
    let turn_gap = |g: &CircleGap| {
        let start = round_mm((g.start + t.rotate_deg).rem_euclid(360.0));
        CircleGap {
            start,
            end: round_mm(start + (g.end - g.start)),
        }
    };
    let grow_gap = |g: &LegGap| LegGap {
        from: round_mm(g.from * t.scale),
        to: round_mm(g.to * t.scale),
    };
    let course_control = |cc: &mut CourseControl| -> Result<(), EditError> {
        move_all(&mut cc.bends, &extent)?;
        cc.circle_gaps = cc.circle_gaps.iter().map(turn_gap).collect();
        cc.leg_gaps = cc.leg_gaps.iter().map(grow_gap).collect();
        if let Some(n) = &mut cc.number {
            n.direction = round_mm((n.direction - t.rotate_deg).rem_euclid(360.0));
        }
        Ok(())
    };
    apply(event, |e| {
        for c in &mut e.controls {
            c.map_mm = map(&c.map_mm, &extent)?;
            if let Some(n) = &mut c.number {
                n.direction = round_mm((n.direction - t.rotate_deg).rem_euclid(360.0));
            }
        }
        for s in &mut e.specials {
            let new = s
                .points()
                .into_iter()
                .map(|p| map(p, &extent))
                .collect::<Result<Vec<_>, _>>()?;
            for (slot, p) in s.points_mut().into_iter().zip(new) {
                *slot = p;
            }
            if t.scale != 1.0 {
                apply_extra(s, Extra::Stretch(t.scale, t.scale))?;
            }
            if t.rotate_deg != 0.0 {
                apply_extra(s, Extra::Rotate(t.rotate_deg))?;
            }
        }
        for course in &mut e.courses {
            if let Some(lead) = &mut course.map_issue {
                move_all(&mut lead.bends, &extent)?;
                lead.leg_gaps = lead.leg_gaps.iter().map(grow_gap).collect();
            }
            move_all(&mut course.start_bends, &extent)?;
            course.start_leg_gaps = course.start_leg_gaps.iter().map(grow_gap).collect();
            course.finish_circle_gaps = course.finish_circle_gaps.iter().map(turn_gap).collect();
            if let Some(area) = &mut course.print_area {
                // A sheet area may reach past the mapped part, so only the coordinate limit applies.
                let a = map(&area.min, &None)?;
                let b = map(
                    &MapPoint {
                        x: area.min.x,
                        y: area.max.y,
                    },
                    &None,
                )?;
                let c = map(&area.max, &None)?;
                let d = map(
                    &MapPoint {
                        x: area.max.x,
                        y: area.min.y,
                    },
                    &None,
                )?;
                area.min = MapPoint {
                    x: a.x.min(b.x).min(c.x).min(d.x),
                    y: a.y.min(b.y).min(c.y).min(d.y),
                };
                area.max = MapPoint {
                    x: a.x.max(b.x).max(c.x).max(d.x),
                    y: a.y.max(b.y).max(c.y).max(d.y),
                };
            }
            match &mut course.kind {
                CourseKind::Individual { controls } => {
                    controls.iter_mut().try_for_each(&course_control)?;
                }
                CourseKind::Team { mandatory, .. } => {
                    mandatory.iter_mut().try_for_each(&course_control)?;
                }
                CourseKind::Relay { parts, .. } => {
                    for part in parts {
                        match part {
                            RelayPart::Common { controls } => {
                                controls.iter_mut().try_for_each(&course_control)?;
                            }
                            RelayPart::Fork { variants } => {
                                for v in variants {
                                    v.iter_mut().try_for_each(&course_control)?;
                                }
                            }
                        }
                    }
                }
                // The graph of a forked course holds no positions.
                CourseKind::Score { .. } | CourseKind::Forked { .. } => {}
            }
        }
        move_all(&mut e.rejected_sites, &extent)?;
        let mut points: Vec<&MapPoint> = e.controls.iter().map(|c| &c.map_mm).collect();
        points.extend(e.specials.iter().flat_map(|s| s.points()));
        let (min, max) = bbox(&points);
        Ok(TransformSummary {
            controls: e.controls.len(),
            specials: e.specials.len(),
            extent: Some((min, max)),
        })
    })
}

fn bbox(points: &[&MapPoint]) -> (MapPoint, MapPoint) {
    let mut min = points[0].clone();
    let mut max = points[0].clone();
    for p in points {
        min.x = min.x.min(p.x);
        min.y = min.y.min(p.y);
        max.x = max.x.max(p.x);
        max.y = max.y.max(p.y);
    }
    (min, max)
}

#[cfg(test)]
mod tests {
    use freemapper_courseplan_model::{
        ControlCode, ControlDescription, ControlKind, NumberPlacement, PrintArea, SpecialObject,
    };

    use freemapper_courseplan_model::{Control, Course, IssueLead};

    use super::*;
    use crate::edit::EditError;

    fn pt(x: f64, y: f64) -> MapPoint {
        MapPoint { x, y }
    }

    fn cc(code: &str) -> CourseControl {
        CourseControl::new(ControlCode(code.to_owned()))
    }

    fn control(code: &str, x: f64, y: f64) -> Control {
        Control {
            issue_at: Default::default(),
            punch: None,
            code: ControlCode(code.to_owned()),
            kind: ControlKind::default(),
            map_mm: pt(x, y),
            description: ControlDescription::default(),
            number: None,
            ppen_id: None,
            sheet: Default::default(),
        }
    }

    fn event() -> Event {
        let mut e: Event =
            toml::from_str("format = 1\n[event]\ntitle = \"t\"\n[sources]\nmap = \"m.omap\"\n")
                .unwrap();
        e.controls = vec![control("31", 50.0, 50.0), control("32", 70.0, 50.0)];
        e.specials = vec![
            SpecialObject::Start {
                id: "S1".into(),
                ppen_id: None,
                map_mm: pt(40.0, 50.0),
                description: ControlDescription::default(),
                sheet: Default::default(),
            },
            SpecialObject::Finish {
                id: "F1".into(),
                ppen_id: None,
                map_mm: pt(80.0, 50.0),
                description: ControlDescription::default(),
                sheet: Default::default(),
            },
        ];
        let mut first = cc("31");
        first.bends = vec![pt(55.0, 55.0)];
        let mut second = cc("32");
        second.circle_gaps = vec![CircleGap {
            start: 0.0,
            end: 30.0,
        }];
        second.number = Some(NumberPlacement {
            direction: 0.0,
            gap_mm: 1.0,
        });
        let mut course = Course {
            start_leg_gaps: Vec::new(),
            finish_circle_gaps: Vec::new(),
            name: "A".to_owned(),
            classes: vec![],
            start: "S1".to_owned(),
            finish: "F1".to_owned(),
            start_bends: vec![],
            start_taped: false,
            print_area: None,
            climb_m: None,
            planned_print_scale: None,
            ppen_id: None,
            kind: CourseKind::Individual {
                controls: vec![first, second],
            },
            secondary_title: None,
            length_override_m: None,
            load: None,
            hide_from_reports: false,
            first_control_number: 1,
            score_column: Default::default(),
            start_flag_part: None,
            map_issue: None,
        };
        course.print_area = Some(PrintArea {
            min: pt(30.0, 40.0),
            max: pt(90.0, 60.0),
        });
        course.start_bends = vec![pt(45.0, 52.0)];
        e.courses = vec![course];
        e.rejected_sites = vec![pt(60.0, 60.0)];
        e
    }

    fn big() -> Option<(MapPoint, MapPoint)> {
        Some((pt(0.0, 0.0), pt(200.0, 200.0)))
    }

    fn mv(dx: f64, dy: f64) -> EventTransform {
        EventTransform {
            dx,
            dy,
            ..Default::default()
        }
    }

    fn controls_of(e: &Event) -> &Vec<CourseControl> {
        let CourseKind::Individual { controls } = &e.courses[0].kind else {
            unreachable!()
        };
        controls
    }

    #[test]
    fn moves_the_leg_from_the_map_issue_point() {
        let mut e = event();
        e.courses[0].map_issue = Some(IssueLead {
            code: e.controls[0].code.clone(),
            bends: vec![pt(45.0, 45.0)],
            leg_gaps: vec![LegGap { from: 1.0, to: 2.0 }],
        });
        e.controls[0].kind = freemapper_courseplan_model::ControlKind::MapIssue;
        let CourseKind::Individual { controls } = &mut e.courses[0].kind else {
            unreachable!()
        };
        controls.remove(0);
        let t = EventTransform {
            dx: 10.0,
            dy: 5.0,
            scale: 2.0,
            pivot: Some(pt(50.0, 50.0)),
            ..Default::default()
        };
        transform_event(&mut e, big(), &t).unwrap();
        let lead = e.courses[0].map_issue.as_ref().unwrap();
        assert_eq!(lead.bends, vec![pt(50.0, 45.0)]);
        assert_eq!(lead.leg_gaps, vec![LegGap { from: 2.0, to: 4.0 }]);
    }

    #[test]
    fn moves_every_point() {
        let mut e = event();
        let s = transform_event(&mut e, big(), &mv(10.0, 5.0)).unwrap();
        assert_eq!(s.controls, 2);
        assert_eq!(s.specials, 2);
        assert_eq!(e.controls[0].map_mm, pt(60.0, 55.0));
        assert_eq!(e.specials[0].points()[0], &pt(50.0, 55.0));
        assert_eq!(controls_of(&e)[0].bends, vec![pt(65.0, 60.0)]);
        assert_eq!(e.courses[0].start_bends, vec![pt(55.0, 57.0)]);
        let area = e.courses[0].print_area.as_ref().unwrap();
        assert_eq!(
            (area.min.clone(), area.max.clone()),
            (pt(40.0, 45.0), pt(100.0, 65.0))
        );
        assert_eq!(e.rejected_sites, vec![pt(70.0, 65.0)]);
        assert_eq!(s.extent, Some((pt(50.0, 55.0), pt(90.0, 55.0))));
    }

    #[test]
    fn rotates_90_about_pivot_turns_number_direction() {
        let mut e = event();
        let t = EventTransform {
            rotate_deg: 90.0,
            pivot: Some(pt(50.0, 50.0)),
            ..Default::default()
        };
        transform_event(&mut e, big(), &t).unwrap();
        // 70,50 is 20 east of the pivot; clockwise on the paper it ends 20 south.
        assert_eq!(e.controls[1].map_mm, pt(50.0, 70.0));
        let second = &controls_of(&e)[1];
        assert_eq!(second.number.as_ref().unwrap().direction, 270.0);
        assert_eq!(
            second.circle_gaps,
            vec![CircleGap {
                start: 90.0,
                end: 120.0
            }]
        );
    }

    #[test]
    fn scale_two_doubles_leg_gaps_only() {
        let mut e = event();
        {
            let CourseKind::Individual { controls } = &mut e.courses[0].kind else {
                unreachable!()
            };
            controls[0].leg_gaps = vec![LegGap { from: 2.0, to: 5.0 }];
            controls[1].circle_gaps = vec![CircleGap {
                start: 0.0,
                end: 30.0,
            }];
        }
        e.specials.push(SpecialObject::Text {
            id: "TEXT1".into(),
            ppen_id: None,
            map_mm: pt(60.0, 60.0),
            text: "x".into(),
            size_mm: 3.0,
            style: Default::default(),
            courses: vec![],
        });
        let t = EventTransform {
            scale: 2.0,
            pivot: Some(pt(0.0, 0.0)),
            ..Default::default()
        };
        transform_event(&mut e, big(), &t).unwrap();
        assert_eq!(e.controls[0].map_mm, pt(100.0, 100.0));
        let c = controls_of(&e);
        assert_eq!(
            c[0].leg_gaps,
            vec![LegGap {
                from: 4.0,
                to: 10.0
            }]
        );
        assert_eq!(
            c[1].circle_gaps,
            vec![CircleGap {
                start: 0.0,
                end: 30.0
            }]
        );
        assert_eq!(c[1].number.as_ref().unwrap().gap_mm, 1.0);
        assert!(matches!(&e.specials[2], SpecialObject::Text { size_mm, .. } if *size_mm == 6.0));
    }

    #[test]
    fn text_size_out_of_range_is_refused_and_changes_nothing() {
        let mut e = event();
        e.specials.push(SpecialObject::Text {
            id: "TEXT1".into(),
            ppen_id: None,
            map_mm: pt(60.0, 60.0),
            text: "x".into(),
            size_mm: 40.0,
            style: Default::default(),
            courses: vec![],
        });
        let before = e.clone();
        let t = EventTransform {
            scale: 2.0,
            pivot: Some(pt(0.0, 0.0)),
            ..Default::default()
        };
        let err = transform_event(&mut e, None, &t).unwrap_err();
        assert!(matches!(
            err,
            EditError::BadTransform(TransformError::TextSizeOutOfRange)
        ));
        assert_eq!(e, before);
    }

    #[test]
    fn refuses_when_a_point_leaves_the_map_and_changes_nothing() {
        let mut e = event();
        let before = e.clone();
        let err = transform_event(&mut e, big(), &mv(125.0, 0.0)).unwrap_err();
        assert!(matches!(err, EditError::OutsideMap { .. }));
        assert_eq!(e, before);
    }

    #[test]
    fn default_pivot_is_the_bounding_box_centre() {
        let mut e = event();
        // Bounding box of controls and specials: x 40 to 80, y 50 to 50; centre (60, 50).
        let t = EventTransform {
            rotate_deg: 180.0,
            ..Default::default()
        };
        transform_event(&mut e, big(), &t).unwrap();
        assert_eq!(e.specials[0].points()[0], &pt(80.0, 50.0));
        assert_eq!(e.specials[1].points()[0], &pt(40.0, 50.0));
    }

    #[test]
    fn empty_event_is_refused() {
        let mut e = event();
        e.controls.clear();
        e.specials.clear();
        let err = transform_event(&mut e, big(), &mv(1.0, 1.0)).unwrap_err();
        assert_eq!(err, EditError::NothingToTransform);
    }

    #[test]
    fn no_change_is_refused() {
        let mut e = event();
        let err = transform_event(&mut e, big(), &EventTransform::default()).unwrap_err();
        assert_eq!(err, EditError::NothingToChange);
    }

    #[test]
    fn scale_out_of_range_refused() {
        for scale in [0.001, 1000.0, f64::NAN] {
            let mut e = event();
            let t = EventTransform {
                scale,
                ..Default::default()
            };
            assert!(transform_event(&mut e, big(), &t).is_err(), "{scale}");
        }
    }

    #[test]
    fn rotation_refuses_an_image_by_id() {
        let mut e = event();
        e.specials.push(SpecialObject::Descriptions {
            id: "DESCRIPTIONS1".into(),
            ppen_id: None,
            from: pt(10.0, 10.0),
            to: pt(20.0, 20.0),
            columns: None,
            courses: vec![],
        });
        let t = EventTransform {
            rotate_deg: 10.0,
            ..Default::default()
        };
        let err = transform_event(&mut e, big(), &t).unwrap_err();
        assert!(matches!(err, EditError::NotRotatable { ref id, .. } if id == "DESCRIPTIONS1"));
    }

    #[test]
    fn rotation_refuses_a_rectangle_and_an_ellipse_and_changes_nothing() {
        for special in [
            SpecialObject::Rectangle {
                id: "RECT1".into(),
                ppen_id: None,
                from: pt(10.0, 10.0),
                to: pt(20.0, 20.0),
                corner_radius_mm: 0.0,
                appearance: None,
                courses: vec![],
            },
            SpecialObject::Ellipse {
                id: "ELLIPSE1".into(),
                ppen_id: None,
                from: pt(10.0, 10.0),
                to: pt(20.0, 20.0),
                appearance: None,
                courses: vec![],
            },
        ] {
            let id = special.id().to_owned();
            let mut e = event();
            e.specials.push(special);
            let before = e.clone();
            let t = EventTransform {
                rotate_deg: 10.0,
                ..Default::default()
            };
            let err = transform_event(&mut e, big(), &t).unwrap_err();
            assert!(matches!(err, EditError::NotRotatable { id: ref got, .. } if *got == id));
            assert_eq!(e, before);
            // A move carries both corners.
            let t = EventTransform {
                dx: 5.0,
                ..Default::default()
            };
            transform_event(&mut e, big(), &t).unwrap();
            let moved = e.specials.last().unwrap().points();
            assert_eq!((moved[0], moved[1]), (&pt(15.0, 10.0), &pt(25.0, 20.0)));
        }
    }
}
