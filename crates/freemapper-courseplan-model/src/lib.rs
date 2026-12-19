// SPDX-License-Identifier: AGPL-3.0-or-later

//! The event data model of freemapper-courseplan and its project file: controls, courses of all kinds
//! (individual, team, relay, score), classes and special objects.
//!
//! This crate has no map or rendering dependencies, so freemapper-print can read courseplan events
//! through it later instead of a reader of its own (design §5). Terms follow `docs/glossary.md`.

mod appearance;
pub mod base64;
mod gaps;
mod project_file;
mod punch;
mod sheet;
mod types;
mod validate;

pub use appearance::*;
pub use gaps::*;
pub use project_file::{ModelError, ProjectError, ProjectFile, write_atomic};
pub use punch::*;
pub use sheet::*;
pub use types::*;
pub use validate::{
    MAX_CODE_CHARS, MAX_IMAGE_BASE64, MAX_NAME_CHARS, MAX_SPECIAL_POINTS, validate,
};
