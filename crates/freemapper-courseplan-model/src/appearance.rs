// SPDX-License-Identifier: AGPL-3.0-or-later

//! The appearance of an event (ADR 0136): the sizes of the course symbols, the numbers, the purple of the
//! overprint and how it meets the map, as Purple Pen keeps them. Terms follow `docs/glossary.md`.

use serde::{Deserialize, Serialize};

/// Smallest ratio of a symbol size, line width or number size.
pub const MIN_RATIO: f64 = 0.1;
/// Largest ratio of a symbol size, line width or number size.
pub const MAX_RATIO: f64 = 10.0;
/// Largest number of a map layer below which the purple lies.
pub const MAX_MAP_LAYER: i32 = 1000;
/// Largest length in millimetres (centre dot, number outline, automatic leg gap).
pub const MAX_LENGTH_MM: f64 = 20.0;
/// The fonts Purple Pen offers for the control numbers.
pub const NUMBER_FONTS: [&str; 2] = ["Roboto", "Arial"];

/// Why an appearance value is refused.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum AppearanceError {
    #[error("{field} is {value}; use 0.1 to 10")]
    Ratio { field: &'static str, value: f64 },
    #[error("{field} is {value} mm; use 0 to 20")]
    Length { field: &'static str, value: f64 },
    #[error(
        "the purple has the value {value}; each of cyan, magenta, yellow and black must be 0 to 1"
    )]
    Cmyk { value: f64 },
    #[error("the map layer is {value}; use 0 to 1000")]
    Layer { value: i32 },
    #[error("the number font \"{value}\" is not offered; use Roboto or Arial")]
    Font { value: String },
}

/// How Purple Pen scales the size of the course symbols (`scale-sizes`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScaleSizes {
    /// Symbols keep their size on the printed page.
    None,
    /// Symbols scale with the map.
    RelativeToMap,
    /// Symbols are sized for a print scale of 1:15000.
    #[serde(rename = "relative_to_15000")]
    RelativeTo15000,
}

impl ScaleSizes {
    /// The word of the project file, the command line and the tools.
    pub fn as_str(self) -> &'static str {
        match self {
            ScaleSizes::None => "none",
            ScaleSizes::RelativeToMap => "relative_to_map",
            ScaleSizes::RelativeTo15000 => "relative_to_15000",
        }
    }

    /// The scaling a word names.
    pub fn parse(word: &str) -> Option<Self> {
        [Self::None, Self::RelativeToMap, Self::RelativeTo15000]
            .into_iter()
            .find(|s| s.as_str() == word)
    }
}

/// How the purple of the overprint meets the map.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Blend {
    /// The purple covers the map.
    Off,
    /// The purple blends with the map.
    Blend,
    /// The purple lies below the map layer `map_layer`, 0 to 1000.
    Layer { map_layer: i32 },
}

/// The appearance of the courses and of the sheet. Every value is optional; an absent value stays absent in the
/// file, so that Purple Pen keeps its default.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Appearance {
    /// Size of the control circle relative to the standard, 0.1 to 10.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub circle_size_ratio: Option<f64>,
    /// Width of the course lines relative to the standard, 0.1 to 10.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line_width_ratio: Option<f64>,
    /// Diameter of the centre dot in millimetres, 0 to 20.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub center_dot_mm: Option<f64>,
    /// Size of the control numbers relative to the standard, 0.1 to 10.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number_size_ratio: Option<f64>,
    /// The control numbers are bold.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number_bold: Option<bool>,
    /// Font of the control numbers, `Roboto` or `Arial`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number_font: Option<String>,
    /// Width of the white outline of the numbers in millimetres, 0 to 20.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number_outline_mm: Option<f64>,
    /// Size of the gaps Purple Pen cuts into legs by itself, in millimetres, 0 to 20.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_leg_gap_mm: Option<f64>,
    /// How the symbol sizes scale.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scale_sizes: Option<ScaleSizes>,
    /// How the purple meets the map.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blend: Option<Blend>,
    /// The purple of the overprint as cyan, magenta, yellow and black, each 0 to 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub purple_cmyk: Option<[f64; 4]>,
    /// The description sheet is purple (true) or black (false).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub descriptions_purple: Option<bool>,
    /// OCAD overprint colours.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ocad_overprint: Option<bool>,
}

/// One value of the appearance, by the name the project file, the tools and the sync key use.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AppearanceField {
    CircleSizeRatio,
    LineWidthRatio,
    CenterDot,
    NumberSizeRatio,
    NumberBold,
    NumberFont,
    NumberOutline,
    AutoLegGap,
    ScaleSizes,
    Blend,
    PurpleCmyk,
    DescriptionsPurple,
    OcadOverprint,
}

impl AppearanceField {
    /// Every field, in the order of the struct.
    pub const ALL: [AppearanceField; 13] = [
        Self::CircleSizeRatio,
        Self::LineWidthRatio,
        Self::CenterDot,
        Self::NumberSizeRatio,
        Self::NumberBold,
        Self::NumberFont,
        Self::NumberOutline,
        Self::AutoLegGap,
        Self::ScaleSizes,
        Self::Blend,
        Self::PurpleCmyk,
        Self::DescriptionsPurple,
        Self::OcadOverprint,
    ];

    /// The name of the field in the project file and the tools.
    pub fn name(self) -> &'static str {
        match self {
            Self::CircleSizeRatio => "circle_size_ratio",
            Self::LineWidthRatio => "line_width_ratio",
            Self::CenterDot => "center_dot_mm",
            Self::NumberSizeRatio => "number_size_ratio",
            Self::NumberBold => "number_bold",
            Self::NumberFont => "number_font",
            Self::NumberOutline => "number_outline_mm",
            Self::AutoLegGap => "auto_leg_gap_mm",
            Self::ScaleSizes => "scale_sizes",
            Self::Blend => "blend",
            Self::PurpleCmyk => "purple_cmyk",
            Self::DescriptionsPurple => "descriptions_purple",
            Self::OcadOverprint => "ocad_overprint",
        }
    }

    /// The field a name stands for.
    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|f| f.name() == name)
    }
}

fn number(text: &str) -> Option<f64> {
    text.parse::<f64>().ok().filter(|v| v.is_finite())
}

impl Appearance {
    /// The value of one field as text, `None` when it is not set. Numbers are written the shortest way that
    /// reads back to the same number.
    pub fn text(&self, field: AppearanceField) -> Option<String> {
        use AppearanceField as F;
        match field {
            F::CircleSizeRatio => self.circle_size_ratio.map(|v| v.to_string()),
            F::LineWidthRatio => self.line_width_ratio.map(|v| v.to_string()),
            F::CenterDot => self.center_dot_mm.map(|v| v.to_string()),
            F::NumberSizeRatio => self.number_size_ratio.map(|v| v.to_string()),
            F::NumberBold => self.number_bold.map(|v| v.to_string()),
            F::NumberFont => self.number_font.clone(),
            F::NumberOutline => self.number_outline_mm.map(|v| v.to_string()),
            F::AutoLegGap => self.auto_leg_gap_mm.map(|v| v.to_string()),
            F::ScaleSizes => self.scale_sizes.map(|v| v.as_str().to_owned()),
            F::Blend => self.blend.map(|b| match b {
                Blend::Off => "off".to_owned(),
                Blend::Blend => "blend".to_owned(),
                Blend::Layer { map_layer } => format!("layer:{map_layer}"),
            }),
            F::PurpleCmyk => self.purple_cmyk.map(|c| {
                c.iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(",")
            }),
            F::DescriptionsPurple => self.descriptions_purple.map(|v| v.to_string()),
            F::OcadOverprint => self.ocad_overprint.map(|v| v.to_string()),
        }
    }

    /// Sets one field from text, or clears it with `None`. Returns false, and changes nothing, when the text is
    /// no value of the field. The range is not checked here; [`Appearance::check`] does that.
    pub fn set_text(&mut self, field: AppearanceField, text: Option<&str>) -> bool {
        use AppearanceField as F;
        let Some(text) = text else {
            match field {
                F::CircleSizeRatio => self.circle_size_ratio = None,
                F::LineWidthRatio => self.line_width_ratio = None,
                F::CenterDot => self.center_dot_mm = None,
                F::NumberSizeRatio => self.number_size_ratio = None,
                F::NumberBold => self.number_bold = None,
                F::NumberFont => self.number_font = None,
                F::NumberOutline => self.number_outline_mm = None,
                F::AutoLegGap => self.auto_leg_gap_mm = None,
                F::ScaleSizes => self.scale_sizes = None,
                F::Blend => self.blend = None,
                F::PurpleCmyk => self.purple_cmyk = None,
                F::DescriptionsPurple => self.descriptions_purple = None,
                F::OcadOverprint => self.ocad_overprint = None,
            }
            return true;
        };
        let flag = text.parse::<bool>().ok();
        match field {
            F::CircleSizeRatio => number(text)
                .map(|v| self.circle_size_ratio = Some(v))
                .is_some(),
            F::LineWidthRatio => number(text)
                .map(|v| self.line_width_ratio = Some(v))
                .is_some(),
            F::CenterDot => number(text).map(|v| self.center_dot_mm = Some(v)).is_some(),
            F::NumberSizeRatio => number(text)
                .map(|v| self.number_size_ratio = Some(v))
                .is_some(),
            F::NumberBold => flag.map(|v| self.number_bold = Some(v)).is_some(),
            F::NumberFont => {
                self.number_font = Some(text.to_owned());
                true
            }
            F::NumberOutline => number(text)
                .map(|v| self.number_outline_mm = Some(v))
                .is_some(),
            F::AutoLegGap => number(text)
                .map(|v| self.auto_leg_gap_mm = Some(v))
                .is_some(),
            F::ScaleSizes => ScaleSizes::parse(text)
                .map(|v| self.scale_sizes = Some(v))
                .is_some(),
            F::Blend => {
                let blend = match text {
                    "off" => Some(Blend::Off),
                    "blend" => Some(Blend::Blend),
                    other => other
                        .strip_prefix("layer:")
                        .and_then(|n| n.parse::<i32>().ok())
                        .map(|map_layer| Blend::Layer { map_layer }),
                };
                blend.map(|v| self.blend = Some(v)).is_some()
            }
            F::PurpleCmyk => {
                let parts: Vec<Option<f64>> = text.split(',').map(number).collect();
                match parts.as_slice() {
                    [Some(c), Some(m), Some(y), Some(k)] => {
                        self.purple_cmyk = Some([*c, *m, *y, *k]);
                        true
                    }
                    _ => false,
                }
            }
            F::DescriptionsPurple => flag.map(|v| self.descriptions_purple = Some(v)).is_some(),
            F::OcadOverprint => flag.map(|v| self.ocad_overprint = Some(v)).is_some(),
        }
    }
}

fn ratio(field: &'static str, v: Option<f64>) -> Result<(), AppearanceError> {
    match v {
        Some(value) if !(MIN_RATIO..=MAX_RATIO).contains(&value) => {
            Err(AppearanceError::Ratio { field, value })
        }
        _ => Ok(()),
    }
}

fn length(field: &'static str, v: Option<f64>) -> Result<(), AppearanceError> {
    match v {
        Some(value) if !(0.0..=MAX_LENGTH_MM).contains(&value) => {
            Err(AppearanceError::Length { field, value })
        }
        _ => Ok(()),
    }
}

impl Appearance {
    /// Whether no value is set.
    pub fn is_empty(&self) -> bool {
        *self == Appearance::default()
    }

    /// Removes every value that is outside its range and returns the names of the fields it removed. Each
    /// value is judged alone, so one bad value does not take the others with it.
    pub fn drop_invalid(&mut self) -> Vec<&'static str> {
        let mut dropped = Vec::new();
        macro_rules! each {
            ($($field:ident),*) => {$(
                let alone = Appearance { $field: self.$field.clone(), ..Appearance::default() };
                if alone.check().is_err() {
                    self.$field = None;
                    dropped.push(stringify!($field));
                }
            )*};
        }
        each!(
            circle_size_ratio,
            line_width_ratio,
            center_dot_mm,
            number_size_ratio,
            number_font,
            number_outline_mm,
            auto_leg_gap_mm,
            blend,
            purple_cmyk
        );
        dropped
    }

    /// Checks every value that is set against its range; a NaN is outside every range.
    pub fn check(&self) -> Result<(), AppearanceError> {
        ratio("circle_size_ratio", self.circle_size_ratio)?;
        ratio("line_width_ratio", self.line_width_ratio)?;
        ratio("number_size_ratio", self.number_size_ratio)?;
        length("center_dot_mm", self.center_dot_mm)?;
        length("number_outline_mm", self.number_outline_mm)?;
        length("auto_leg_gap_mm", self.auto_leg_gap_mm)?;
        if let Some(cmyk) = self.purple_cmyk
            && let Some(value) = cmyk.into_iter().find(|v| !(0.0..=1.0).contains(v))
        {
            return Err(AppearanceError::Cmyk { value });
        }
        if let Some(Blend::Layer { map_layer }) = self.blend
            && !(0..=MAX_MAP_LAYER).contains(&map_layer)
        {
            return Err(AppearanceError::Layer { value: map_layer });
        }
        if let Some(font) = &self.number_font
            && !NUMBER_FONTS.contains(&font.as_str())
        {
            return Err(AppearanceError::Font {
                value: font.clone(),
            });
        }
        Ok(())
    }
}
