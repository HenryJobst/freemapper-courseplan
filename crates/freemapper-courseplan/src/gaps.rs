// SPDX-License-Identifier: AGPL-3.0-or-later

//! What is left of a control circle and of a leg once its gaps are cut out (glossary: Kreislücke,
//! Streckenlücke). The editor overlay draws these parts; the print layer hands the same gaps to the renderer.

use freemapper_courseplan_model::{CircleGap, LegGap, MapPoint};

/// The arcs of a circle that stay drawn when `gaps` are cut out, as `(start, end)` in degrees on the map (y down,
/// from +x towards +y). No gap leaves `[(0, 360)]`, a full gap leaves nothing, and an arc across +x has
/// `end > 360`.
#[must_use]
pub fn kept_arcs(gaps: &[CircleGap]) -> Vec<(f64, f64)> {
    let mut cut: Vec<(f64, f64)> = Vec::new();
    for g in gaps {
        let (a, b) = (g.start, g.end);
        if !(a.is_finite() && b.is_finite()) || b <= a {
            continue;
        }
        if b - a >= 360.0 {
            return Vec::new();
        }
        let start = a.rem_euclid(360.0);
        let end = start + (b - a);
        if end > 360.0 {
            cut.push((start, 360.0));
            cut.push((0.0, end - 360.0));
        } else {
            cut.push((start, end));
        }
    }
    cut.sort_by(|x, y| x.0.total_cmp(&y.0));
    let mut kept = Vec::new();
    let mut at = 0.0;
    for (a, b) in cut {
        if a > at {
            kept.push((at, a));
        }
        at = f64::max(at, b);
    }
    if at < 360.0 {
        kept.push((at, 360.0));
    }
    // An arc across +x: join its two halves, as the renderer does.
    if kept.len() > 1 && kept[0].0 == 0.0 && kept[kept.len() - 1].1 == 360.0 {
        let last = kept.pop().expect("more than one arc");
        kept[0] = (last.0, kept[0].1 + 360.0);
    }
    kept
}

/// The pieces of the polyline `points` between the distances `from_mm` and `to_mm` along it, measured from its
/// first point, with the ranges `gaps` cut out. The distances are where the circles at the two ends stop hiding the
/// line (`drawn_part_between`'s rule).
#[must_use]
pub fn cut_polyline(
    points: &[MapPoint],
    from_mm: f64,
    to_mm: f64,
    gaps: &[LegGap],
) -> Vec<Vec<MapPoint>> {
    if points.len() < 2 {
        return Vec::new();
    }
    let mut cum = vec![0.0];
    for w in points.windows(2) {
        let last = cum[cum.len() - 1];
        cum.push(last + (w[1].x - w[0].x).hypot(w[1].y - w[0].y));
    }
    let mut cuts: Vec<(f64, f64)> = gaps
        .iter()
        .map(|g| (g.from, g.to))
        .filter(|(a, b)| a.is_finite() && b.is_finite() && b > a)
        .collect();
    cuts.sort_by(|x, y| x.0.total_cmp(&y.0));
    let mut spans = Vec::new();
    let mut at = from_mm;
    for (a, b) in cuts {
        if a > at {
            spans.push((at, a.min(to_mm)));
        }
        at = at.max(b);
        if at >= to_mm {
            break;
        }
    }
    if at < to_mm {
        spans.push((at, to_mm));
    }
    spans
        .into_iter()
        .filter(|(a, b)| b - a > 1e-9)
        .map(|(a, b)| between(points, &cum, a, b))
        .collect()
}

fn point_at(points: &[MapPoint], cum: &[f64], s: f64) -> MapPoint {
    let i = cum.partition_point(|&c| c <= s).clamp(1, points.len() - 1);
    let (a, b) = (&points[i - 1], &points[i]);
    let seg = cum[i] - cum[i - 1];
    let t = if seg > 0.0 {
        (s - cum[i - 1]) / seg
    } else {
        0.0
    };
    MapPoint {
        x: a.x + (b.x - a.x) * t,
        y: a.y + (b.y - a.y) * t,
    }
}

/// The part of `points` between the distances `a` and `b` along it.
fn between(points: &[MapPoint], cum: &[f64], a: f64, b: f64) -> Vec<MapPoint> {
    let mut out = vec![point_at(points, cum, a)];
    for (p, c) in points.iter().zip(cum) {
        if *c > a && *c < b {
            out.push(p.clone());
        }
    }
    out.push(point_at(points, cum, b));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cg(start: f64, end: f64) -> CircleGap {
        CircleGap { start, end }
    }

    fn lg(from: f64, to: f64) -> LegGap {
        LegGap { from, to }
    }

    fn p(x: f64, y: f64) -> MapPoint {
        MapPoint { x, y }
    }

    #[test]
    fn no_gaps_keep_the_whole_circle() {
        assert_eq!(kept_arcs(&[]), vec![(0.0, 360.0)]);
    }

    #[test]
    fn a_gap_leaves_one_open_arc() {
        assert_eq!(kept_arcs(&[cg(30.0, 90.0)]), vec![(90.0, 390.0)]);
    }

    #[test]
    fn two_gaps_leave_two_arcs() {
        assert_eq!(
            kept_arcs(&[cg(30.0, 90.0), cg(180.0, 200.0)]),
            vec![(200.0, 390.0), (90.0, 180.0)]
        );
    }

    #[test]
    fn gap_across_east_leaves_an_arc_that_wraps() {
        // 350 to 380 cuts 350..360 and 0..20; what is kept runs 20..350.
        assert_eq!(kept_arcs(&[cg(350.0, 380.0)]), vec![(20.0, 350.0)]);
        // A gap on the far side leaves an arc that crosses east.
        assert_eq!(kept_arcs(&[cg(100.0, 200.0)]), vec![(200.0, 460.0)]);
    }

    #[test]
    fn full_gap_leaves_nothing() {
        assert!(kept_arcs(&[cg(0.0, 360.0)]).is_empty());
    }

    #[test]
    fn leg_without_gaps_is_one_piece() {
        let line = [p(0.0, 0.0), p(10.0, 0.0)];
        assert_eq!(
            cut_polyline(&line, 2.0, 8.0, &[]),
            vec![vec![p(2.0, 0.0), p(8.0, 0.0)]]
        );
    }

    #[test]
    fn leg_gap_splits_the_line_in_two() {
        let line = [p(0.0, 0.0), p(10.0, 0.0)];
        assert_eq!(
            cut_polyline(&line, 2.0, 8.0, &[lg(4.0, 6.0)]),
            vec![
                vec![p(2.0, 0.0), p(4.0, 0.0)],
                vec![p(6.0, 0.0), p(8.0, 0.0)]
            ]
        );
    }

    #[test]
    fn leg_gap_across_a_bend_cuts_both_segments() {
        let line = [p(0.0, 0.0), p(10.0, 0.0), p(10.0, 10.0)];
        assert_eq!(
            cut_polyline(&line, 0.0, 20.0, &[lg(8.0, 13.0)]),
            vec![
                vec![p(0.0, 0.0), p(8.0, 0.0)],
                vec![p(10.0, 3.0), p(10.0, 10.0)]
            ]
        );
    }

    #[test]
    fn leg_gap_inside_a_circle_changes_nothing() {
        let line = [p(0.0, 0.0), p(10.0, 0.0)];
        assert_eq!(
            cut_polyline(&line, 2.0, 8.0, &[lg(0.0, 1.5), lg(8.5, 9.5)]),
            vec![vec![p(2.0, 0.0), p(8.0, 0.0)]]
        );
    }
}
