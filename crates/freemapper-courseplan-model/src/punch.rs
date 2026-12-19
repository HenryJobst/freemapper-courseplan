// SPDX-License-Identifier: AGPL-3.0-or-later

//! Punch patterns and the punch card of an event (ADR 0135): what Purple Pen keeps for the punch of a
//! control and for the card of the sheet. Terms follow `docs/glossary.md`.

use serde::{Deserialize, Serialize};

/// Largest edge of a punch pattern, in dots (the limit of freemapper-course).
pub const MAX_PUNCH_SIZE: usize = 32;
/// Largest number of rows or columns of the punch card.
pub const MAX_PUNCH_CARD_EDGE: u32 = 16;

/// Why a punch pattern is refused.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PunchError {
    #[error("the punch pattern has no rows")]
    Empty,
    #[error("the punch pattern is larger than {max} by {max} dots")]
    TooBig { max: usize },
    #[error("the punch pattern is not square: every row needs as many dots as there are rows")]
    NotSquare,
    #[error("a punch pattern row may hold only 0 and 1")]
    BadCharacter,
}

/// The punch pattern of a control: a square grid of dots, kept as rows of `0` (no dot) and `1` (a dot),
/// top row first, such as `["0100010", ...]`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Punch(Vec<String>);

impl Punch {
    /// A pattern from its rows; square, 1 to [`MAX_PUNCH_SIZE`], only `0` and `1`.
    pub fn from_rows(rows: impl IntoIterator<Item = String>) -> Result<Self, PunchError> {
        let punch = Self(rows.into_iter().collect());
        punch.check()?;
        Ok(punch)
    }

    /// A pattern from a comma separated list of rows, such as `010,101,010`.
    pub fn parse_list(list: &str) -> Result<Self, PunchError> {
        Self::from_rows(list.split(',').map(|r| r.trim().to_owned()))
    }

    /// A pattern from `size * size` dots, row by row.
    pub fn from_dots(size: usize, dots: &[bool]) -> Result<Self, PunchError> {
        if size == 0 {
            return Err(PunchError::Empty);
        }
        if dots.len() != size * size {
            return Err(PunchError::NotSquare);
        }
        Self::from_rows(
            dots.chunks(size)
                .map(|row| row.iter().map(|d| if *d { '1' } else { '0' }).collect()),
        )
    }

    /// Checks the pattern; used by the constructors and by the consistency rules.
    pub fn check(&self) -> Result<(), PunchError> {
        let size = self.0.len();
        if size == 0 {
            return Err(PunchError::Empty);
        }
        if size > MAX_PUNCH_SIZE {
            return Err(PunchError::TooBig {
                max: MAX_PUNCH_SIZE,
            });
        }
        if self
            .0
            .iter()
            .any(|r| r.chars().any(|c| c != '0' && c != '1'))
        {
            return Err(PunchError::BadCharacter);
        }
        if self.0.iter().any(|r| r.chars().count() != size) {
            return Err(PunchError::NotSquare);
        }
        Ok(())
    }

    /// Dots per row and column.
    pub fn size(&self) -> usize {
        self.0.len()
    }

    /// The rows, top row first.
    pub fn rows(&self) -> &[String] {
        &self.0
    }

    /// The rows as a comma separated list, as the command line takes them.
    pub fn list(&self) -> String {
        self.0.join(",")
    }

    /// The dots row by row; `true` is a punched dot.
    pub fn dots(&self) -> Vec<bool> {
        self.0
            .iter()
            .flat_map(|r| r.chars().map(|c| c == '1'))
            .collect()
    }
}

/// The punch card of an event: the layout of the card the sheet shows. An absent value stays absent, so that
/// Purple Pen keeps its default.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PunchCard {
    /// Rows of the card, 1 to [`MAX_PUNCH_CARD_EDGE`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rows: Option<u32>,
    /// Columns of the card, 1 to [`MAX_PUNCH_CARD_EDGE`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub columns: Option<u32>,
    /// The boxes are numbered from left to right.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub left_to_right: Option<bool>,
    /// The boxes are numbered from top to bottom.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub top_to_bottom: Option<bool>,
}

impl PunchCard {
    /// Checks rows and columns; the message names the field.
    pub fn check(&self) -> Result<(), (&'static str, u32)> {
        for (what, v) in [("rows", self.rows), ("columns", self.columns)] {
            if let Some(n) = v
                && !(1..=MAX_PUNCH_CARD_EDGE).contains(&n)
            {
                return Err((what, n));
            }
        }
        Ok(())
    }
}
