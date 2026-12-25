// SPDX-License-Identifier: AGPL-3.0-or-later

//! Program texts from Fluent files (ADR 0022).
//!
//! Provenance: the program independent part (languages, lookup with English fallback, language
//! detection, catalog checks) lives in `freemapper-text` of freemapper-core (ADR 0010 there). This
//! file holds the embedded catalogs and the `Localize` implementations of this program.
//!
//! Every user-facing text lives in `i18n/<language>/courseplan.ftl`. The files are embedded with
//! `include_str!`, so adding a language means adding a folder, listing it in `TEXTS` and
//! running the tests. English is the reference and the fallback: a message missing in another
//! language is taken from English, and a message missing everywhere comes back as its id.
//!
//! # Language detection
//!
//! [`detect_lang`] looks at these sources in order and takes the first one that names an
//! available language:
//!
//! 1. the `--lang` argument,
//! 2. `FREEMAPPER_LANG`,
//! 3. `LC_ALL`, 4. `LC_MESSAGES`, 5. `LANG`.
//!
//! Only the language part counts, case-insensitively: `de`, `de-DE`, `de_DE.UTF-8` and `de_AT`
//! all mean German. An unset or empty variable, `C`, `POSIX` and a language the program does not
//! have (`fr`) pass to the next source, so `FREEMAPPER_LANG=fr` with `LANG=de_DE.UTF-8` gives
//! German. If nothing matches, the result is English. A `--lang` value that names no available
//! language is a usage error for the caller: [`parse_lang_arg`] reports it with the available
//! languages, while [`detect_lang`] alone skips it.
//!
//! # What is not translated
//!
//! Only the sentence around a foreign text is localized. Parser messages of the `toml` crate
//! (inside `ProjectError::Parse`), XML parser messages and operating system error texts from
//! `std::io::Error` arrive as arguments and stay English. `Display` of every error type stays
//! English too (logs, tests); `Localize::localize(&Lang::english())` returns exactly that text.

use freemapper_text::Catalog;
pub use freemapper_text::{FluentValue, Lang};

use freemapper_courseplan_model::{GapError, ModelError, ProjectError};

use crate::check::Place;
use crate::course::CourseError;
use crate::edit::EditError;
use crate::init::InitError;
use crate::numbers::MAX_GAP_MM;
use crate::omap::OmapError;
use crate::ppen_export::{ExportNote, PpenExportError};
use crate::ppen_import::{ASSUMED_SCORE_TIME_LIMIT_MIN, ImportNote, PpenImportError};
use crate::rules::RulesError;
use crate::score::ScoreError;
use crate::sync::SyncError;
use crate::sync::apply::SyncNote;
use crate::transform::TransformError;

/// Program texts for a value, for example an error.
///
/// Defined here and not taken from `freemapper_text::Localize`: this program implements it for
/// `ModelError` and `ProjectError` of the model crate, which the orphan rule forbids for a trait
/// from a third crate.
pub trait Localize {
    /// The text in `lang`. In English it equals `to_string()` for error types.
    fn localize(&self, lang: &Lang) -> String;
}

/// The embedded catalogs: language code and file content. English comes first.
pub static TEXTS: Catalog = Catalog::new(&[
    ("en", include_str!("../i18n/en/courseplan.ftl")),
    ("de", include_str!("../i18n/de/courseplan.ftl")),
]);

/// The languages the program has texts for, English first.
pub fn available() -> Vec<Lang> {
    TEXTS.available()
}

/// The `--lang` value as a language, or the list of available languages when it names none.
pub fn parse_lang_arg(arg: &str) -> Result<Lang, Vec<Lang>> {
    TEXTS.parse_lang_arg(arg)
}

/// Picks the language: `--lang`, else `FREEMAPPER_LANG`, else `LC_ALL`, `LC_MESSAGES`, `LANG`,
/// else English (see `freemapper_text::Catalog::detect_lang`).
pub fn detect_lang(arg: Option<&str>, env: &dyn Fn(&str) -> Option<String>) -> Lang {
    TEXTS.detect_lang(arg, env)
}

/// The text `id` in `lang`, falling back to English, and to the id itself as a last resort.
pub fn text(lang: &Lang, id: &str, args: &[(&str, FluentValue)]) -> String {
    TEXTS.text(lang, id, args)
}

// ---------------------------------------------------------------------------------------------
// Program specific part: the error types of this program.

fn v(value: impl ToString) -> FluentValue<'static> {
    FluentValue::from(value.to_string())
}

/// A word inside a message, such as a course kind. `raw` is the English word used in the error
/// values; a word without catalog entry stays as it is.
fn word(lang: &Lang, prefix: &str, raw: &str) -> String {
    let id = format!("{prefix}-{}", raw.replace(' ', "-"));
    let found = text(lang, &id, &[]);
    if found == id { raw.to_owned() } else { found }
}

/// The reason a punch pattern is refused, as a sentence part.
fn punch_reason(lang: &Lang, reason: &freemapper_courseplan_model::PunchError) -> String {
    use freemapper_courseplan_model::PunchError;
    match reason {
        PunchError::Empty => text(lang, "error-punch-empty", &[]),
        PunchError::TooBig { max } => text(lang, "error-punch-too-big", &[("max", v(max))]),
        PunchError::NotSquare => text(lang, "error-punch-not-square", &[]),
        PunchError::BadCharacter => text(lang, "error-punch-bad-character", &[]),
    }
}

/// The reason an appearance value is refused, as a sentence part.
fn appearance_reason(lang: &Lang, reason: &freemapper_courseplan_model::AppearanceError) -> String {
    use freemapper_courseplan_model::AppearanceError;
    match reason {
        AppearanceError::Ratio { field, value } => text(
            lang,
            "error-appearance-ratio",
            &[
                ("what", v(word(lang, "word-appearance", field))),
                ("value", v(value)),
            ],
        ),
        AppearanceError::Length { field, value } => text(
            lang,
            "error-appearance-length",
            &[
                ("what", v(word(lang, "word-appearance", field))),
                ("value", v(value)),
            ],
        ),
        AppearanceError::Cmyk { value } => {
            text(lang, "error-appearance-cmyk", &[("value", v(value))])
        }
        AppearanceError::Layer { value } => {
            text(lang, "error-appearance-layer", &[("value", v(value))])
        }
        AppearanceError::Font { value } => {
            text(lang, "error-appearance-font", &[("value", v(value))])
        }
    }
}

/// The reason a text of the description sheet is refused, as a sentence part.
fn sheet_reason(lang: &Lang, reason: &freemapper_courseplan_model::SheetTextError) -> String {
    use freemapper_courseplan_model::SheetTextError;
    match reason {
        SheetTextError::Empty => text(lang, "error-sheet-empty", &[]),
        SheetTextError::TooLong { max } => text(lang, "error-sheet-too-long", &[("max", v(max))]),
        SheetTextError::ControlCharacter => text(lang, "error-sheet-control-character", &[]),
    }
}

/// The reason a gap list is refused, as a sentence part.
fn gap_reason(lang: &Lang, reason: &GapError) -> String {
    match reason {
        GapError::Empty => text(lang, "error-gap-empty", &[]),
        GapError::NotFinite => text(lang, "error-gap-not-finite", &[]),
        GapError::OutOfRange => text(lang, "error-gap-out-of-range", &[]),
        GapError::TooMany { limit } => text(lang, "error-gap-too-many", &[("limit", v(limit))]),
        GapError::BeyondLeg { to, length_mm } => text(
            lang,
            "error-gap-beyond-leg",
            &[("to", v(to)), ("length", v(length_mm))],
        ),
    }
}

/// The reason a value of the course data is refused. The model hands over the English sentence of
/// `CourseDataError`; a sentence that is none of the six stays as it is.
fn course_data_reason(lang: &Lang, reason: &str) -> String {
    use freemapper_courseplan_model::{
        CourseDataError, LOAD_MAX, SECONDARY_TITLE_MAX_CHARS, SECONDARY_TITLE_MAX_LINES,
    };
    let known = [
        (
            CourseDataError::TitleTooLong {
                max: SECONDARY_TITLE_MAX_CHARS,
            },
            "error-course-data-title-too-long",
            SECONDARY_TITLE_MAX_CHARS,
        ),
        (
            CourseDataError::TitleControlCharacter,
            "error-course-data-title-control-character",
            0,
        ),
        (
            CourseDataError::TitleTooManyLines {
                max: SECONDARY_TITLE_MAX_LINES,
            },
            "error-course-data-title-too-many-lines",
            SECONDARY_TITLE_MAX_LINES,
        ),
        (
            CourseDataError::LengthOutOfRange,
            "error-course-data-length-out-of-range",
            0,
        ),
        (
            CourseDataError::LoadTooLarge {
                max: LOAD_MAX as usize,
            },
            "error-course-data-load-too-large",
            LOAD_MAX as usize,
        ),
        (
            CourseDataError::FirstNumberOutOfRange,
            "error-course-data-first-number-out-of-range",
            0,
        ),
    ];
    known
        .into_iter()
        .find(|(e, _, _)| e.to_string() == reason)
        .map_or_else(
            || reason.to_owned(),
            |(_, id, max)| text(lang, id, &[("max", v(max))]),
        )
}

/// The reason a partial flagging is refused, worded like [`course_data_reason`].
fn flag_part_reason(lang: &Lang, reason: &str) -> String {
    use freemapper_courseplan_model::FlagPartError;
    [
        (FlagPartError::NoSuchBend, "error-flag-part-no-such-bend"),
        (FlagPartError::WithTaped, "error-flag-part-with-taped"),
    ]
    .into_iter()
    .find(|(e, _)| e.to_string() == reason)
    .map_or_else(|| reason.to_owned(), |(_, id)| text(lang, id, &[]))
}

/// The reason a text special object is refused, as the catalog words it. The model hands over the English
/// sentence of `SpecialTextError`; a sentence that is none of the four stays as it is.
fn special_text_reason(lang: &Lang, reason: &str) -> String {
    use freemapper_courseplan_model::{SpecialTextError, TEXT_MAX_CHARS};
    let known = [
        (SpecialTextError::Blank, "error-special-text-blank"),
        (
            SpecialTextError::TooLong {
                max: TEXT_MAX_CHARS,
            },
            "error-special-text-too-long",
        ),
        (
            SpecialTextError::ControlCharacter,
            "error-special-text-control-character",
        ),
        (
            SpecialTextError::SizeOutOfRange,
            "error-special-text-size-out-of-range",
        ),
    ];
    known
        .into_iter()
        .find(|(e, _)| e.to_string() == reason)
        .map_or_else(
            || reason.to_owned(),
            |(_, id)| text(lang, id, &[("max", v(TEXT_MAX_CHARS))]),
        )
}

impl Localize for ModelError {
    fn localize(&self, lang: &Lang) -> String {
        match self {
            ModelError::DuplicateControl(code) => {
                text(lang, "error-model-duplicate-control", &[("code", v(code))])
            }
            ModelError::DuplicateCourse(name) => {
                text(lang, "error-model-duplicate-course", &[("name", v(name))])
            }
            ModelError::ForkGraphIndex { course, index } => text(
                lang,
                "error-model-fork-graph-index",
                &[("course", v(course)), ("index", v(index))],
            ),
            ModelError::DuplicateClass(name) => {
                text(lang, "error-model-duplicate-class", &[("name", v(name))])
            }
            ModelError::DuplicateSpecialId(id) => {
                text(lang, "error-model-duplicate-special-id", &[("id", v(id))])
            }
            ModelError::UnknownCourseInSpecial { id, course } => text(
                lang,
                "error-model-unknown-course-in-special",
                &[("id", v(id)), ("course", v(course))],
            ),
            ModelError::UnknownControl { course, code } => text(
                lang,
                "error-model-unknown-control",
                &[("course", v(course)), ("code", v(code))],
            ),
            ModelError::UnknownStart { course, id } => text(
                lang,
                "error-model-unknown-start",
                &[("course", v(course)), ("id", v(id))],
            ),
            ModelError::UnknownFinish { course, id } => text(
                lang,
                "error-model-unknown-finish",
                &[("course", v(course)), ("id", v(id))],
            ),
            ModelError::TeamTooSmall { course, team_size } => text(
                lang,
                "error-model-team-too-small",
                &[("course", v(course)), ("team_size", v(team_size))],
            ),
            ModelError::FreeControlIsMandatory { course, code } => text(
                lang,
                "error-model-free-control-is-mandatory",
                &[("course", v(course)), ("code", v(code))],
            ),
            ModelError::BlankName { what, value } => text(
                lang,
                "error-model-blank-name",
                &[
                    ("what", v(word(lang, "word-name", what))),
                    ("value", v(value)),
                ],
            ),
            ModelError::InvalidCharacter { what, point } => text(
                lang,
                "error-model-invalid-character",
                &[
                    ("what", v(word(lang, "word-name", what))),
                    ("point", v(point)),
                ],
            ),
            ModelError::TooLong { what, limit, len } => text(
                lang,
                "error-model-too-long",
                &[
                    ("what", v(word(lang, "word-name", what))),
                    ("limit", v(limit)),
                    ("len", v(len)),
                ],
            ),
            ModelError::BlankNote { rule } => {
                text(lang, "error-model-blank-note", &[("name", v(rule))])
            }
            ModelError::BadDescriptionSetting { what, value } => text(
                lang,
                "error-model-bad-description-setting",
                &[
                    ("what", v(word(lang, "word-name", what))),
                    ("value", v(value)),
                ],
            ),
            ModelError::BadPunch { code, reason } => text(
                lang,
                "error-model-bad-punch",
                &[("code", v(code)), ("reason", v(punch_reason(lang, reason)))],
            ),
            ModelError::BadAppearance(reason) => text(
                lang,
                "error-model-bad-appearance",
                &[("reason", v(appearance_reason(lang, reason)))],
            ),
            ModelError::BadPunchCard { what, value } => text(
                lang,
                "error-model-bad-punch-card",
                &[
                    ("what", v(word(lang, "word-punch-card", what))),
                    ("value", v(value)),
                ],
            ),
            ModelError::DuplicateSymbolText(symbol) => text(
                lang,
                "error-model-duplicate-symbol-text",
                &[("symbol", v(symbol))],
            ),
            ModelError::CodeClashesWithSpecial(code) => text(
                lang,
                "error-model-code-clashes-with-special",
                &[("code", v(code))],
            ),
            ModelError::DuplicateCourseInSpecial { id, course } => text(
                lang,
                "error-model-duplicate-course-in-special",
                &[("id", v(id)), ("course", v(course))],
            ),
            ModelError::BadSpecial { id, reason } => text(
                lang,
                "error-model-bad-special",
                &[
                    ("id", v(id)),
                    ("reason", v(special_text_reason(lang, reason))),
                ],
            ),
            ModelError::TooManyPoints { id, kind, limit } => {
                let kind_id = match *kind {
                    "out-of-bounds area" => "out-of-bounds",
                    other => other,
                };
                text(
                    lang,
                    "error-model-too-many-points",
                    &[
                        ("kind", v(word(lang, "word-special", kind_id))),
                        ("id", v(id)),
                        ("limit", FluentValue::from(*limit)),
                    ],
                )
            }
            ModelError::TooFewPoints { id, kind, needed } => {
                // The words of `special add`, which name the out-of-bounds area without "area".
                let kind_id = match *kind {
                    "out-of-bounds area" => "out-of-bounds",
                    other => other,
                };
                text(
                    lang,
                    "error-model-too-few-points",
                    &[
                        ("kind", v(word(lang, "word-special", kind_id))),
                        ("id", v(id)),
                        ("needed", FluentValue::from(*needed)),
                    ],
                )
            }
            ModelError::LinkToUnknownControl { course, a, b, code } => text(
                lang,
                "error-model-link-to-unknown-control",
                &[
                    ("course", v(course)),
                    ("a", v(a)),
                    ("b", v(b)),
                    ("code", v(code)),
                ],
            ),
            ModelError::LinkToItself { course, code } => text(
                lang,
                "error-model-link-to-itself",
                &[("course", v(course)), ("code", v(code))],
            ),
            ModelError::DuplicateLink { course, a, b } => text(
                lang,
                "error-model-duplicate-link",
                &[("course", v(course)), ("a", v(a)), ("b", v(b))],
            ),
            ModelError::LinkBranches { course, code } => text(
                lang,
                "error-model-link-branches",
                &[("course", v(course)), ("code", v(code))],
            ),
            ModelError::LinkCycle { course, a, b } => text(
                lang,
                "error-model-link-cycle",
                &[("course", v(course)), ("a", v(a)), ("b", v(b))],
            ),
            ModelError::ScoreSettingOutOfRange { what, reason } => text(
                lang,
                "error-model-score-setting-out-of-range",
                &[
                    ("what", v(what)),
                    ("reason", v(word(lang, "word-score-problem", reason))),
                ],
            ),
            ModelError::DateNotADate(date) => {
                text(lang, "error-model-date-not-a-date", &[("date", v(date))])
            }
            ModelError::BadGap {
                course,
                site,
                reason,
            } => text(
                lang,
                "error-model-bad-gap",
                &[
                    ("course", v(course)),
                    ("site", v(site)),
                    ("reason", v(gap_reason(lang, reason))),
                ],
            ),
            ModelError::BadCourseData { course, reason } => text(
                lang,
                "error-model-bad-course-data",
                &[
                    ("course", v(course)),
                    ("reason", v(course_data_reason(lang, reason))),
                ],
            ),
            ModelError::BadExchange { course, code, flip } => text(
                lang,
                "error-model-bad-exchange",
                &[
                    ("course", v(course)),
                    ("code", v(code)),
                    ("flip", v(if *flip { "flip" } else { "mark" })),
                ],
            ),
            ModelError::BadIssueLead { course, code } => text(
                lang,
                "error-model-bad-issue-lead",
                &[("course", v(course)), ("code", v(code))],
            ),
            ModelError::BadIssueAt { code } => {
                text(lang, "error-model-bad-issue-at", &[("code", v(code))])
            }
            ModelError::BadFlagPart {
                course,
                after,
                reason,
            } => text(
                lang,
                "error-model-bad-flag-part",
                &[
                    ("course", v(course)),
                    ("after", v(after)),
                    ("reason", v(flag_part_reason(lang, reason))),
                ],
            ),
            ModelError::UnsupportedFormat(format) => text(
                lang,
                "error-model-unsupported-format",
                &[("format", v(format))],
            ),
            ModelError::UnknownKey { table, key } if table.is_empty() => {
                text(lang, "error-model-unknown-key-top", &[("key", v(key))])
            }
            ModelError::UnknownKey { table, key } => text(
                lang,
                "error-model-unknown-key-in",
                &[("key", v(key)), ("table", v(table))],
            ),
        }
    }
}

impl Localize for ProjectError {
    fn localize(&self, lang: &Lang) -> String {
        match self {
            ProjectError::Read { path, source } => text(
                lang,
                "error-project-read",
                &[("path", v(path.display())), ("source", v(source))],
            ),
            ProjectError::Write { path, source } => text(
                lang,
                "error-project-write",
                &[("path", v(path.display())), ("source", v(source))],
            ),
            ProjectError::ChangedMeanwhile { path } => text(
                lang,
                "error-project-changed",
                &[("path", v(path.display()))],
            ),
            ProjectError::AlreadyExists { path } => text(
                lang,
                "error-project-already-exists",
                &[("path", v(path.display()))],
            ),
            ProjectError::Parse { path, message } => {
                // The model crate builds `message` as "cannot parse <path>: <parser text>" (or
                // "cannot serialise"); the parser text is split off and stays English.
                let shown = path.display().to_string();
                let split = |verb: &str| {
                    message
                        .strip_prefix(&format!("{verb} {shown}: "))
                        .map(str::to_owned)
                };
                let (id, rest) = if let Some(rest) = split("cannot parse") {
                    ("error-project-parse", rest)
                } else if let Some(rest) = split("cannot serialise") {
                    ("error-project-serialise", rest)
                } else {
                    return message.clone();
                };
                text(lang, id, &[("path", v(&shown)), ("message", v(rest))])
            }
            ProjectError::Invalid { path, errors } => {
                let list: String = errors
                    .iter()
                    .map(|e| format!("\n  {}", e.localize(lang)))
                    .collect();
                text(
                    lang,
                    "error-project-invalid",
                    &[("path", v(path.display())), ("list", v(list))],
                )
            }
        }
    }
}

impl Localize for OmapError {
    fn localize(&self, lang: &Lang) -> String {
        /// The text of the binary-format refusal in `omap/read.rs` (copied code, ADR 0017).
        const BINARY_FORMAT_MESSAGE: &str = "This file is in the old binary format of OpenOrienteering Mapper, which this program cannot read. Open it in Mapper and save it again as a current .omap or .xmap file.";
        match self {
            OmapError::Xml(message) => text(lang, "error-omap-xml", &[("message", v(message))]),
            OmapError::MissingElement(name) => {
                text(lang, "error-omap-missing-element", &[("name", v(name))])
            }
            OmapError::Io(source) => text(lang, "error-omap-io", &[("message", v(source))]),
            OmapError::Unsupported(message) if message == BINARY_FORMAT_MESSAGE => {
                text(lang, "error-omap-binary-format", &[])
            }
            OmapError::Unsupported(message) => {
                text(lang, "error-omap-unsupported", &[("message", v(message))])
            }
        }
    }
}

impl Localize for InitError {
    fn localize(&self, lang: &Lang) -> String {
        match self {
            InitError::Map { path, source } => text(
                lang,
                "error-init-map",
                &[
                    ("path", v(path.display())),
                    ("source", v(source.localize(lang))),
                ],
            ),
            InitError::ForestSymbolSetNotSupported { found } => {
                let found = if found.trim().is_empty() {
                    text(lang, "word-symbol-set-unnamed", &[])
                } else {
                    found.clone()
                };
                text(lang, "error-init-forest", &[("found", v(found))])
            }
            InitError::Project(error) => error.localize(lang),
            InitError::Io { path, source } => text(
                lang,
                "error-init-io",
                &[("path", v(path.display())), ("source", v(source))],
            ),
        }
    }
}

impl Localize for CourseError {
    fn localize(&self, lang: &Lang) -> String {
        match self {
            CourseError::NotSupported { course, kind } => text(
                lang,
                "error-course-not-supported",
                &[
                    ("course", v(course)),
                    ("kind", v(word(lang, "word-kind", kind))),
                ],
            ),
            CourseError::UnknownCourse(course) => text(
                lang,
                "error-course-unknown-course",
                &[("course", v(course))],
            ),
            CourseError::UnknownReference { course, id } => text(
                lang,
                "error-course-unknown-reference",
                &[("course", v(course)), ("id", v(id))],
            ),
        }
    }
}

impl Localize for PpenImportError {
    fn localize(&self, lang: &Lang) -> String {
        use freemapper_course::FitError;
        match self {
            PpenImportError::Read(error) => {
                text(lang, "error-import-ppen-invalid", &[("source", v(error))])
            }
            PpenImportError::Fit(FitError::ScaleMismatch { file, map }) => text(
                lang,
                "error-import-ppen-scale-mismatch",
                &[("file", v(file)), ("map", v(map))],
            ),
            PpenImportError::Fit(FitError::MapScaleUnknown { file }) => text(
                lang,
                "error-import-ppen-map-scale-unknown",
                &[("file", v(file))],
            ),
            PpenImportError::Fit(FitError::OutsideMap { inside, total }) => text(
                lang,
                "error-import-ppen-outside-map",
                &[("inside", v(inside)), ("total", v(total))],
            ),
            PpenImportError::Fit(other) => {
                text(lang, "error-import-ppen-fit", &[("source", v(other))])
            }
        }
    }
}

impl Localize for ImportNote {
    fn localize(&self, lang: &Lang) -> String {
        let t = |id: &str, args: &[(&str, FluentValue)]| text(lang, id, args);
        match self {
            ImportNote::UnknownElement(what) => {
                t("import-ppen-note-unknown-element", &[("what", v(what))])
            }
            ImportNote::Skipped { course, why } => t(
                "import-ppen-note-skipped",
                &[
                    ("course", v(course)),
                    ("why", v(word(lang, "word-import-why", why))),
                ],
            ),
            ImportNote::GapsLimited { course, limit } => t(
                "import-ppen-note-gaps-limited",
                &[("course", v(course)), ("limit", v(limit))],
            ),
            ImportNote::UnmappedSymbol {
                control,
                column,
                id,
            } => t(
                "import-ppen-note-unmapped-symbol",
                &[
                    ("control", v(control)),
                    ("column", v(column)),
                    ("id", v(id)),
                ],
            ),
            ImportNote::NumberIntoCircle { control } => t(
                "import-ppen-note-number-into-circle",
                &[("control", v(control))],
            ),
            ImportNote::Fit(note) => {
                use freemapper_course::FitNote;
                match note {
                    FitNote::ScaleUnchecked => t("import-ppen-note-fit-scale-unchecked", &[]),
                    FitNote::OrientationAssumed => {
                        t("import-ppen-note-fit-orientation-assumed", &[])
                    }
                    FitNote::AxisAgainstFormat { .. } => {
                        t("import-ppen-note-fit-axis-against-format", &[])
                    }
                    // `worth_reporting` keeps these out of an import; a text is here for completeness.
                    FitNote::YUpDetected
                    | FitNote::GeorefChecked { .. }
                    | FitNote::GeorefSkipped(_)
                    | FitNote::GeorefCheckOff
                    | FitNote::PlacedByGeoref(_) => t("import-ppen-note-fit-other", &[]),
                }
            }
            ImportNote::CourseValueDropped { course, field } => t(
                "import-ppen-note-course-value-dropped",
                &[
                    ("course", v(course)),
                    ("field", v(word(lang, "word-import-field", field))),
                ],
            ),
            ImportNote::ScoreDetailsAssumed { course } => t(
                "import-ppen-note-score-details-assumed",
                &[
                    ("course", v(course)),
                    ("minutes", v(ASSUMED_SCORE_TIME_LIMIT_MIN.to_string())),
                ],
            ),
            ImportNote::ScorePointsIgnored { course, control } => t(
                "import-ppen-note-score-points-ignored",
                &[("course", v(course)), ("control", v(control))],
            ),
            ImportNote::FlagPartDropped { course, control } => t(
                "import-ppen-note-flag-part-dropped",
                &[
                    ("course", v(course)),
                    (
                        "from",
                        v(if control.is_some() {
                            "control"
                        } else {
                            "start"
                        }),
                    ),
                    ("control", v(control.as_deref().unwrap_or_default())),
                ],
            ),
            ImportNote::MapIssueAsStart { id } => {
                t("import-ppen-note-map-issue-as-start", &[("id", v(id))])
            }
            ImportNote::SpecialWithoutCourse { kind } => t(
                "import-ppen-note-special-without-course",
                &[("kind", v(word(lang, "word-import-special", kind)))],
            ),
            ImportNote::ImageFormatMismatch { format } => {
                t("import-ppen-note-image-format", &[("format", v(format))])
            }
            ImportNote::SpecialWithoutBox { kind } => t(
                "import-ppen-note-special-without-box",
                &[("kind", v(word(lang, "word-import-special", kind)))],
            ),
            ImportNote::SpecialOffMap { kind } => t(
                "import-ppen-note-special-off-map",
                &[("kind", v(word(lang, "word-import-special", kind)))],
            ),
            ImportNote::CourseRenamed { from, to } => t(
                "import-ppen-note-course-renamed",
                &[("from", v(from)), ("to", v(to))],
            ),
            ImportNote::ControlWithoutPosition { control } => t(
                "import-ppen-note-control-without-position",
                &[("control", v(control))],
            ),
            ImportNote::NumberGapClamped { control } => t(
                "import-ppen-note-number-gap-clamped",
                &[("control", v(control)), ("max", v(MAX_GAP_MM))],
            ),
            ImportNote::SpecialCourseAmbiguous { kind, name } => t(
                "import-ppen-note-special-course-ambiguous",
                &[
                    ("kind", v(word(lang, "word-import-special", kind))),
                    ("name", v(name)),
                ],
            ),
            ImportNote::Forked { family, variants } => t(
                "import-ppen-note-forked",
                &[("family", v(family)), ("variants", v(variants.join(", ")))],
            ),
            ImportNote::NotesTruncated => t("import-ppen-note-notes-truncated", &[]),
            ImportNote::SheetTextDropped { owner, what } => t(
                "import-ppen-note-sheet-text-dropped",
                &[
                    ("owner", v(owner)),
                    ("what", v(word(lang, "word-sheet", what))),
                ],
            ),
            ImportNote::DescriptionSettingDropped { what } => t(
                "import-ppen-note-description-setting-dropped",
                &[("what", v(word(lang, "word-description-setting", what)))],
            ),
            ImportNote::PunchPatternDropped { code } => t(
                "import-ppen-note-punch-pattern-dropped",
                &[("code", v(code))],
            ),
            ImportNote::AppearanceValueDropped { what } => t(
                "import-ppen-note-appearance-value-dropped",
                &[("what", v(word(lang, "word-appearance", what)))],
            ),
            ImportNote::PunchCardValueDropped { what } => t(
                "import-ppen-note-punch-card-value-dropped",
                &[("what", v(word(lang, "word-punch-card", what)))],
            ),
        }
    }
}

impl Localize for ExportNote {
    fn localize(&self, lang: &Lang) -> String {
        use freemapper_course::KeptObject;
        let t = |id: &str, args: &[(&str, FluentValue)]| text(lang, id, args);
        match self {
            ExportNote::CourseSkipped { course, kind } => t(
                "export-ppen-note-course-skipped",
                &[
                    ("course", v(course)),
                    ("kind", v(word(lang, "word-kind", kind))),
                ],
            ),
            ExportNote::ScoreDetailsNotStored { course } => t(
                "export-ppen-note-score-details-not-stored",
                &[("course", v(course))],
            ),
            ExportNote::SpecialSkipped { id, why } => t(
                "export-ppen-note-special-skipped",
                &[
                    ("id", v(id)),
                    ("why", v(word(lang, "word-export-why", why))),
                ],
            ),
            ExportNote::TextBoxEstimated { id } => {
                t("export-ppen-note-text-box-estimated", &[("id", v(id))])
            }
            ExportNote::SymbolWithoutPpenId {
                control,
                column,
                id,
            } => t(
                "export-ppen-note-symbol-without-id",
                &[
                    ("control", v(control)),
                    ("column", v(column)),
                    ("id", v(id)),
                ],
            ),
            ExportNote::SymbolNotInStandard {
                control,
                column,
                id,
                standard,
            } => t(
                "export-ppen-note-symbol-not-in-standard",
                &[
                    ("control", v(control)),
                    ("column", v(column)),
                    ("id", v(id)),
                    ("standard", v(standard)),
                ],
            ),
            ExportNote::SymbolWrongColumn {
                control,
                column,
                id,
            } => t(
                "export-ppen-note-symbol-wrong-column",
                &[
                    ("control", v(control)),
                    ("column", v(column)),
                    ("id", v(id)),
                ],
            ),
            ExportNote::SymbolVariantChosen {
                control,
                column,
                id,
                written,
            } => t(
                "export-ppen-note-symbol-variant-chosen",
                &[
                    ("control", v(control)),
                    ("column", v(column)),
                    ("id", v(id)),
                    ("written", v(written)),
                ],
            ),
            ExportNote::SheetTextAdopted { owner, what } => t(
                "export-ppen-note-sheet-text-adopted",
                &[
                    ("owner", v(owner)),
                    ("what", v(word(lang, "word-adopted", what))),
                ],
            ),
            ExportNote::ColumnTextDropped { control } => t(
                "export-ppen-note-column-text-dropped",
                &[("control", v(control))],
            ),
            ExportNote::CodeNotStored { code } => {
                t("export-ppen-note-code-not-stored", &[("code", v(code))])
            }
            ExportNote::FlaggingImplied { course, from, to } => t(
                "export-ppen-note-flagging-implied",
                &[("course", v(course)), ("from", v(from)), ("to", v(to))],
            ),
            ExportNote::PartialFlaggingDropped { course, from, to } => t(
                "export-ppen-note-partial-flagging-dropped",
                &[("course", v(course)), ("from", v(from)), ("to", v(to))],
            ),
            ExportNote::CourseDataAdopted { course, field } => t(
                "export-ppen-note-course-data-adopted",
                &[
                    ("course", v(course)),
                    ("field", v(word(lang, "word-import-field", field))),
                ],
            ),
            ExportNote::DescriptionAdopted { control, field } => t(
                "export-ppen-note-description-adopted",
                &[
                    ("control", v(control)),
                    ("field", v(word(lang, "word-import-field", field))),
                ],
            ),
            ExportNote::DescriptionRemoved { control, field } => t(
                "export-ppen-note-description-removed",
                &[
                    ("control", v(control)),
                    ("field", v(word(lang, "word-import-field", field))),
                ],
            ),
            ExportNote::LegGapsDropped { course, from, to } => t(
                "export-ppen-note-leg-gaps-dropped",
                &[("course", v(course)), ("from", v(from)), ("to", v(to))],
            ),
            ExportNote::MapIssueNotWritten { course, control } => t(
                "export-ppen-note-map-issue-not-written",
                &[("course", v(course)), ("control", v(control))],
            ),
            ExportNote::CircleGapsRemoved { course, control } => t(
                "export-ppen-note-circle-gaps-removed",
                &[("course", v(course)), ("control", v(control))],
            ),
            ExportNote::LegGapsRemoved { course, from, to } => t(
                "export-ppen-note-leg-gaps-removed",
                &[("course", v(course)), ("from", v(from)), ("to", v(to))],
            ),
            ExportNote::LinkedFileNotRead => t("export-ppen-note-linked-file-not-read", &[]),
            ExportNote::Kept(KeptObject::Control { id, code }) => t(
                "export-ppen-kept-control",
                &[("id", v(id)), ("code", v(code))],
            ),
            ExportNote::Kept(KeptObject::Course { id, name }) => t(
                "export-ppen-kept-course",
                &[("id", v(id)), ("name", v(name))],
            ),
            ExportNote::Kept(KeptObject::Special { id, kind }) => t(
                "export-ppen-kept-special",
                &[
                    ("id", v(id)),
                    ("kind", v(word(lang, "word-import-special", kind))),
                ],
            ),
        }
    }
}

impl Localize for SyncNote {
    fn localize(&self, lang: &Lang) -> String {
        let t = |id: &str, args: &[(&str, FluentValue)]| text(lang, id, args);
        match self {
            SyncNote::DeletionKept { control, course } => t(
                "sync-note-deletion-kept",
                &[("control", v(control)), ("course", v(course))],
            ),
            SyncNote::LegChangeDropped { from, to } => t(
                "sync-note-leg-change-dropped",
                &[("from", v(from)), ("to", v(to))],
            ),
            SyncNote::NewNameTaken { from, to } => t(
                "sync-note-new-name-taken",
                &[("from", v(from)), ("to", v(to))],
            ),
            SyncNote::BaseIgnored { why } => t(
                "sync-note-base-ignored",
                &[("why", v(word(lang, "word-sync-why", why)))],
            ),
            SyncNote::FirstSync => t("sync-note-first-sync", &[]),
            SyncNote::BaseRepaired => t("sync-note-base-repaired", &[]),
            SyncNote::NotWritten(note) => {
                t("sync-note-not-written", &[("note", v(note.localize(lang)))])
            }
            SyncNote::NotTaken(note) => note.localize(lang),
            SyncNote::Adoption(note) => note.localize(lang),
        }
    }
}

/// The words of a rendered sync value that a front end translates.
const SYNC_WORDS: [&str; 11] = [
    "deleted",
    "none",
    "empty",
    "yes",
    "no",
    "control",
    "crossing point",
    "map exchange",
    "map issue point",
    "start",
    "finish",
];

/// Whether `raw` is one of the words [`sync_value`] translates. A name that is one is rendered in quotes.
pub fn is_sync_word(raw: &str) -> bool {
    SYNC_WORDS.contains(&raw)
}

/// A value of a sync conflict or change as the user reads it. The values are rendered in English; the
/// whole-value words (`deleted`, the control kinds, `none`, `empty`, `yes`, `no`) are translated, in a value of several
/// parts (`35; control; empty`) each part, any other value (positions, stop lists) is language-neutral and
/// stays.
pub fn sync_value(lang: &Lang, raw: &str) -> String {
    raw.split("; ")
        .map(|part| {
            let prefix = if matches!(part, "deleted" | "none" | "empty" | "yes" | "no") {
                "word-sync-value"
            } else {
                "word-sync-kind"
            };
            word(lang, prefix, part)
        })
        .collect::<Vec<_>>()
        .join("; ")
}

/// The text of a refused or failed sync of the linked file `path`.
pub fn sync_error(e: &SyncError, lang: &Lang, path: &str) -> String {
    let t = |id: &str, args: &[(&str, FluentValue)]| text(lang, id, args);
    match e {
        SyncError::Base(e) => t(
            "error-sync-base",
            &[("path", v(path)), ("source", v(e.localize(lang)))],
        ),
        SyncError::Theirs(e) => t(
            "error-sync-theirs",
            &[("path", v(path)), ("source", v(e.localize(lang)))],
        ),
        SyncError::Export(e) => t(
            "error-sync-export",
            &[
                ("path", v(path)),
                ("source", v(ppen_export_error(e, lang, path))),
            ],
        ),
        SyncError::UnknownVersion(version) => t(
            "error-sync-unknown-version",
            &[("path", v(path)), ("version", v(version))],
        ),
        SyncError::Unmatched(kept) => t(
            "error-sync-unmatched",
            &[
                ("count", v(kept.len())),
                ("path", v(path)),
                (
                    "list",
                    v(kept
                        .iter()
                        .map(|k| ExportNote::Kept(k.clone()).localize(lang))
                        .collect::<Vec<_>>()
                        .join("; ")),
                ),
            ],
        ),
        SyncError::Invalid(errors) => t(
            "error-sync-invalid",
            &[(
                "errors",
                v(errors
                    .iter()
                    .map(|e| e.localize(lang))
                    .collect::<Vec<_>>()
                    .join("; ")),
            )],
        ),
        SyncError::Verify(keys) => t("error-sync-verify", &[("list", v(keys.join(", ")))]),
    }
}

impl Localize for SyncError {
    fn localize(&self, lang: &Lang) -> String {
        sync_error(self, lang, "")
    }
}

/// The text of a failed `.ppen` export to `path`; an unusable base file names it, since one call can
/// write two files.
pub fn ppen_export_error(e: &PpenExportError, lang: &Lang, path: &str) -> String {
    use freemapper_course::PpenWriteError as W;
    let base = |source: String| {
        text(
            lang,
            "error-export-ppen-base",
            &[("path", v(path)), ("source", v(source))],
        )
    };
    match e {
        PpenExportError::Base(e) => base(e.localize(lang)),
        PpenExportError::Write(e) => match e {
            W::Base(e) => base(e.to_string()),
            W::UnknownVersion(version) => text(
                lang,
                "error-export-ppen-unknown-version",
                &[("version", v(version))],
            ),
            W::Unsupported(what) => {
                text(lang, "error-export-ppen-unsupported", &[("what", v(what))])
            }
            W::Invalid(what) => text(lang, "error-export-ppen-invalid", &[("what", v(what))]),
            W::SharedLeg {
                from,
                to,
                first,
                second,
            } => text(
                lang,
                "error-export-ppen-shared-leg",
                &[
                    ("from", v(from)),
                    ("to", v(to)),
                    ("first", v(first)),
                    ("second", v(second)),
                ],
            ),
            W::SharedCircleGaps {
                control,
                scale,
                first,
                second,
            } => text(
                lang,
                "error-export-ppen-shared-circle-gaps",
                &[
                    ("control", v(control)),
                    ("scale", v(scale)),
                    ("first", v(first)),
                    ("second", v(second)),
                ],
            ),
            W::Limit(what) => text(lang, "error-export-ppen-limit", &[("what", v(what))]),
        },
        PpenExportError::CircleGapLimit { limit } => text(
            lang,
            "error-export-ppen-circle-gap-limit",
            &[("limit", v(limit))],
        ),
        PpenExportError::Fork { course, source } => text(
            lang,
            "error-export-ppen-fork",
            &[
                ("course", v(course)),
                ("source", v(variation_error(source, lang))),
            ],
        ),
    }
}

/// The text of a graph of forks and loops that core refused (ADR 0139).
pub fn variation_error(e: &freemapper_course::variation::VariationError, lang: &Lang) -> String {
    use freemapper_course::variation::{
        MAX_BRANCH_LETTERS, MAX_SPLIT_DEPTH, Shape, VariationError as E,
    };
    match e {
        E::TooManyBranches => text(
            lang,
            "error-fork-too-many-branches",
            &[("max", v(MAX_BRANCH_LETTERS))],
        ),
        E::TooDeep => text(lang, "error-fork-too-deep", &[("max", v(MAX_SPLIT_DEPTH))]),
        E::Unverified { shape } => {
            let word = match shape {
                Shape::LoopInLoopBody => "fork-shape-loop-in-loop-body",
                Shape::TwoForksInLoopBody => "fork-shape-two-forks-in-loop-body",
                Shape::SplitInForkInLoopBody => "fork-shape-split-in-fork-in-loop-body",
                Shape::DeepNesting => "fork-shape-deep-nesting",
                Shape::LoopAtEnd => "fork-shape-loop-at-end",
                Shape::LoopAtStart => "fork-shape-loop-at-start",
                _ => "fork-shape-other",
            };
            text(
                lang,
                "error-fork-unverified",
                &[("shape", v(text(lang, word, &[])))],
            )
        }
        E::Score => text(lang, "error-fork-score", &[]),
        E::TooManyStops | E::TooLarge => text(lang, "error-fork-too-large", &[]),
        E::Control { id } => text(lang, "error-fork-control", &[("id", v(id))]),
        _ => text(lang, "error-fork-broken", &[]),
    }
}

fn place_word(lang: &Lang, place: &Place) -> String {
    text(lang, &format!("word-place-{}", place.as_str()), &[])
}

/// "a, b or c" of place kinds.
fn place_list(lang: &Lang, places: &[Place]) -> String {
    let words: Vec<String> = places.iter().map(|p| place_word(lang, p)).collect();
    match words.split_last() {
        Some((last, rest)) if !rest.is_empty() => {
            let or = text(lang, "word-or", &[]);
            format!("{} {or} {last}", rest.join(", "))
        }
        _ => words.concat(),
    }
}

impl Localize for EditError {
    fn localize(&self, lang: &Lang) -> String {
        match self {
            EditError::Invalid(errors) => {
                let list = errors
                    .iter()
                    .map(|e| e.localize(lang))
                    .collect::<Vec<_>>()
                    .join("; ");
                text(lang, "error-edit-invalid", &[("errors", v(list))])
            }
            EditError::NotFound { what, id } => text(
                lang,
                "error-edit-not-found",
                &[("what", v(word(lang, "word-what", what))), ("id", v(id))],
            ),
            EditError::CodeTaken(code) => text(lang, "error-edit-code-taken", &[("code", v(code))]),
            EditError::CodeTakenSwap(code) => {
                text(lang, "error-edit-code-taken-swap", &[("code", v(code))])
            }
            EditError::NotVisited { course, code } => text(
                lang,
                "error-edit-not-visited",
                &[("course", v(course)), ("code", v(code))],
            ),
            EditError::BadCode(code) => text(lang, "error-edit-bad-code", &[("code", v(code))]),
            EditError::IdTaken(id) => text(lang, "error-edit-id-taken", &[("id", v(id))]),
            EditError::NameTaken(name) => text(lang, "error-edit-name-taken", &[("name", v(name))]),
            EditError::OutsideMap { at, min, max } => text(
                lang,
                "error-edit-outside-map",
                &[
                    ("x", v(format!("{:.1}", at.x))),
                    ("y", v(format!("{:.1}", at.y))),
                    ("min_x", v(format!("{:.1}", min.x))),
                    ("min_y", v(format!("{:.1}", min.y))),
                    ("max_x", v(format!("{:.1}", max.x))),
                    ("max_y", v(format!("{:.1}", max.y))),
                ],
            ),
            EditError::InUse { id, courses } => text(
                lang,
                "error-edit-in-use",
                &[("id", v(id)), ("courses", v(courses.join(", ")))],
            ),
            EditError::NotSupported { course } => {
                text(lang, "error-edit-not-supported", &[("course", v(course))])
            }
            EditError::Fork { course, source } => text(
                lang,
                "error-edit-fork",
                &[
                    ("course", v(course)),
                    ("source", v(variation_error(source, lang))),
                ],
            ),
            EditError::ForkTooFewBranches => text(lang, "error-edit-fork-too-few-branches", &[]),
            EditError::ForkEmptyBranch => text(lang, "error-edit-fork-empty-branch", &[]),
            EditError::NotForked { course } => {
                text(lang, "error-edit-not-forked", &[("course", v(course))])
            }
            EditError::NoSuchSplit { course, split } => text(
                lang,
                "error-edit-no-such-split",
                &[("course", v(course)), ("split", v(split))],
            ),
            EditError::NoSuchBranch {
                course,
                split,
                branch,
            } => text(
                lang,
                "error-edit-no-such-branch",
                &[
                    ("course", v(course)),
                    ("split", v(split)),
                    ("branch", v(branch)),
                ],
            ),
            EditError::ForkNested { course } => {
                text(lang, "error-edit-fork-nested", &[("course", v(course))])
            }
            EditError::ForkIssuePoint { course } => text(
                lang,
                "error-edit-fork-issue-point",
                &[("course", v(course))],
            ),
            EditError::MapIssueTwice { course } => {
                text(lang, "error-edit-map-issue-twice", &[("course", v(course))])
            }
            EditError::MapIssueNotAtStart { course } => text(
                lang,
                "error-edit-map-issue-not-at-start",
                &[("course", v(course))],
            ),
            EditError::NoMapIssueBeforeStart { course } => text(
                lang,
                "error-edit-no-map-issue-before-start",
                &[("course", v(course))],
            ),
            EditError::BadStopKind { code } => text(
                lang,
                "error-edit-bad-stop-kind",
                &[
                    ("code", v(code)),
                    ("which", v(if code.is_empty() { "add" } else { "stop" })),
                ],
            ),
            EditError::BadIndex { course, index } => text(
                lang,
                "error-edit-bad-index",
                &[("course", v(course)), ("index", v(index))],
            ),
            EditError::SpecialWouldCoverAllCourses { course, specials } => text(
                lang,
                "error-edit-special-would-cover-all-courses",
                &[
                    ("course", v(course)),
                    ("specials", v(specials.join(", "))),
                    ("count", FluentValue::from(specials.len())),
                ],
            ),
            EditError::StartOrFinishHasNoCourses(id) => text(
                lang,
                "error-edit-start-or-finish-has-no-courses",
                &[("id", v(id))],
            ),
            EditError::NoLayer(id) => text(lang, "error-edit-no-layer", &[("id", v(id))]),
            EditError::OrderOutOfRange { to, count } => text(
                lang,
                "error-edit-order-out-of-range",
                &[
                    ("to", FluentValue::from(*to)),
                    ("count", FluentValue::from(*count)),
                ],
            ),
            EditError::BadSelection => text(lang, "error-edit-bad-selection", &[]),
            EditError::UnknownRule { rule, profile } => text(
                lang,
                "error-edit-unknown-rule",
                &[("name", v(rule)), ("id", v(profile))],
            ),
            EditError::FindingNeedsPlace { rule, places } => text(
                lang,
                "error-edit-finding-needs-place",
                &[("name", v(rule)), ("places", v(place_list(lang, places)))],
            ),
            EditError::FindingHasOnePlace { rule } => text(
                lang,
                "error-edit-finding-has-one-place",
                &[("name", v(rule))],
            ),
            EditError::FindingWrongPlace {
                rule,
                place,
                places,
            } => text(
                lang,
                "error-edit-finding-wrong-place",
                &[
                    ("name", v(rule)),
                    ("place", v(place_word(lang, place))),
                    ("places", v(place_list(lang, places))),
                ],
            ),
            EditError::AcceptedNotFound { rule } => {
                text(lang, "error-edit-accepted-not-found", &[("name", v(rule))])
            }
            EditError::StartWindowZero => text(lang, "error-edit-start-window-zero", &[]),
            EditError::TooManyBends { course, limit } => text(
                lang,
                "error-edit-too-many-bends",
                &[("course", v(course)), ("limit", v(limit))],
            ),
            EditError::BadGap { course, reason } => text(
                lang,
                "error-gap",
                &[
                    ("course", v(course)),
                    ("reason", v(gap_reason(lang, reason))),
                ],
            ),
            EditError::NoCircleGaps { code } => {
                text(lang, "error-no-circle-gaps", &[("code", v(code))])
            }
            EditError::BlankOrganizer => text(lang, "error-edit-blank-organizer", &[]),
            EditError::BlankRuleCategory { class } => text(
                lang,
                "error-edit-blank-rule-category",
                &[("name", v(class))],
            ),
            EditError::BadSymbol { column, id } => text(
                lang,
                "error-edit-bad-symbol",
                &[("column", v(column)), ("id", v(id))],
            ),
            EditError::BadColumnText { control } => {
                text(lang, "error-edit-bad-column-text", &[("code", v(control))])
            }
            EditError::NoDescription { id } => {
                text(lang, "error-edit-no-description", &[("id", v(id))])
            }
            EditError::BadSheetText { what, reason } => text(
                lang,
                "error-edit-bad-sheet-text",
                &[
                    ("what", v(word(lang, "word-sheet", what))),
                    ("reason", v(sheet_reason(lang, reason))),
                ],
            ),
            EditError::PunchNeedsControl { code } => {
                text(lang, "error-edit-punch-needs-control", &[("code", v(code))])
            }
            EditError::BadPunch(reason) => text(
                lang,
                "error-edit-bad-punch",
                &[("reason", v(punch_reason(lang, reason)))],
            ),
            EditError::BadAppearance(reason) => text(
                lang,
                "error-edit-bad-appearance",
                &[("reason", v(appearance_reason(lang, reason)))],
            ),
            EditError::BadAppearanceChoice { what, value } => text(
                lang,
                "error-edit-bad-appearance-choice",
                &[("what", v(what)), ("value", v(value))],
            ),
            EditError::BlendNeedsLayer => text(lang, "error-edit-blend-needs-layer", &[]),
            EditError::LayerNeedsBlend => text(lang, "error-edit-layer-needs-blend", &[]),
            EditError::UnsetAndSet { what } => {
                text(lang, "error-edit-unset-and-set", &[("what", v(what))])
            }
            EditError::PurpleBothWays => text(lang, "error-edit-purple-both-ways", &[]),
            EditError::BadPunchCard { what, value } => text(
                lang,
                "error-edit-bad-punch-card",
                &[
                    ("what", v(word(lang, "word-punch-card", what))),
                    ("value", v(value)),
                ],
            ),
            EditError::MapIssueHasNoText { code } => text(
                lang,
                "error-edit-map-issue-has-no-text",
                &[("code", v(code))],
            ),
            EditError::VisitHasNoOwnText => text(lang, "error-edit-visit-has-no-own-text", &[]),
            EditError::BadDescriptionSetting { what, value } => text(
                lang,
                "error-edit-bad-description-setting",
                &[
                    ("what", v(word(lang, "word-name", what))),
                    ("value", v(value)),
                ],
            ),
            EditError::NoSymbolText { symbol } => {
                text(lang, "error-edit-no-symbol-text", &[("symbol", v(symbol))])
            }
            EditError::NotAText { id } => text(lang, "error-edit-not-a-text", &[("id", v(id))]),
            EditError::ImageFormat => text(lang, "error-edit-image-format", &[]),
            EditError::ImageTooLarge { bytes } => {
                text(lang, "error-edit-image-too-large", &[("bytes", v(bytes))])
            }
            EditError::NotRotatable { id, kind } => text(
                lang,
                "error-edit-not-rotatable",
                &[("id", v(id)), ("kind", v(kind))],
            ),
            EditError::NotStretchable { id, kind } => text(
                lang,
                "error-edit-not-stretchable",
                &[("id", v(id)), ("kind", v(kind))],
            ),
            EditError::WrongKind { id, kind, expected } => text(
                lang,
                "error-edit-wrong-kind",
                &[("id", v(id)), ("kind", v(kind)), ("expected", v(expected))],
            ),
            EditError::FlatBox { id } => text(lang, "error-edit-flat-box", &[("id", v(id))]),
            EditError::NothingToChange => text(lang, "error-edit-nothing-to-change", &[]),
            EditError::MapScaleDiffers { old, new } => text(
                lang,
                "error-edit-map-scale-differs",
                &[("old", v(old)), ("new", v(new))],
            ),
            EditError::OutsideNewMap { id, at, min, max } => text(
                lang,
                "error-edit-outside-new-map",
                &[
                    ("id", v(id)),
                    ("x", v(format!("{:.1}", at.x))),
                    ("y", v(format!("{:.1}", at.y))),
                    ("min_x", v(format!("{:.1}", min.x))),
                    ("min_y", v(format!("{:.1}", min.y))),
                    ("max_x", v(format!("{:.1}", max.x))),
                    ("max_y", v(format!("{:.1}", max.y))),
                ],
            ),
            EditError::NothingToTransform => text(lang, "error-edit-nothing-to-transform", &[]),
            EditError::NoExtent { id } => text(lang, "error-edit-no-extent", &[("id", v(id))]),
            EditError::BadTransform(e) => text(
                lang,
                match e {
                    TransformError::NotFinite => "error-transform-not-finite",
                    TransformError::FactorOutOfRange => "error-transform-factor-out-of-range",
                    TransformError::OutOfRange => "error-transform-out-of-range",
                    TransformError::NoChange => "error-transform-no-change",
                    TransformError::AngleOutOfRange => "error-transform-angle-out-of-range",
                    TransformError::TextSizeOutOfRange => "error-transform-text-size-out-of-range",
                },
                &[],
            ),
            EditError::BadCourseData { course, reason } => text(
                lang,
                "error-course-data",
                &[
                    ("course", v(course)),
                    ("reason", v(course_data_reason(lang, &reason.to_string()))),
                ],
            ),
            EditError::FlagBendOutOfRange {
                course,
                bend,
                bends,
            } => text(
                lang,
                "error-flag-bend-out-of-range",
                &[
                    ("course", v(course)),
                    ("bend", v(bend + 1)),
                    ("bends", v(bends)),
                ],
            ),
            EditError::NotForScoreCourse { course, what } => text(
                lang,
                "error-not-for-score-course",
                &[
                    ("course", v(course)),
                    ("what", v(word(lang, "word-what", what))),
                ],
            ),
            EditError::Rules(e) => e.localize(lang),
            EditError::ScoreCourse { course } => {
                text(lang, "error-edit-score-course", &[("course", v(course))])
            }
            EditError::NotScoreCourse { course } => text(
                lang,
                "error-edit-not-score-course",
                &[("course", v(course))],
            ),
            EditError::ValueDisagreesWithCode {
                code,
                value,
                expected,
            } => text(
                lang,
                "error-edit-value-disagrees",
                &[
                    ("code", v(code)),
                    ("value", v(value)),
                    ("expected", v(expected)),
                ],
            ),
            EditError::CodeCarriesNoValue(code) => text(
                lang,
                "error-edit-code-carries-no-value",
                &[("code", v(code))],
            ),
            EditError::DuplicateScoreControl(code) => text(
                lang,
                "error-edit-duplicate-score-control",
                &[("code", v(code))],
            ),
            EditError::BadTimeLimit => text(lang, "error-edit-bad-time-limit", &[]),
            EditError::ValueMaxBelowControl {
                value_max,
                code,
                value,
            } => text(
                lang,
                "error-edit-value-max-below-control",
                &[
                    ("value_max", v(value_max)),
                    ("code", v(code)),
                    ("value", v(value)),
                ],
            ),
            EditError::Score(e) => e.localize(lang),
        }
    }
}

impl Localize for ScoreError {
    fn localize(&self, lang: &Lang) -> String {
        let t = |id: &str, args: &[(&str, FluentValue<'static>)]| text(lang, id, args);
        match self {
            ScoreError::Unreachable { from, to } => t(
                "error-score-unreachable",
                &[
                    ("from_x", v(from.x)),
                    ("from_y", v(from.y)),
                    ("to_x", v(to.x)),
                    ("to_y", v(to.y)),
                ],
            ),
            ScoreError::StartUnreachable { at } => t(
                "error-score-start-unreachable",
                &[("x", v(at.x)), ("y", v(at.y))],
            ),
            ScoreError::FinishUnreachable { at } => t(
                "error-score-finish-unreachable",
                &[("x", v(at.x)), ("y", v(at.y))],
            ),
            ScoreError::StartFinishTooFar {
                start,
                finish,
                metres,
                limit_m,
            } => t(
                "error-score-start-finish-too-far",
                &[
                    ("start_x", v(start.x)),
                    ("start_y", v(start.y)),
                    ("finish_x", v(finish.x)),
                    ("finish_y", v(finish.y)),
                    ("metres", v(metres.round() as i64)),
                    ("limit", v(*limit_m)),
                ],
            ),
            ScoreError::EndTooCloseToMapEdge {
                kind,
                at,
                metres,
                limit_m,
            } => t(
                "error-score-end-too-close-to-map-edge",
                &[
                    ("kind", v(*kind)),
                    ("x", v(at.x)),
                    ("y", v(at.y)),
                    ("metres", v(metres.round() as i64)),
                    ("limit", v(*limit_m)),
                ],
            ),
            ScoreError::UnknownCourse(name) => {
                t("error-score-unknown-course", &[("course", v(name))])
            }
            ScoreError::NotAScoreCourse(name) => {
                t("error-score-not-a-score-course", &[("course", v(name))])
            }
            ScoreError::UnknownControl(code) => {
                t("error-score-unknown-control", &[("code", v(code))])
            }
            ScoreError::MapEmpty => t("error-score-map-empty", &[]),
            ScoreError::ForestMap => t("error-score-forest", &[]),
            ScoreError::BadRouteSetting { name, value } => t(
                "error-score-bad-route-setting",
                &[("name", v(name)), ("value", v(value))],
            ),
            ScoreError::GridTooLarge { cells, limit } => t(
                "error-score-grid-too-large",
                &[("cells", v(cells)), ("limit", v(limit))],
            ),
            ScoreError::CodeSpaceExhausted { limit } => {
                t("error-score-code-space-exhausted", &[("limit", v(limit))])
            }
            ScoreError::ValueSpaceExhausted { value, limit } => t(
                "error-score-value-space-exhausted",
                &[("value", v(value)), ("limit", v(limit))],
            ),
            ScoreError::BadValue { value, value_max } => t(
                "error-score-bad-value",
                &[("value", v(value)), ("value_max", v(value_max))],
            ),
            ScoreError::PositionsMismatch { values, coords } => t(
                "error-score-positions-mismatch",
                &[("values", v(values)), ("coords", v(coords))],
            ),
            ScoreError::LinkDoesNotFit { a, b } => {
                t("error-score-link-does-not-fit", &[("a", v(a)), ("b", v(b))])
            }
            ScoreError::BadLink { a, b } => t("error-score-bad-link", &[("a", v(a)), ("b", v(b))]),
            ScoreError::LinkEndNotACandidate { link } => {
                t("error-score-link-end-not-candidate", &[("link", v(link))])
            }
            ScoreError::LinksNotAChain { control } => {
                t("error-score-links-not-a-chain", &[("control", v(control))])
            }
            ScoreError::LinkTourNotFound { a, b } => t(
                "error-score-link-tour-not-found",
                &[("a", v(a)), ("b", v(b))],
            ),
        }
    }
}

impl Localize for RulesError {
    fn localize(&self, lang: &Lang) -> String {
        match self {
            RulesError::UnknownProfile { id, available } => text(
                lang,
                "error-rules-unknown-profile",
                &[("id", v(id)), ("list", v(available))],
            ),
            RulesError::NotABase(id) => text(lang, "error-rules-not-a-base", &[("id", v(id))]),
            RulesError::NotAnOverlay(id) => {
                text(lang, "error-rules-not-an-overlay", &[("id", v(id))])
            }
            RulesError::OverlayForAnotherBase {
                overlay,
                extends,
                base,
            } => text(
                lang,
                "error-rules-overlay-for-another-base",
                &[("id", v(overlay)), ("other", v(extends)), ("name", v(base))],
            ),
            RulesError::Malformed { profile, message } => text(
                lang,
                "error-rules-malformed",
                &[("id", v(profile)), ("message", v(message))],
            ),
            RulesError::UnknownKey { profile, rule, key } => text(
                lang,
                "error-rules-unknown-key",
                &[("id", v(profile)), ("name", v(rule)), ("key", v(key))],
            ),
            RulesError::UnknownRule { overlay, rule } => text(
                lang,
                "error-rules-unknown-rule",
                &[("id", v(overlay)), ("name", v(rule))],
            ),
            RulesError::Ambiguous { key, value, rules } => text(
                lang,
                "error-rules-ambiguous",
                &[
                    ("key", v(key)),
                    ("value", v(value)),
                    ("list", v(rules.join(", "))),
                ],
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sync::decide::KindWord;
    use freemapper_courseplan_model::{ControlCode, MapPoint};
    use freemapper_courseplan_model::{CourseDataError, FlagPartError};
    use std::collections::BTreeSet;
    use std::path::PathBuf;

    fn de() -> Lang {
        parse_lang_arg("de").unwrap()
    }

    /// Sample values for every variable the catalogs use.
    fn sample_args() -> Vec<(&'static str, FluentValue<'static>)> {
        [
            "owner",
            "language",
            "found",
            "load",
            "measured",
            "first",
            "clear",
            "new",
            "old",
            "released",
            "notes",
            "size",
            "bytes",
            "dx",
            "position",
            "dy",
            "fx",
            "fy",
            "mode",
            "page",
            "platform",
            "needed",
            "field",
            "from",
            "after",
            "current",
            "text",
            "code",
            "name",
            "id",
            "good",
            "default",
            "very_good",
            "mix_hard",
            "good_band",
            "very_good_band",
            "seed",
            "value_max",
            "cells",
            "link",
            "values",
            "coords",
            "from_x",
            "from_y",
            "to_x",
            "to_y",
            "error",
            "excess",
            "expected",
            "high",
            "highest",
            "hull",
            "low",
            "missing",
            "penalty",
            "tolerance",
            "variation",
            "wanted",
            "a",
            "b",
            "course",
            "team_size",
            "date",
            "format",
            "key",
            "table",
            "path",
            "source",
            "message",
            "list",
            "kind",
            "errors",
            "what",
            "len",
            "limit",
            "version",
            "x",
            "y",
            "min_x",
            "min_y",
            "max_x",
            "max_y",
            "courses",
            "index",
            "value",
            "count",
            "total",
            "individual",
            "team",
            "relay",
            "score",
            "available",
            "arg",
            "args",
            "other",
            "columns",
            "direction",
            "gap",
            "codes",
            "bends",
            "bend",
            "taped",
            "km",
            "controls",
            "climb",
            "line",
            "column",
            "needed",
            "max",
            "shape",
            "split",
            "branch",
            "variations",
            "splits",
            "specials",
            "values",
            "crossings",
            "discipline",
            "scale",
            "warnings",
            "hints",
            "accepted",
            "skipped",
            "note",
            "rule",
            "location",
            "reason",
            "doc",
            "section",
            "port",
            "first",
            "first_kind",
            "second",
            "second_kind",
            "first_symbol",
            "second_symbol",
            "metres",
            "limit",
            "stop",
            "stop_kind",
            "place",
            "places",
            "legs",
            "leg",
            "overlay",
            "unmatched",
            "minutes",
            "degrees",
            "min_length",
            "min",
            "max",
            "symbol",
            "start",
            "shared",
            "classes",
            "category",
            "categories",
            "percent",
            "reference",
            "rows",
            "easy",
            "hard",
            "actual",
            "length",
            "climb",
            "target",
            "file",
            "map",
            "inside",
            "total",
            "what",
            "why",
            "note",
            "from",
            "to",
            "title",
            "family",
            "variants",
            "name",
            "id",
            "column",
            "text",
            "controls",
            "courses",
            "course",
            "control",
            "point",
            "kind",
            "path",
            "source",
            "standard",
            "written",
            "ours",
            "theirs",
            "both",
            "side",
            "base",
            "base_scale",
            "points",
            "all",
            "at",
            "choice",
            "difficulty",
            "effort",
            "miss",
            "distance",
            "gap",
            "value1_min",
            "min_gap",
            "reach",
            "high_gap",
            "bound",
            "finish",
            "dead_end",
            "start_finish",
            "map_margin",
            "start_x",
            "start_y",
            "finish_x",
            "finish_y",
            "dir",
            "exit",
            "scales",
            "needed",
            "found",
            "site",
            "reason",
            "to",
            "there",
            "back",
            "flip",
            "which",
            "action",
            "place",
        ]
        .iter()
        .map(|n| (*n, v("sample")))
        .collect()
    }

    #[test]
    fn sync_values_and_notes_speak_german() {
        let de = de();
        assert_eq!(sync_value(&de, "deleted"), "gelöscht");
        assert_eq!(
            sync_value(&de, "35; control; -1.2, 3 mm; empty"),
            "35; Posten; -1.2, 3 mm; leer"
        );
        // A name that reads like a word is quoted by the renderer and stays.
        assert_eq!(sync_value(&de, "\"none\""), "\"none\"");
        assert_eq!(sync_value(&de, "crossing point"), "Querungsstelle");
        assert_eq!(sync_value(&de, "yes"), "ja");
        assert_eq!(sync_value(&de, "no"), "nein");
        assert_eq!(sync_value(&de, "-1.200, 12.400 mm"), "-1.200, 12.400 mm");
        let en = Lang::english();
        assert_eq!(sync_value(&en, "finish"), "finish");
        for note in [
            SyncNote::BaseRepaired,
            SyncNote::FirstSync,
            SyncNote::BaseIgnored { why: "hash" },
            SyncNote::DeletionKept {
                control: s("36"),
                course: s("A"),
            },
        ] {
            for lang in available() {
                let out = note.localize(&lang);
                assert!(!out.is_empty() && !out.starts_with("sync-"), "{out}");
            }
        }
        assert!(
            SyncNote::BaseIgnored { why: "hash" }
                .localize(&de)
                .contains("Hashwert")
        );
    }

    #[test]
    fn catalogs_have_no_problems() {
        let problems = TEXTS.problems(&sample_args());
        assert!(problems.is_empty(), "{problems:#?}");
    }

    fn ids_in_source(source: &str) -> BTreeSet<String> {
        let mut ids =
            freemapper_text::ids_in_source(source, &["error-", "cli-", "word-", "mcp-", "check-"]);
        for excluded in [
            "word-kind",
            "word-what",
            "word-name",
            "word-special",
            "word-score-problem",
            "word-import-why",
            "word-import-field",
            "word-import-special",
            "word-export-why",
            "word-sync-why",
            "word-sync-value",
            "word-sync-kind",
            "word-sheet",
            "word-punch-card",
            "word-appearance",
            "word-adopted",
            "word-description-setting",
        ] {
            ids.remove(excluded);
        }
        ids
    }

    /// Every non-test source file directly under `src/check/`; the guard test below fails when a
    /// new module is missing here, so its message ids are scanned.
    const CHECK_SOURCES: [(&str, &str); 18] = [
        ("mod.rs", include_str!("check/mod.rs")),
        ("audit.rs", include_str!("check/audit.rs")),
        ("codes.rs", include_str!("check/codes.rs")),
        ("context.rs", include_str!("check/context.rs")),
        ("distance.rs", include_str!("check/distance.rs")),
        ("forbidden.rs", include_str!("check/forbidden.rs")),
        ("forest_tests.rs", include_str!("check/forest_tests.rs")),
        ("geometry.rs", include_str!("check/geometry.rs")),
        ("inside.rs", include_str!("check/inside.rs")),
        ("legs.rs", include_str!("check/legs.rs")),
        ("numbers.rs", include_str!("check/numbers.rs")),
        ("practical.rs", include_str!("check/practical.rs")),
        ("score.rs", include_str!("check/score.rs")),
        ("start.rs", include_str!("check/start.rs")),
        ("stops.rs", include_str!("check/stops.rs")),
        ("tables.rs", include_str!("check/tables.rs")),
        ("tests.rs", include_str!("check/tests.rs")),
        ("testing.rs", include_str!("check/testing.rs")),
    ];

    #[test]
    fn every_check_module_is_scanned_for_message_ids() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/check");
        let mut missing = Vec::new();
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_some_and(|e| e == "rs") {
                let name = path.file_name().unwrap().to_str().unwrap().to_owned();
                if !CHECK_SOURCES.iter().any(|(n, _)| *n == name) {
                    missing.push(name);
                }
            }
        }
        assert!(
            missing.is_empty(),
            "add to CHECK_SOURCES in text.rs: {missing:?}"
        );
    }

    #[test]
    fn list_and_table_check_texts_render_in_every_language() {
        let n = |x: f64| FluentValue::from(x);
        let row = |lang: &Lang| {
            text(
                lang,
                "check-nor-lkm-row",
                &[
                    ("categories", v("H-12")),
                    ("target", n(3.9)),
                    ("min", n(3.7)),
                    ("max", n(4.1)),
                ],
            )
        };
        let en = row(&parse_lang_arg("en").unwrap());
        assert!(
            en.contains("H-12") && en.contains("3.9") && en.contains("4.1"),
            "{en}"
        );
        let de = row(&parse_lang_arg("de").unwrap());
        assert!(de.contains("H-12") && de.contains("Ziel-Lkm"), "{de}");
        for lang in available() {
            let empty = text(
                &lang,
                "check-skip-length-reference-empty",
                &[("course", v("HE"))],
            );
            assert!(empty.contains("HE") && empty.contains('0'), "{empty}");
            let unknown = text(
                &lang,
                "check-skip-category-not-in-table",
                &[("categories", v("D-99"))],
            );
            assert!(unknown.contains("D-99"), "{unknown}");
        }
    }

    #[test]
    fn ids_used_in_code_exist() {
        let mut ids = ids_in_source(include_str!("text.rs"));
        for (_, source) in CHECK_SOURCES {
            ids.extend(ids_in_source(source));
        }
        assert!(
            ids.contains("check-skip-print-scale"),
            "the scanner sees the check module"
        );
        assert!(ids.len() > 30, "scanner found only {}", ids.len());
        for kind in ["individual", "team", "relay", "score"] {
            ids.insert(format!("word-kind-{kind}"));
        }
        for what in [
            "control",
            "course",
            "special-object",
            "class",
            "control-or-special-object",
        ] {
            ids.insert(format!("word-what-{what}"));
        }
        for what in [
            "control-code",
            "special-object-id",
            "course-name",
            "class-name",
            "organizer",
            "description-standard",
        ] {
            ids.insert(format!("word-name-{what}"));
        }
        for problem in [
            "must-be-1-to-9",
            "must-be-more-than-0",
            "low-is-above-high",
            "must-not-exceed-100",
            "must-be-below-the-good-pace",
            "must-be-0-to-10",
            "must-not-start-below-the-good-band",
        ] {
            ids.insert(format!("word-score-problem-{problem}"));
        }
        for place in Place::ALL {
            ids.insert(format!("word-place-{}", place.as_str()));
        }
        for kind in [
            "marked-route",
            "forbidden-route",
            "out-of-bounds",
            "dangerous-area",
        ] {
            ids.insert(format!("word-special-{kind}"));
        }
        for why in [
            "variations",
            "alternative-controls",
            "score-course",
            "no-start",
            "no-finish",
            "start-or-finish-inside-the-course",
            "no-name",
        ] {
            ids.insert(format!("word-import-why-{why}"));
        }
        for why in [
            "marked-route",
            "forbidden-route-with-several-points",
            "no-course-left",
        ] {
            ids.insert(format!("word-export-why-{why}"));
        }
        for kind in [
            "out-of-bounds",
            "dangerous-area",
            "forbidden-route",
            "boundary",
            "marked-route",
            "first-aid",
            "water",
            "text",
            "line",
            "white-out",
            "rectangle",
            "ellipse",
        ] {
            ids.insert(format!("word-import-special-{kind}"));
        }
        for field in [
            "secondary-title",
            "length",
            "load",
            "first-control-number",
            "hide-from-reports",
            "partial-flagging",
            "circle-gaps",
            "leg-gaps",
        ] {
            ids.insert(format!("word-import-field-{field}"));
        }
        for what in ["text", "line-before", "line-after", "symbol-text"] {
            ids.insert(format!("word-sheet-{what}"));
        }
        for what in [
            "text",
            "line-before",
            "line-after",
            "standard",
            "language",
            "symbol-text",
            "punch-pattern",
            "punch-card",
            "appearance",
        ] {
            ids.insert(format!("word-adopted-{what}"));
        }
        for what in ["rows", "columns"] {
            ids.insert(format!("word-punch-card-{what}"));
        }
        for what in [
            "circle_size_ratio",
            "line_width_ratio",
            "number_size_ratio",
            "center_dot_mm",
            "number_outline_mm",
            "auto_leg_gap_mm",
            "number_font",
            "purple_cmyk",
        ] {
            ids.insert(format!("word-appearance-{what}"));
        }
        for what in ["language", "symbol"] {
            ids.insert(format!("word-description-setting-{what}"));
        }
        for why in ["missing", "other-link", "hash"] {
            ids.insert(format!("word-sync-why-{why}"));
        }
        for value in ["deleted", "none", "empty", "yes", "no"] {
            ids.insert(format!("word-sync-value-{value}"));
        }
        for kind in [
            KindWord::Control,
            KindWord::CrossingPoint,
            KindWord::MapExchange,
            KindWord::MapIssue,
            KindWord::Start,
            KindWord::Finish,
        ] {
            ids.insert(format!(
                "word-sync-kind-{}",
                kind.as_str().replace(' ', "-")
            ));
        }
        let args = sample_args();
        for lang in available() {
            for id in &ids {
                let out = text(&lang, id, &args);
                assert_ne!(&out, id, "{}: {id} is missing", lang.code());
                assert!(
                    !out.contains(['\u{2068}', '\u{2069}']),
                    "{}/{id} has isolation marks",
                    lang.code()
                );
            }
        }
        let english = TEXTS.message_ids("en");
        for id in &ids {
            assert!(english.contains(id), "{id} not in the English file");
        }
    }

    fn code(s: &str) -> ControlCode {
        ControlCode(s.to_owned())
    }

    fn s(x: &str) -> String {
        x.to_owned()
    }

    fn bad_course_data(reason: CourseDataError) -> ModelError {
        ModelError::BadCourseData {
            course: s("A"),
            reason: reason.to_string(),
        }
    }

    fn bad_flag_part(reason: FlagPartError) -> ModelError {
        ModelError::BadFlagPart {
            course: s("A"),
            after: 1,
            reason: reason.to_string(),
        }
    }

    /// A reason left in English would still pass `check`, because the sentence around it is German.
    #[test]
    fn course_data_and_flag_part_reasons_speak_german() {
        let mut seen = BTreeSet::new();
        for e in model_errors() {
            if let ModelError::BadCourseData { reason, .. }
            | ModelError::BadFlagPart { reason, .. } = &e
            {
                let german = e.localize(&de());
                assert!(!german.contains(reason.as_str()), "{german}");
                seen.insert(german);
            }
        }
        assert_eq!(seen.len(), 8, "{seen:#?}");
    }

    fn model_errors() -> Vec<ModelError> {
        vec![
            ModelError::DuplicateControl(code("31")),
            ModelError::DuplicateCourse(s("A")),
            ModelError::DuplicateClass(s("H21")),
            ModelError::DuplicateSpecialId(s("w1")),
            ModelError::UnknownCourseInSpecial {
                id: s("w1"),
                course: s("A"),
            },
            ModelError::UnknownControl {
                course: s("A"),
                code: code("31"),
            },
            ModelError::UnknownStart {
                course: s("A"),
                id: s("s1"),
            },
            ModelError::UnknownFinish {
                course: s("A"),
                id: s("f1"),
            },
            ModelError::TeamTooSmall {
                course: s("A"),
                team_size: 1,
            },
            ModelError::FreeControlIsMandatory {
                course: s("A"),
                code: code("31"),
            },
            ModelError::BlankName {
                what: "control code",
                value: s(" 31"),
            },
            ModelError::InvalidCharacter {
                what: "control code",
                point: s("U+202E"),
            },
            ModelError::TooLong {
                what: "course name",
                limit: 200,
                len: 201,
            },
            ModelError::BlankNote { rule: s("r") },
            ModelError::BadDescriptionSetting {
                what: "description language",
                value: s("d e"),
            },
            ModelError::DuplicateSymbolText(s("6.2")),
            ModelError::BadIssueAt { code: s("ISSUE1") },
            ModelError::BadPunch {
                code: s("31"),
                reason: freemapper_courseplan_model::PunchError::NotSquare,
            },
            ModelError::BadPunchCard {
                what: "rows",
                value: 17,
            },
            ModelError::BadAppearance(freemapper_courseplan_model::AppearanceError::Ratio {
                field: "circle_size_ratio",
                value: 11.0,
            }),
            ModelError::BadAppearance(freemapper_courseplan_model::AppearanceError::Length {
                field: "center_dot_mm",
                value: 21.0,
            }),
            ModelError::BadAppearance(freemapper_courseplan_model::AppearanceError::Cmyk {
                value: 1.5,
            }),
            ModelError::BadAppearance(freemapper_courseplan_model::AppearanceError::Layer {
                value: 1001,
            }),
            ModelError::BadAppearance(freemapper_courseplan_model::AppearanceError::Font {
                value: s("Comic"),
            }),
            ModelError::CodeClashesWithSpecial(code("S1")),
            ModelError::DuplicateCourseInSpecial {
                id: s("w1"),
                course: s("A"),
            },
            ModelError::TooFewPoints {
                id: s("o1"),
                kind: "out-of-bounds area",
                needed: 3,
            },
            ModelError::TooFewPoints {
                id: s("b1"),
                kind: "boundary",
                needed: 2,
            },
            ModelError::TooFewPoints {
                id: s("w1"),
                kind: "white-out",
                needed: 3,
            },
            ModelError::BadSpecial {
                id: s("t1"),
                reason: freemapper_courseplan_model::SpecialTextError::Blank.to_string(),
            },
            ModelError::BadSpecial {
                id: s("t1"),
                reason: freemapper_courseplan_model::SpecialTextError::TooLong { max: 200 }
                    .to_string(),
            },
            ModelError::BadSpecial {
                id: s("t1"),
                reason: freemapper_courseplan_model::SpecialTextError::ControlCharacter.to_string(),
            },
            ModelError::BadSpecial {
                id: s("t1"),
                reason: freemapper_courseplan_model::SpecialTextError::SizeOutOfRange.to_string(),
            },
            ModelError::TooFewPoints {
                id: s("r1"),
                kind: "forbidden route",
                needed: 1,
            },
            ModelError::DateNotADate(s("2026-13-45")),
            ModelError::BadGap {
                course: s("A"),
                site: s("31"),
                reason: GapError::Empty,
            },
            ModelError::BadGap {
                course: s("A"),
                site: s("31"),
                reason: GapError::TooMany { limit: 64 },
            },
            ModelError::BadGap {
                course: s("A"),
                site: s("31"),
                reason: GapError::BeyondLeg {
                    to: 12.5,
                    length_mm: 12.0,
                },
            },
            bad_course_data(CourseDataError::TitleTooLong { max: 200 }),
            bad_course_data(CourseDataError::TitleControlCharacter),
            bad_course_data(CourseDataError::TitleTooManyLines { max: 4 }),
            bad_course_data(CourseDataError::LengthOutOfRange),
            bad_course_data(CourseDataError::LoadTooLarge { max: 100_000 }),
            bad_course_data(CourseDataError::FirstNumberOutOfRange),
            bad_flag_part(FlagPartError::NoSuchBend),
            bad_flag_part(FlagPartError::WithTaped),
            ModelError::UnsupportedFormat(7),
            ModelError::UnknownKey {
                table: s(""),
                key: s("colour"),
            },
            ModelError::UnknownKey {
                table: s("courses[0]"),
                key: s("colour"),
            },
        ]
    }

    /// Checks one value: German is not empty and differs, English equals `Display`.
    fn check<E: Localize + std::fmt::Display + std::fmt::Debug>(e: &E) {
        let en = e.localize(&Lang::english());
        assert_eq!(en, e.to_string(), "{e:?}");
        let german = e.localize(&de());
        assert!(!german.is_empty(), "{e:?}");
        assert_ne!(german, en, "{e:?}");
    }

    #[test]
    fn every_error_has_both_languages() {
        let path = || PathBuf::from("ev/x.toml");
        let io = || std::io::Error::other("disk on fire");
        for e in model_errors() {
            check(&e);
        }
        let project = vec![
            ProjectError::Read {
                path: path(),
                source: io(),
            },
            ProjectError::Write {
                path: path(),
                source: io(),
            },
            ProjectError::AlreadyExists { path: path() },
            ProjectError::ChangedMeanwhile { path: path() },
            ProjectError::Parse {
                path: path(),
                message: "cannot parse ev/x.toml: TOML parse error at line 3".into(),
            },
            ProjectError::Parse {
                path: path(),
                message: "cannot serialise ev/x.toml: unsupported value".into(),
            },
            ProjectError::Invalid {
                path: path(),
                errors: model_errors(),
            },
        ];
        for e in &project {
            check(e);
        }
        let omap = || {
            vec![
                OmapError::Xml("unexpected end".into()),
                OmapError::MissingElement("map"),
                OmapError::Io(io()),
                OmapError::Unsupported("This file is in the old binary format of OpenOrienteering Mapper, which this program cannot read. Open it in Mapper and save it again as a current .omap or .xmap file.".into()),
            ]
        };
        for e in omap() {
            check(&e);
        }
        // A free-form Unsupported text is passed through in both languages.
        let other = OmapError::Unsupported("something else".into());
        assert_eq!(other.localize(&de()), other.to_string());
        for source in omap() {
            check(&InitError::Map {
                path: path(),
                source,
            });
        }
        check(&InitError::ForestSymbolSetNotSupported {
            found: "ISOM2000".into(),
        });
        let unnamed = InitError::ForestSymbolSetNotSupported {
            found: String::new(),
        };
        assert!(unnamed.localize(&de()).contains("(ohne Namen)"));
        assert!(unnamed.localize(&Lang::english()).contains("(no name)"));
        check(&InitError::Project(ProjectError::AlreadyExists {
            path: path(),
        }));
        check(&InitError::Io {
            path: path(),
            source: io(),
        });
        for e in [
            CourseError::NotSupported {
                course: s("T"),
                kind: "team",
            },
            CourseError::NotSupported {
                course: s("T"),
                kind: "relay",
            },
            CourseError::UnknownCourse(s("T")),
            CourseError::UnknownReference {
                course: s("T"),
                id: s("31"),
            },
        ] {
            check(&e);
        }
        let at = MapPoint { x: 1.25, y: -3.0 };
        let min = MapPoint { x: 0.0, y: 0.0 };
        let max = MapPoint { x: 100.0, y: 80.5 };
        let mut edits = vec![
            EditError::Invalid(model_errors()),
            EditError::CodeTaken(code("31")),
            EditError::CodeTakenSwap(code("31")),
            EditError::BadCode(code("3 1")),
            EditError::NotVisited {
                course: s("A"),
                code: code("31"),
            },
            EditError::IdTaken(s("w1")),
            EditError::NameTaken(s("A")),
            EditError::OutsideMap { at, min, max },
            EditError::InUse {
                id: s("31"),
                courses: vec![s("A"), s("B")],
            },
            EditError::NotSupported { course: s("T") },
            EditError::ScoreCourse { course: s("S") },
            EditError::NotScoreCourse { course: s("A") },
            EditError::ValueDisagreesWithCode {
                code: code("33"),
                value: 5,
                expected: 3,
            },
            EditError::CodeCarriesNoValue(code("A1")),
            EditError::DuplicateScoreControl(code("31")),
            EditError::BadTimeLimit,
            EditError::ValueMaxBelowControl {
                value_max: 3,
                code: code("35"),
                value: 5,
            },
            EditError::Score(ScoreError::BadValue {
                value: 7,
                value_max: 5,
            }),
            EditError::BadIndex {
                course: s("A"),
                index: 9,
            },
            EditError::SpecialWouldCoverAllCourses {
                course: s("A"),
                specials: vec![s("W1")],
            },
            EditError::SpecialWouldCoverAllCourses {
                course: s("A"),
                specials: vec![s("W1"), s("M2")],
            },
            EditError::StartOrFinishHasNoCourses(s("S1")),
            EditError::NoLayer(s("S1")),
            EditError::OrderOutOfRange { to: 9, count: 3 },
            EditError::BadSelection,
            EditError::MapIssueTwice { course: s("A") },
            EditError::Fork {
                course: s("A"),
                source: freemapper_course::variation::VariationError::TooDeep,
            },
            EditError::ForkTooFewBranches,
            EditError::ForkEmptyBranch,
            EditError::NotForked { course: s("A") },
            EditError::NoSuchSplit {
                course: s("A"),
                split: 3,
            },
            EditError::NoSuchBranch {
                course: s("A"),
                split: 1,
                branch: 4,
            },
            EditError::ForkNested { course: s("A") },
            EditError::ForkIssuePoint { course: s("A") },
            EditError::MapIssueNotAtStart { course: s("A") },
            EditError::NoMapIssueBeforeStart { course: s("A") },
            EditError::UnknownRule {
                rule: s("wkb2026.no.such"),
                profile: s("wkb-2026 + nor-bb-2021"),
            },
            EditError::FindingNeedsPlace {
                rule: s("wkb2026.distance.min"),
                places: vec![Place::Controls],
            },
            EditError::FindingHasOnePlace {
                rule: s("wkb2026.distance.min"),
            },
            EditError::FindingWrongPlace {
                rule: s("wkb2026.distance.min"),
                place: Place::Course,
                places: vec![Place::Controls],
            },
            EditError::AcceptedNotFound {
                rule: s("wkb2026.distance.min"),
            },
            EditError::StartWindowZero,
            EditError::TooManyBends {
                course: s("A"),
                limit: 200,
            },
            EditError::BlankOrganizer,
            EditError::BadGap {
                course: s("A"),
                reason: GapError::Empty,
            },
            EditError::NoCircleGaps { code: s("31") },
            EditError::BlankRuleCategory { class: s("H21") },
            EditError::BadSymbol {
                column: 'D',
                id: s("12.1N"),
            },
            EditError::BadColumnText {
                control: ControlCode(s("31")),
            },
            EditError::NoDescription { id: s("M1") },
            EditError::BadSheetText {
                what: "line before",
                reason: freemapper_courseplan_model::SheetTextError::TooLong { max: 200 },
            },
            EditError::VisitHasNoOwnText,
            EditError::MapIssueHasNoText { code: s("ISSUE1") },
            EditError::PunchNeedsControl { code: s("X1") },
            EditError::BadPunch(freemapper_courseplan_model::PunchError::NotSquare),
            EditError::BadPunch(freemapper_courseplan_model::PunchError::Empty),
            EditError::BadPunch(freemapper_courseplan_model::PunchError::TooBig { max: 32 }),
            EditError::BadPunch(freemapper_courseplan_model::PunchError::BadCharacter),
            EditError::BadPunchCard {
                what: "rows",
                value: 0,
            },
            EditError::BadAppearance(freemapper_courseplan_model::AppearanceError::Font {
                value: s("Comic"),
            }),
            EditError::UnsetAndSet { what: "blend" },
            EditError::BadDescriptionSetting {
                what: "description language",
                value: s("d e"),
            },
            EditError::NoSymbolText { symbol: s("6.2") },
            EditError::NotAText { id: s("B1") },
            EditError::ImageFormat,
            EditError::ImageTooLarge { bytes: 7_000_000 },
            EditError::NotRotatable {
                id: s("IMAGE1"),
                kind: "image",
            },
            EditError::NotStretchable {
                id: s("REGMARK1"),
                kind: "registration_mark",
            },
            EditError::WrongKind {
                id: s("B1"),
                kind: "text",
                expected: "line, rectangle or ellipse",
            },
            EditError::FlatBox {
                id: s("DESCRIPTIONS1"),
            },
            EditError::NoExtent { id: s("S1") },
            EditError::NothingToTransform,
            EditError::MapScaleDiffers {
                old: 10000,
                new: 15000,
            },
            EditError::OutsideNewMap {
                id: s("31"),
                at: MapPoint { x: 1.0, y: 2.0 },
                min: MapPoint { x: 3.0, y: 4.0 },
                max: MapPoint { x: 5.0, y: 6.0 },
            },
            EditError::BadTransform(TransformError::NotFinite),
            EditError::BadTransform(TransformError::FactorOutOfRange),
            EditError::BadTransform(TransformError::OutOfRange),
            EditError::BadTransform(TransformError::NoChange),
            EditError::BadTransform(TransformError::AngleOutOfRange),
            EditError::BadTransform(TransformError::TextSizeOutOfRange),
            EditError::NothingToChange,
            EditError::BadCourseData {
                course: s("A"),
                reason: CourseDataError::LengthOutOfRange,
            },
            EditError::FlagBendOutOfRange {
                course: s("A"),
                bend: 1,
                bends: 1,
            },
            EditError::NotForScoreCourse {
                course: s("Sc"),
                what: "length override",
            },
            EditError::NotForScoreCourse {
                course: s("Sc"),
                what: "first control number",
            },
            EditError::Rules(RulesError::NotABase(s("nor-bb-2021"))),
        ];
        let p = |x, y| MapPoint { x, y };
        for e in [
            ScoreError::Unreachable {
                from: p(1.25, -3.0),
                to: p(0.0, 7.5),
            },
            ScoreError::StartUnreachable { at: p(1.25, -3.0) },
            ScoreError::StartFinishTooFar {
                start: p(1.0, 2.0),
                finish: p(200.0, 90.0),
                metres: 812.4,
                limit_m: 400,
            },
            ScoreError::EndTooCloseToMapEdge {
                kind: "finish",
                at: p(5.0, 6.5),
                metres: 12.0,
                limit_m: 50,
            },
            ScoreError::FinishUnreachable { at: p(100.0, 80.5) },
            ScoreError::MapEmpty,
            ScoreError::ForestMap,
            ScoreError::BadRouteSetting {
                name: "overlap",
                value: 1.5,
            },
            ScoreError::GridTooLarge {
                cells: 9_000_000,
                limit: 4_000_000,
            },
            ScoreError::CodeSpaceExhausted { limit: 35 },
            ScoreError::ValueSpaceExhausted { value: 3, limit: 7 },
            ScoreError::BadValue {
                value: 7,
                value_max: 5,
            },
            ScoreError::PositionsMismatch {
                values: 3,
                coords: 4,
            },
            ScoreError::LinkDoesNotFit { a: 1, b: 2 },
            ScoreError::BadLink { a: 1, b: 1 },
            ScoreError::LinkEndNotACandidate { link: 0 },
            ScoreError::LinksNotAChain { control: 3 },
            ScoreError::LinkTourNotFound { a: 1, b: 2 },
        ] {
            check(&e);
        }
        for what in [
            "control",
            "course",
            "link",
            "special object",
            "class",
            "control or special object",
        ] {
            edits.push(EditError::NotFound { what, id: s("x") });
        }
        for e in &edits {
            check(e);
        }
        for e in [
            RulesError::UnknownProfile {
                id: s("wkb-2025"),
                available: s("wkb-2026, nor-bb-2021"),
            },
            RulesError::NotABase(s("nor-bb-2021")),
            RulesError::NotAnOverlay(s("wkb-2026")),
            RulesError::OverlayForAnotherBase {
                overlay: s("nor-bb-2021"),
                extends: s("wkb-2026"),
                base: s("iof-2026"),
            },
            RulesError::Malformed {
                profile: s("wkb-2026"),
                message: s("format = 1 is missing"),
            },
            RulesError::UnknownKey {
                profile: s("wkb-2026"),
                rule: s("wkb2026.x.y"),
                key: s("no_such_check"),
            },
            RulesError::UnknownRule {
                overlay: s("nor-bb-2021"),
                rule: s("wkb2026.x.y"),
            },
            RulesError::Ambiguous {
                key: s("min_distance"),
                value: s("metres"),
                rules: vec![s("wkb2026.distance.min"), s("wkb2026.distance.min_half")],
            },
        ] {
            check(&e);
        }
    }

    #[test]
    fn german_texts_use_the_domain_words() {
        let e = EditError::NotFound {
            what: "special object",
            id: s("w1"),
        };
        assert_eq!(e.localize(&de()), "Sonderobjekt w1 gibt es nicht");
        let e = CourseError::NotSupported {
            course: s("M"),
            kind: "team",
        };
        assert!(e.localize(&de()).contains("Mannschaftsbahn"));
    }

    #[test]
    fn a_special_that_would_cover_all_courses_is_named_in_german() {
        let one = EditError::SpecialWouldCoverAllCourses {
            course: s("A"),
            specials: vec![s("W1")],
        };
        assert_eq!(
            one.localize(&de()),
            "Bahn A ist die einzige Bahn von W1; ohne sie gälte W1 für alle Bahnen. Ordne W1 \
             zuerst einer anderen Bahn zu oder lösche es"
        );
        let two = EditError::SpecialWouldCoverAllCourses {
            course: s("A"),
            specials: vec![s("W1"), s("M2")],
        };
        assert!(
            two.localize(&de()).contains("W1, M2"),
            "{}",
            two.localize(&de())
        );
        assert!(!two.localize(&de()).contains("gälte "));
    }

    /// The German catalog uses the glossary terms (ruling R13), not the older wording.
    #[test]
    fn german_catalog_uses_the_glossary_terms() {
        let german = include_str!("../i18n/de/courseplan.ftl");
        for old in [
            "Querungspunkt",
            "Nummernplatz",
            "Erste-Hilfe-Posten",
            "Verbotene Strecke",
            "Teilstrecke",
            "Markierte Strecke",
        ] {
            assert!(!german.contains(old), "the German catalog still says {old}");
        }
    }

    #[test]
    fn parser_text_stays_english_inside_a_german_sentence() {
        let e = ProjectError::Parse {
            path: PathBuf::from("a.toml"),
            message: "cannot parse a.toml: TOML parse error at line 3".into(),
        };
        assert_eq!(
            e.localize(&de()),
            "a.toml lässt sich nicht einlesen: TOML parse error at line 3"
        );
    }

    /// Every value renders a finished sentence in both languages: the German one differs from the
    /// English one, no message id or placeholder is left in it, and every argument shows up.
    #[test]
    fn a_bad_punch_pattern_of_the_model_is_german_in_german() {
        use freemapper_courseplan_model::PunchError;
        let e = ModelError::BadPunch {
            code: s("31"),
            reason: PunchError::NotSquare,
        };
        let out = e.localize(&de());
        assert!(out.contains("quadratisch"), "{out}");
        assert!(!out.contains("punch pattern"), "{out}");
    }

    fn speaks(value: &impl Localize, needles: &[&str]) {
        let en = value.localize(&Lang::english());
        let german = value.localize(&de());
        assert_ne!(en, german, "German equals English: {en}");
        for (lang, out) in [("en", &en), ("de", &german)] {
            assert!(out.contains(' '), "{lang}: not a sentence: {out}");
            assert!(!out.contains('{') && !out.contains("$"), "{lang}: {out}");
            for needle in needles {
                assert!(out.contains(needle), "{lang}: `{needle}` missing in {out}");
            }
        }
    }

    #[test]
    fn every_import_note_names_its_arguments_in_both_languages() {
        use freemapper_course::FitNote;
        use freemapper_course::fit::YAxis;
        let notes: Vec<(ImportNote, Vec<&str>)> = vec![
            (ImportNote::UnknownElement(s("Zork")), vec!["Zork"]),
            (
                ImportNote::Skipped {
                    course: s("KURS7"),
                    why: "no start",
                },
                vec!["KURS7"],
            ),
            (
                ImportNote::GapsLimited {
                    course: s("KURS7"),
                    limit: 64,
                },
                vec!["KURS7", "64"],
            ),
            (
                ImportNote::UnmappedSymbol {
                    control: s("CTL44"),
                    column: 'D',
                    id: s("SYM9.9"),
                },
                vec!["CTL44", "D", "SYM9.9"],
            ),
            (
                ImportNote::NumberIntoCircle {
                    control: s("CTL44"),
                },
                vec!["CTL44"],
            ),
            (ImportNote::Fit(FitNote::ScaleUnchecked), vec![]),
            (ImportNote::Fit(FitNote::OrientationAssumed), vec![]),
            (
                ImportNote::Fit(FitNote::AxisAgainstFormat {
                    set: YAxis::Up,
                    format: YAxis::Down,
                }),
                vec![],
            ),
            (ImportNote::Fit(FitNote::GeorefCheckOff), vec![]),
            (
                ImportNote::CourseValueDropped {
                    course: s("KURS7"),
                    field: "load",
                },
                vec!["KURS7"],
            ),
            (
                ImportNote::ScoreDetailsAssumed { course: s("KURS7") },
                vec!["KURS7", "45"],
            ),
            (
                ImportNote::ScorePointsIgnored {
                    course: s("KURS7"),
                    control: s("CTL44"),
                },
                vec!["KURS7", "CTL44"],
            ),
            (
                ImportNote::FlagPartDropped {
                    course: s("KURS7"),
                    control: None,
                },
                vec!["KURS7"],
            ),
            (
                ImportNote::FlagPartDropped {
                    course: s("KURS7"),
                    control: Some(s("XCHG1")),
                },
                vec!["KURS7", "XCHG1"],
            ),
            (ImportNote::MapIssueAsStart { id: s("MI12") }, vec!["MI12"]),
            (ImportNote::SpecialWithoutCourse { kind: "water" }, vec![]),
            (ImportNote::SpecialOffMap { kind: "first aid" }, vec![]),
            (ImportNote::SpecialWithoutBox { kind: "text" }, vec![]),
            (
                ImportNote::ImageFormatMismatch { format: s("jpg") },
                vec!["jpg"],
            ),
            (
                ImportNote::CourseRenamed {
                    from: s("ALT"),
                    to: s("NEU"),
                },
                vec!["ALT", "NEU"],
            ),
            (
                ImportNote::ControlWithoutPosition {
                    control: s("CTL44"),
                },
                vec!["CTL44"],
            ),
            (
                ImportNote::NumberGapClamped {
                    control: s("CTL44"),
                },
                vec!["CTL44"],
            ),
            (
                ImportNote::SpecialCourseAmbiguous {
                    kind: "water",
                    name: s("KURS7"),
                },
                vec!["KURS7"],
            ),
            (
                ImportNote::Forked {
                    family: s("FAM"),
                    variants: vec![s("FAM1"), s("FAM2")],
                },
                vec!["FAM", "FAM1, FAM2"],
            ),
            (ImportNote::NotesTruncated, vec![]),
            (
                ImportNote::SheetTextDropped {
                    owner: s("CTL45"),
                    what: "line before",
                },
                vec!["CTL45"],
            ),
            (
                ImportNote::DescriptionSettingDropped { what: "language" },
                vec![],
            ),
            (
                ImportNote::PunchPatternDropped { code: s("31") },
                vec!["31"],
            ),
            (ImportNote::PunchCardValueDropped { what: "rows" }, vec![]),
            (
                ImportNote::AppearanceValueDropped {
                    what: "circle_size_ratio",
                },
                vec![],
            ),
        ];
        for (note, needles) in &notes {
            speaks(note, needles);
        }
        // The kind words of the special objects are translated, not passed through.
        let de = de();
        let skipped = ImportNote::SpecialOffMap {
            kind: "out-of-bounds",
        };
        assert!(
            skipped.localize(&de).contains("Sperrgebiet"),
            "{}",
            skipped.localize(&de)
        );
        // The reasons a course is left out all have a German text of their own.
        for why in [
            "variations",
            "alternative controls",
            "score course",
            "no start",
            "no finish",
            "start or finish inside the course",
            "no name",
        ] {
            let note = ImportNote::Skipped {
                course: s("K"),
                why,
            };
            let out = note.localize(&de);
            assert!(
                !out.contains(why),
                "reason `{why}` is not translated: {out}"
            );
            assert_ne!(out, note.localize(&Lang::english()));
        }
    }

    #[test]
    fn export_and_sync_notes_name_their_arguments_in_both_languages() {
        use freemapper_course::KeptObject;
        let kept = |o| ExportNote::Kept(o);
        let notes: Vec<(ExportNote, Vec<&str>)> = vec![
            (
                ExportNote::CourseSkipped {
                    course: s("KURS7"),
                    kind: "team",
                },
                vec!["KURS7"],
            ),
            (
                ExportNote::SpecialSkipped {
                    id: s("SP5"),
                    why: "marked route",
                },
                vec!["SP5"],
            ),
            (
                ExportNote::TextBoxEstimated { id: s("TEXT5") },
                vec!["TEXT5"],
            ),
            (
                ExportNote::SymbolWithoutPpenId {
                    control: s("CTL44"),
                    column: 'E',
                    id: s("SYM1.2"),
                },
                vec!["CTL44", "E", "SYM1.2"],
            ),
            (
                ExportNote::SymbolNotInStandard {
                    control: s("CTL44"),
                    column: 'E',
                    id: s("SYM1.2"),
                    standard: s("ISCD2018"),
                },
                vec!["CTL44", "SYM1.2", "ISCD2018"],
            ),
            (
                ExportNote::SymbolWrongColumn {
                    control: s("CTL44"),
                    column: 'E',
                    id: s("SYM1.2"),
                },
                vec!["CTL44", "SYM1.2"],
            ),
            (
                ExportNote::ColumnTextDropped {
                    control: s("CTL44"),
                },
                vec!["CTL44"],
            ),
            (
                ExportNote::SheetTextAdopted {
                    owner: s("CTL45"),
                    what: "line before",
                },
                vec!["CTL45"],
            ),
            (
                ExportNote::SymbolVariantChosen {
                    control: s("CTL44"),
                    column: 'E',
                    id: s("SYM1.2"),
                    written: s("SYM1.2b"),
                },
                vec!["CTL44", "SYM1.2", "SYM1.2b"],
            ),
            (
                ExportNote::CodeNotStored { code: s("CODE88") },
                vec!["CODE88"],
            ),
            (
                ExportNote::FlaggingImplied {
                    course: s("KURS7"),
                    from: s("FROM1"),
                    to: s("TO1"),
                },
                vec!["KURS7", "FROM1", "TO1"],
            ),
            (
                ExportNote::CourseDataAdopted {
                    course: s("KURS7"),
                    field: "load",
                },
                vec!["KURS7"],
            ),
            (
                ExportNote::DescriptionAdopted {
                    control: s("XCHG1"),
                    field: "column text",
                },
                vec!["XCHG1"],
            ),
            (
                ExportNote::DescriptionRemoved {
                    control: s("XCHG1"),
                    field: "description",
                },
                vec!["XCHG1"],
            ),
            (
                ExportNote::LegGapsDropped {
                    course: s("KURS7"),
                    from: s("31"),
                    to: s("XCHG1"),
                },
                vec!["KURS7", "XCHG1"],
            ),
            (
                ExportNote::MapIssueNotWritten {
                    course: s("KURS7"),
                    control: s("ISSUE1"),
                },
                vec!["KURS7", "ISSUE1"],
            ),
            (
                ExportNote::CircleGapsRemoved {
                    course: s("KURS7"),
                    control: s("XCHG1"),
                },
                vec!["KURS7", "XCHG1"],
            ),
            (
                ExportNote::LegGapsRemoved {
                    course: s("KURS7"),
                    from: s("31"),
                    to: s("XCHG1"),
                },
                vec!["KURS7", "XCHG1"],
            ),
            (ExportNote::LinkedFileNotRead, vec![]),
            (
                ExportNote::PartialFlaggingDropped {
                    course: s("KURS7"),
                    from: s("FROM1"),
                    to: s("TO1"),
                },
                vec!["KURS7", "FROM1", "TO1"],
            ),
            (
                kept(KeptObject::Control {
                    id: 4711,
                    code: s("CODE88"),
                }),
                vec!["4711", "CODE88"],
            ),
            (
                kept(KeptObject::Course {
                    id: 4712,
                    name: s("KURS7"),
                }),
                vec!["4712", "KURS7"],
            ),
            (
                kept(KeptObject::Special {
                    id: 4713,
                    kind: s("water"),
                }),
                vec!["4713"],
            ),
        ];
        for (note, needles) in &notes {
            speaks(note, needles);
        }
        let sync = vec![
            (
                SyncNote::DeletionKept {
                    control: s("CTL44"),
                    course: s("KURS7"),
                },
                vec!["CTL44", "KURS7"],
            ),
            (
                SyncNote::LegChangeDropped {
                    from: s("FROM1"),
                    to: s("TO1"),
                },
                vec!["FROM1", "TO1"],
            ),
            (
                SyncNote::NewNameTaken {
                    from: s("ALT"),
                    to: s("NEU"),
                },
                vec!["ALT", "NEU"],
            ),
            (SyncNote::BaseIgnored { why: "missing" }, vec![]),
            (SyncNote::BaseIgnored { why: "other link" }, vec![]),
            (SyncNote::FirstSync, vec![]),
            (SyncNote::BaseRepaired, vec![]),
        ];
        for (note, needles) in &sync {
            speaks(note, needles);
        }
        // A note that was not written carries the text of the export note inside its own.
        let wrapped = SyncNote::NotWritten(ExportNote::CodeNotStored { code: s("CODE88") });
        speaks(&wrapped, &["CODE88"]);
        let adopted = SyncNote::Adoption(ExportNote::CourseDataAdopted {
            course: s("KURS7"),
            field: "load",
        });
        speaks(&adopted, &["KURS7"]);
        // The reason of an ignored base copy is a German phrase, not the English key.
        for why in ["missing", "other link", "hash"] {
            let out = SyncNote::BaseIgnored { why }.localize(&de());
            assert!(!out.contains(why), "`{why}` untranslated: {out}");
        }
    }

    #[test]
    fn ppen_import_errors_say_what_does_not_fit() {
        use freemapper_course::{CourseError, FitError};
        let scale = PpenImportError::Fit(FitError::ScaleMismatch {
            file: 4000,
            map: 15000,
        });
        speaks(&scale, &["4000", "15000"]);
        let unknown = PpenImportError::Fit(FitError::MapScaleUnknown { file: 4000 });
        speaks(&unknown, &["4000"]);
        let outside = PpenImportError::Fit(FitError::OutsideMap {
            inside: 3,
            total: 41,
        });
        speaks(&outside, &["3", "41"]);
        // The other fit errors keep the library's English text inside a localized sentence.
        let other = PpenImportError::Fit(FitError::GeorefMismatch {
            control: s("CTL44"),
            metres: 1234.0,
        });
        speaks(&other, &["CTL44"]);
        let read = PpenImportError::Read(CourseError::Xml(s("kaputt")));
        speaks(&read, &["kaputt"]);
        // Each of them is a different text.
        let all = [&scale, &unknown, &outside, &other, &read];
        let texts: BTreeSet<String> = all.iter().map(|e| e.localize(&de())).collect();
        assert_eq!(texts.len(), all.len());
    }

    #[test]
    fn sync_and_ppen_export_errors_name_the_file_and_the_cause() {
        use freemapper_course::{CourseError, KeptObject, PpenWriteError as W};
        let lang_en = Lang::english();
        let base = || PpenImportError::Read(CourseError::Xml(s("kaputt")));
        // The path of the linked file reaches the texts that are about the file.
        for (e, needles) in [
            (SyncError::Base(base()), vec!["a/b.ppen", "kaputt"]),
            (SyncError::Theirs(base()), vec!["a/b.ppen", "kaputt"]),
            (SyncError::UnknownVersion(s("V99")), vec!["a/b.ppen", "V99"]),
            (
                SyncError::Unmatched(vec![
                    KeptObject::Control {
                        id: 1,
                        code: s("CODE88"),
                    },
                    KeptObject::Course {
                        id: 2,
                        name: s("KURS7"),
                    },
                ]),
                vec!["a/b.ppen", "CODE88", "KURS7", "2"],
            ),
            (
                SyncError::Verify(vec![s("KEY1"), s("KEY2")]),
                vec!["KEY1, KEY2"],
            ),
            (
                SyncError::Invalid(vec![ModelError::DuplicateCourse(s("KURS7"))]),
                vec!["KURS7"],
            ),
        ] {
            for lang in available() {
                let out = sync_error(&e, &lang, "a/b.ppen");
                for needle in &needles {
                    assert!(
                        out.contains(needle),
                        "{}: `{needle}` missing in {out}",
                        lang.code()
                    );
                }
            }
            assert_ne!(
                sync_error(&e, &lang_en, "a/b.ppen"),
                sync_error(&e, &de(), "a/b.ppen"),
                "{e:?}"
            );
        }
        // Without a path, `localize` still renders the error.
        assert!(
            SyncError::Verify(vec![s("KEY1")])
                .localize(&lang_en)
                .contains("KEY1")
        );

        let writes = vec![
            (PpenExportError::Base(base()), vec!["a/b.ppen", "kaputt"]),
            (
                PpenExportError::Write(W::Base(CourseError::Xml(s("kaputt")))),
                vec!["a/b.ppen"],
            ),
            (
                PpenExportError::Write(W::UnknownVersion(s("V99"))),
                vec!["V99"],
            ),
            (
                PpenExportError::Write(W::Unsupported(s("WAS1"))),
                vec!["WAS1"],
            ),
            (PpenExportError::Write(W::Invalid(s("WAS2"))), vec!["WAS2"]),
            (
                PpenExportError::Write(W::SharedLeg {
                    from: s("FROM1"),
                    to: s("TO1"),
                    first: s("KURS1"),
                    second: s("KURS2"),
                }),
                vec!["FROM1", "TO1", "KURS1", "KURS2"],
            ),
            (
                PpenExportError::Write(W::SharedCircleGaps {
                    control: s("CTL44"),
                    scale: 7500,
                    first: s("KURS1"),
                    second: s("KURS2"),
                }),
                vec!["CTL44", "7500", "KURS1", "KURS2"],
            ),
            (PpenExportError::Write(W::Limit(s("WAS3"))), vec!["WAS3"]),
            (
                PpenExportError::CircleGapLimit { limit: 4242 },
                vec!["4242"],
            ),
        ];
        let mut seen = BTreeSet::new();
        for (e, needles) in &writes {
            for lang in available() {
                let out = ppen_export_error(e, &lang, "a/b.ppen");
                for needle in needles {
                    assert!(
                        out.contains(needle),
                        "{}: `{needle}` missing in {out}",
                        lang.code()
                    );
                }
            }
            let german = ppen_export_error(e, &de(), "a/b.ppen");
            assert_ne!(ppen_export_error(e, &lang_en, "a/b.ppen"), german, "{e:?}");
            seen.insert(german);
        }
        assert_eq!(seen.len(), writes.len(), "two errors share one text");
    }
}
