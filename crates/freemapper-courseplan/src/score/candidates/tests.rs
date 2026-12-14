// SPDX-License-Identifier: AGPL-3.0-or-later

use freemapper_courseplan_model::{MapPoint, SpecialObject};

use std::sync::atomic::{AtomicUsize, Ordering};

use super::*;
use crate::map::{FeatureGeometry, MapFeature};
use crate::score::travel::{LegRoutes, Route};

fn p(x: f64, y: f64) -> MapPoint {
    MapPoint { x, y }
}

fn feature(code: &str, geometry: FeatureGeometry) -> MapFeature {
    MapFeature {
        symbol_code: Some(code.to_owned()),
        part: "p".into(),
        geometry,
    }
}

fn boulder(x: f64, y: f64) -> MapFeature {
    feature("204", FeatureGeometry::Point(p(x, y)))
}

fn route(len: f64) -> Route {
    Route {
        points: vec![],
        length_m: len,
        time_s: len,
    }
}

/// Straight single routes unless `many` says an end of the leg has several; `blocked` points are not
/// passable and legs to or from `lost` points fail.
struct Fake {
    many: Vec<MapPoint>,
    /// Discs (centre, radius in map mm) that are not passable.
    blocked: Vec<(MapPoint, f64)>,
    lost: Vec<MapPoint>,
    /// Legs between two candidates fail; legs from the start and to the finish still work.
    pairs_lost: bool,
    /// Legs from the start to anything but the finish fail.
    no_start_legs: bool,
    calls: AtomicUsize,
    /// Sites the start leg was asked for, in order.
    probed: std::sync::Mutex<Vec<MapPoint>>,
}

impl Fake {
    fn plain() -> Fake {
        Fake {
            many: vec![],
            blocked: vec![],
            lost: vec![],
            pairs_lost: false,
            no_start_legs: false,
            calls: AtomicUsize::new(0),
            probed: std::sync::Mutex::new(vec![]),
        }
    }
}

impl TravelTime for Fake {
    fn legs(&self, from: MapPoint, to: MapPoint) -> Result<LegRoutes, ScoreError> {
        self.calls.fetch_add(1, Ordering::Relaxed);
        if from == p(0.0, 0.0) {
            self.probed.lock().unwrap().push(to.clone());
        }
        let end = |q: &MapPoint| *q == p(0.0, 0.0) || *q == p(100.0, 0.0);
        if self.lost.contains(&from)
            || self.lost.contains(&to)
            || (self.pairs_lost && !end(&from) && !end(&to))
            || (self.no_start_legs && from == p(0.0, 0.0) && to != p(100.0, 0.0))
        {
            return Err(ScoreError::Unreachable { from, to });
        }
        let len = (from.x - to.x).hypot(from.y - to.y).max(1.0);
        let n = if self.many.contains(&from) || self.many.contains(&to) {
            3
        } else {
            1
        };
        Ok(LegRoutes {
            routes: (0..n)
                .map(|i| route(len * (1.0 + 0.02 * i as f64)))
                .collect(),
        })
    }

    fn passable(&self, at: MapPoint) -> bool {
        !self
            .blocked
            .iter()
            .any(|(c, r)| (c.x - at.x).hypot(c.y - at.y) <= *r)
    }
}

fn ctx<'a>(specials: &'a [SpecialObject], existing: &'a [MapPoint]) -> SuggestContext<'a> {
    SuggestContext {
        start: p(0.0, 0.0),
        finish: p(100.0, 0.0),
        specials,
        min_distance_mm: 1.0,
        min_end_distance_mm: 0.0,
        max_reach_mm: None,
        existing,
        limit: 50,
        line_margin_mm: 1.0,
        dead_end: None,
        margin: None,
        rejected: &[],
        rejected_tolerance_mm: 0.0,
    }
}

fn positions(found: &[Candidate]) -> Vec<(f64, f64)> {
    found.iter().map(|c| (c.at.x, c.at.y)).collect()
}

fn sorted(mut v: Vec<(f64, f64)>) -> Vec<(f64, f64)> {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v
}

#[test]
fn only_clear_features_are_candidates() {
    let building = feature(
        "521.3",
        FeatureGeometry::Area(vec![vec![
            p(40.0, 40.0),
            p(60.0, 40.0),
            p(60.0, 60.0),
            p(40.0, 60.0),
        ]]),
    );
    let forest = feature(
        "405",
        FeatureGeometry::Area(vec![vec![
            p(70.0, 70.0),
            p(90.0, 70.0),
            p(90.0, 90.0),
            p(70.0, 90.0),
        ]]),
    );
    let unknown = feature("999", FeatureGeometry::Point(p(80.0, 20.0)));
    let wall = feature(
        "515",
        FeatureGeometry::Line(vec![p(10.0, 70.0), p(10.0, 90.0), p(30.0, 90.0)]),
    );
    let index = MapIndex::from_features(vec![building, forest, unknown, wall, boulder(20.0, 20.0)]);
    let found = suggest(&index, &Fake::plain(), &ctx(&[], &[])).unwrap();
    assert_eq!(
        sorted(positions(&found)),
        sorted(vec![
            (40.0, 40.0),
            (60.0, 40.0),
            (60.0, 60.0),
            (40.0, 60.0),
            (10.0, 70.0),
            (10.0, 90.0),
            (30.0, 90.0),
            (20.0, 20.0)
        ])
    );
    let b = found.iter().find(|c| c.at == p(20.0, 20.0)).unwrap();
    assert_eq!(b.symbol_code.as_deref(), Some("204"));
}

#[test]
fn blocked_and_out_of_bounds_are_excluded() {
    let index = MapIndex::from_features(vec![
        boulder(20.0, 20.0),
        boulder(40.0, 20.0),
        boulder(60.0, 20.0),
        boulder(80.0, 20.0),
    ]);
    let specials = [SpecialObject::OutOfBoundsArea {
        id: "O1".into(),
        ppen_id: None,
        polygon: vec![p(35.0, 15.0), p(45.0, 15.0), p(45.0, 25.0), p(35.0, 25.0)],
        courses: vec![],
    }];
    let travel = Fake {
        blocked: vec![(p(20.0, 20.0), 0.0)],
        lost: vec![p(60.0, 20.0)],
        ..Fake::plain()
    };
    let found = suggest(&index, &travel, &ctx(&specials, &[])).unwrap();
    assert_eq!(positions(&found), vec![(80.0, 20.0)]);
}

/// A square map area with the symbol from x 30 to 50 and y 10 to 30.
fn square_area(code: &str) -> MapFeature {
    feature(
        code,
        FeatureGeometry::Area(vec![vec![
            p(30.0, 10.0),
            p(50.0, 10.0),
            p(50.0, 30.0),
            p(30.0, 30.0),
        ]]),
    )
}

#[test]
fn sites_in_or_on_a_map_area_with_an_out_of_bounds_symbol_are_excluded() {
    for code in ["520", "709", "714"] {
        let index = MapIndex::from_features(vec![
            square_area(code),
            boulder(40.0, 20.0), // inside
            boulder(50.0, 20.0), // on the edge
            boulder(30.0, 30.0), // on a corner
            boulder(50.1, 20.0), // just outside
            boulder(70.0, 20.0), // far outside
        ]);
        let found = suggest(&index, &Fake::plain(), &ctx(&[], &[])).unwrap();
        assert_eq!(
            sorted(positions(&found)),
            vec![(50.1, 20.0), (70.0, 20.0)],
            "{code}"
        );
    }
}

#[test]
fn other_map_areas_and_the_hole_of_an_area_do_not_exclude_sites() {
    let holed = feature(
        "520",
        FeatureGeometry::Area(vec![
            vec![p(30.0, 10.0), p(70.0, 10.0), p(70.0, 50.0), p(30.0, 50.0)],
            vec![p(45.0, 25.0), p(55.0, 25.0), p(55.0, 35.0), p(45.0, 35.0)],
        ]),
    );
    let index = MapIndex::from_features(vec![
        holed,
        square_area("521.3"),
        boulder(50.0, 30.0), // in the hole
        boulder(40.0, 20.0), // in the ring
    ]);
    let found = suggest(&index, &Fake::plain(), &ctx(&[], &[])).unwrap();
    assert!(positions(&found).contains(&(50.0, 30.0)), "{found:?}");
    assert!(!positions(&found).contains(&(40.0, 20.0)), "{found:?}");
}

#[test]
fn a_site_on_the_edge_of_an_out_of_bounds_special_is_excluded() {
    let index = MapIndex::from_features(vec![boulder(45.0, 20.0), boulder(70.0, 20.0)]);
    let specials = [SpecialObject::OutOfBoundsArea {
        id: "O1".into(),
        ppen_id: None,
        polygon: vec![p(35.0, 15.0), p(45.0, 15.0), p(45.0, 25.0), p(35.0, 25.0)],
        courses: vec![],
    }];
    let found = suggest(&index, &Fake::plain(), &ctx(&specials, &[])).unwrap();
    assert_eq!(positions(&found), vec![(70.0, 20.0)]);
}

#[test]
fn the_symbols_of_the_candidates_equal_the_values_of_the_sprint_check_rule() {
    let rules = crate::rules::load_rule_set("wkb-2026", &[]).unwrap();
    let rule = rules
        .rules
        .iter()
        .find(|r| r.rule.id == "wkb2026.control.in_forbidden_sprint")
        .unwrap();
    let in_rule: Vec<&str> = rule.rule.values["area_symbols"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    assert_eq!(in_rule, crate::check::SPRINT_AREA_SYMBOLS);
}

#[test]
fn sites_on_a_forbidden_route_line_are_excluded() {
    let index = MapIndex::from_features(vec![boulder(40.0, 20.0), boulder(60.0, 20.0)]);
    // The line runs through the first site; the second is 20 mm from it, far outside the margin.
    let specials = [SpecialObject::ForbiddenRoute {
        id: "V1".into(),
        ppen_id: None,
        points: vec![p(40.0, 0.0), p(40.0, 40.0)],
        courses: vec![],
    }];
    let found = suggest(&index, &Fake::plain(), &ctx(&specials, &[])).unwrap();
    assert_eq!(positions(&found), vec![(60.0, 20.0)]);
}

#[test]
fn sites_the_user_rejected_are_left_out_within_the_tolerance() {
    let index = MapIndex::from_features(vec![
        boulder(40.0, 20.0),
        boulder(60.0, 20.0),
        boulder(80.0, 20.0),
    ]);
    // A rejection a little beside the first site (0.4 mm, within 0.5 mm) and one exactly on the second.
    let rejected = [p(40.3, 20.3), p(60.0, 20.0)];
    let mut c = ctx(&[], &[]);
    c.rejected = &rejected;
    c.rejected_tolerance_mm = 0.5;
    let found = suggest(&index, &Fake::plain(), &c).unwrap();
    assert_eq!(positions(&found), vec![(80.0, 20.0)]);
    // A rejection farther than the tolerance leaves the site alone.
    let far = [p(40.0, 21.0)];
    c.rejected = &far;
    let found = suggest(&index, &Fake::plain(), &c).unwrap();
    assert_eq!(sorted(positions(&found)).len(), 3);
}

#[test]
fn minimum_distance_to_start_finish_and_other_controls_holds() {
    let index = MapIndex::from_features(vec![
        boulder(5.0, 0.0),
        boulder(100.0, 6.0),
        boulder(52.0, 50.0),
        boulder(30.0, 30.0),
        boulder(33.0, 30.0),
        boulder(70.0, 70.0),
    ]);
    let existing = [p(50.0, 50.0)];
    let mut c = ctx(&[], &existing);
    c.min_distance_mm = 10.0;
    let found = suggest(&index, &Fake::plain(), &c).unwrap();
    assert_eq!(sorted(positions(&found)), vec![(30.0, 30.0), (70.0, 70.0)]);
}

#[test]
fn many_similar_routes_score_higher_than_one_obvious() {
    let index = MapIndex::from_features(vec![boulder(20.0, 20.0), boulder(80.0, 80.0)]);
    let travel = Fake {
        many: vec![p(80.0, 80.0)],
        ..Fake::plain()
    };
    let found = suggest(&index, &travel, &ctx(&[], &[])).unwrap();
    assert_eq!(found[0].at, p(80.0, 80.0));
    assert!(found[0].route_choice > found[1].route_choice);
    assert!(found.iter().all(|c| (0.0..=1.0).contains(&c.route_choice)));
    assert!(found[0].route_choice > 0.9, "{}", found[0].route_choice);
}

#[test]
fn a_clearly_shorter_route_weighs_the_choice_down() {
    struct Skewed(f64);
    impl TravelTime for Skewed {
        fn legs(&self, from: MapPoint, to: MapPoint) -> Result<LegRoutes, ScoreError> {
            let len = (from.x - to.x).hypot(from.y - to.y).max(1.0);
            Ok(LegRoutes {
                routes: vec![route(len), route(len * self.0), route(len * self.0)],
            })
        }
        fn passable(&self, _: MapPoint) -> bool {
            true
        }
    }
    let index = MapIndex::from_features(vec![boulder(20.0, 20.0)]);
    let even = suggest(&index, &Skewed(1.02), &ctx(&[], &[])).unwrap();
    let skewed = suggest(&index, &Skewed(1.24), &ctx(&[], &[])).unwrap();
    assert!(even[0].route_choice > skewed[0].route_choice);
    assert!(skewed[0].route_choice > 0.0);
}

#[test]
fn crowded_surroundings_raise_difficulty() {
    let mut features = vec![boulder(150.0, 150.0)];
    for i in 0..6 {
        features.push(boulder(20.0 + 1.5 * f64::from(i), 20.0));
    }
    let index = MapIndex::from_features(features);
    let found = suggest(&index, &Fake::plain(), &ctx(&[], &[])).unwrap();
    let at = |x, y| found.iter().find(|c| c.at == p(x, y)).unwrap();
    assert!(at(20.0, 20.0).difficulty > at(150.0, 150.0).difficulty);
    assert!(found.iter().all(|c| (0.0..=1.0).contains(&c.difficulty)));
}

#[test]
fn effort_is_the_fastest_time_from_the_start() {
    let index = MapIndex::from_features(vec![boulder(30.0, 40.0)]);
    let found = suggest(&index, &Fake::plain(), &ctx(&[], &[])).unwrap();
    assert!((found[0].effort_s - 50.0).abs() < 1e-9);
}

#[test]
fn candidates_are_sorted_by_route_choice_then_position() {
    let index = MapIndex::from_features(vec![
        boulder(90.0, 10.0),
        boulder(10.0, 90.0),
        boulder(10.0, 20.0),
        boulder(50.0, 50.0),
    ]);
    let found = suggest(&index, &Fake::plain(), &ctx(&[], &[])).unwrap();
    assert_eq!(
        positions(&found),
        vec![(10.0, 20.0), (10.0, 90.0), (50.0, 50.0), (90.0, 10.0)]
    );
    assert_eq!(
        found,
        suggest(&index, &Fake::plain(), &ctx(&[], &[])).unwrap()
    );
}

#[test]
fn limit_cuts_the_list() {
    let index = MapIndex::from_features(
        (0..10)
            .map(|i| boulder(10.0 + 8.0 * f64::from(i), 40.0))
            .collect(),
    );
    let mut c = ctx(&[], &[]);
    c.limit = 3;
    let found = suggest(&index, &Fake::plain(), &c).unwrap();
    assert_eq!(found.len(), 3);
    c.limit = 0;
    assert!(suggest(&index, &Fake::plain(), &c).unwrap().is_empty());
}

#[test]
fn many_sites_stay_bounded_and_deterministic() {
    // 400 boulders: only a bounded number of legs are computed, and two runs agree.
    let index = MapIndex::from_features(
        (0..400)
            .map(|i| boulder(5.0 + 3.0 * f64::from(i % 20), 5.0 + 3.0 * f64::from(i / 20)))
            .collect(),
    );
    let mut c = ctx(&[], &[]);
    c.limit = 5;
    let fake = Fake::plain();
    let a = suggest(&index, &fake, &c).unwrap();
    assert_eq!(a.len(), 5);
    // 2 * limit = 10 sites; each costs three legs (fastest from the start, fastest to the finish, start leg
    // with alternatives), then at most 4 neighbour legs each, plus the start-to-finish probe.
    let calls = fake.calls.load(Ordering::Relaxed);
    assert!(calls <= 1 + 10 * 3 + 10 * 4, "{calls} legs");
    assert_eq!(a, suggest(&index, &Fake::plain(), &c).unwrap());
}

#[test]
fn the_selection_spreads_over_a_wide_map() {
    // 10 rows of 40 boulders on a 400 mm wide, flat map.
    let index = MapIndex::from_features(
        (0..400)
            .map(|i| {
                boulder(
                    5.0 + 10.0 * f64::from(i % 40),
                    5.0 + 10.0 * f64::from(i / 40),
                )
            })
            .collect(),
    );
    let mut c = ctx(&[], &[]);
    c.limit = 8;
    let fake = Fake::plain();
    suggest(&index, &fake, &c).unwrap();
    // The 16 sites picked for routing, before the cut by route choice.
    let mut picked = fake.probed.lock().unwrap().clone();
    picked.retain(|q| *q != p(100.0, 0.0)); // the probe from start to finish
    picked.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    picked.dedup();
    let west = picked.iter().filter(|q| q.x < 200.0).count();
    assert_eq!(picked.len(), 16);
    assert!((5..=11).contains(&west), "{west} of 16 in the west half");
    assert!(picked.iter().any(|q| q.y < 30.0) && picked.iter().any(|q| q.y > 70.0));
}

#[test]
fn unreachable_candidates_are_replaced_by_further_sites() {
    // Farthest-first tries the far end (x 130 to 230) first; those sites are lost, so the picks fail
    // before the near ones replace them.
    let at = |i: i32| p(10.0 + 20.0 * f64::from(i), 40.0);
    let index = MapIndex::from_features((0..12).map(|i| boulder(at(i).x, 40.0)).collect());
    let travel = Fake {
        lost: (6..12).map(at).collect(),
        ..Fake::plain()
    };
    let mut c = ctx(&[], &[]);
    c.limit = 3;
    let found = suggest(&index, &travel, &c).unwrap();
    assert_eq!(found.len(), 3);
    assert!(found.iter().all(|c| c.at.x < 130.0));
    // The first start leg is the probe to the finish.
    let first_try = travel.probed.lock().unwrap()[1].clone();
    assert_eq!(first_try, at(11), "the far end is tried first and fails");
}

#[test]
fn the_loop_stops_after_four_tries_per_limit_when_everything_is_lost() {
    let at = |i: i32| p(10.0 + 20.0 * f64::from(i), 40.0);
    let index = MapIndex::from_features((0..30).map(|i| boulder(at(i).x, 40.0)).collect());
    let travel = Fake {
        lost: (0..30).map(at).collect(),
        ..Fake::plain()
    };
    let mut c = ctx(&[], &[]);
    c.limit = 2;
    assert!(suggest(&index, &travel, &c).unwrap().is_empty());
    // 8 tries, one leg each, plus the start-to-finish probe of the coarse surface.
    assert_eq!(travel.calls.load(Ordering::Relaxed), 9);
}

#[test]
fn a_site_is_not_picked_twice_with_minimum_distance_zero() {
    let index = MapIndex::from_features(vec![boulder(30.0, 30.0), boulder(60.0, 60.0)]);
    let mut c = ctx(&[], &[]);
    c.min_distance_mm = 0.0;
    c.limit = 5;
    assert_eq!(suggest(&index, &Fake::plain(), &c).unwrap().len(), 2);
}

#[test]
fn a_coarse_start_leg_that_fails_drops_the_candidate_without_nan() {
    // One candidate only (no neighbours); the coarse surface loses the leg from the start.
    let index = MapIndex::from_features(vec![boulder(30.0, 30.0)]);
    let coarse = Fake {
        no_start_legs: true,
        ..Fake::plain()
    };
    let found = suggest_with(&index, &Fake::plain(), &coarse, &ctx(&[], &[])).unwrap();
    assert!(found.is_empty());
    // A coarse surface that cannot join start and finish at all gives way to the fine one.
    let cut = Fake {
        lost: vec![p(0.0, 0.0)],
        ..Fake::plain()
    };
    let found = suggest_with(&index, &Fake::plain(), &cut, &ctx(&[], &[])).unwrap();
    assert_eq!(found.len(), 1);
    // With the leg intact, a lone candidate has finite numbers.
    let found = suggest(&index, &Fake::plain(), &ctx(&[], &[])).unwrap();
    assert_eq!(found.len(), 1);
    let c = &found[0];
    assert!(
        [c.route_choice, c.difficulty, c.effort_s]
            .iter()
            .all(|v| v.is_finite())
    );
}

#[test]
fn a_coarse_surface_that_blocks_an_end_gives_way_to_the_fine_one() {
    let index = MapIndex::from_features(vec![boulder(30.0, 30.0), boulder(60.0, 60.0)]);
    let coarse = Fake {
        blocked: vec![(p(0.0, 0.0), 0.0)],
        lost: vec![p(0.0, 0.0)],
        ..Fake::plain()
    };
    let found = suggest_with(&index, &Fake::plain(), &coarse, &ctx(&[], &[])).unwrap();
    assert_eq!(found.len(), 2);
    assert_eq!(
        coarse.calls.load(Ordering::Relaxed),
        1,
        "only the end probe"
    );
}

#[test]
fn a_corner_on_a_blocked_cell_stays_when_a_free_place_is_near() {
    let building = feature(
        "521",
        FeatureGeometry::Area(vec![vec![
            p(40.0, 40.0),
            p(60.0, 40.0),
            p(60.0, 60.0),
            p(40.0, 60.0),
        ]]),
    );
    let index = MapIndex::from_features(vec![building]);
    let near = Fake {
        blocked: vec![(p(40.0, 40.0), 0.7)],
        ..Fake::plain()
    };
    let found = suggest(&index, &near, &ctx(&[], &[])).unwrap();
    assert!(found.iter().any(|c| c.at == p(40.0, 40.0)));
    let walled = Fake {
        blocked: vec![(p(40.0, 40.0), 5.0)],
        ..Fake::plain()
    };
    let found = suggest(&index, &walled, &ctx(&[], &[])).unwrap();
    assert!(!found.iter().any(|c| c.at == p(40.0, 40.0)));
    assert_eq!(found.len(), 3);
}

#[test]
fn a_corner_the_coarse_surface_cannot_route_from_is_no_candidate() {
    // The fine surface finds a free place beside the corner, but the tours route from the corner itself on
    // the coarse surface, where it is lost.
    let building = feature(
        "521",
        FeatureGeometry::Area(vec![vec![
            p(40.0, 40.0),
            p(60.0, 40.0),
            p(60.0, 60.0),
            p(40.0, 60.0),
        ]]),
    );
    let index = MapIndex::from_features(vec![building]);
    let fine = Fake {
        blocked: vec![(p(40.0, 40.0), 0.7)],
        ..Fake::plain()
    };
    let coarse = Fake {
        lost: vec![p(40.0, 40.0)],
        ..Fake::plain()
    };
    let found = suggest_with(&index, &fine, &coarse, &ctx(&[], &[])).unwrap();
    assert!(!found.iter().any(|c| c.at == p(40.0, 40.0)));
    assert_eq!(found.len(), 3);
}

#[test]
fn unreachable_start_and_finish_are_errors() {
    let index = MapIndex::from_features(vec![boulder(30.0, 30.0)]);
    let no_start = Fake {
        blocked: vec![(p(0.0, 0.0), 0.0)],
        lost: vec![p(0.0, 0.0)],
        ..Fake::plain()
    };
    assert_eq!(
        suggest(&index, &no_start, &ctx(&[], &[])),
        Err(ScoreError::StartUnreachable { at: p(0.0, 0.0) })
    );
    let no_finish = Fake {
        blocked: vec![(p(100.0, 0.0), 0.0)],
        lost: vec![p(100.0, 0.0)],
        ..Fake::plain()
    };
    assert_eq!(
        suggest(&index, &no_finish, &ctx(&[], &[])),
        Err(ScoreError::FinishUnreachable { at: p(100.0, 0.0) })
    );
}

fn surface(index: &MapIndex) -> crate::score::travel::CostSurface {
    use crate::score::travel::{CostSurface, Pace, RouteParams};
    CostSurface::build(index, 1000, &[], Pace(360), &RouteParams::default()).unwrap()
}

fn open_field() -> MapFeature {
    feature(
        "401",
        FeatureGeometry::Area(vec![vec![
            p(0.0, 0.0),
            p(200.0, 0.0),
            p(200.0, 200.0),
            p(0.0, 200.0),
        ]]),
    )
}

#[test]
fn a_start_on_a_thin_wall_snaps_and_one_inside_a_building_fails() {
    let wall = feature(
        "515",
        FeatureGeometry::Line(vec![p(100.0, 0.0), p(100.0, 200.0)]),
    );
    let building = feature(
        "521",
        FeatureGeometry::Area(vec![vec![
            p(140.0, 140.0),
            p(190.0, 140.0),
            p(190.0, 190.0),
            p(140.0, 190.0),
        ]]),
    );
    let index = MapIndex::from_features(vec![open_field(), wall, building, boulder(50.0, 100.0)]);
    let s = surface(&index);
    let mut c = ctx(&[], &[]);
    c.start = p(100.0, 100.0);
    c.finish = p(30.0, 30.0);
    c.min_distance_mm = 5.0;
    assert!(!s.passable(c.start.clone()), "the wall cell is blocked");
    assert!(suggest(&index, &s, &c).is_ok());
    c.start = p(165.0, 165.0);
    assert_eq!(
        suggest(&index, &s, &c),
        Err(ScoreError::StartUnreachable {
            at: p(165.0, 165.0)
        })
    );
}

fn routes(lengths: &[f64]) -> LegRoutes {
    LegRoutes {
        routes: lengths.iter().map(|&l| route(l)).collect(),
    }
}

#[test]
fn route_choice_of_one_leg() {
    assert_eq!(leg_choice(&routes(&[100.0]), 1.25), 0.0);
    // Two equal routes: half the richness, no penalty.
    assert!((leg_choice(&routes(&[100.0, 100.0]), 1.25) - 0.5).abs() < 1e-12);
    // The second route is beyond the ratio: it counts for nothing.
    assert_eq!(leg_choice(&routes(&[100.0, 130.0]), 1.25), 0.0);
    // Three equal routes: full; a second route at the limit halves it.
    assert!((leg_choice(&routes(&[100.0, 100.0, 100.0]), 1.25) - 1.0).abs() < 1e-12);
    assert!((leg_choice(&routes(&[100.0, 125.0, 125.0]), 1.25) - 0.5).abs() < 1e-12);
}

#[test]
fn candidates_with_unreachable_pair_legs_keep_the_start_leg() {
    let index = MapIndex::from_features(vec![boulder(30.0, 30.0), boulder(60.0, 60.0)]);
    let travel = Fake {
        pairs_lost: true,
        many: vec![p(30.0, 30.0)],
        ..Fake::plain()
    };
    let found = suggest(&index, &travel, &ctx(&[], &[])).unwrap();
    assert_eq!(found.len(), 2);
    assert!(found.iter().all(|c| c.route_choice.is_finite()));
    assert!(found[0].route_choice > 0.9 && found[1].route_choice == 0.0);
}

/// Run time on the Lübeck example map: `cargo test --release -- --ignored luebeck_timing --nocapture`.
#[test]
#[ignore = "timing run, prints the duration"]
fn luebeck_timing_for_limit_60() {
    const COARSE_CELL_M: f64 = 8.0;
    use crate::score::travel::{CostSurface, Pace, RouteParams};
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    let project = freemapper_courseplan_model::ProjectFile::load(std::path::Path::new(&format!(
        "{root}/tests/fixtures/luebeck-sprint/luebeck-sprint.courseplan.toml"
    )))
    .unwrap();
    let doc = crate::omap::read::read_map_file(std::path::Path::new(&format!(
        "{root}/tests/fixtures/maps/luebeck.omap"
    )))
    .unwrap();
    let index = MapIndex::from_document(&doc);
    let specials = &project.event.specials;
    let at = |want_start: bool| {
        specials
            .iter()
            .find_map(|s| match s {
                SpecialObject::Start { map_mm, .. } if want_start => Some(map_mm.clone()),
                SpecialObject::Finish { map_mm, .. } if !want_start => Some(map_mm.clone()),
                _ => None,
            })
            .unwrap()
    };
    let t0 = std::time::Instant::now();
    let scale = doc.georef.scale_denominator;
    let surface =
        CostSurface::build(&index, scale, &[], Pace(360), &RouteParams::default()).unwrap();
    let coarse_params = RouteParams {
        cell_m: COARSE_CELL_M,
        ..RouteParams::default()
    };
    let coarse = CostSurface::build(&index, scale, &[], Pace(360), &coarse_params).unwrap();
    let built = t0.elapsed();
    let c = SuggestContext {
        // The example's start flag stands where the surface is blocked; use a passable control instead.
        start: project
            .event
            .controls
            .iter()
            .map(|c| c.map_mm.clone())
            .find(|q| surface.passable(q.clone()) && coarse.fastest(q.clone(), at(false)).is_ok())
            .unwrap_or_else(|| at(true)),
        finish: at(false),
        specials,
        min_distance_mm: 3.0,
        min_end_distance_mm: 0.0,
        max_reach_mm: None,
        line_margin_mm: 1.0,
        existing: &[],
        limit: 60,
        dead_end: None,
        margin: None,
        rejected: &[],
        rejected_tolerance_mm: 0.0,
    };
    // The example's start flag lies inside a building (ADR 0062).
    let flagged = SuggestContext {
        start: at(true),
        ..c.clone()
    };
    assert!(matches!(
        suggest_with(&index, &surface, &coarse, &flagged),
        Err(ScoreError::StartUnreachable { .. })
    ));
    let t1 = std::time::Instant::now();
    let found = suggest_with(&index, &surface, &coarse, &c).unwrap();
    println!(
        "surface {built:?}, suggest {:?}, {} candidates",
        t1.elapsed(),
        found.len()
    );
    assert!(!found.is_empty());
}

#[test]
fn site_weight_favours_near_clear_sites_away_from_the_rim() {
    // Same clarity: a site far from the start needs more room, a site at the rim counts less.
    assert!(super::site_weight(0.9, 1.0, 1.0) > super::site_weight(0.9, 3.0, 1.0));
    assert!(super::site_weight(0.9, 1.0, 1.0) > super::site_weight(0.9, 1.0, 0.3));
    assert!(super::site_weight(0.9, 1.0, 1.0) > super::site_weight(0.6, 1.0, 1.0));
}

fn grid() -> MapIndex {
    let mut f = Vec::new();
    for x in (10..=90).step_by(10) {
        for y in (10..=60).step_by(10) {
            f.push(boulder(f64::from(x), f64::from(y)));
        }
    }
    MapIndex::from_features(f)
}

#[test]
fn no_candidate_lies_closer_to_start_or_finish_than_the_value_1_distance() {
    let mut c = ctx(&[], &[]);
    c.min_end_distance_mm = 25.0;
    let found = suggest(&grid(), &Fake::plain(), &c).unwrap();
    assert!(!found.is_empty());
    for f in &found {
        assert!(
            dist(&f.at, &c.start) >= 25.0 && dist(&f.at, &c.finish) >= 25.0,
            "{:?}",
            f.at
        );
    }
    // Without the filter sites nearer than that exist.
    let all = suggest(&grid(), &Fake::plain(), &ctx(&[], &[])).unwrap();
    assert!(all.iter().any(|f| dist(&f.at, &c.start) < 25.0));
}

#[test]
fn candidates_keep_the_minimum_gap_between_each_other() {
    let mut c = ctx(&[], &[]);
    c.min_distance_mm = 25.0;
    let found = suggest(&grid(), &Fake::plain(), &c).unwrap();
    assert!(found.len() > 2);
    for (i, a) in found.iter().enumerate() {
        for b in &found[i + 1..] {
            assert!(dist(&a.at, &b.at) >= 25.0, "{:?} {:?}", a.at, b.at);
        }
    }
}

#[test]
fn no_candidate_lies_farther_from_the_start_than_the_reach() {
    let mut c = ctx(&[], &[]);
    c.max_reach_mm = Some(40.0);
    let found = suggest(&grid(), &Fake::plain(), &c).unwrap();
    assert!(!found.is_empty());
    assert!(found.iter().all(|f| dist(&f.at, &c.start) <= 40.0));
    let all = suggest(&grid(), &Fake::plain(), &ctx(&[], &[])).unwrap();
    assert!(all.iter().any(|f| dist(&f.at, &c.start) > 40.0));
}

fn line(code: &str, pts: &[(f64, f64)]) -> MapFeature {
    feature(
        code,
        FeatureGeometry::Line(pts.iter().map(|&(x, y)| p(x, y)).collect()),
    )
}

fn found_at(features: Vec<MapFeature>) -> Vec<(f64, f64)> {
    let index = MapIndex::from_features(features);
    sorted(positions(
        &suggest(&index, &Fake::plain(), &ctx(&[], &[])).unwrap(),
    ))
}

#[test]
fn the_ends_of_a_wall_a_fence_and_a_stairway_are_sites_and_the_bend_stays() {
    let wall = line("515", &[(10.0, 10.0), (10.0, 30.0), (30.0, 30.0)]);
    let fence = line("516", &[(50.0, 10.0), (70.0, 10.0)]);
    let stairs = line("532.6", &[(50.0, 40.0), (50.0, 50.0)]);
    assert_eq!(
        found_at(vec![wall, fence, stairs]),
        sorted(vec![
            (10.0, 10.0),
            (10.0, 30.0),
            (30.0, 30.0),
            (50.0, 10.0),
            (70.0, 10.0),
            (50.0, 40.0),
            (50.0, 50.0)
        ])
    );
}

#[test]
fn a_closed_line_has_no_ends() {
    // A ring of fence: only its corners count, no end.
    let ring = line(
        "518",
        &[
            (40.0, 40.0),
            (60.0, 40.0),
            (60.0, 60.0),
            (40.0, 60.0),
            (40.0, 40.0),
        ],
    );
    assert_eq!(
        found_at(vec![ring]),
        sorted(vec![(40.0, 40.0), (60.0, 40.0), (60.0, 60.0), (40.0, 60.0)])
    );
}

#[test]
fn path_ends_and_t_junctions_are_sites_but_a_split_path_is_not_a_junction() {
    // A long path along y = 50 with a branch that ends on it at (30, 50) and runs on to (30, 80).
    let main = line("505.1", &[(10.0, 50.0), (90.0, 50.0)]);
    let branch = line("506", &[(30.0, 50.0), (30.0, 80.0)]);
    // One path cut in two at (60, 20): the cut is no junction.
    let first = line("501.6", &[(40.0, 20.0), (60.0, 20.0)]);
    let second = line("501.6", &[(60.0, 20.0), (80.0, 20.0)]);
    let got = found_at(vec![main, branch, first, second]);
    assert!(got.contains(&(30.0, 50.0)), "the T junction");
    assert!(got.contains(&(30.0, 80.0)), "the free end of the branch");
    assert!(got.contains(&(10.0, 50.0)) && got.contains(&(90.0, 50.0)));
    assert!(got.contains(&(40.0, 20.0)) && got.contains(&(80.0, 20.0)));
    assert!(!got.contains(&(60.0, 20.0)), "a split path is no junction");
}

#[test]
fn a_fork_where_three_path_ends_meet_is_a_junction() {
    let a = line("506", &[(10.0, 10.0), (30.0, 30.0)]);
    let b = line("506", &[(30.0, 30.0), (50.0, 10.0)]);
    let c = line("506", &[(30.0, 30.0), (30.0, 60.0)]);
    assert!(found_at(vec![a, b, c]).contains(&(30.0, 30.0)));
}

#[test]
fn small_buildings_trees_canopies_and_paved_corners_are_sites() {
    let small_building = feature("521.1", FeatureGeometry::Point(p(20.0, 20.0)));
    let tree = feature("417", FeatureGeometry::Point(p(60.0, 20.0)));
    let canopy = feature(
        "522",
        FeatureGeometry::Area(vec![vec![
            p(40.0, 60.0),
            p(60.0, 60.0),
            p(60.0, 80.0),
            p(40.0, 80.0),
        ]]),
    );
    let paved = feature(
        "501.5",
        FeatureGeometry::Area(vec![vec![
            p(80.0, 60.0),
            p(95.0, 60.0),
            p(95.0, 75.0),
            p(80.0, 75.0),
        ]]),
    );
    let got = found_at(vec![small_building, tree, canopy, paved]);
    for site in [
        (20.0, 20.0),
        (60.0, 20.0),
        (40.0, 60.0),
        (60.0, 80.0),
        (80.0, 60.0),
        (95.0, 75.0),
    ] {
        assert!(got.contains(&site), "{site:?} in {got:?}");
    }
}

#[test]
fn every_class_has_a_clarity_and_movable_or_vague_things_are_less_clear() {
    let classes = Classes::embedded();
    let end = |code: &str| classes.lookup(code, Kind::End).unwrap();
    let corner = |code: &str| classes.lookup(code, Kind::Corner).unwrap();
    let junction = |code: &str| classes.lookup(code, Kind::Junction).unwrap();
    // A wall is firmer than a hedge, a hedge than the edge of a paved area, a junction is less clear
    // than a building corner.
    assert!(end("515") > end("410.1"));
    assert!(corner("521") > corner("410.1"));
    assert!(corner("521") > corner("501.5"));
    assert!(corner("521") > junction("506"));
    assert!(junction("505.1") <= 0.7);
    assert!(classes.lookup("521.1", Kind::Point).unwrap() >= 0.9);
    // Forest area and roads that are not in the list stay out.
    assert!(classes.lookup("405", Kind::Corner).is_none());
    assert!(classes.lookup("509.1", Kind::End).is_none());
}

#[test]
fn a_lost_site_pushes_only_its_close_neighbours_away() {
    // The lost site comes first (lower spacing); a neighbour 10 mm away is 10 mm from it, below the
    // minimum gap of 20 mm, but must still be tried and picked.
    let index = MapIndex::from_features(vec![boulder(50.0, 50.0), boulder(60.0, 50.0)]);
    let travel = Fake {
        lost: vec![p(50.0, 50.0)],
        ..Fake::plain()
    };
    let mut c = ctx(&[], &[]);
    c.min_distance_mm = 20.0;
    let found = suggest(&index, &travel, &c).unwrap();
    assert_eq!(positions(&found), vec![(60.0, 50.0)]);
}

#[test]
fn the_frame_some_maps_draw_around_their_content_gives_no_sites() {
    let extent = Some((p(-100.0, -200.0), p(100.0, 200.0)));
    let frame = vec![
        p(-100.0, -190.0),
        p(100.0, -190.0),
        p(100.0, 190.0),
        p(-100.0, 190.0),
        p(-100.0, -190.0),
    ];
    assert!(is_map_frame(&frame, &extent));
    // A building is a rectangle too, but small.
    let building = vec![p(0.0, 0.0), p(10.0, 0.0), p(10.0, 8.0), p(0.0, 8.0)];
    assert!(!is_map_frame(&building, &extent));
    // A large outline with more than four corners is no frame.
    let big = vec![
        p(-100.0, -190.0),
        p(100.0, -190.0),
        p(100.0, 190.0),
        p(0.0, 150.0),
        p(-100.0, 190.0),
    ];
    assert!(!is_map_frame(&big, &extent));
    assert!(!is_map_frame(&frame, &None));
}

/// A lane of 12 m width that leaves a field and is closed at its tip, framed by buildings, at 1:1000.
fn lane_map(points: &[(f64, f64)]) -> MapIndex {
    let building = |x0: f64, y0: f64, x1: f64, y1: f64| {
        feature(
            "521",
            FeatureGeometry::Area(vec![vec![p(x0, y0), p(x1, y0), p(x1, y1), p(x0, y1)]]),
        )
    };
    let mut all = vec![
        building(-250.0, 600.0, 750.0, 700.0),
        building(-300.0, -300.0, -250.0, 700.0),
        building(750.0, -300.0, 800.0, 700.0),
        building(-250.0, -300.0, 244.0, 100.0),
        building(256.0, -300.0, 750.0, 100.0),
        building(244.0, -300.0, 256.0, -50.0),
    ];
    all.extend(points.iter().map(|&(x, y)| boulder(x, y)));
    MapIndex::from_features(all)
}

#[test]
fn sites_deep_in_a_dead_end_are_left_out_and_the_setting_decides() {
    use crate::score::dead_end::DeadEnds;
    let index = lane_map(&[(250.0, -30.0), (250.0, 60.0), (250.0, 400.0)]);
    let analysis = DeadEnds::build(&index, 1000).unwrap();
    let travel = Fake::plain();
    let at = |found: &[Candidate], x: f64, y: f64| found.iter().any(|c| c.at == p(x, y));
    let mut c = ctx(&[], &[]);
    c.min_distance_mm = 5.0;
    c.start = p(100.0, 400.0);
    c.finish = p(120.0, 400.0);
    // Without the filter every boulder is a site.
    let all = suggest(&index, &travel, &c).unwrap();
    assert!(at(&all, 250.0, -30.0) && at(&all, 250.0, 60.0) && at(&all, 250.0, 400.0));
    // At 60 m the tip of the lane is out; the boulder 40 m from the mouth and the one in the field stay.
    c.dead_end = Some((&analysis, 60));
    let kept = suggest(&index, &travel, &c).unwrap();
    assert!(!at(&kept, 250.0, -30.0), "the deep site is left out");
    assert!(at(&kept, 250.0, 400.0), "the site in the field stays");
    // At 20 m the boulder 40 m from the mouth goes too.
    c.dead_end = Some((&analysis, 20));
    let strict = suggest(&index, &travel, &c).unwrap();
    assert!(!at(&strict, 250.0, 60.0) && !at(&strict, 250.0, -30.0));
    assert!(at(&strict, 250.0, 400.0));
}

#[test]
fn sites_too_close_to_the_edge_of_the_mapped_area_are_left_out() {
    use crate::mapped::MappedArea;
    let building = feature(
        "521",
        FeatureGeometry::Area(vec![vec![
            p(0.0, 0.0),
            p(300.0, 0.0),
            p(300.0, 300.0),
            p(0.0, 300.0),
        ]]),
    );
    // The edge of the mapped area lies 50 m beyond the wall: x = 20 has a margin of 70 m, x = -5 (outside the wall) one of 45 m.
    let index = MapIndex::from_features(vec![
        building,
        boulder(20.0, 150.0),
        boulder(-5.0, 150.0),
        boulder(150.0, 150.0),
    ]);
    let area = MappedArea::build(&index, 1000).unwrap();
    let travel = Fake::plain();
    let mut c = ctx(&[], &[]);
    c.min_distance_mm = 5.0;
    c.start = p(100.0, 100.0);
    c.finish = p(120.0, 100.0);
    c.margin = Some((&area, 50));
    let found = suggest(&index, &travel, &c).unwrap();
    let at = |x: f64, y: f64| found.iter().any(|c| c.at == p(x, y));
    assert!(at(20.0, 150.0) && at(150.0, 150.0));
    assert!(!at(-5.0, 150.0), "45 m from the edge is too close");
    // At 40 m the one at 45 m stays.
    c.margin = Some((&area, 40));
    let looser = suggest(&index, &travel, &c).unwrap();
    assert!(looser.iter().any(|c| c.at == p(-5.0, 150.0)));
}

/// The five kinds of S3b (a temporary construction among them) block no site and move none: Purple Pen draws a
/// construction as a map change, not as a no-go area.
#[test]
fn score_sites_ignore_the_s3b_kinds() {
    let index = MapIndex::from_features(vec![
        boulder(20.0, 20.0),
        boulder(40.0, 20.0),
        boulder(60.0, 20.0),
    ]);
    let specials = [
        SpecialObject::RegistrationMark {
            id: "R1".into(),
            ppen_id: None,
            map_mm: p(20.0, 20.0),
            courses: vec![],
        },
        SpecialObject::OptionalCrossing {
            id: "O1".into(),
            ppen_id: None,
            map_mm: p(40.0, 20.0),
            orientation_deg: 0.0,
            stretch: None,
            courses: vec![],
        },
        SpecialObject::TemporaryConstruction {
            id: "C1".into(),
            ppen_id: None,
            polygon: vec![p(15.0, 15.0), p(65.0, 15.0), p(65.0, 25.0), p(15.0, 25.0)],
            courses: vec![],
        },
        SpecialObject::Image {
            id: "I1".into(),
            ppen_id: None,
            from: p(10.0, 10.0),
            to: p(70.0, 30.0),
            format: "png".into(),
            data_base64: "iVBORw0KGgo=".into(),
            courses: vec![],
        },
        SpecialObject::Descriptions {
            id: "D1".into(),
            ppen_id: None,
            from: p(10.0, 10.0),
            to: p(70.0, 30.0),
            columns: None,
            courses: vec![],
        },
    ];
    let with = suggest(&index, &Fake::plain(), &ctx(&specials, &[])).unwrap();
    let without = suggest(&index, &Fake::plain(), &ctx(&[], &[])).unwrap();
    assert_eq!(positions(&with), positions(&without));
    assert_eq!(positions(&with).len(), 3);
}
