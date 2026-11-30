// SPDX-License-Identifier: AGPL-3.0-or-later

use freemapper_courseplan_model::{
    CircleGap, GapError, LegGap, MAX_GAPS_PER_SITE, clip_leg_gaps, normalise_circle_gaps,
    normalise_leg_gaps,
};

fn c(start: f64, end: f64) -> CircleGap {
    CircleGap { start, end }
}

fn l(from: f64, to: f64) -> LegGap {
    LegGap { from, to }
}

#[test]
fn circle_gap_across_east_keeps_end_beyond_360() {
    assert_eq!(
        normalise_circle_gaps(&[c(330.0, 390.0)]).unwrap(),
        vec![c(330.0, 390.0)]
    );
    // The same gap written with a negative start is moved into 0..360.
    assert_eq!(
        normalise_circle_gaps(&[c(-30.0, 30.0)]).unwrap(),
        vec![c(330.0, 390.0)]
    );
}

#[test]
fn circle_gaps_merge_around_the_circle() {
    assert_eq!(
        normalise_circle_gaps(&[c(350.0, 370.0), c(5.0, 20.0)]).unwrap(),
        vec![c(350.0, 380.0)]
    );
}

#[test]
fn touching_circle_gaps_merge() {
    assert_eq!(
        normalise_circle_gaps(&[c(40.0, 60.0), c(10.0, 40.0), c(100.0, 110.0)]).unwrap(),
        vec![c(10.0, 60.0), c(100.0, 110.0)]
    );
}

#[test]
fn circle_gaps_covering_the_circle_become_one_full_gap() {
    assert_eq!(
        normalise_circle_gaps(&[c(0.0, 200.0), c(200.0, 360.0)]).unwrap(),
        vec![c(0.0, 360.0)]
    );
    assert_eq!(
        normalise_circle_gaps(&[c(100.0, 300.0), c(250.0, 460.0)]).unwrap(),
        vec![c(0.0, 360.0)]
    );
    assert_eq!(
        normalise_circle_gaps(&[c(-360.0, 0.0)]).unwrap(),
        vec![c(0.0, 360.0)]
    );
}

#[test]
fn circle_gap_is_rounded_to_hundredths() {
    assert_eq!(
        normalise_circle_gaps(&[c(29.8812, 135.5791)]).unwrap(),
        vec![c(29.88, 135.58)]
    );
}

#[test]
fn empty_and_reversed_circle_gap_is_refused() {
    assert_eq!(
        normalise_circle_gaps(&[c(10.0, 10.0)]),
        Err(GapError::Empty)
    );
    assert_eq!(
        normalise_circle_gaps(&[c(20.0, 10.0)]),
        Err(GapError::Empty)
    );
    // Empty after rounding.
    assert_eq!(
        normalise_circle_gaps(&[c(10.001, 10.004)]),
        Err(GapError::Empty)
    );
}

#[test]
fn circle_gap_longer_than_a_circle_is_refused() {
    assert_eq!(
        normalise_circle_gaps(&[c(0.0, 360.5)]),
        Err(GapError::OutOfRange)
    );
    assert_eq!(
        normalise_circle_gaps(&[c(700.0, 730.0)]),
        Err(GapError::OutOfRange)
    );
    assert_eq!(
        normalise_circle_gaps(&[c(-800.0, -780.0)]),
        Err(GapError::OutOfRange)
    );
}

#[test]
fn non_finite_gap_is_refused() {
    assert_eq!(
        normalise_circle_gaps(&[c(f64::NAN, 10.0)]),
        Err(GapError::NotFinite)
    );
    assert_eq!(
        normalise_circle_gaps(&[c(0.0, f64::INFINITY)]),
        Err(GapError::NotFinite)
    );
    assert_eq!(
        normalise_leg_gaps(&[l(0.0, f64::NAN)], None),
        Err(GapError::NotFinite)
    );
}

#[test]
fn more_than_the_limit_is_refused_after_merging() {
    // 64 separate gaps are fine, 65 are not.
    let separate = |n: usize| -> Vec<CircleGap> {
        (0..n)
            .map(|i| c(i as f64 * 5.0, i as f64 * 5.0 + 2.0))
            .collect()
    };
    assert_eq!(MAX_GAPS_PER_SITE, 64);
    assert_eq!(normalise_circle_gaps(&separate(64)).unwrap().len(), 64);
    assert_eq!(
        normalise_circle_gaps(&separate(65)),
        Err(GapError::TooMany { limit: 64 })
    );
    // Many ranges that merge into few are fine.
    let touching: Vec<CircleGap> = (0..100).map(|i| c(i as f64, i as f64 + 1.0)).collect();
    assert_eq!(
        normalise_circle_gaps(&touching).unwrap(),
        vec![c(0.0, 100.0)]
    );
    let legs: Vec<LegGap> = (0..65)
        .map(|i| l(i as f64 * 2.0, i as f64 * 2.0 + 1.0))
        .collect();
    assert_eq!(
        normalise_leg_gaps(&legs, None),
        Err(GapError::TooMany { limit: 64 })
    );
}

#[test]
fn leg_gaps_sort_and_merge() {
    assert_eq!(
        normalise_leg_gaps(
            &[l(20.0, 25.0), l(2.0, 5.0), l(5.0, 8.0), l(4.0, 6.0)],
            None
        )
        .unwrap(),
        vec![l(2.0, 8.0), l(20.0, 25.0)]
    );
    assert_eq!(
        normalise_leg_gaps(&[l(1.00049, 2.0004)], None).unwrap(),
        vec![l(1.0, 2.0)]
    );
}

#[test]
fn leg_gap_before_the_start_is_refused() {
    assert_eq!(
        normalise_leg_gaps(&[l(-1.0, 3.0)], None),
        Err(GapError::OutOfRange)
    );
    assert_eq!(
        normalise_leg_gaps(&[l(3.0, 3.0)], None),
        Err(GapError::Empty)
    );
    assert_eq!(
        normalise_leg_gaps(&[l(4.0, 3.0)], None),
        Err(GapError::Empty)
    );
}

#[test]
fn leg_gap_beyond_the_length_is_refused_when_the_length_is_known() {
    assert_eq!(
        normalise_leg_gaps(&[l(5.0, 12.5)], Some(12.0)),
        Err(GapError::BeyondLeg {
            to: 12.5,
            length_mm: 12.0
        })
    );
    assert_eq!(
        normalise_leg_gaps(&[l(5.0, 12.0)], Some(12.0)).unwrap(),
        vec![l(5.0, 12.0)]
    );
    // Without a length nothing is beyond.
    assert_eq!(
        normalise_leg_gaps(&[l(5.0, 1000.0)], None).unwrap(),
        vec![l(5.0, 1000.0)]
    );
}

#[test]
fn clip_trims_a_gap_across_the_end_and_drops_one_beyond() {
    assert_eq!(
        clip_leg_gaps(
            &[l(2.0, 4.0), l(9.0, 15.0), l(12.0, 20.0), l(30.0, 31.0)],
            12.0
        ),
        vec![l(2.0, 4.0), l(9.0, 12.0)]
    );
    assert_eq!(clip_leg_gaps(&[l(12.0, 13.0)], 12.0), vec![]);
}
