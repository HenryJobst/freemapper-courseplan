// SPDX-License-Identifier: AGPL-3.0-or-later

//! Texts of the description sheet and the description settings of an event (ADR 0134): what Purple Pen keeps
//! beside the symbols of a control. Terms follow `docs/glossary.md`.

use serde::{Deserialize, Serialize};

/// Longest sheet text, text line or custom symbol text, in characters.
pub const MAX_SHEET_TEXT_CHARS: usize = 200;

/// The texts of a control, a start or a finish on the description sheet: its own text and a line before and
/// after its row. A visit of a course has only the two lines (`CourseControl::sheet_before` and
/// `CourseControl::sheet_after`). Each text is 1 to [`MAX_SHEET_TEXT_CHARS`] characters; `|` and a line break
/// are kept as given.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SheetText {
    /// The own text of the control (Purple Pen `description-text`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// The line above the row of the control (`description-text-line` with `location="before"`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
    /// The line below the row of the control (`location="after"`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
}

impl SheetText {
    /// True when no text is set.
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

/// Why a sheet text is refused.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SheetTextError {
    #[error("the text is empty")]
    Empty,
    #[error("the text is longer than {max} characters")]
    TooLong { max: usize },
    #[error("the text contains a control or invisible character; only line breaks are allowed")]
    ControlCharacter,
}

/// Checks one sheet text, text line or symbol text.
pub fn check_sheet_text(text: &str) -> Result<(), SheetTextError> {
    if text.is_empty() {
        return Err(SheetTextError::Empty);
    }
    if text.chars().count() > MAX_SHEET_TEXT_CHARS {
        return Err(SheetTextError::TooLong {
            max: MAX_SHEET_TEXT_CHARS,
        });
    }
    if text
        .chars()
        .any(|c| c != '\n' && crate::validate::is_invisible_control(c))
    {
        return Err(SheetTextError::ControlCharacter);
    }
    Ok(())
}

/// The description standard of a `.ppen`: the IOF symbol set Purple Pen reads and writes the descriptions in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DescriptionStandard {
    #[serde(rename = "2004")]
    Iof2004,
    #[serde(rename = "2018")]
    Iof2018,
}

impl DescriptionStandard {
    /// The value in the file and on the command line.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Iof2004 => "2004",
            Self::Iof2018 => "2018",
        }
    }

    /// The standard of a value in a file or on the command line; `None` for any other.
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "2004" => Some(Self::Iof2004),
            "2018" => Some(Self::Iof2018),
            _ => None,
        }
    }
}

/// The description settings of an event: the standard and language of the sheet and the custom symbol texts.
/// A missing standard or language stays as the `.ppen` has it (a new file: 2018 and the program's language).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DescriptionSettings {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub standard: Option<DescriptionStandard>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub symbols: Vec<CustomSymbolText>,
}

impl DescriptionSettings {
    /// True when nothing is set.
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

/// The texts of one description symbol, as the sheet shows them in place of the built-in ones.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustomSymbolText {
    /// The symbol by its IOF 2004 number, such as `6.2`.
    pub symbol: String,
    /// The legend of the sheet lists the symbol with its texts.
    #[serde(default, skip_serializing_if = "is_false")]
    pub show_key: bool,
    pub texts: Vec<SymbolTextEntry>,
}

/// One text of a [`CustomSymbolText`] for a language and grammatical form.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SymbolTextEntry {
    pub lang: String,
    #[serde(default, skip_serializing_if = "is_false")]
    pub plural: bool,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub gender: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub case: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub modified_case: String,
    pub text: String,
}

/// The most custom symbols and the most texts of one symbol.
pub const MAX_CUSTOM_SYMBOLS: usize = 200;
/// The most texts of one custom symbol.
pub const MAX_SYMBOL_TEXTS: usize = 64;

/// Whether `value` is a language or grammar code: 1 to 16 ASCII letters, digits, `-` or `_`.
pub fn is_code_word(value: &str) -> bool {
    (1..=16).contains(&value.len())
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// Whether `value` is a symbol number: digits, dots and letters, such as `6.2` or `9.1high`.
pub fn is_symbol_id(value: &str) -> bool {
    (1..=16).contains(&value.len())
        && value.chars().all(|c| c.is_ascii_alphanumeric() || c == '.')
        && value.chars().next().is_some_and(|c| c.is_ascii_digit())
}

fn is_false(value: &bool) -> bool {
    !*value
}
