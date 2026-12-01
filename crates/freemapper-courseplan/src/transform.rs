// SPDX-License-Identifier: AGPL-3.0-or-later

//! Pure geometry for moving, rotating and stretching special objects (ADR 0109).
//!
//! Angles are clockwise on the paper: the y axis points down, so a positive angle turns east
//! towards south. Lengths are map millimetres.

use freemapper_courseplan_model::MapPoint;

/// Why a move, rotate or stretch was refused before it touched any point.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum TransformError {
    /// A number is NaN or infinite.
    #[error("a number is not finite")]
    NotFinite,
    /// A position would lie beyond the coordinate limit.
    #[error("a position would lie more than 100000 mm from the origin")]
    OutOfRange,
    /// A stretch factor is outside 0.01 to 100.
    #[error("a stretch factor must be between 0.01 and 100")]
    FactorOutOfRange,
    /// Both stretch factors are 1.
    #[error("both stretch factors are 1, so nothing would change")]
    NoChange,
    /// The angle is outside -360 to 360 degrees.
    #[error("the angle must be between -360 and 360 degrees")]
    AngleOutOfRange,
    /// A text would get a font height outside 1 to 50 mm.
    #[error("the text would get a size outside 1 to 50 mm")]
    TextSizeOutOfRange,
}

/// Allowed stretch factors.
pub const FACTOR_RANGE: std::ops::RangeInclusive<f64> = 0.01..=100.0;
/// Allowed rotation angles in degrees.
pub const ANGLE_RANGE: std::ops::RangeInclusive<f64> = -360.0..=360.0;

/// Rounds to 0.001 mm, the precision of an imported position.
pub fn round_mm(v: f64) -> f64 {
    (v * 1000.0).round() / 1000.0
}

/// Turns `p` about `pivot` by `degrees`, clockwise on the paper (y down).
pub fn rotate_point(p: MapPoint, pivot: MapPoint, degrees: f64) -> MapPoint {
    let a = degrees.to_radians();
    let (sin, cos) = a.sin_cos();
    let (dx, dy) = (p.x - pivot.x, p.y - pivot.y);
    MapPoint {
        x: pivot.x + dx * cos - dy * sin,
        y: pivot.y + dx * sin + dy * cos,
    }
}

/// Scales `p` about `pivot` by `fx` and `fy`.
pub fn scale_point(p: MapPoint, pivot: MapPoint, fx: f64, fy: f64) -> MapPoint {
    MapPoint {
        x: pivot.x + (p.x - pivot.x) * fx,
        y: pivot.y + (p.y - pivot.y) * fy,
    }
}

/// The centre of the bounding box of the points, or `None` for no point.
pub fn bbox_centre(points: &[&MapPoint]) -> Option<MapPoint> {
    let first = points.first()?;
    let (mut min_x, mut max_x, mut min_y, mut max_y) = (first.x, first.x, first.y, first.y);
    for p in points {
        min_x = min_x.min(p.x);
        max_x = max_x.max(p.x);
        min_y = min_y.min(p.y);
        max_y = max_y.max(p.y);
    }
    Some(MapPoint {
        x: (min_x + max_x) / 2.0,
        y: (min_y + max_y) / 2.0,
    })
}
