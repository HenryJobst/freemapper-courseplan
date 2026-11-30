// SPDX-License-Identifier: AGPL-3.0-or-later

//! Printing through the installed freemapper-print (ADR 0104, design
//! `docs/superpowers/specs/2026-11-30-print-integration-design.md`). courseplan writes the event file,
//! print owns the layout and the PDFs.

pub mod locate;

use std::path::PathBuf;

use locate::Version;

/// Why printing did not happen.
#[derive(Debug, PartialEq, Eq)]
pub enum PrintError {
    /// No freemapper-print in any of the places that are searched.
    NotFound,
    /// A path given by `--print-bin` or `FREEMAPPER_PRINT` that does not exist.
    Missing(PathBuf),
    /// A path given by `--print-bin` or `FREEMAPPER_PRINT` that is not absolute.
    RelativePath(PathBuf),
    /// A file named freemapper-print that cannot be run.
    NotExecutable(PathBuf),
    /// `--version` of the program gave no version.
    VersionUnreadable(PathBuf),
    /// The program is older than the first version that prints.
    TooOld { found: Version, needed: Version },
}
