// SPDX-License-Identifier: AGPL-3.0-or-later

//! Serde domain types of an event: controls, special objects, courses of all kinds, classes.
//!
//! Positions are [`MapPoint`]s: millimetres at map scale, y down. Terms follow `docs/glossary.md`.

use std::fmt;
use std::path::PathBuf;

use crate::{Appearance, CircleGap, DescriptionSettings, LegGap, Punch, PunchCard, SheetText};
use serde::de::{self, Visitor};
use std::ops::RangeInclusive;
use thiserror::Error;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Version of the project file format written into `format`.
pub const FORMAT_VERSION: u32 = 1;

/// A point on the map in millimetres at map scale, y down. Written as `[x, y]`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(from = "[f64; 2]", into = "[f64; 2]")]
pub struct MapPoint {
    pub x: f64,
    pub y: f64,
}

impl From<[f64; 2]> for MapPoint {
    fn from([x, y]: [f64; 2]) -> Self {
        Self { x, y }
    }
}

impl From<MapPoint> for [f64; 2] {
    fn from(p: MapPoint) -> Self {
        [p.x, p.y]
    }
}

/// The code of a control as printed on the map and the control flag, for example `31` or `S1`.
///
/// Read from a TOML integer or string. Written as an integer when the text is all ASCII digits
/// without a leading zero, otherwise as a string.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ControlCode(pub String);

impl fmt::Display for ControlCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl Serialize for ControlCode {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let s = &self.0;
        let plain_number = !s.is_empty()
            && s.bytes().all(|b| b.is_ascii_digit())
            && (!s.starts_with('0') || s == "0");
        match s.parse::<i64>() {
            Ok(n) if plain_number => serializer.serialize_i64(n),
            _ => serializer.serialize_str(s),
        }
    }
}

impl<'de> Deserialize<'de> for ControlCode {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct CodeVisitor;

        impl Visitor<'_> for CodeVisitor {
            type Value = ControlCode;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a control code as integer or string")
            }

            fn visit_i64<E: de::Error>(self, v: i64) -> Result<Self::Value, E> {
                Ok(ControlCode(v.to_string()))
            }

            fn visit_u64<E: de::Error>(self, v: u64) -> Result<Self::Value, E> {
                Ok(ControlCode(v.to_string()))
            }

            fn visit_str<E: de::Error>(self, v: &str) -> Result<Self::Value, E> {
                Ok(ControlCode(v.to_owned()))
            }
        }

        deserializer.deserialize_any(CodeVisitor)
    }
}

/// Where the control number is drawn relative to the control circle.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NumberPlacement {
    /// Degrees, 0 = east, counter-clockwise.
    pub direction: f64,
    /// Shortest distance in print millimetres between the outer edge of the circle line and the
    /// number box, which sits centred on the direction ray (agreed with freemapper-print, ADR 0030).
    pub gap_mm: f64,
}

/// Control description: IOF 2024 symbol ids per column C to H, for example `"1.8"`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ControlDescription {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub c: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub d: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub e: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub f: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub g: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub h: Option<String>,
    /// Text of column F, such as the dimensions `5x5|3`, besides or instead of a symbol (ADR 0107).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub f_text: Option<String>,
}

impl ControlDescription {
    /// True when no column has a symbol or a text.
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

/// What a [`Control`] is. A crossing point, a map exchange and a map issue point are listed in the
/// sequence of a course but get no number and no circle (IOF XML `CrossingPoint`; the other two are
/// Purple Pen's, ADR 0129).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ControlKind {
    #[default]
    Control,
    CrossingPoint,
    /// A point where the runner changes the map (Purple Pen `map-exchange`).
    MapExchange,
    /// A point where the map is issued, in the middle of a course (Purple Pen `map-issue`).
    MapIssue,
}

impl ControlKind {
    /// A normal control: numbered, with a circle.
    pub fn is_control(&self) -> bool {
        *self == ControlKind::Control
    }

    /// A stop that lies inside a leg for lengths and reports: it ends no leg.
    pub fn ends_no_leg(self) -> bool {
        self != ControlKind::Control
    }
}

/// Where a map issue point sits in its leg (ADR 0137), as Purple Pen's `map-issue-location` says. Only a
/// control of kind [`ControlKind::MapIssue`] has a place other than the default, the beginning.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IssueAt {
    /// Before the start, the place Purple Pen gives a new point.
    #[default]
    Beginning,
    Middle,
    End,
}

impl IssueAt {
    /// The default place, for `skip_serializing_if`.
    pub fn is_beginning(&self) -> bool {
        *self == IssueAt::Beginning
    }
}

/// A control site with code and description, shared by all courses that use it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Control {
    pub code: ControlCode,
    #[serde(default, skip_serializing_if = "ControlKind::is_control")]
    pub kind: ControlKind,
    pub map_mm: MapPoint,
    #[serde(default)]
    pub description: ControlDescription,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number: Option<NumberPlacement>,
    /// Purple Pen's id of the control (`control/@id`), kept by the `.ppen` import as a second key
    /// for the sync.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ppen_id: Option<u32>,
    /// Own text and text lines of the control on the description sheet (ADR 0134).
    #[serde(default, skip_serializing_if = "SheetText::is_empty")]
    pub sheet: SheetText,
    /// Punch pattern of the control, rows of `0` and `1` (ADR 0135).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub punch: Option<Punch>,
    /// The place of a map issue point in its leg (ADR 0137); only a control of kind `map_issue` may have
    /// another than the beginning.
    #[serde(default, skip_serializing_if = "IssueAt::is_beginning")]
    pub issue_at: IssueAt,
}

/// A course object that is not a control. `courses` names the courses the object belongs to; empty
/// means all courses.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SpecialObject {
    Start {
        id: String,
        /// Purple Pen's id of the special object, kept by the `.ppen` import (start and finish: the control id).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        ppen_id: Option<u32>,
        map_mm: MapPoint,
        /// Description of the start or finish, kept by the `.ppen` import (ADR 0107).
        #[serde(default, skip_serializing_if = "ControlDescription::is_empty")]
        description: ControlDescription,
        /// Own text and text lines on the description sheet (ADR 0134).
        #[serde(default, skip_serializing_if = "SheetText::is_empty")]
        sheet: SheetText,
    },
    Finish {
        id: String,
        /// Purple Pen's id of the special object, kept by the `.ppen` import (start and finish: the control id).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        ppen_id: Option<u32>,
        map_mm: MapPoint,
        /// Description of the start or finish, kept by the `.ppen` import (ADR 0107).
        #[serde(default, skip_serializing_if = "ControlDescription::is_empty")]
        description: ControlDescription,
        /// Own text and text lines on the description sheet (ADR 0134).
        #[serde(default, skip_serializing_if = "SheetText::is_empty")]
        sheet: SheetText,
    },
    MarkedRoute {
        id: String,
        /// Purple Pen's id of the special object, kept by the `.ppen` import (start and finish: the control id).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        ppen_id: Option<u32>,
        points: Vec<MapPoint>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        courses: Vec<String>,
    },
    OutOfBoundsArea {
        id: String,
        /// Purple Pen's id of the special object, kept by the `.ppen` import (start and finish: the control id).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        ppen_id: Option<u32>,
        polygon: Vec<MapPoint>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        courses: Vec<String>,
    },
    ForbiddenRoute {
        id: String,
        /// Purple Pen's id of the special object, kept by the `.ppen` import (start and finish: the control id).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        ppen_id: Option<u32>,
        points: Vec<MapPoint>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        courses: Vec<String>,
    },
    DangerousArea {
        id: String,
        /// Purple Pen's id of the special object, kept by the `.ppen` import (start and finish: the control id).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        ppen_id: Option<u32>,
        polygon: Vec<MapPoint>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        courses: Vec<String>,
    },
    FirstAid {
        id: String,
        /// Purple Pen's id of the special object, kept by the `.ppen` import (start and finish: the control id).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        ppen_id: Option<u32>,
        map_mm: MapPoint,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        courses: Vec<String>,
    },
    Water {
        id: String,
        /// Purple Pen's id of the special object, kept by the `.ppen` import (start and finish: the control id).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        ppen_id: Option<u32>,
        map_mm: MapPoint,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        courses: Vec<String>,
    },
    /// A boundary line: an open path of at least two points.
    Boundary {
        id: String,
        /// Purple Pen's id of the special object, kept by the `.ppen` import (start and finish: the control id).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        ppen_id: Option<u32>,
        points: Vec<MapPoint>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        courses: Vec<String>,
    },
    /// A free line: an open path of at least two points.
    Line {
        id: String,
        /// Purple Pen's id of the special object, kept by the `.ppen` import (start and finish: the control id).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        ppen_id: Option<u32>,
        points: Vec<MapPoint>,
        /// Kind, colour and width; `None` is no look of its own (ADR 0116).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        appearance: Option<LineAppearance>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        courses: Vec<String>,
    },
    /// A white-out: a polygon that hides the map below it.
    WhiteOut {
        id: String,
        /// Purple Pen's id of the special object, kept by the `.ppen` import (start and finish: the control id).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        ppen_id: Option<u32>,
        polygon: Vec<MapPoint>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        courses: Vec<String>,
    },
    /// A text box. `map_mm` is its top-left corner; `size_mm` the font height on the printed page.
    Text {
        id: String,
        /// Purple Pen's id of the special object, kept by the `.ppen` import (start and finish: the control id).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        ppen_id: Option<u32>,
        map_mm: MapPoint,
        text: String,
        size_mm: f64,
        /// Font, box and colour; the default means no look of its own (ADR 0116).
        #[serde(default, skip_serializing_if = "TextStyle::is_default")]
        style: TextStyle,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        courses: Vec<String>,
    },
    /// A registration mark: a cross that marks the position of the map on the sheet.
    RegistrationMark {
        id: String,
        /// Purple Pen's id of the special object, kept by the `.ppen` import (start and finish: the control id).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        ppen_id: Option<u32>,
        map_mm: MapPoint,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        courses: Vec<String>,
    },
    /// An optional crossing point, turned by `orientation_deg` and stretched by `stretch`.
    OptionalCrossing {
        id: String,
        /// Purple Pen's id of the special object, kept by the `.ppen` import (start and finish: the control id).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        ppen_id: Option<u32>,
        map_mm: MapPoint,
        #[serde(default, skip_serializing_if = "is_zero")]
        orientation_deg: f64,
        /// The stretch attribute as the `.ppen` gives it; `None` is 1.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        stretch: Option<f64>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        courses: Vec<String>,
    },
    /// A temporary construction: an area of at least three points, drawn as a change of the map.
    TemporaryConstruction {
        id: String,
        /// Purple Pen's id of the special object, kept by the `.ppen` import (start and finish: the control id).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        ppen_id: Option<u32>,
        polygon: Vec<MapPoint>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        courses: Vec<String>,
    },
    /// An image in the box between two corners. The data stays base64 text, so that a write gives the
    /// same bytes.
    Image {
        id: String,
        /// Purple Pen's id of the special object, kept by the `.ppen` import (start and finish: the control id).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        ppen_id: Option<u32>,
        from: MapPoint,
        to: MapPoint,
        /// `png`, `jpg`, `jpeg`, `gif` or `bmp`.
        format: String,
        data_base64: String,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        courses: Vec<String>,
    },
    /// A rectangle between two opposite corners; its sides are parallel to the axes of the page. It has
    /// no fill (Purple Pen has none).
    Rectangle {
        id: String,
        /// Purple Pen's id of the special object, kept by the `.ppen` import (start and finish: the control id).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        ppen_id: Option<u32>,
        from: MapPoint,
        to: MapPoint,
        /// Radius of the rounded corners in mm, 0 to 50; 0 is square.
        #[serde(default, skip_serializing_if = "is_zero")]
        corner_radius_mm: f64,
        /// Kind, colour and width of the outline; `None` is no look of its own.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        appearance: Option<LineAppearance>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        courses: Vec<String>,
    },
    /// An ellipse inscribed in the box between two opposite corners. No fill.
    Ellipse {
        id: String,
        /// Purple Pen's id of the special object, kept by the `.ppen` import (start and finish: the control id).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        ppen_id: Option<u32>,
        from: MapPoint,
        to: MapPoint,
        /// Kind, colour and width of the outline; `None` is no look of its own.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        appearance: Option<LineAppearance>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        courses: Vec<String>,
    },
    /// The space Purple Pen reserves for the control descriptions, between two corners.
    Descriptions {
        id: String,
        /// Purple Pen's id of the special object, kept by the `.ppen` import (start and finish: the control id).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        ppen_id: Option<u32>,
        from: MapPoint,
        to: MapPoint,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        columns: Option<u32>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        courses: Vec<String>,
    },
}

/// A colour of a text or a line, as Purple Pen stores it.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SpecialColor {
    Black,
    /// The colour of the course overprint.
    Purple,
    /// Purple below the black of the map.
    LowerPurple,
    /// Cyan, magenta, yellow and black, each from 0 to 1.
    Cmyk([f64; 4]),
}

/// How a line is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LineKind {
    Single,
    Double,
    Dashed,
}

/// The look of a line: kind, colour, width and, for a double or dashed line, gap and dash length.
/// Lengths are millimetres at the print scale, as Purple Pen stores them.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LineAppearance {
    pub kind: LineKind,
    pub color: SpecialColor,
    pub width_mm: f64,
    /// Between the two lines of a double line or the dashes of a dashed one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gap_mm: Option<f64>,
    /// The length of a dash.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dash_mm: Option<f64>,
}

/// The look of a text: font, weight, box and colour. The default is no look of its own: a new text gets
/// Purple Pen's default (Arial, purple) when written, a patch keeps the look the file has.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TextStyle {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub font: Option<String>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub bold: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub italic: bool,
    /// The size is the height of the box, not of the font.
    #[serde(default, skip_serializing_if = "is_false")]
    pub auto_size: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub box_width_mm: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub box_height_mm: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<SpecialColor>,
}

impl TextStyle {
    /// No look of its own; such a style is not written to the project file.
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

/// Longest text of a text special object, in characters.
pub const TEXT_MAX_CHARS: usize = 200;
/// The largest absolute coordinate, in map millimetres at map scale, that an edit accepts
/// (100 m on the paper, far beyond any map sheet). It keeps a position finite and rounding safe.
pub const MAX_COORD_MM: f64 = 100_000.0;
/// Allowed font height of a text special object on the printed page, in millimetres.
pub const TEXT_SIZE_MM: std::ops::RangeInclusive<f64> = 1.0..=50.0;

/// Why a text or its size is refused.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SpecialTextError {
    #[error("the text is empty or blank")]
    Blank,
    #[error("the text is longer than {max} characters")]
    TooLong { max: usize },
    #[error("the text contains a control character; only line breaks are allowed")]
    ControlCharacter,
    #[error("the text size is outside 1 to 50 mm")]
    SizeOutOfRange,
}

/// Checks the text and font height of a text special object.
pub fn check_special_text(text: &str, size_mm: f64) -> Result<(), SpecialTextError> {
    if text.trim().is_empty() {
        return Err(SpecialTextError::Blank);
    }
    if text.chars().count() > TEXT_MAX_CHARS {
        return Err(SpecialTextError::TooLong {
            max: TEXT_MAX_CHARS,
        });
    }
    if text.chars().any(|c| c.is_control() && c != '\n') {
        return Err(SpecialTextError::ControlCharacter);
    }
    if !TEXT_SIZE_MM.contains(&size_mm) {
        return Err(SpecialTextError::SizeOutOfRange);
    }
    Ok(())
}

impl SpecialObject {
    pub fn id(&self) -> &str {
        match self {
            Self::Start { id, .. }
            | Self::Finish { id, .. }
            | Self::MarkedRoute { id, .. }
            | Self::OutOfBoundsArea { id, .. }
            | Self::ForbiddenRoute { id, .. }
            | Self::DangerousArea { id, .. }
            | Self::FirstAid { id, .. }
            | Self::Boundary { id, .. }
            | Self::Line { id, .. }
            | Self::WhiteOut { id, .. }
            | Self::Text { id, .. }
            | Self::RegistrationMark { id, .. }
            | Self::OptionalCrossing { id, .. }
            | Self::TemporaryConstruction { id, .. }
            | Self::Image { id, .. }
            | Self::Rectangle { id, .. }
            | Self::Ellipse { id, .. }
            | Self::Descriptions { id, .. }
            | Self::Water { id, .. } => id,
        }
    }

    /// Purple Pen's id of the object, when it came from a `.ppen` file.
    pub fn ppen_id(&self) -> Option<u32> {
        match self {
            Self::Start { ppen_id, .. }
            | Self::Finish { ppen_id, .. }
            | Self::MarkedRoute { ppen_id, .. }
            | Self::OutOfBoundsArea { ppen_id, .. }
            | Self::ForbiddenRoute { ppen_id, .. }
            | Self::DangerousArea { ppen_id, .. }
            | Self::FirstAid { ppen_id, .. }
            | Self::Boundary { ppen_id, .. }
            | Self::Line { ppen_id, .. }
            | Self::WhiteOut { ppen_id, .. }
            | Self::Text { ppen_id, .. }
            | Self::RegistrationMark { ppen_id, .. }
            | Self::OptionalCrossing { ppen_id, .. }
            | Self::TemporaryConstruction { ppen_id, .. }
            | Self::Image { ppen_id, .. }
            | Self::Rectangle { ppen_id, .. }
            | Self::Ellipse { ppen_id, .. }
            | Self::Descriptions { ppen_id, .. }
            | Self::Water { ppen_id, .. } => *ppen_id,
        }
    }

    /// Sets Purple Pen's id of the object, as the `.ppen` export does after it wrote the object.
    pub fn set_ppen_id(&mut self, id: Option<u32>) {
        match self {
            Self::Start { ppen_id, .. }
            | Self::Finish { ppen_id, .. }
            | Self::MarkedRoute { ppen_id, .. }
            | Self::OutOfBoundsArea { ppen_id, .. }
            | Self::ForbiddenRoute { ppen_id, .. }
            | Self::DangerousArea { ppen_id, .. }
            | Self::FirstAid { ppen_id, .. }
            | Self::Boundary { ppen_id, .. }
            | Self::Line { ppen_id, .. }
            | Self::WhiteOut { ppen_id, .. }
            | Self::Text { ppen_id, .. }
            | Self::RegistrationMark { ppen_id, .. }
            | Self::OptionalCrossing { ppen_id, .. }
            | Self::TemporaryConstruction { ppen_id, .. }
            | Self::Image { ppen_id, .. }
            | Self::Rectangle { ppen_id, .. }
            | Self::Ellipse { ppen_id, .. }
            | Self::Descriptions { ppen_id, .. }
            | Self::Water { ppen_id, .. } => *ppen_id = id,
        }
    }

    /// The description of a start or finish, `None` for the other special objects.
    pub fn description(&self) -> Option<&ControlDescription> {
        match self {
            Self::Start { description, .. } | Self::Finish { description, .. } => Some(description),
            _ => None,
        }
    }

    /// The description of a start or finish for changing, `None` for the other special objects.
    pub fn description_mut(&mut self) -> Option<&mut ControlDescription> {
        match self {
            Self::Start { description, .. } | Self::Finish { description, .. } => Some(description),
            _ => None,
        }
    }

    /// The fewest points the object needs: lines and boxes 2, areas 3, a forbidden route and the point
    /// kinds 1.
    pub fn min_points(&self) -> usize {
        match self {
            Self::Boundary { .. }
            | Self::Line { .. }
            | Self::MarkedRoute { .. }
            | Self::Image { .. }
            | Self::Rectangle { .. }
            | Self::Ellipse { .. }
            | Self::Descriptions { .. } => 2,
            Self::WhiteOut { .. }
            | Self::OutOfBoundsArea { .. }
            | Self::DangerousArea { .. }
            | Self::TemporaryConstruction { .. } => 3,
            _ => 1,
        }
    }

    /// Every point of the object, in map millimetres; for a text its top-left corner.
    pub fn points(&self) -> Vec<&MapPoint> {
        match self {
            Self::Start { map_mm, .. }
            | Self::Finish { map_mm, .. }
            | Self::FirstAid { map_mm, .. }
            | Self::Water { map_mm, .. }
            | Self::RegistrationMark { map_mm, .. }
            | Self::OptionalCrossing { map_mm, .. }
            | Self::Text { map_mm, .. } => vec![map_mm],
            Self::Image { from, to, .. }
            | Self::Rectangle { from, to, .. }
            | Self::Ellipse { from, to, .. }
            | Self::Descriptions { from, to, .. } => vec![from, to],
            Self::MarkedRoute { points, .. }
            | Self::ForbiddenRoute { points, .. }
            | Self::Boundary { points, .. }
            | Self::Line { points, .. } => points.iter().collect(),
            Self::OutOfBoundsArea { polygon, .. }
            | Self::DangerousArea { polygon, .. }
            | Self::TemporaryConstruction { polygon, .. }
            | Self::WhiteOut { polygon, .. } => polygon.iter().collect(),
        }
    }

    /// [`Self::points`] for changing.
    pub fn points_mut(&mut self) -> Vec<&mut MapPoint> {
        match self {
            Self::Start { map_mm, .. }
            | Self::Finish { map_mm, .. }
            | Self::FirstAid { map_mm, .. }
            | Self::Water { map_mm, .. }
            | Self::RegistrationMark { map_mm, .. }
            | Self::OptionalCrossing { map_mm, .. }
            | Self::Text { map_mm, .. } => vec![map_mm],
            Self::Image { from, to, .. }
            | Self::Rectangle { from, to, .. }
            | Self::Ellipse { from, to, .. }
            | Self::Descriptions { from, to, .. } => vec![from, to],
            Self::MarkedRoute { points, .. }
            | Self::ForbiddenRoute { points, .. }
            | Self::Boundary { points, .. }
            | Self::Line { points, .. } => points.iter_mut().collect(),
            Self::OutOfBoundsArea { polygon, .. }
            | Self::DangerousArea { polygon, .. }
            | Self::TemporaryConstruction { polygon, .. }
            | Self::WhiteOut { polygon, .. } => polygon.iter_mut().collect(),
        }
    }

    /// The kind as the project file names it (`white_out`, `optional_crossing`, ...).
    pub fn kind_name(&self) -> &'static str {
        match self {
            Self::Start { .. } => "start",
            Self::Finish { .. } => "finish",
            Self::MarkedRoute { .. } => "marked_route",
            Self::OutOfBoundsArea { .. } => "out_of_bounds_area",
            Self::ForbiddenRoute { .. } => "forbidden_route",
            Self::DangerousArea { .. } => "dangerous_area",
            Self::FirstAid { .. } => "first_aid",
            Self::Water { .. } => "water",
            Self::Boundary { .. } => "boundary",
            Self::Line { .. } => "line",
            Self::WhiteOut { .. } => "white_out",
            Self::Text { .. } => "text",
            Self::RegistrationMark { .. } => "registration_mark",
            Self::OptionalCrossing { .. } => "optional_crossing",
            Self::TemporaryConstruction { .. } => "temporary_construction",
            Self::Image { .. } => "image",
            Self::Rectangle { .. } => "rectangle",
            Self::Ellipse { .. } => "ellipse",
            Self::Descriptions { .. } => "descriptions",
        }
    }

    /// The courses the object is limited to; empty for all courses, and always empty for start and finish.
    pub fn courses(&self) -> &[String] {
        match self {
            Self::Start { .. } | Self::Finish { .. } => &[],
            Self::MarkedRoute { courses, .. }
            | Self::OutOfBoundsArea { courses, .. }
            | Self::ForbiddenRoute { courses, .. }
            | Self::DangerousArea { courses, .. }
            | Self::FirstAid { courses, .. }
            | Self::Boundary { courses, .. }
            | Self::Line { courses, .. }
            | Self::WhiteOut { courses, .. }
            | Self::Text { courses, .. }
            | Self::RegistrationMark { courses, .. }
            | Self::OptionalCrossing { courses, .. }
            | Self::TemporaryConstruction { courses, .. }
            | Self::Image { courses, .. }
            | Self::Rectangle { courses, .. }
            | Self::Ellipse { courses, .. }
            | Self::Descriptions { courses, .. }
            | Self::Water { courses, .. } => courses,
        }
    }
}

/// A control as used in one course, with its own number placement and the bends of the leg
/// that leaves it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CourseControl {
    pub code: ControlCode,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number: Option<NumberPlacement>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bends: Vec<MapPoint>,
    /// The leg leaving this control is a marked route.
    #[serde(default, skip_serializing_if = "is_false")]
    pub taped: bool,
    /// The part of the leg leaving this control that is taped; not together with `taped`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flag_part: Option<FlagPart>,
    /// Parts of the circle of this visit that are not drawn.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub circle_gaps: Vec<CircleGap>,
    /// Parts of the leg leaving this control that are not drawn.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub leg_gaps: Vec<LegGap>,
    /// This visit of a normal control is a map exchange as well (Purple Pen `map-exchange` at a normal
    /// control, ADR 0129).
    #[serde(default, skip_serializing_if = "is_false")]
    pub exchange: bool,
    /// The map exchange of this stop turns the map over; only where the stop is an exchange.
    #[serde(default, skip_serializing_if = "is_false")]
    pub flip: bool,
    /// A text line above the row of this visit on the description sheet (ADR 0134).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sheet_before: Option<String>,
    /// A text line below the row of this visit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sheet_after: Option<String>,
}

impl CourseControl {
    /// A course control with no number placement, bends or gaps.
    pub fn new(code: ControlCode) -> Self {
        Self {
            code,
            number: None,
            bends: Vec::new(),
            taped: false,
            flag_part: None,
            circle_gaps: Vec::new(),
            leg_gaps: Vec::new(),
            exchange: false,
            flip: false,
            sheet_before: None,
            sheet_after: None,
        }
    }

    /// The stop is a map exchange: `exchange` is set, or its control is of kind `MapExchange`.
    pub fn is_exchange(&self, kind: ControlKind) -> bool {
        self.exchange || kind == ControlKind::MapExchange
    }

    /// What is taped of the leg leaving this control.
    pub fn flagging(&self) -> Flagging {
        flagging(self.taped, self.flag_part)
    }
}

/// Which end of a leg, or its middle, a partial flagging covers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FlagKind {
    /// From the start of the leg to the bend.
    Beginning,
    /// From the bend to the end of the leg.
    End,
    /// At the bend.
    Middle,
}

/// The column of the control description that shows the points of a score course's controls (ADR 0126).
/// The default is column A, which is freemapper-print's default too.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScoreColumn {
    #[default]
    A,
    B,
    H,
    /// The points are not shown in the description.
    None,
}

impl ScoreColumn {
    /// The word of the command line and of MCP.
    pub fn name(self) -> &'static str {
        match self {
            ScoreColumn::A => "a",
            ScoreColumn::B => "b",
            ScoreColumn::H => "h",
            ScoreColumn::None => "none",
        }
    }

    /// The reverse of [`ScoreColumn::name`], ignoring case.
    pub fn parse(word: &str) -> Option<ScoreColumn> {
        [
            ScoreColumn::A,
            ScoreColumn::B,
            ScoreColumn::H,
            ScoreColumn::None,
        ]
        .into_iter()
        .find(|c| c.name().eq_ignore_ascii_case(word))
    }
}

fn is_default_score_column(column: &ScoreColumn) -> bool {
    *column == ScoreColumn::default()
}

/// A partial flagging of a leg.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FlagPart {
    pub kind: FlagKind,
    /// Index into the bends of the leg, from 0.
    pub bend: u16,
}

/// What is taped of a leg.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Flagging {
    None,
    All,
    Part(FlagPart),
}

fn flagging(taped: bool, part: Option<FlagPart>) -> Flagging {
    match part {
        _ if taped => Flagging::All,
        Some(part) => Flagging::Part(part),
        None => Flagging::None,
    }
}

/// Why a partial flagging is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum FlagPartError {
    #[error("its bend is not a bend of the leg")]
    NoSuchBend,
    #[error("the leg is a marked route as a whole")]
    WithTaped,
}

fn is_false(value: &bool) -> bool {
    !*value
}

fn is_zero_level(value: &u32) -> bool {
    *value == 0
}

fn is_zero(value: &f64) -> bool {
    *value == 0.0
}

/// A control of a score course with its value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScoreControl {
    pub code: ControlCode,
    pub value: u32,
}

/// A mandatory link of a score course: the two controls have to be visited directly one after the other,
/// in either direction (ADR 0060).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScoreLink {
    pub a: ControlCode,
    pub b: ControlCode,
}

/// A part of a relay course: shared by all runners or split into fork variants.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum RelayPart {
    Common { controls: Vec<CourseControl> },
    Fork { variants: Vec<Vec<CourseControl>> },
}

/// A fork or a loop in a [`CourseKind::Forked`] course (ADR 0138).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ForkKind {
    /// The runners split up and meet again at the join.
    Fork,
    /// The runners run a loop body, then leave at the exit.
    Loop,
}

/// One course-control of a course with forks and loops, as Purple Pen stores it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ForkNode {
    /// Purple Pen's course-control id.
    pub cc: i64,
    pub control: ControlCode,
    /// The next node, as an index into the course's `nodes`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next: Option<usize>,
    /// The group this node is a member of, as an index into the course's `splits`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub split: Option<usize>,
}

/// A fork or loop: its members in file order and the join (fork) or exit (loop).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ForkSplit {
    pub kind: ForkKind,
    /// The join or exit, as an index into `nodes`.
    pub end: usize,
    /// The members, as indices into `nodes`.
    pub members: Vec<usize>,
}

/// The kind of a course and the data that depends on it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum CourseKind {
    Individual {
        controls: Vec<CourseControl>,
    },
    Team {
        team_size: u8,
        mandatory: Vec<CourseControl>,
        free: Vec<ControlCode>,
    },
    Relay {
        legs: u8,
        parts: Vec<RelayPart>,
    },
    /// A course with forks and loops read from Purple Pen (ADR 0138). The graph is read-only: the project
    /// keeps it, shows it and hands it on, but does not edit it.
    Forked {
        /// How many different courses the graph gives (as core counts them).
        variations: u64,
        nodes: Vec<ForkNode>,
        splits: Vec<ForkSplit>,
    },
    Score {
        time_limit_min: u32,
        /// Points deducted per started minute over the limit. `None` means the default, which
        /// [`score_penalty`] works out from the controls and the event's highest value.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        penalty_per_min: Option<u32>,
        controls: Vec<ScoreControl>,
        /// Pairs of controls to run directly after each other; a runner who does not is disqualified.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        links: Vec<ScoreLink>,
    },
}

/// The map issue point before the start of an individual or score course (ADR 0131): the point where the
/// map is handed out, as Purple Pen places it. The leg from it to the start is always a marked route. It
/// names a control of kind [`ControlKind::MapIssue`] and is no part of the course length.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IssueLead {
    pub code: ControlCode,
    /// Bends of the leg from the map issue point to the start.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bends: Vec<MapPoint>,
    /// Parts of that leg that are not drawn.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub leg_gaps: Vec<LegGap>,
}

impl IssueLead {
    pub fn new(code: ControlCode) -> IssueLead {
        IssueLead {
            code,
            bends: Vec::new(),
            leg_gaps: Vec::new(),
        }
    }
}

/// The part of the map a course sheet shows: corners in map millimetres, y down.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PrintArea {
    pub min: MapPoint,
    pub max: MapPoint,
}

/// Longest secondary title of a course, in characters.
pub const SECONDARY_TITLE_MAX_CHARS: usize = 200;
/// The most lines, separated by `|`, a secondary title has.
pub const SECONDARY_TITLE_MAX_LINES: usize = 4;
/// The lengths in metres a length override takes.
pub const LENGTH_OVERRIDE_M: RangeInclusive<f64> = 1.0..=200_000.0;
/// The highest load of a course.
pub const LOAD_MAX: u32 = 100_000;
/// The numbers the first control of a course may get.
pub const FIRST_CONTROL_NUMBER: RangeInclusive<u32> = 1..=9_999;

fn default_first_control_number() -> u32 {
    1
}

fn is_default_first_control_number(number: &u32) -> bool {
    *number == default_first_control_number()
}

/// Why a value of the course data is refused.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum CourseDataError {
    #[error("the secondary title is longer than {max} characters")]
    TitleTooLong { max: usize },
    #[error("the secondary title contains a control character")]
    TitleControlCharacter,
    #[error("the secondary title has more than {max} lines")]
    TitleTooManyLines { max: usize },
    #[error("the length override is not between 1 and 200000 m")]
    LengthOutOfRange,
    #[error("the load is more than {max}")]
    LoadTooLarge { max: usize },
    #[error("the first control number is not between 1 and 9999")]
    FirstNumberOutOfRange,
}

/// The secondary title without the space around it; `None` for a blank one.
pub fn normalise_secondary_title(text: &str) -> Result<Option<String>, CourseDataError> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(None);
    }
    if text.chars().any(char::is_control) {
        return Err(CourseDataError::TitleControlCharacter);
    }
    if text.chars().count() > SECONDARY_TITLE_MAX_CHARS {
        return Err(CourseDataError::TitleTooLong {
            max: SECONDARY_TITLE_MAX_CHARS,
        });
    }
    if text.split('|').count() > SECONDARY_TITLE_MAX_LINES {
        return Err(CourseDataError::TitleTooManyLines {
            max: SECONDARY_TITLE_MAX_LINES,
        });
    }
    Ok(Some(text.to_owned()))
}

/// A length override rounded to 0.1 m.
pub fn check_length_override(m: f64) -> Result<f64, CourseDataError> {
    let rounded = (m * 10.0).round() / 10.0;
    if LENGTH_OVERRIDE_M.contains(&rounded) {
        Ok(rounded)
    } else {
        Err(CourseDataError::LengthOutOfRange)
    }
}

pub fn check_load(load: u32) -> Result<u32, CourseDataError> {
    if load <= LOAD_MAX {
        Ok(load)
    } else {
        Err(CourseDataError::LoadTooLarge {
            max: LOAD_MAX as usize,
        })
    }
}

pub fn check_first_control_number(number: u32) -> Result<u32, CourseDataError> {
    if FIRST_CONTROL_NUMBER.contains(&number) {
        Ok(number)
    } else {
        Err(CourseDataError::FirstNumberOutOfRange)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Course {
    pub name: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub classes: Vec<String>,
    /// Id of the start special object.
    pub start: String,
    /// Id of the finish special object.
    pub finish: String,
    /// The map issue point before the start.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub map_issue: Option<IssueLead>,
    /// Bends of the leg from the start to the first control.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub start_bends: Vec<MapPoint>,
    /// The leg from the start to the first control is a marked route.
    #[serde(default, skip_serializing_if = "is_false")]
    pub start_taped: bool,
    /// The part of the leg from the start to the first control that is taped; not together with
    /// `start_taped`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_flag_part: Option<FlagPart>,
    /// Parts of the leg from the start to the first control that are not drawn.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub start_leg_gaps: Vec<LegGap>,
    /// Parts of the finish circle that are not drawn.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub finish_circle_gaps: Vec<CircleGap>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub print_area: Option<PrintArea>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub climb_m: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub planned_print_scale: Option<u32>,
    /// The second line under the event title on the course's sheet; `|` separates lines.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub secondary_title: Option<String>,
    /// The announced length in metres, which replaces the measured one where the course is reported.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub length_override_m: Option<f64>,
    /// How many competitors are expected on the course.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub load: Option<u32>,
    /// Reports leave the course out.
    #[serde(default, skip_serializing_if = "is_false")]
    pub hide_from_reports: bool,
    /// The number of the first control on the map.
    #[serde(
        default = "default_first_control_number",
        skip_serializing_if = "is_default_first_control_number"
    )]
    pub first_control_number: u32,
    /// For a score course: the description column that shows the points of its controls.
    #[serde(default, skip_serializing_if = "is_default_score_column")]
    pub score_column: ScoreColumn,
    /// Purple Pen's id of the course (`course/@id`), kept by the `.ppen` import as a second key
    /// for the sync.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ppen_id: Option<u32>,
    #[serde(flatten)]
    pub kind: CourseKind,
}

impl Course {
    /// What is taped of the leg from the start to the first control.
    pub fn start_flagging(&self) -> Flagging {
        flagging(self.start_taped, self.start_flag_part)
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Discipline {
    Sprint,
    Middle,
    Long,
    Ultralong,
    #[default]
    Training,
}

impl Discipline {
    /// Every discipline, in declaration order.
    pub const ALL: [Discipline; 5] = [
        Discipline::Sprint,
        Discipline::Middle,
        Discipline::Long,
        Discipline::Ultralong,
        Discipline::Training,
    ];

    /// The name used in project and profile files.
    pub fn as_str(self) -> &'static str {
        match self {
            Discipline::Sprint => "sprint",
            Discipline::Middle => "middle",
            Discipline::Long => "long",
            Discipline::Ultralong => "ultralong",
            Discipline::Training => "training",
        }
    }
}

/// A start class, optionally tied to a rule category.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Class {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rule_category: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_starters: Option<u32>,
}

/// A finding the course setter marked as an intended exception.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AcceptedFinding {
    pub rule: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub controls: Vec<ControlCode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub course: Option<String>,
    /// Legs the finding sits on; part of its key together with `rule` and `controls`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub legs: Vec<LegRef>,
    pub note: String,
}

/// What identifies an accepted finding: rule id, course, and the controls and legs it names.
/// Controls and legs are deduplicated and sorted, so their order in the file does not matter.
/// `course: None` and `Some` are different keys.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FindingKey {
    pub rule: String,
    pub course: Option<String>,
    pub controls: Vec<ControlCode>,
    pub legs: Vec<LegRef>,
}

impl AcceptedFinding {
    /// The key a check finding is matched against. Controls whose code is all digits come first,
    /// by numeric value; other codes follow in lexical order.
    pub fn key(&self) -> FindingKey {
        let mut controls = self.controls.clone();
        controls.sort_by(|a, b| control_order(a).cmp(&control_order(b)));
        controls.dedup();
        let mut legs = self.legs.clone();
        legs.sort();
        legs.dedup();
        FindingKey {
            rule: self.rule.clone(),
            course: self.course.clone(),
            controls,
            legs,
        }
    }
}

impl FindingKey {
    /// The key with the ends of its legs left out, so legs compare by course and position only.
    /// `finding remove` names a leg this way, also after its ends changed.
    pub fn by_position(&self) -> FindingKey {
        let mut legs: Vec<LegRef> = self
            .legs
            .iter()
            .map(|l| LegRef::at(l.course.clone(), l.after))
            .collect();
        legs.sort();
        legs.dedup();
        FindingKey {
            legs,
            ..self.clone()
        }
    }
}

/// Sort key of a control code: numeric codes (by value, then spelling) before the rest.
fn control_order(code: &ControlCode) -> (bool, usize, &str, &str) {
    let text = code.0.as_str();
    if !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit()) {
        let digits = text.trim_start_matches('0');
        (false, digits.len(), digits, text)
    } else {
        (true, 0, text, text)
    }
}

/// A leg of a course: the leg that leaves position `after` of the course's stop list (1-based,
/// as in the CLI, crossing points included; 0 is the leg from the start), with the ids of the
/// stops at its ends: control codes, or the ids of the start and the finish (ruling R24 of plan
/// M2b). The ends are part of the key, so an accepted finding on a leg comes back once the leg
/// runs between other stops. A file without them reads them as empty; such a key matches no
/// finding.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct LegRef {
    pub course: String,
    pub after: u32,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub from: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub to: String,
}

impl LegRef {
    /// The leg by course and position only, with empty ends.
    pub fn at(course: impl Into<String>, after: u32) -> LegRef {
        LegRef {
            course: course.into(),
            after,
            from: String::new(),
            to: String::new(),
        }
    }
}

/// The rule profile of an event whose file names none.
pub(crate) const DEFAULT_RULE_PROFILE: &str = "wkb-2026";

fn default_rule_profile() -> String {
    DEFAULT_RULE_PROFILE.to_owned()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EventMeta {
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Local date, written as an unquoted TOML date.
    pub date: Option<toml::value::Datetime>,
    /// Name of the organizer, as the event prints it (ADR 0090). Not empty when set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub organizer: Option<String>,
    #[serde(default)]
    pub discipline: Discipline,
    #[serde(default = "default_rule_profile")]
    pub rule_profile: String,
    /// Overlay profiles applied on top of `rule_profile`, in order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rule_overlays: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_window_min: Option<u32>,
}

/// The `[score]` table: settings that all score courses of the event share (ADR 0060).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ScoreSettings {
    /// Highest control value; values run from 1 to this (the code carries the value, ADR 0060).
    pub value_max: u8,
    /// Pace of a good runner, seconds per kilometre.
    pub good_pace_s_per_km: u32,
    /// Pace of a very good runner, seconds per kilometre.
    pub very_good_pace_s_per_km: u32,
    /// Share of all points the good runner scores within the limit, low and high, in percent.
    pub good_band_percent: (u8, u8),
    /// Share of the time limit the very good runner finishes in, low and high, in percent.
    pub very_good_band_percent: (u8, u8),
    /// How many percentage points outside a band still count as near the target (ADR 0083); 0 to 10.
    pub band_tolerance_percent: u8,
    /// Share of hard controls in the mix, in percent.
    pub mix_hard_percent: u8,
    /// Seed of the draft search, so that every run gives the same answer.
    pub seed: u32,
    /// Smallest distance in metres on the ground from start and finish to any control, so value 1 starts there
    /// (ADR 0072).
    pub value1_min_m: u32,
    /// Smallest distance in metres between two controls of a score course (ADR 0072).
    pub min_gap_m: u32,
    /// Farthest distance in metres from the start to any candidate; none means a quarter of the ground
    /// the good runner covers in the time limit (see [`ScoreSettings::reach_m`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_reach_m: Option<u32>,
    /// Smallest distance in metres between two high-valued controls (ADR 0072).
    pub high_value_gap_m: u32,
    /// Farthest walk in metres into a dead end that a generated control may need; `check` warns above it
    /// (ADR 0085). 20 to 300.
    pub dead_end_max_m: u32,
    /// Farthest straight-line distance in metres between start and finish that a generated course accepts;
    /// `check` hints above it (ADR 0086). 50 to 2000.
    pub start_finish_max_m: u32,
    /// Least distance in metres from start, finish and controls to the edge of the mapped area (ADR 0087).
    /// 0 to 200.
    pub map_margin_m: u32,
}

/// The default of [`ScoreSettings::dead_end_max_m`] in metres (ADR 0085).
pub const DEFAULT_DEAD_END_MAX_M: u32 = 60;
/// Range of [`ScoreSettings::dead_end_max_m`].
pub const DEAD_END_MAX_RANGE_M: (u32, u32) = (20, 300);
/// The default of [`ScoreSettings::start_finish_max_m`] in metres (ADR 0086).
pub const DEFAULT_START_FINISH_MAX_M: u32 = 400;
/// Range of [`ScoreSettings::start_finish_max_m`].
pub const START_FINISH_MAX_RANGE_M: (u32, u32) = (50, 2000);
/// The default of [`ScoreSettings::map_margin_m`] in metres (ADR 0087).
pub const DEFAULT_MAP_MARGIN_M: u32 = 50;
/// Range of [`ScoreSettings::map_margin_m`].
pub const MAP_MARGIN_RANGE_M: (u32, u32) = (0, 200);

/// The default of [`ScoreSettings::band_tolerance_percent`], in percentage points (ADR 0083).
pub const DEFAULT_BAND_TOLERANCE_PERCENT: u8 = 3;

/// Largest value of [`ScoreSettings::band_tolerance_percent`].
pub const MAX_BAND_TOLERANCE_PERCENT: u8 = 10;

/// Share of `value_max` from which a control counts as high-valued (ADR 0072).
pub const HIGH_VALUE_SHARE: f64 = 0.6;

impl ScoreSettings {
    /// The lowest value that counts as high: the first one above 0.6 of `value_max` (4 at 5, 6 at 9).
    pub fn high_from(&self) -> u8 {
        (HIGH_VALUE_SHARE * f64::from(self.value_max)).floor() as u8 + 1
    }

    /// The reach in metres for a time limit: the stored one, else a quarter of the ground the good runner
    /// covers in the limit. None while the reach is automatic and no limit is known.
    pub fn reach_m(&self, time_limit_min: Option<u32>) -> Option<f64> {
        self.max_reach_m.map(f64::from).or_else(|| {
            time_limit_min.map(|min| {
                f64::from(min) * 60.0 / f64::from(self.good_pace_s_per_km.max(1)) * 1000.0 / 4.0
            })
        })
    }
}

impl Default for ScoreSettings {
    fn default() -> Self {
        ScoreSettings {
            value_max: 5,
            good_pace_s_per_km: 250,
            very_good_pace_s_per_km: 225,
            good_band_percent: (87, 93),
            very_good_band_percent: (95, 100),
            band_tolerance_percent: DEFAULT_BAND_TOLERANCE_PERCENT,
            mix_hard_percent: 40,
            seed: 1,
            value1_min_m: 150,
            min_gap_m: 100,
            max_reach_m: None,
            high_value_gap_m: 200,
            dead_end_max_m: DEFAULT_DEAD_END_MAX_M,
            start_finish_max_m: DEFAULT_START_FINISH_MAX_M,
            map_margin_m: DEFAULT_MAP_MARGIN_M,
        }
    }
}

/// Input files of the event. Paths are relative to the project file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Sources {
    pub map: PathBuf,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ppen: Option<PathBuf>,
    /// The project holds the course data and flag parts of the linked `.ppen`, so a default here is the
    /// user's removal. A project linked before it could hold them lacks the marker and takes the file's
    /// values over at its next export or sync.
    #[serde(default, skip_serializing_if = "is_false")]
    pub ppen_course_data: bool,
    /// How much of what a `.ppen` keeps beyond the courses the project holds (ADR 0134, 0135): level 1 is the
    /// texts of the description sheet and the description settings, level 2 the punch patterns and the punch
    /// card, level 4 the appearance (ADR 0136). The levels are bits. Below a level, export and sync take that
    /// level's values from the linked file first, so that writing does not delete them.
    #[serde(default, skip_serializing_if = "is_zero_level")]
    pub ppen_extras: u32,
}

/// A whole event as stored in the project file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Event {
    pub format: u32,
    pub event: EventMeta,
    pub sources: Sources,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub classes: Vec<Class>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub controls: Vec<Control>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub specials: Vec<SpecialObject>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub courses: Vec<Course>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub accepted_findings: Vec<AcceptedFinding>,
    /// State of the three-way sync with the linked `.ppen`; absent until a sync ran (ADR 0040).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sync: Option<SyncState>,
    /// Score settings; absent until set (ADR 0060).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub score: Option<ScoreSettings>,
    /// Candidate sites the user rejected; `score suggest` and `score draft` leave them out (ADR 0089).
    /// Positions in map millimetres; a site within [`REJECTED_SITE_TOLERANCE_M`] of one counts as the same.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rejected_sites: Vec<MapPoint>,
    /// Standard, language and custom symbol texts of the description sheet; absent until set (ADR 0134).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub descriptions: Option<DescriptionSettings>,
    /// Layout of the punch card of the sheet; absent until set (ADR 0135).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub punch_card: Option<PunchCard>,
    /// Appearance of the courses and the sheet: sizes, numbers, purple; absent until set (ADR 0136).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub appearance: Option<Appearance>,
}

/// Distance in metres on the ground within which a candidate site counts as the rejected one (ADR 0089).
pub const REJECTED_SITE_TOLERANCE_M: f64 = 3.0;

/// The penalty per started minute of a score course: the stored one, or the default, the highest control
/// value of the course and at least the event's highest value, so that a minute over never pays off.
pub fn score_penalty(
    stored: Option<u32>,
    controls: &[ScoreControl],
    settings: &ScoreSettings,
) -> u32 {
    stored.unwrap_or_else(|| default_penalty(controls, settings))
}

/// The default penalty of a score course (ADR 0067).
pub fn default_penalty(controls: &[ScoreControl], settings: &ScoreSettings) -> u32 {
    controls
        .iter()
        .map(|c| c.value)
        .max()
        .unwrap_or(0)
        .max(u32::from(settings.value_max))
}

impl Event {
    /// The score settings of the event, or the defaults while none are set.
    pub fn score_settings(&self) -> ScoreSettings {
        self.score.clone().unwrap_or_default()
    }
}

/// The side of a sync conflict a user picked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Side {
    /// The project's value.
    Ours,
    /// The value in the `.ppen`.
    Theirs,
}

/// A stored answer to one sync conflict. It counts only while the fingerprint of the conflict's two
/// values still matches, and the next completed sync clears it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncDecision {
    pub key: String,
    pub take: Side,
    pub fingerprint: String,
}

/// The `[sync]` table: what the last sync left behind.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncState {
    /// The link the base copy belongs to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ppen: Option<PathBuf>,
    /// FNV-1a 64 of the stored base copy, 16 lowercase hex digits.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_fnv1a64: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub decisions: Vec<SyncDecision>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_start_without_description_loads_and_saves_without_it() {
        #[derive(Serialize, Deserialize)]
        struct Holder {
            specials: Vec<SpecialObject>,
        }
        let old = "[[specials]]\nkind = \"start\"\nid = \"S1\"\nmap_mm = [1.0, 2.0]\n";
        let mut holder: Holder = toml::from_str(old).unwrap();
        assert!(holder.specials[0].description().unwrap().is_empty());
        let text = toml::to_string(&holder).unwrap();
        assert!(!text.contains("description"), "{text}");
        if let SpecialObject::Start { description, .. } = &mut holder.specials[0] {
            description.d = Some("1.10".to_owned());
        }
        let text = toml::to_string(&holder).unwrap();
        let back: Holder = toml::from_str(&text).unwrap();
        assert_eq!(back.specials, holder.specials);
    }

    fn code(s: &str) -> ControlCode {
        ControlCode(s.to_owned())
    }

    fn cc(s: &str) -> CourseControl {
        CourseControl {
            exchange: false,
            flip: false,
            circle_gaps: Vec::new(),
            leg_gaps: Vec::new(),
            code: code(s),
            number: None,
            bends: vec![],
            taped: false,
            flag_part: None,
            sheet_after: None,
            sheet_before: None,
        }
    }

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct Holder {
        code: ControlCode,
    }

    #[test]
    fn control_code_reads_integer_and_string() {
        let a: Holder = toml::from_str("code = 31").unwrap();
        let b: Holder = toml::from_str("code = \"S31\"").unwrap();
        assert_eq!(a.code, code("31"));
        assert_eq!(b.code, code("S31"));
        assert_eq!(a.code.to_string(), "31");

        let ser = |s: &str| toml::to_string(&Holder { code: code(s) }).unwrap();
        assert_eq!(ser("31").trim(), "code = 31");
        assert_eq!(ser("031").trim(), "code = \"031\"");
        assert_eq!(ser("S31").trim(), "code = \"S31\"");
    }

    #[test]
    fn a_control_code_that_is_neither_integer_nor_string_says_what_it_expected() {
        let error = toml::from_str::<Holder>("code = true")
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("a control code as integer or string"),
            "{error}"
        );
    }

    proptest::proptest! {
        /// Whatever text a control code holds, writing it to TOML and reading it back gives the same code: an
        /// integer where the text is a plain number that fits, a string everywhere else (leading zeros, 20
        /// digits, quotes, line breaks).
        #[test]
        fn any_control_code_survives_toml(
            text in proptest::prop_oneof!["[0-9]{0,22}", "[A-Z]{0,2}[0-9]{0,3}", "\\PC{0,12}"]
        ) {
            let holder = Holder { code: ControlCode(text) };
            let written = toml::to_string(&holder).unwrap();
            proptest::prop_assert_eq!(toml::from_str::<Holder>(&written).unwrap(), holder);
        }
    }

    #[test]
    fn special_ppen_id_round_trips_in_toml() {
        #[derive(Debug, PartialEq, Serialize, Deserialize)]
        struct Wrap {
            specials: Vec<SpecialObject>,
        }
        let wrap = |ppen_id| Wrap {
            specials: vec![SpecialObject::Water {
                id: "WATER1".to_owned(),
                ppen_id,
                map_mm: MapPoint { x: 1.0, y: 2.0 },
                courses: vec![],
            }],
        };
        let with = toml::to_string(&wrap(Some(7))).unwrap();
        assert!(with.contains("ppen_id = 7"), "{with}");
        assert_eq!(toml::from_str::<Wrap>(&with).unwrap(), wrap(Some(7)));
        assert_eq!(
            toml::from_str::<Wrap>(&with).unwrap().specials[0].ppen_id(),
            Some(7)
        );
        let without = toml::to_string(&wrap(None)).unwrap();
        assert!(!without.contains("ppen_id"), "{without}");
        assert_eq!(toml::from_str::<Wrap>(&without).unwrap(), wrap(None));
        assert_eq!(FORMAT_VERSION, 1);
    }

    #[test]
    fn every_course_kind_round_trips() {
        let course = |name: &str, kind| Course {
            start_leg_gaps: Vec::new(),
            finish_circle_gaps: Vec::new(),
            ppen_id: Some(3),
            name: name.to_owned(),
            classes: vec!["H21".to_owned()],
            start: "S1".to_owned(),
            finish: "F1".to_owned(),
            start_bends: vec![],
            start_taped: false,
            print_area: None,
            climb_m: Some(35),
            planned_print_scale: Some(4000),
            kind,
            secondary_title: None,
            length_override_m: None,
            load: None,
            hide_from_reports: false,
            first_control_number: 1,
            score_column: Default::default(),
            start_flag_part: None,
            map_issue: None,
        };
        let event = Event {
            format: FORMAT_VERSION,
            event: EventMeta {
                title: "Test".to_owned(),
                date: Some("2026-11-14".parse().unwrap()),
                organizer: Some("OLV Beispiel".to_owned()),
                discipline: Discipline::Sprint,
                rule_profile: "wkb-2026".to_owned(),
                rule_overlays: vec!["nor-bb-2021".to_owned()],
                start_window_min: Some(90),
            },
            sources: Sources {
                ppen_course_data: false,
                map: "maps/a.omap".into(),
                ppen: Some("a.ppen".into()),
                ppen_extras: 0,
            },
            classes: vec![Class {
                name: "H21".to_owned(),
                rule_category: Some("H21".to_owned()),
                expected_starters: Some(12),
            }],
            controls: vec![Control {
                issue_at: Default::default(),
                ppen_id: Some(4_000_000_000),
                code: code("31"),
                kind: ControlKind::Control,
                map_mm: MapPoint { x: 12.4, y: -33.1 },
                description: ControlDescription {
                    d: Some("1.8".to_owned()),
                    g: Some("11.2".to_owned()),
                    ..Default::default()
                },
                number: Some(NumberPlacement {
                    direction: 45.0,
                    gap_mm: 1.0,
                }),
                sheet: Default::default(),
                punch: Punch::parse_list("010,101,010").ok(),
            }],
            specials: vec![
                SpecialObject::Start {
                    id: "S1".to_owned(),
                    ppen_id: None,
                    map_mm: MapPoint { x: 0.0, y: 0.0 },
                    description: Default::default(),
                    sheet: Default::default(),
                },
                SpecialObject::MarkedRoute {
                    id: "m1".to_owned(),
                    ppen_id: None,
                    points: vec![MapPoint { x: 1.0, y: 2.0 }, MapPoint { x: 3.0, y: 4.0 }],
                    courses: vec![],
                },
                SpecialObject::OutOfBoundsArea {
                    id: "o1".to_owned(),
                    ppen_id: None,
                    polygon: vec![MapPoint { x: 1.0, y: 2.0 }; 3],
                    courses: vec![],
                },
                SpecialObject::Water {
                    id: "w1".to_owned(),
                    ppen_id: None,
                    map_mm: MapPoint { x: 5.0, y: 5.0 },
                    courses: vec!["A".to_owned()],
                },
            ],
            courses: vec![
                course(
                    "A",
                    CourseKind::Individual {
                        controls: vec![CourseControl {
                            exchange: false,
                            flip: false,
                            bends: vec![MapPoint { x: 20.0, y: -30.0 }],
                            taped: true,
                            ..cc("31")
                        }],
                    },
                ),
                course(
                    "T",
                    CourseKind::Team {
                        team_size: 3,
                        mandatory: vec![cc("31"), cc("32"), cc("33")],
                        free: vec![code("40"), code("41")],
                    },
                ),
                course(
                    "R",
                    CourseKind::Relay {
                        legs: 3,
                        parts: vec![
                            RelayPart::Common {
                                controls: vec![cc("31")],
                            },
                            RelayPart::Fork {
                                variants: vec![vec![cc("32")], vec![cc("33"), cc("34")]],
                            },
                        ],
                    },
                ),
                course(
                    "S",
                    CourseKind::Score {
                        time_limit_min: 60,
                        penalty_per_min: Some(30),
                        controls: vec![
                            ScoreControl {
                                code: code("31"),
                                value: 10,
                            },
                            ScoreControl {
                                code: code("32"),
                                value: 40,
                            },
                        ],
                        links: vec![ScoreLink {
                            a: code("31"),
                            b: code("32"),
                        }],
                    },
                ),
            ],
            accepted_findings: vec![AcceptedFinding {
                rule: "wkb26.b7.2.1.min_distance".to_owned(),
                controls: vec![code("31"), code("44")],
                course: None,
                legs: vec![LegRef {
                    course: "A".to_owned(),
                    after: 3,
                    from: "33".to_owned(),
                    to: "34".to_owned(),
                }],
                note: "Checked on site.".to_owned(),
            }],
            sync: None,
            score: Some(ScoreSettings::default()),
            rejected_sites: vec![MapPoint { x: 1.5, y: 2.5 }],
            descriptions: None,
            punch_card: Some(PunchCard {
                rows: Some(5),
                ..Default::default()
            }),
            appearance: Some(Appearance {
                circle_size_ratio: Some(1.5),
                blend: Some(crate::Blend::Layer { map_layer: 2 }),
                ..Default::default()
            }),
        };
        let text = toml::to_string(&event).unwrap();
        let back: Event = toml::from_str(&text).unwrap();
        assert_eq!(back, event, "{text}");
    }

    #[test]
    fn finding_key_sorts_and_deduplicates() {
        let code = |s: &str| ControlCode(s.to_owned());
        let leg = |c: &str, after| LegRef::at(c, after);
        let finding =
            |controls: Vec<ControlCode>, legs: Vec<LegRef>, course: Option<&str>| AcceptedFinding {
                rule: "r".to_owned(),
                controls,
                course: course.map(str::to_owned),
                legs,
                note: "n".to_owned(),
            };
        let key = finding(
            vec![
                code("100"),
                code("S1"),
                code("31"),
                code("100"),
                code("9"),
                code("A"),
            ],
            vec![leg("B", 1), leg("A", 3), leg("A", 0), leg("A", 3)],
            None,
        )
        .key();
        assert_eq!(
            key.controls,
            vec![code("9"), code("31"), code("100"), code("A"), code("S1")]
        );
        assert_eq!(key.legs, vec![leg("A", 0), leg("A", 3), leg("B", 1)]);
        let shuffled = finding(
            vec![code("A"), code("9"), code("S1"), code("100"), code("31")],
            vec![leg("A", 3), leg("B", 1), leg("A", 0)],
            None,
        );
        assert_eq!(shuffled.key(), key);
        let with_course = finding(shuffled.controls.clone(), shuffled.legs.clone(), Some("A"));
        assert_ne!(with_course.key(), key);
    }

    #[test]
    fn leg_ends_are_part_of_the_key_but_not_of_the_position() {
        let leg = |from: &str, to: &str| LegRef {
            course: "A".to_owned(),
            after: 6,
            from: from.to_owned(),
            to: to.to_owned(),
        };
        let accepted = |legs: Vec<LegRef>| AcceptedFinding {
            rule: "r".to_owned(),
            controls: vec![],
            course: None,
            legs,
            note: "n".to_owned(),
        };
        let old = accepted(vec![leg("36", "37")]).key();
        let moved = accepted(vec![leg("36", "38")]).key();
        assert_ne!(old, moved);
        assert_eq!(old.by_position(), moved.by_position());
        assert_eq!(old.by_position().legs, vec![LegRef::at("A", 6)]);
    }

    #[test]
    fn event_date_is_unquoted_toml_date() {
        let read = |text: &str| -> EventMeta { toml::from_str(text).unwrap() };
        let meta = read("title = \"T\"\ndate = 2026-11-14\n");
        assert_eq!(meta.date, Some("2026-11-14".parse().unwrap()));
        let text = toml::to_string(&meta).unwrap();
        assert!(text.contains("date = 2026-11-14\n"), "{text}");
        let none = read("title = \"T\"\n");
        assert_eq!(none.date, None);
        assert!(!toml::to_string(&none).unwrap().contains("date"));
    }

    #[test]
    fn event_organizer_is_written_only_when_set() {
        let read = |text: &str| -> EventMeta { toml::from_str(text).unwrap() };
        let meta = read("title = \"T\"\norganizer = \"OLV Beispiel\"\n");
        assert_eq!(meta.organizer.as_deref(), Some("OLV Beispiel"));
        let text = toml::to_string(&meta).unwrap();
        assert!(text.contains("organizer = \"OLV Beispiel\"\n"), "{text}");
        let none = read("title = \"T\"\n");
        assert_eq!(none.organizer, None);
        assert!(!toml::to_string(&none).unwrap().contains("organizer"));
    }

    #[test]
    fn special_object_kinds_are_spelt_in_snake_case() {
        #[derive(Debug, PartialEq, Serialize, Deserialize)]
        struct Specials {
            specials: Vec<SpecialObject>,
        }
        let p = || MapPoint { x: 1.0, y: 2.0 };
        let specials = Specials {
            specials: vec![
                SpecialObject::Start {
                    id: "S1".to_owned(),
                    ppen_id: None,
                    map_mm: p(),
                    description: Default::default(),
                    sheet: Default::default(),
                },
                SpecialObject::Finish {
                    id: "F1".to_owned(),
                    ppen_id: None,
                    map_mm: p(),
                    description: Default::default(),
                    sheet: Default::default(),
                },
                SpecialObject::MarkedRoute {
                    id: "m1".to_owned(),
                    ppen_id: None,
                    points: vec![p()],
                    courses: vec![],
                },
                SpecialObject::OutOfBoundsArea {
                    id: "o1".to_owned(),
                    ppen_id: None,
                    polygon: vec![p()],
                    courses: vec![],
                },
                SpecialObject::ForbiddenRoute {
                    id: "f1".to_owned(),
                    ppen_id: None,
                    points: vec![p()],
                    courses: vec![],
                },
                SpecialObject::DangerousArea {
                    id: "d1".to_owned(),
                    ppen_id: None,
                    polygon: vec![p()],
                    courses: vec![],
                },
                SpecialObject::FirstAid {
                    id: "a1".to_owned(),
                    ppen_id: None,
                    map_mm: p(),
                    courses: vec![],
                },
                SpecialObject::Water {
                    id: "w1".to_owned(),
                    ppen_id: None,
                    map_mm: p(),
                    courses: vec![],
                },
            ],
        };
        let text = toml::to_string(&specials).unwrap();
        let kinds: Vec<&str> = text
            .lines()
            .filter_map(|l| l.strip_prefix("kind = "))
            .collect();
        assert_eq!(
            kinds,
            [
                "\"start\"",
                "\"finish\"",
                "\"marked_route\"",
                "\"out_of_bounds_area\"",
                "\"forbidden_route\"",
                "\"dangerous_area\"",
                "\"first_aid\"",
                "\"water\"",
            ],
            "{text}"
        );
        let back: Specials = toml::from_str(&text).unwrap();
        assert_eq!(back, specials);
    }

    #[test]
    fn omitted_rule_profile_and_discipline_take_their_defaults() {
        let meta: EventMeta = toml::from_str("title = \"T\"\n").unwrap();
        assert_eq!(meta.rule_profile, "wkb-2026");
        assert_eq!(meta.discipline, Discipline::Training);
        assert_eq!(
            toml::to_string(&meta).unwrap(),
            "title = \"T\"\ndiscipline = \"training\"\nrule_profile = \"wkb-2026\"\n"
        );
        let spelt = |text: &str| toml::from_str::<EventMeta>(text).unwrap().discipline;
        assert_eq!(
            spelt("title = \"T\"\ndiscipline = \"sprint\"\n"),
            Discipline::Sprint
        );
        assert_eq!(
            spelt("title = \"T\"\ndiscipline = \"middle\"\n"),
            Discipline::Middle
        );
        assert_eq!(
            spelt("title = \"T\"\ndiscipline = \"long\"\n"),
            Discipline::Long
        );
        assert_eq!(
            spelt("title = \"T\"\ndiscipline = \"ultralong\"\n"),
            Discipline::Ultralong
        );
    }

    #[test]
    fn individual_course_toml_shape() {
        let text = r#"
name = "A"
kind = "individual"
classes = ["H21", "D21"]
start = "S1"
finish = "F1"
climb_m = 35
controls = [
  { code = 31, number = { direction = 270, gap_mm = 1.0 } },
  { code = 32, bends = [[20.0, -30.0]] },
]
"#;
        let got: Course = toml::from_str(text).unwrap();
        let want = Course {
            start_leg_gaps: Vec::new(),
            finish_circle_gaps: Vec::new(),
            ppen_id: None,
            name: "A".to_owned(),
            classes: vec!["H21".to_owned(), "D21".to_owned()],
            start: "S1".to_owned(),
            finish: "F1".to_owned(),
            start_bends: vec![],
            start_taped: false,
            print_area: None,
            climb_m: Some(35),
            planned_print_scale: None,
            kind: CourseKind::Individual {
                controls: vec![
                    CourseControl {
                        exchange: false,
                        flip: false,
                        circle_gaps: Vec::new(),
                        leg_gaps: Vec::new(),
                        code: code("31"),
                        number: Some(NumberPlacement {
                            direction: 270.0,
                            gap_mm: 1.0,
                        }),
                        bends: vec![],
                        taped: false,
                        flag_part: None,
                        sheet_after: None,
                        sheet_before: None,
                    },
                    CourseControl {
                        exchange: false,
                        flip: false,
                        circle_gaps: Vec::new(),
                        leg_gaps: Vec::new(),
                        code: code("32"),
                        number: None,
                        bends: vec![MapPoint { x: 20.0, y: -30.0 }],
                        taped: false,
                        flag_part: None,
                        sheet_after: None,
                        sheet_before: None,
                    },
                ],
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
        assert_eq!(got, want);
    }

    #[test]
    fn length_override_is_rounded_before_the_range_is_checked() {
        assert_eq!(check_length_override(200_000.04), Ok(200_000.0));
        assert_eq!(check_length_override(0.96), Ok(1.0));
        assert!(check_length_override(200_000.06).is_err());
        assert!(check_length_override(0.94).is_err());
        assert!(check_length_override(f64::NAN).is_err());
    }
}
