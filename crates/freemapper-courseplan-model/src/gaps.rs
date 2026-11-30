// SPDX-License-Identifier: AGPL-3.0-or-later

//! Circle gaps and leg gaps: the parts of a control circle or a leg that are not drawn (glossary: Kreislücke,
//! Streckenlücke).
//!
//! Both are stored as `[a, b]` pairs. Circle gap angles are in degrees on the map (y down, from +x towards
//! +y, clockwise on paper); leg gap distances are map millimetres along the leg from the centre of its first
//! control. The `normalise_*` functions bring a list into its normal form and refuse what cannot be one.

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// The most gaps one circle or one leg keeps, after merging.
pub const MAX_GAPS_PER_SITE: usize = 64;

/// An angle range of a control circle that is not drawn, in degrees, written as `[start, end]`.
///
/// In normal form `start` is in 0..360 and `end` in `(start, start + 360]`, so a gap across east has
/// `end > 360`. A whole circle is `[0, 360]`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(from = "[f64; 2]", into = "[f64; 2]")]
pub struct CircleGap {
    pub start: f64,
    pub end: f64,
}

impl From<[f64; 2]> for CircleGap {
    fn from([start, end]: [f64; 2]) -> Self {
        Self { start, end }
    }
}

impl From<CircleGap> for [f64; 2] {
    fn from(g: CircleGap) -> Self {
        [g.start, g.end]
    }
}

/// A part of a leg that is not drawn, written as `[from, to]` in map millimetres along the leg.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(from = "[f64; 2]", into = "[f64; 2]")]
pub struct LegGap {
    pub from: f64,
    pub to: f64,
}

impl From<[f64; 2]> for LegGap {
    fn from([from, to]: [f64; 2]) -> Self {
        Self { from, to }
    }
}

impl From<LegGap> for [f64; 2] {
    fn from(g: LegGap) -> Self {
        [g.from, g.to]
    }
}

/// Why a list of gaps is refused.
#[derive(Debug, Clone, PartialEq, Error)]
pub enum GapError {
    #[error("a gap has no extent")]
    Empty,
    #[error("a gap holds a number that is not finite")]
    NotFinite,
    #[error("a gap lies outside the allowed range")]
    OutOfRange,
    #[error("more than {limit} gaps in one place")]
    TooMany { limit: usize },
    #[error("a gap ends at {to} mm, beyond the leg of {length_mm} mm")]
    BeyondLeg { to: f64, length_mm: f64 },
}

/// Hundredths of a degree.
const CIRCLE_UNIT: f64 = 100.0;
/// Thousandths of a millimetre.
const LEG_UNIT: f64 = 1000.0;
const FULL: i64 = 36_000;

fn scaled(value: f64, unit: f64) -> Result<i64, GapError> {
    if !value.is_finite() {
        return Err(GapError::NotFinite);
    }
    Ok((value * unit).round() as i64)
}

/// Brings circle gaps into normal form: rounded to hundredths of a degree, `start` in 0..360, sorted, overlapping
/// and touching ranges (also around the circle) merged, full coverage as `[0, 360]`.
pub fn normalise_circle_gaps(gaps: &[CircleGap]) -> Result<Vec<CircleGap>, GapError> {
    let mut ranges: Vec<(i64, i64)> = Vec::with_capacity(gaps.len());
    for gap in gaps {
        let start = scaled(gap.start, CIRCLE_UNIT)?;
        let end = scaled(gap.end, CIRCLE_UNIT)?;
        let limit = (720.0 * CIRCLE_UNIT) as i64;
        if start.abs() > limit || end.abs() > limit {
            return Err(GapError::OutOfRange);
        }
        if end <= start {
            return Err(GapError::Empty);
        }
        if end - start > FULL {
            return Err(GapError::OutOfRange);
        }
        let shift = start.div_euclid(FULL) * FULL;
        ranges.push((start - shift, end - shift));
    }
    ranges.sort_unstable();
    let mut merged: Vec<(i64, i64)> = Vec::new();
    for (start, end) in ranges {
        match merged.last_mut() {
            Some(last) if start <= last.1 => last.1 = last.1.max(end),
            _ => merged.push((start, end)),
        }
    }
    // The last range can run past 360 into the first ones.
    while merged.len() > 1 {
        let first = merged[0];
        let last = merged[merged.len() - 1];
        if last.1 < first.0 + FULL {
            break;
        }
        let last = merged.len() - 1;
        merged[last].1 = merged[last].1.max(first.1 + FULL);
        merged.remove(0);
    }
    if merged.iter().any(|&(s, e)| e - s >= FULL) {
        merged = vec![(0, FULL)];
    }
    if merged.len() > MAX_GAPS_PER_SITE {
        return Err(GapError::TooMany {
            limit: MAX_GAPS_PER_SITE,
        });
    }
    Ok(merged
        .into_iter()
        .map(|(s, e)| CircleGap {
            start: s as f64 / CIRCLE_UNIT,
            end: e as f64 / CIRCLE_UNIT,
        })
        .collect())
}

/// Brings leg gaps into normal form: rounded to thousandths of a millimetre, `0 <= from < to`, sorted, overlapping
/// and touching ranges merged. With `length_mm` a gap that ends beyond the leg is refused.
pub fn normalise_leg_gaps(
    gaps: &[LegGap],
    length_mm: Option<f64>,
) -> Result<Vec<LegGap>, GapError> {
    let limit = (1.0e9 * LEG_UNIT) as i64;
    let length = match length_mm {
        Some(length) => Some((length, scaled(length, LEG_UNIT)?)),
        None => None,
    };
    let mut ranges: Vec<(i64, i64)> = Vec::with_capacity(gaps.len());
    for gap in gaps {
        let from = scaled(gap.from, LEG_UNIT)?;
        let to = scaled(gap.to, LEG_UNIT)?;
        if from < 0 || to > limit {
            return Err(GapError::OutOfRange);
        }
        if to <= from {
            return Err(GapError::Empty);
        }
        if let Some((length_mm, scaled_length)) = length
            && to > scaled_length
        {
            return Err(GapError::BeyondLeg {
                to: to as f64 / LEG_UNIT,
                length_mm,
            });
        }
        ranges.push((from, to));
    }
    ranges.sort_unstable();
    let mut merged: Vec<(i64, i64)> = Vec::new();
    for (from, to) in ranges {
        match merged.last_mut() {
            Some(last) if from <= last.1 => last.1 = last.1.max(to),
            _ => merged.push((from, to)),
        }
    }
    if merged.len() > MAX_GAPS_PER_SITE {
        return Err(GapError::TooMany {
            limit: MAX_GAPS_PER_SITE,
        });
    }
    Ok(merged
        .into_iter()
        .map(|(from, to)| LegGap {
            from: from as f64 / LEG_UNIT,
            to: to as f64 / LEG_UNIT,
        })
        .collect())
}

/// Trims leg gaps to a leg of `length_mm`: a gap across the end is cut there, one that starts at or beyond it is
/// dropped. Never an error; used when a gap is drawn or exported, never to change what is stored.
pub fn clip_leg_gaps(gaps: &[LegGap], length_mm: f64) -> Vec<LegGap> {
    gaps.iter()
        .filter(|g| g.from < length_mm)
        .map(|g| LegGap {
            from: g.from,
            to: g.to.min(length_mm),
        })
        .filter(|g| g.to > g.from)
        .collect()
}
