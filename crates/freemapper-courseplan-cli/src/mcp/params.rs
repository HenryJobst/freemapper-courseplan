// SPDX-License-Identifier: AGPL-3.0-or-later

//! The parameters of the MCP tools. Their descriptions come from the catalog
//! (`localize_schema` in the parent module), not from doc comments.

use std::borrow::Cow;
use std::fmt;

use freemapper_courseplan_model::MapPoint;
use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::Deserialize;
use serde::de::{self, Deserializer, Visitor};

/// A name or id from the assistant, without surrounding white space.
#[derive(Clone)]
pub(super) struct Name(pub(super) String);

impl<'de> Deserialize<'de> for Name {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Ok(Name(String::deserialize(deserializer)?.trim().to_owned()))
    }
}

impl JsonSchema for Name {
    fn inline_schema() -> bool {
        true
    }

    fn schema_name() -> Cow<'static, str> {
        "Name".into()
    }

    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        String::json_schema(generator)
    }
}

/// The names of a list; empty ones are left out.
pub(super) fn name_list(list: Vec<Name>) -> Vec<String> {
    list.into_iter()
        .map(|n| n.0)
        .filter(|n| !n.is_empty())
        .collect()
}

/// A control code: a JSON string or a whole number, as in the project file, without surrounding
/// white space.
#[derive(Clone)]
pub(super) struct Code(pub(super) String);

impl<'de> Deserialize<'de> for Code {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct CodeVisitor;

        impl Visitor<'_> for CodeVisitor {
            type Value = Code;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a control code as string or whole number")
            }

            fn visit_i64<E: de::Error>(self, v: i64) -> Result<Code, E> {
                Ok(Code(v.to_string()))
            }

            fn visit_u64<E: de::Error>(self, v: u64) -> Result<Code, E> {
                Ok(Code(v.to_string()))
            }

            fn visit_str<E: de::Error>(self, v: &str) -> Result<Code, E> {
                Ok(Code(v.trim().to_owned()))
            }
        }

        deserializer.deserialize_any(CodeVisitor)
    }
}

impl JsonSchema for Code {
    fn inline_schema() -> bool {
        true
    }

    fn schema_name() -> Cow<'static, str> {
        "ControlCode".into()
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        json_schema!({ "type": ["string", "integer"] })
    }
}

/// The codes of a list; empty ones are left out.
pub(super) fn code_list(list: Vec<Code>) -> Vec<String> {
    list.into_iter()
        .map(|c| c.0)
        .filter(|c| !c.is_empty())
        .collect()
}

/// A position on the map in millimetres at map scale, y pointing down.
#[derive(Deserialize, JsonSchema, Clone, Copy)]
#[serde(deny_unknown_fields)]
pub(super) struct Point {
    pub(super) x: f64,
    pub(super) y: f64,
}

impl Point {
    pub(super) fn map_point(self) -> MapPoint {
        MapPoint {
            x: self.x,
            y: self.y,
        }
    }
}

pub(super) fn map_points(points: Vec<Point>) -> Vec<MapPoint> {
    points.into_iter().map(Point::map_point).collect()
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct ProjectOnly {
    pub(super) project: String,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct CheckCourses {
    pub(super) project: String,
    pub(super) all: Option<bool>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct PrintCourses {
    pub(super) project: String,
    pub(super) course: Option<Name>,
    pub(super) open: Option<bool>,
    pub(super) reset_layout: Option<bool>,
    pub(super) yes: Option<bool>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct ExportIofXml {
    pub(super) project: String,
    pub(super) path: String,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct ExportScore {
    pub(super) project: String,
    pub(super) course: Name,
    pub(super) path: String,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct ExportPpen {
    pub(super) project: String,
    pub(super) path: String,
    pub(super) new: Option<bool>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct ImportPpen {
    pub(super) project: String,
    pub(super) path: String,
    pub(super) replace: Option<bool>,
}

/// The side of a sync conflict to keep.
#[derive(Deserialize, JsonSchema, Clone, Copy)]
#[serde(rename_all = "snake_case")]
pub(super) enum SyncSide {
    Ours,
    Theirs,
}

impl From<SyncSide> for freemapper_courseplan_model::Side {
    fn from(side: SyncSide) -> Self {
        match side {
            SyncSide::Ours => Self::Ours,
            SyncSide::Theirs => Self::Theirs,
        }
    }
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct SyncPpen {
    pub(super) project: String,
    pub(super) dry_run: Option<bool>,
    pub(super) take: Option<SyncSide>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct ResolveSyncConflict {
    pub(super) project: String,
    pub(super) key: String,
    pub(super) take: SyncSide,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct AddControl {
    pub(super) project: String,
    pub(super) at: Point,
    pub(super) code: Option<Code>,
    pub(super) crossing_point: Option<bool>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct MoveControl {
    pub(super) project: String,
    pub(super) code: Code,
    pub(super) at: Point,
    pub(super) course: Option<String>,
    pub(super) new_code: Option<Code>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct ControlRef {
    pub(super) project: String,
    pub(super) code: Code,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct RemoveUnusedControls {
    pub(super) project: String,
    pub(super) dry_run: Option<bool>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct RenumberControls {
    pub(super) project: String,
    pub(super) start: Option<u32>,
    pub(super) keep_invertible: Option<bool>,
    pub(super) dry_run: Option<bool>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct SetControlCode {
    pub(super) project: String,
    pub(super) from: Code,
    pub(super) to: Code,
    pub(super) swap: Option<bool>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct RenameCourse {
    pub(super) project: String,
    pub(super) from: Name,
    pub(super) to: Name,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct DuplicateCourse {
    pub(super) project: String,
    pub(super) from: Name,
    pub(super) to: Name,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct DescribeControl {
    pub(super) project: String,
    pub(super) code: Code,
    pub(super) c: Option<String>,
    pub(super) d: Option<String>,
    pub(super) e: Option<String>,
    pub(super) f: Option<String>,
    pub(super) g: Option<String>,
    pub(super) h: Option<String>,
    pub(super) f_text: Option<String>,
    pub(super) clear: Option<bool>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct DescribeSpecial {
    pub(super) project: String,
    pub(super) id: Name,
    pub(super) c: Option<String>,
    pub(super) d: Option<String>,
    pub(super) e: Option<String>,
    pub(super) f: Option<String>,
    pub(super) g: Option<String>,
    pub(super) h: Option<String>,
    pub(super) f_text: Option<String>,
    pub(super) clear: Option<bool>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct SetControlNumber {
    pub(super) project: String,
    pub(super) code: Code,
    pub(super) direction: Option<f64>,
    pub(super) gap_mm: Option<f64>,
    pub(super) clear: Option<bool>,
}

/// The kinds of special objects, named as in the project file.
#[derive(Deserialize, JsonSchema, Clone, Copy)]
#[serde(rename_all = "snake_case")]
pub(super) enum SpecialKindArg {
    Start,
    Finish,
    MarkedRoute,
    OutOfBounds,
    ForbiddenRoute,
    DangerousArea,
    FirstAid,
    Water,
    Boundary,
    Line,
    WhiteOut,
    Text,
    RegistrationMark,
    OptionalCrossing,
    TemporaryConstruction,
    Image,
    Rectangle,
    Ellipse,
    Descriptions,
}

impl SpecialKindArg {
    pub(super) fn word_id(self) -> &'static str {
        match self {
            Self::Start => "word-special-start",
            Self::Finish => "word-special-finish",
            Self::MarkedRoute => "word-special-marked-route",
            Self::OutOfBounds => "word-special-out-of-bounds",
            Self::ForbiddenRoute => "word-special-forbidden-route",
            Self::DangerousArea => "word-special-dangerous-area",
            Self::FirstAid => "word-special-first-aid",
            Self::Water => "word-special-water",
            Self::Boundary => "word-special-boundary",
            Self::Line => "word-special-line",
            Self::WhiteOut => "word-special-white-out",
            Self::Text => "word-special-text",
            Self::RegistrationMark => "word-special-registration-mark",
            Self::OptionalCrossing => "word-special-optional-crossing",
            Self::TemporaryConstruction => "word-special-temporary-construction",
            Self::Image => "word-special-image",
            Self::Rectangle => "word-special-rectangle",
            Self::Ellipse => "word-special-ellipse",
            Self::Descriptions => "word-special-descriptions",
        }
    }

    pub(super) fn is_point(self) -> bool {
        matches!(
            self,
            Self::Start
                | Self::Finish
                | Self::FirstAid
                | Self::Water
                | Self::Text
                | Self::RegistrationMark
                | Self::OptionalCrossing
        )
    }

    /// The kinds that sit in a box between two corners (`from` and `to`).
    pub(super) fn is_box(self) -> bool {
        matches!(
            self,
            Self::Image | Self::Descriptions | Self::Rectangle | Self::Ellipse
        )
    }

    /// The prefix of the id a kind gets when the call gives none.
    pub(super) fn id_prefix(self) -> &'static str {
        match self {
            Self::Start => "S",
            Self::Finish => "F",
            Self::MarkedRoute => "MR",
            Self::OutOfBounds => "OB",
            Self::ForbiddenRoute => "FR",
            Self::DangerousArea => "DA",
            Self::FirstAid => "FA",
            Self::Water => "W",
            Self::Boundary => "B",
            Self::Line => "L",
            Self::WhiteOut => "WO",
            Self::Text => "T",
            Self::RegistrationMark => "RM",
            Self::OptionalCrossing => "OC",
            Self::TemporaryConstruction => "TC",
            Self::Image => "IMG",
            Self::Rectangle => "RECT",
            Self::Ellipse => "ELLIPSE",
            Self::Descriptions => "D",
        }
    }
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct AddSpecial {
    pub(super) project: String,
    pub(super) kind: SpecialKindArg,
    pub(super) id: Option<Name>,
    pub(super) at: Option<Point>,
    pub(super) points: Option<Vec<Point>>,
    pub(super) from: Option<Point>,
    pub(super) to: Option<Point>,
    pub(super) file: Option<String>,
    pub(super) orientation_deg: Option<f64>,
    pub(super) stretch: Option<f64>,
    pub(super) columns: Option<u32>,
    pub(super) corner_radius_mm: Option<f64>,
    pub(super) courses: Option<Vec<Name>>,
    pub(super) text: Option<String>,
    pub(super) size_mm: Option<f64>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct SetTextStyle {
    pub(super) project: String,
    pub(super) id: Name,
    pub(super) font: Option<String>,
    pub(super) bold: Option<bool>,
    pub(super) italic: Option<bool>,
    pub(super) auto_size: Option<bool>,
    pub(super) box_width_mm: Option<f64>,
    pub(super) box_height_mm: Option<f64>,
    pub(super) no_box: Option<bool>,
    pub(super) color: Option<String>,
    pub(super) no_color: Option<bool>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct SetLineAppearance {
    pub(super) project: String,
    pub(super) id: Name,
    pub(super) kind: Option<String>,
    pub(super) color: Option<String>,
    pub(super) width_mm: Option<f64>,
    pub(super) gap_mm: Option<f64>,
    pub(super) dash_mm: Option<f64>,
    pub(super) corner_radius_mm: Option<f64>,
    pub(super) no_appearance: Option<bool>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct SetControlText {
    pub(super) project: String,
    pub(super) code: Code,
    pub(super) text: Option<String>,
    pub(super) line_before: Option<String>,
    pub(super) line_after: Option<String>,
    pub(super) clear: Option<bool>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct SetPunchPattern {
    pub(super) project: String,
    pub(super) code: Code,
    pub(super) rows: Option<Vec<String>>,
    pub(super) clear: Option<bool>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct SetPunchCard {
    pub(super) project: String,
    pub(super) rows: Option<u32>,
    pub(super) columns: Option<u32>,
    pub(super) left_to_right: Option<bool>,
    pub(super) top_to_bottom: Option<bool>,
    pub(super) none: Option<bool>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct SetAppearance {
    pub(super) project: String,
    pub(super) circle_size_ratio: Option<f64>,
    pub(super) line_width_ratio: Option<f64>,
    pub(super) center_dot_mm: Option<f64>,
    pub(super) number_size_ratio: Option<f64>,
    pub(super) number_bold: Option<bool>,
    pub(super) number_font: Option<String>,
    pub(super) number_outline_mm: Option<f64>,
    pub(super) auto_leg_gap_mm: Option<f64>,
    pub(super) scale_sizes: Option<String>,
    pub(super) blend: Option<String>,
    pub(super) layer: Option<i32>,
    pub(super) purple_cmyk: Option<Vec<f64>>,
    pub(super) default_purple: Option<bool>,
    pub(super) descriptions_purple: Option<bool>,
    pub(super) ocad_overprint: Option<bool>,
    pub(super) unset: Option<Vec<String>>,
    pub(super) reset: Option<bool>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct SetSpecialTextLines {
    pub(super) project: String,
    pub(super) id: Name,
    pub(super) text: Option<String>,
    pub(super) line_before: Option<String>,
    pub(super) line_after: Option<String>,
    pub(super) clear: Option<bool>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct SetVisitText {
    pub(super) project: String,
    pub(super) name: Name,
    pub(super) after: u32,
    pub(super) line_before: Option<String>,
    pub(super) line_after: Option<String>,
    pub(super) clear: Option<bool>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct SetDescriptionSettings {
    pub(super) project: String,
    pub(super) standard: Option<String>,
    pub(super) language: Option<String>,
    pub(super) no_standard: Option<bool>,
    pub(super) no_language: Option<bool>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct SetSymbolText {
    pub(super) project: String,
    pub(super) symbol: Name,
    pub(super) lang: Option<String>,
    pub(super) text: Option<String>,
    pub(super) plural: Option<bool>,
    pub(super) gender: Option<String>,
    pub(super) case: Option<String>,
    pub(super) modified_case: Option<String>,
    pub(super) show_key: Option<bool>,
    pub(super) remove: Option<bool>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct SetSpecialText {
    pub(super) project: String,
    pub(super) id: Name,
    pub(super) text: Option<String>,
    pub(super) size_mm: Option<f64>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct MoveSpecial {
    pub(super) project: String,
    pub(super) id: Name,
    pub(super) dx: f64,
    pub(super) dy: f64,
}

/// The editor's selection operations (ADR 0130); no MCP tools.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct MoveSpecials {
    pub(super) project: String,
    pub(super) ids: Vec<Name>,
    pub(super) dx: f64,
    pub(super) dy: f64,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct RemoveSpecials {
    pub(super) project: String,
    pub(super) ids: Vec<Name>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct OrderSpecial {
    pub(super) project: String,
    pub(super) id: Name,
    pub(super) front: Option<bool>,
    pub(super) back: Option<bool>,
    pub(super) to: Option<usize>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct RotateSpecial {
    pub(super) project: String,
    pub(super) id: Name,
    pub(super) degrees: f64,
    pub(super) pivot: Option<Point>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct StretchSpecial {
    pub(super) project: String,
    pub(super) id: Name,
    pub(super) factor: Option<f64>,
    pub(super) factor_x: Option<f64>,
    pub(super) factor_y: Option<f64>,
    pub(super) pivot: Option<Point>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct RemoveSpecial {
    pub(super) project: String,
    pub(super) id: Name,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct SetSpecialCourses {
    pub(super) project: String,
    pub(super) id: Name,
    pub(super) courses: Option<Vec<Name>>,
    pub(super) all: Option<bool>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct AddClass {
    pub(super) project: String,
    pub(super) name: Name,
    pub(super) rule_category: Option<String>,
    pub(super) expected_starters: Option<u32>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct SetClass {
    pub(super) project: String,
    pub(super) name: Name,
    pub(super) rule_category: Option<String>,
    pub(super) no_rule_category: Option<bool>,
    pub(super) expected_starters: Option<u32>,
    pub(super) no_expected_starters: Option<bool>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct RemoveClass {
    pub(super) project: String,
    pub(super) name: Name,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct AddCourse {
    pub(super) project: String,
    pub(super) name: Name,
    pub(super) start: Name,
    pub(super) finish: Name,
    pub(super) controls: Option<Vec<Code>>,
    pub(super) classes: Option<Vec<Name>>,
    pub(super) climb_m: Option<u32>,
    pub(super) print_scale: Option<u32>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct CourseRef {
    pub(super) project: String,
    pub(super) name: Name,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct SetCourseControls {
    pub(super) project: String,
    pub(super) name: Name,
    pub(super) codes: Vec<Code>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct SetLeg {
    pub(super) project: String,
    pub(super) name: Name,
    pub(super) from_start: Option<bool>,
    pub(super) after: Option<u32>,
    pub(super) bends: Option<Vec<Point>>,
    pub(super) taped: Option<bool>,
    pub(super) flag: Option<FlagKindArg>,
    pub(super) flag_bend: Option<u32>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct SetMapExchange {
    pub(super) project: String,
    pub(super) name: Name,
    pub(super) from_start: Option<bool>,
    pub(super) after: Option<u32>,
    pub(super) at: Option<Point>,
    pub(super) flip: Option<bool>,
    pub(super) unmark: Option<bool>,
    pub(super) remove: Option<bool>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct SetMapIssue {
    pub(super) project: String,
    pub(super) name: Name,
    pub(super) before_start: Option<bool>,
    pub(super) after_start: Option<bool>,
    pub(super) after: Option<u32>,
    pub(super) at: Option<Point>,
    pub(super) remove: Option<bool>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct AddFork {
    pub(super) project: String,
    pub(super) name: Name,
    pub(super) from_start: Option<bool>,
    pub(super) after: Option<u32>,
    pub(super) branches: Vec<Vec<Code>>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct AddLoop {
    pub(super) project: String,
    pub(super) name: Name,
    pub(super) from_start: Option<bool>,
    pub(super) after: Option<u32>,
    pub(super) body: Vec<Code>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct SetBranch {
    pub(super) project: String,
    pub(super) name: Name,
    pub(super) split: u32,
    pub(super) branch: u32,
    pub(super) controls: Vec<Code>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct RemoveSplit {
    pub(super) project: String,
    pub(super) name: Name,
    pub(super) split: u32,
}

/// Which part of a leg a partial flagging covers.
#[derive(Deserialize, JsonSchema, Clone, Copy)]
#[serde(rename_all = "snake_case")]
pub(super) enum FlagKindArg {
    Beginning,
    End,
    Middle,
}

/// An angle range of a control circle, in degrees.
#[derive(Deserialize, JsonSchema, Clone, Copy)]
#[serde(deny_unknown_fields)]
pub(super) struct CircleGapIn {
    pub(super) start: f64,
    pub(super) end: f64,
}

/// A range along a leg, in map millimetres from the centre of its first control.
#[derive(Deserialize, JsonSchema, Clone, Copy)]
#[serde(deny_unknown_fields)]
pub(super) struct LegGapIn {
    pub(super) from: f64,
    pub(super) to: f64,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct SetCircleGaps {
    pub(super) project: String,
    pub(super) name: Name,
    pub(super) control: Option<u32>,
    pub(super) finish: Option<bool>,
    pub(super) gaps: Vec<CircleGapIn>,
    pub(super) same_scale: Option<bool>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct SetLegGaps {
    pub(super) project: String,
    pub(super) name: Name,
    pub(super) from_start: Option<bool>,
    pub(super) after: Option<u32>,
    pub(super) gaps: Vec<LegGapIn>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct SetCourseDetails {
    pub(super) project: String,
    pub(super) name: Name,
    pub(super) classes: Option<Vec<Name>>,
    pub(super) climb_m: Option<u32>,
    pub(super) no_climb: Option<bool>,
    pub(super) print_scale: Option<u32>,
    pub(super) no_print_scale: Option<bool>,
    pub(super) secondary_title: Option<String>,
    pub(super) no_secondary_title: Option<bool>,
    pub(super) length_override_m: Option<f64>,
    pub(super) no_length_override: Option<bool>,
    pub(super) load: Option<u32>,
    pub(super) no_load: Option<bool>,
    pub(super) hide_from_reports: Option<bool>,
    /// Signed and wide, so that a number out of range gets the sentence naming the course.
    pub(super) first_control_number: Option<i64>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct PlaceNumbers {
    pub(super) project: String,
    pub(super) name: Name,
    pub(super) overwrite: Option<bool>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct SetCourseNumber {
    pub(super) project: String,
    pub(super) name: Name,
    pub(super) after: u32,
    pub(super) direction: Option<f64>,
    pub(super) gap_mm: Option<f64>,
    pub(super) clear: Option<bool>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct FeaturesNear {
    pub(super) project: String,
    pub(super) x: f64,
    pub(super) y: f64,
    pub(super) radius_mm: f64,
    pub(super) limit: Option<u32>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct InitEvent {
    pub(super) map: String,
    pub(super) project: Option<String>,
    pub(super) title: Option<String>,
    /// A Purple Pen event (`.ppen`) to start from.
    pub(super) ppen: Option<String>,
    /// Print the courses through freemapper-print right after the start.
    pub(super) print: Option<bool>,
    /// With `print`: open the folder with the PDFs.
    pub(super) open: Option<bool>,
}

/// A leg of a course: the leg after position `after`, counted from 1; 0 is the leg from the start.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct LegArg {
    pub(super) course: Name,
    pub(super) after: u32,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct AcceptFinding {
    pub(super) project: String,
    pub(super) rule: Name,
    pub(super) controls: Option<Vec<Code>>,
    pub(super) legs: Option<Vec<LegArg>>,
    pub(super) course: Option<Name>,
    pub(super) note: String,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct RemoveAcceptedFinding {
    pub(super) project: String,
    pub(super) rule: Name,
    pub(super) controls: Option<Vec<Code>>,
    pub(super) legs: Option<Vec<LegArg>>,
    pub(super) course: Option<Name>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct SetRuleProfile {
    pub(super) project: String,
    pub(super) base: Name,
    pub(super) overlays: Option<Vec<Name>>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct SetStartWindow {
    pub(super) project: String,
    pub(super) minutes: Option<u32>,
    pub(super) no_start_window: Option<bool>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct TransformEvent {
    pub(super) project: String,
    pub(super) dx: Option<f64>,
    pub(super) dy: Option<f64>,
    pub(super) scale: Option<f64>,
    pub(super) rotate_deg: Option<f64>,
    pub(super) pivot: Option<Point>,
    pub(super) dry_run: Option<bool>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct SetEventMap {
    pub(super) project: String,
    pub(super) map: String,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct SetEventDetails {
    pub(super) project: String,
    pub(super) date: Option<String>,
    pub(super) organizer: Option<String>,
    pub(super) no_date: Option<bool>,
    pub(super) no_organizer: Option<bool>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct AddScoreCourse {
    pub(super) project: String,
    pub(super) name: Name,
    pub(super) start: Name,
    pub(super) finish: Name,
    pub(super) time_limit_min: u32,
    pub(super) penalty_per_min: Option<u32>,
}

/// One control of a score course: its code and, if the code does not give it, its value.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct ScoreControlParam {
    pub(super) code: Code,
    pub(super) value: Option<u32>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct SetScoreControls {
    pub(super) project: String,
    pub(super) name: Name,
    pub(super) controls: Vec<ScoreControlParam>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct SetControlValue {
    pub(super) project: String,
    pub(super) name: Name,
    pub(super) code: Code,
    pub(super) value: u32,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct ScoreLinkParams {
    pub(super) project: String,
    pub(super) name: Name,
    pub(super) a: Code,
    pub(super) b: Code,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct SetScoreSettings {
    pub(super) project: String,
    pub(super) value_max: Option<u8>,
    pub(super) good_pace_s_per_km: Option<u32>,
    pub(super) very_good_pace_s_per_km: Option<u32>,
    /// Target band of the good runner, `[low, high]` percent of all points.
    pub(super) good_band_percent: Option<[u8; 2]>,
    /// Target band of the very good runner, `[low, high]` percent of the time limit.
    pub(super) very_good_band_percent: Option<[u8; 2]>,
    pub(super) band_tolerance_percent: Option<u8>,
    pub(super) mix_hard_percent: Option<u8>,
    pub(super) seed: Option<u32>,
    pub(super) value1_min_m: Option<u32>,
    pub(super) min_gap_m: Option<u32>,
    pub(super) max_reach_m: Option<u32>,
    pub(super) auto_reach: Option<bool>,
    pub(super) high_value_gap_m: Option<u32>,
    pub(super) dead_end_max_m: Option<u32>,
    pub(super) start_finish_max_m: Option<u32>,
    pub(super) map_margin_m: Option<u32>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct SetScoreCourseDetails {
    pub(super) project: String,
    pub(super) name: Name,
    pub(super) time_limit_min: Option<u32>,
    pub(super) penalty_per_min: Option<u32>,
    pub(super) no_penalty: Option<bool>,
    /// The description column that shows the points: a, b, h or none.
    pub(super) score_column: Option<String>,
}

/// A candidate site to reject or to take back.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct SitePosition {
    pub(super) project: String,
    pub(super) at: Point,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct ScoreSuggest {
    pub(super) project: String,
    /// A score course: its start and finish are used (`start` and `finish` still override).
    pub(super) course: Option<Name>,
    pub(super) limit: Option<u32>,
    pub(super) min_distance_mm: Option<f64>,
    pub(super) start: Option<Name>,
    pub(super) finish: Option<Name>,
}

/// Two positions the draft must visit one directly after the other.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct LinkEnds {
    pub(super) a: Point,
    pub(super) b: Point,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct ScoreDraft {
    pub(super) project: String,
    pub(super) name: Name,
    pub(super) time_limit_min: u32,
    pub(super) start: Option<Name>,
    pub(super) finish: Option<Name>,
    pub(super) links: Option<Vec<LinkEnds>>,
    pub(super) apply: Option<bool>,
}

/// One control of a draft the editor applies: its code, value and position.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct DraftControl {
    pub(super) code: Code,
    pub(super) value: u32,
    pub(super) at: Point,
}

/// A mandatory link between two controls of the draft, by code.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct DraftLink {
    pub(super) a: Code,
    pub(super) b: Code,
}

/// A draft the editor shows, applied as it is (editor only, ADR 0069).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ScoreApplyDraft {
    pub(super) project: String,
    pub(super) name: Name,
    pub(super) time_limit_min: u32,
    pub(super) controls: Vec<DraftControl>,
    pub(super) links: Vec<DraftLink>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct InstallUpdate {
    /// Only `true` installs; the person has to agree first.
    #[serde(default)]
    pub(super) confirm: bool,
}
