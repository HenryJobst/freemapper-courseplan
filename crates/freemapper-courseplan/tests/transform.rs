// SPDX-License-Identifier: AGPL-3.0-or-later

//! Tests of the pure geometry behind move, rotate and stretch of special objects.

use freemapper_courseplan::transform::{bbox_centre, rotate_point, round_mm, scale_point};
use freemapper_courseplan_model::MapPoint;

fn pt(x: f64, y: f64) -> MapPoint {
    MapPoint { x, y }
}

#[test]
fn rotate_90_degrees_clockwise_maps_east_to_south() {
    let p = rotate_point(pt(1.0, 0.0), pt(0.0, 0.0), 90.0);
    assert!(
        (p.x - 0.0).abs() < 1e-9 && (p.y - 1.0).abs() < 1e-9,
        "{p:?}"
    );
}

#[test]
fn rotate_360_gives_back_the_point_within_a_micrometre() {
    let p = rotate_point(pt(12.345, -6.789), pt(3.0, 4.0), 360.0);
    assert!(
        (p.x - 12.345).abs() < 1e-6 && (p.y + 6.789).abs() < 1e-6,
        "{p:?}"
    );
}

#[test]
fn scale_about_a_pivot_keeps_the_pivot() {
    let pivot = pt(5.0, 5.0);
    assert_eq!(scale_point(pivot.clone(), pivot.clone(), 3.0, 0.5), pivot);
    let p = scale_point(pt(7.0, 9.0), pt(5.0, 5.0), 2.0, 0.5);
    assert_eq!(p, pt(9.0, 7.0));
}

#[test]
fn bbox_centre_of_a_triangle() {
    let (a, b, c) = (pt(0.0, 0.0), pt(10.0, 0.0), pt(2.0, 6.0));
    assert_eq!(bbox_centre(&[&a, &b, &c]), Some(pt(5.0, 3.0)));
    assert_eq!(bbox_centre(&[]), None);
}

#[test]
fn round_mm_rounds_to_thousandths() {
    assert_eq!(round_mm(1.23449), 1.234);
    assert_eq!(round_mm(-1.23451), -1.235);
}
