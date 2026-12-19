// SPDX-License-Identifier: AGPL-3.0-or-later

//! The appearance of an event (ADR 0136): the sizes of the course symbols, the numbers, the purple of the
//! overprint and how it meets the map, as Purple Pen keeps them. Terms follow `docs/glossary.md`.

use serde::{Deserialize, Serialize};

/// Smallest ratio of a symbol size, line width or number size.
pub const MIN_RATIO: f64 = 0.1;
/// Largest ratio of a symbol size, line width or number size.
pub const MAX_RATIO: f64 = 10.0;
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
    /// The purple lies below the map layer `map_layer`.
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
