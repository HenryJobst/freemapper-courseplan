// SPDX-License-Identifier: AGPL-3.0-or-later

//! Import of a Purple Pen event (`.ppen`) into the courseplan model.
//!
//! `freemapper-course` reads the file and fits it to the map (core ADR 0013): after the fit every point is
//! in map coordinates (µm, y down) and every number offset in map mm with y down. This module maps that
//! fitted event onto the project's controls, special objects and courses. Content the model cannot hold is
//! never dropped silently; each case becomes an [`ImportNote`].
//!
//! - Normal controls and crossing points become [`Control`]s with their code, position, description and
//!   Purple Pen id. Starts and finishes become start and finish
//!   special objects named by the code the reader gives them (`STA1`, `FIN1`, …). Map exchange and map issue points are
//!   controls of their own kind (ADR 0129). A map issue point before the start of a course goes into
//!   `Course::map_issue`, with the bends and gaps of its leg (ADR 0131).
//! - Courses: a normal course from a start to a finish becomes an individual course with bends and taped
//!   legs. Secondary title, course length, load, hiding from reports and first control number are
//!   taken over; a value outside the project's limits is noted. A leg taped in part keeps the part as
//!   the index of the bend it names. Score courses, courses with variations and courses without a start or finish are skipped and
//!   named. Purple Pen has no classes, so none are created.
//! - Number offsets become number placements with the circle and number box sizes of the number placement
//!   ([`crate::numbers`]), at the course's `CourseObjRatio`. When every course that numbers a control places
//!   its number the same way, the placement is the control's central one; otherwise each course keeps its
//!   own.
//! - Descriptions: a `.ppen` stores Purple Pen's symbol ids, which are the 2004 numbers with suffixes for
//!   direction and variant (`11.1NE`, `9.1high`, `10.1single`), also for 2018 descriptions. They map to the
//!   numbers of IOF Control Descriptions 2024 by [`iof_2024`] of `freemapper-course` (ADR 0037); a direction suffix stays. An id without a
//!   2024 number is left out of the description and noted ([`ImportNote::UnmappedSymbol`]), because the
//!   same number can mean another symbol in 2024. The instruction rows (such as 15.3 of a crossing point)
//!   are stored in description column c, which the model uses for them.
//!
//! Terms follow `docs/glossary.md`.

use std::collections::{HashMap, HashSet};

use freemapper_course::PpenExtras;
use freemapper_course::description_symbols::{BEND_2024, Mapped, iof_2024};
use freemapper_course::extras::{ControlExtras, EventExtras, MapIssueAt};
use freemapper_course::fit::FitOptions;
/// The largest course file the reader takes, for callers that read the file from disk.
pub use freemapper_course::model::MAX_COURSE_FILE_BYTES;
use freemapper_course::model::{Description, Offset};
use freemapper_course::{
    ControlKind as PKind, CourseError, CourseFilter, CourseKind as PCourseKind, CourseNote,
    FitError, FitNote, FittedEvent, LegFlagKind, LegFlagPart, RawEvent, Special, SpecialStyles,
    fit, placement_from_offset, read_ppen, read_ppen_full, read_ppen_styled,
};
use freemapper_course::{
    LineAppearance as CoreLine, LineKind as CoreLineKind, SpecialColor as CoreColor,
    TextStyle as CoreText,
};
use freemapper_courseplan_model::{
    Appearance, Blend, CircleGap, Control, ControlCode, ControlDescription, ControlKind, Course,
    CourseControl, CourseKind, CustomSymbolText, DescriptionSettings, DescriptionStandard,
    FlagKind, FlagPart, IssueAt, IssueLead, LegGap, LineAppearance, LineKind, MAX_CUSTOM_SYMBOLS,
    MAX_GAPS_PER_SITE, MAX_IMAGE_BASE64, MAX_PUNCH_CARD_EDGE, MAX_SYMBOL_TEXTS, MapPoint,
    NumberPlacement, Punch, PunchCard, ScaleSizes, ScoreControl, SheetText, SpecialColor,
    SpecialObject, SymbolTextEntry, TEXT_MAX_CHARS, TEXT_SIZE_MM, TextStyle,
    check_first_control_number, check_length_override, check_load, check_sheet_text,
    check_special_text, is_code_word, is_symbol_id, normalise_circle_gaps, normalise_leg_gaps,
    normalise_secondary_title,
};

use crate::map::{MapKind, map_kind};
use crate::numbers::{MAX_GAP_MM, circle_outer_radius_mm, normalize_direction, number_box_mm};
use crate::omap::{MapCoord, MapDocument};

/// What an import brings into the project, with the notes on what it could not bring.
#[derive(Debug, Clone, PartialEq)]
pub struct PpenImport {
    pub controls: Vec<Control>,
    /// Starts and finishes first, in file order, then the other special objects.
    pub specials: Vec<SpecialObject>,
    pub courses: Vec<Course>,
    /// The description standard, language and custom symbol texts of the file; `None` when it names none.
    pub descriptions: Option<DescriptionSettings>,
    /// The punch card of the file; `None` when it has none or only values the project cannot hold.
    pub punch_card: Option<PunchCard>,
    /// The appearance of the file; `None` when it has none. A value outside the range the project holds is
    /// left out and noted.
    pub appearance: Option<Appearance>,
    pub notes: Vec<ImportNote>,
}

/// The time limit of an imported score course, in minutes: the usual 45, because a `.ppen` holds none.
pub const ASSUMED_SCORE_TIME_LIMIT_MIN: u32 = 45;

/// Something the import did not take over, or took over changed.
#[derive(Debug, Clone, PartialEq)]
pub enum ImportNote {
    /// An element or attribute value the reader does not know, by name.
    UnknownElement(String),
    /// The course was left out, and why: "variations", "alternative controls", "score course",
    /// "no start", "no finish", "start or finish inside the course", "no name".
    Skipped { course: String, why: &'static str },
    /// A circle or a leg of the course had more than `limit` gaps; the rest are dropped.
    GapsLimited { course: String, limit: usize },
    /// A description symbol id without an IOF 2024 number, left out of the description.
    UnmappedSymbol {
        control: String,
        column: char,
        id: String,
    },
    /// The number box touches or reaches into the circle (gap of 0 or less, which the editors reject); the
    /// placement is kept.
    NumberIntoCircle { control: String },
    /// A note of the fit worth reporting.
    Fit(FitNote),
    /// A value of the course data is outside the project's limits and is left out; `field` is
    /// "secondary title", "length", "load" or "first control number".
    CourseValueDropped { course: String, field: &'static str },
    /// A score course was taken over without its time limit, penalty and links, which a `.ppen` cannot hold:
    /// the time limit is set to [`ASSUMED_SCORE_TIME_LIMIT_MIN`] and the person sets the real one.
    ScoreDetailsAssumed { course: String },
    /// The `points` of a control of a score course differ from the value its code carries; the code wins
    /// (ADR 0060).
    ScorePointsIgnored { course: String, control: String },
    /// The partial flagging of a leg is left out: its point is no bend of the leg. `control` is the control the leg leaves from, `None` for the
    /// leg from the start.
    FlagPartDropped {
        course: String,
        control: Option<String>,
    },
    /// A map issue point with no start behind it in any course that begins there, imported as a start. One
    /// before or after a start keeps the kind `MapIssue` (ADR 0131).
    MapIssueAsStart { id: String },
    /// A point of the special object lies outside the map's bounding box (grown by the margin the fit
    /// uses for controls), so the object is left out.
    SpecialOffMap { kind: &'static str },
    /// A text, image or descriptions special object with fewer than two corners (core's note
    /// `special:<kind> without a box`), left out.
    SpecialWithoutBox { kind: &'static str },
    /// An image whose bytes are not in the format the file names (`format`); it is left out.
    ImageFormatMismatch { format: String },
    /// A special object for courses none of which was imported, left out so that it does not apply to
    /// all courses.
    SpecialWithoutCourse { kind: &'static str },
    /// The course name had white space at its start or end, or another course of the file has the same
    /// name; project course names are unique and trimmed.
    CourseRenamed { from: String, to: String },
    /// An unused control without a position, which cannot be placed on the map and is left out.
    ControlWithoutPosition { control: String },
    /// The number of the control lies farther from the circle than the editors accept; the gap was
    /// shortened to [`MAX_GAP_MM`]. Once per control.
    NumberGapClamped { control: String },
    /// A special object names a course whose name two or more courses of the file share. It applies to
    /// all of them, since the file does not say which one it meant.
    SpecialCourseAmbiguous { kind: &'static str, name: String },
    /// Courses of one family, the variants of a fork (IOF XML only).
    Forked {
        family: String,
        variants: Vec<String>,
    },
    /// The reader kept only its first notes.
    NotesTruncated,
    /// A text of the description sheet or a custom symbol text that the project cannot hold (over 200
    /// characters, or a control character), left out. `owner` is the control, start, finish or course the
    /// text belongs to, or the symbol; `what` is "text", "line before", "line after" or "symbol text".
    SheetTextDropped { owner: String, what: &'static str },
    /// A description setting of the file that the project cannot hold, left out: "language" or "symbol".
    DescriptionSettingDropped { what: &'static str },
    /// A punch pattern of a control that the project cannot hold (not square, or larger than 32 by 32
    /// dots), left out.
    PunchPatternDropped { code: String },
    /// A punch card with rows or columns outside 1 to 16 in the file; the project holds the other values.
    PunchCardValueDropped { what: &'static str },
    /// An appearance value of the file outside the range the project holds (a ratio 0.1 to 10, a length 0 to
    /// 20 mm, a CMYK value 0 to 1, a font other than Roboto and Arial); the project leaves it out. `what` is
    /// the field name.
    AppearanceValueDropped { what: &'static str },
}

/// Why a `.ppen` could not be imported.
#[derive(Debug, thiserror::Error)]
pub enum PpenImportError {
    #[error(transparent)]
    Read(#[from] CourseError),
    #[error(transparent)]
    Fit(#[from] FitError),
}

/// Reads the bytes of a `.ppen` (the first step of [`import_ppen`]).
///
/// # Errors
/// [`PpenImportError::Read`] when the file cannot be read.
pub fn read(bytes: &[u8]) -> Result<RawEvent, PpenImportError> {
    Ok(read_ppen(bytes)?)
}

/// Reads the bytes of a `.ppen` with the look of its texts and lines, keyed by the index of the special
/// object in the event (core ADR 0054).
///
/// # Errors
/// [`PpenImportError::Read`] when the file cannot be read.
pub fn read_styled(bytes: &[u8]) -> Result<(RawEvent, SpecialStyles), PpenImportError> {
    Ok(read_ppen_styled(bytes)?)
}

/// Reads a `.ppen` with the look of its texts and lines and what the model leaves out ([`PpenExtras`]): own
/// texts and text lines, custom symbol texts, the description standard and language.
///
/// # Errors
/// [`PpenImportError::Read`] when the file cannot be read.
pub fn read_full(bytes: &[u8]) -> Result<(RawEvent, SpecialStyles, PpenExtras), PpenImportError> {
    Ok(read_ppen_full(bytes)?)
}

/// Reads a `.ppen`, fits it to `map` and maps it onto the model.
///
/// # Errors
/// [`PpenImportError::Read`] for a file that cannot be read, [`PpenImportError::Fit`] for one that does not
/// fit the map (another scale, controls off the map).
pub fn import_ppen(bytes: &[u8], map: &MapDocument) -> Result<PpenImport, PpenImportError> {
    import_ppen_as(bytes, map, map_kind(map))
}

/// Like [`import_ppen`], with the map kind decided by the caller (see `map_kind_for_file`).
///
/// # Errors
/// As [`import_ppen`].
pub fn import_ppen_as(
    bytes: &[u8],
    map: &MapDocument,
    kind: MapKind,
) -> Result<PpenImport, PpenImportError> {
    import_with(bytes, map, kind, Widths::Printed)
}

/// Which number a number box is as wide as, when the file's offsets are read.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum Widths {
    /// The one printed, counted from the course's first control number.
    #[default]
    Printed,
    /// The sequence number, as a version without first control numbers read it.
    Sequence,
}

pub(crate) fn import_with(
    bytes: &[u8],
    map: &MapDocument,
    kind: MapKind,
    widths: Widths,
) -> Result<PpenImport, PpenImportError> {
    let (raw, styles, extras) = read_full(bytes)?;
    let fitted = fit(raw, map, &FitOptions::default())?;
    let mut import = from_fitted_in(
        fitted.event,
        (&styles, &extras),
        kind,
        map_bounds(map),
        widths,
    );
    let fit_notes = fitted
        .notes
        .into_iter()
        .filter(worth_reporting)
        .map(ImportNote::Fit);
    import.notes.splice(0..0, fit_notes);
    let forked = forked_courses(bytes);
    // A course that is read now is no longer skipped.
    import.notes.retain(|n| {
        !matches!(n, ImportNote::Skipped { course, why: "variations" }
            if forked.iter().any(|c| &c.name == course))
    });
    import.courses.extend(forked);
    Ok(import)
}

/// The courses with forks and loops of a `.ppen` as [`CourseKind::Forked`] (ADR 0138). A course core cannot
/// walk stays skipped.
fn forked_courses(bytes: &[u8]) -> Vec<Course> {
    use freemapper_course::variation::SplitKind;
    use freemapper_courseplan_model::{ForkKind, ForkNode, ForkSplit};
    let Ok((_, variations)) = freemapper_course::read_ppen_with_variations(bytes) else {
        return Vec::new();
    };
    variations
        .courses
        .iter()
        .filter_map(|c| {
            let code = c.first_codes(1).into_iter().next()?;
            let path = c.expand(&code).ok()?;
            let (start, finish) = (path.stops.first()?, path.stops.last()?);
            let nodes = c
                .nodes()
                .iter()
                .map(|n| ForkNode {
                    cc: n.cc,
                    control: ControlCode(n.stop.control.clone()),
                    next: n.next,
                    split: n.split,
                })
                .collect();
            let splits = c
                .splits()
                .iter()
                .map(|s| ForkSplit {
                    kind: match s.kind {
                        SplitKind::Loop => ForkKind::Loop,
                        _ => ForkKind::Fork,
                    },
                    end: s.end,
                    members: s.members.clone(),
                })
                .collect();
            Some(Course {
                start_leg_gaps: Vec::new(),
                finish_circle_gaps: Vec::new(),
                name: c.name.clone(),
                classes: Vec::new(),
                start: start.control.clone(),
                finish: finish.control.clone(),
                start_bends: Vec::new(),
                start_taped: false,
                print_area: None,
                climb_m: path.climb_m.map(|m| m.round() as u32),
                planned_print_scale: path.print_scale_hint,
                ppen_id: c.id,
                kind: CourseKind::Forked {
                    variations: c.count(),
                    nodes,
                    splits,
                },
                secondary_title: path
                    .secondary_title
                    .as_deref()
                    .and_then(|t| normalise_secondary_title(t).ok().flatten()),
                length_override_m: None,
                load: path.load,
                hide_from_reports: path.hide_from_reports,
                first_control_number: path.first_control_number,
                score_column: Default::default(),
                start_flag_part: None,
                map_issue: None,
            })
        })
        .collect()
}

/// The box around every object coordinate of the map without the sheet furniture (scale bar, base area; map mm), grown by the margin the fit allows for
/// controls; `None` for a map without objects.
fn map_bounds(map: &MapDocument) -> Option<Bounds> {
    let mut coords = map
        .parts
        .iter()
        .flat_map(|p| &p.objects)
        .filter(|o| !crate::map::is_sheet_furniture(&o.tags))
        .flat_map(|o| &o.coords);
    let first = coords.next()?;
    let (mut lo, mut hi) = ((first.x, first.y), (first.x, first.y));
    for c in coords {
        lo = (lo.0.min(c.x), lo.1.min(c.y));
        hi = (hi.0.max(c.x), hi.1.max(c.y));
    }
    let m = freemapper_course::fit::MARGIN_MM;
    let mm = |v: i32| f64::from(v) / 1000.0;
    Some(((mm(lo.0) - m, mm(lo.1) - m), (mm(hi.0) + m, mm(hi.1) + m)))
}

/// Lower left and upper right corner in map mm.
type Bounds = ((f64, f64), (f64, f64));

/// The fit notes an import reports: the unchecked scale and the warnings about orientation and axis. The
/// georeferencing notes (`PlacedByGeoref` and the like) are left out: a `.ppen` has no latitude and
/// longitude, so they cannot occur.
fn worth_reporting(note: &FitNote) -> bool {
    matches!(
        note,
        FitNote::ScaleUnchecked | FitNote::OrientationAssumed | FitNote::AxisAgainstFormat { .. }
    )
}

/// Maps a fitted event onto the model; `kind` gives the overprint sizes for the number placements.
pub fn from_fitted(event: FittedEvent, kind: MapKind) -> PpenImport {
    from_fitted_in(
        event,
        (&SpecialStyles::default(), &PpenExtras::default()),
        kind,
        None,
        Widths::Printed,
    )
}

/// Like [`from_fitted`]; special objects with a point outside `bounds` are left out and noted.
fn from_fitted_in(
    event: FittedEvent,
    (styles, extras): (&SpecialStyles, &PpenExtras),
    kind: MapKind,
    bounds: Option<Bounds>,
    widths: Widths,
) -> PpenImport {
    let mut notes = Vec::new();
    let issue = issue_points(&event);
    for note in &event.notes {
        match note {
            CourseNote::UnknownElement(what) => notes.push(match box_missing(what) {
                Some(kind) => ImportNote::SpecialWithoutBox { kind },
                None => ImportNote::UnknownElement(what.clone()),
            }),
            CourseNote::Variations(course) => notes.push(ImportNote::Skipped {
                course: course.clone(),
                why: "variations",
            }),
            CourseNote::AlternativeControls(course) => notes.push(ImportNote::Skipped {
                course: course.clone(),
                why: "alternative controls",
            }),
            CourseNote::MapIssueAsStart(id) => {
                if !issue.contains(id) {
                    notes.push(ImportNote::MapIssueAsStart { id: id.clone() })
                }
            }
            CourseNote::Forked { family, variants } => notes.push(ImportNote::Forked {
                family: family.clone(),
                variants: variants.clone(),
            }),
            CourseNote::NotesTruncated => notes.push(ImportNote::NotesTruncated),
            // The special objects below give their own note; a file without descriptions loses nothing.
            CourseNote::WhiteOutLaterInM4 | CourseNote::NoDescriptions => {}
        }
    }

    let mut out = Builder {
        notes,
        bounds,
        widths,
        issue,
        extras: extras.clone(),
        ..Builder::default()
    };
    for (i, c) in event.controls.iter().enumerate() {
        out.control(c, extras.controls.get(&i));
    }
    let mut names: HashMap<&str, Vec<String>> = HashMap::new();
    for (i, course) in event.courses.iter().enumerate() {
        out.current_course = i;
        if let Some(name) = out.course(course, kind) {
            names.entry(course.name.as_str()).or_default().push(name);
        }
    }
    out.central_numbers();
    for (index, special) in event.specials.into_iter().enumerate() {
        out.special(special, (styles, index), &names);
    }
    PpenImport {
        controls: out.controls,
        specials: out
            .starts_finishes
            .into_iter()
            .chain(out.specials)
            .collect(),
        courses: out.courses,
        descriptions: description_settings(&extras.event, &mut out.notes),
        punch_card: punch_card(&extras.event, &mut out.notes),
        appearance: appearance(&extras.event, &mut out.notes),
        notes: out.notes,
    }
}

/// The description settings of the file as far as the project can hold them; what it cannot is noted.
fn description_settings(
    event: &EventExtras,
    notes: &mut Vec<ImportNote>,
) -> Option<DescriptionSettings> {
    let standard = event
        .description_standard
        .as_deref()
        .and_then(DescriptionStandard::parse);
    let language = match event.description_lang.as_deref() {
        Some(l) if is_code_word(l) => Some(l.to_owned()),
        Some(_) => {
            notes.push(ImportNote::DescriptionSettingDropped { what: "language" });
            None
        }
        None => None,
    };
    let mut symbols: Vec<CustomSymbolText> = Vec::new();
    for symbol in event.symbol_texts.iter().flatten() {
        if !is_symbol_id(&symbol.iof_ref)
            || symbols.iter().any(|s| s.symbol == symbol.iof_ref)
            || symbols.len() >= MAX_CUSTOM_SYMBOLS
        {
            notes.push(ImportNote::DescriptionSettingDropped { what: "symbol" });
            continue;
        }
        let mut texts = Vec::new();
        for t in &symbol.texts {
            let words = [&t.lang, &t.gender, &t.case, &t.modified_case];
            let fine = check_sheet_text(&t.text).is_ok()
                && is_code_word(&t.lang)
                && words[1..].iter().all(|w| w.is_empty() || is_code_word(w))
                && texts.len() < MAX_SYMBOL_TEXTS;
            if fine {
                texts.push(SymbolTextEntry {
                    lang: t.lang.clone(),
                    plural: t.plural,
                    gender: t.gender.clone(),
                    case: t.case.clone(),
                    modified_case: t.modified_case.clone(),
                    text: t.text.clone(),
                });
            } else {
                notes.push(ImportNote::SheetTextDropped {
                    owner: symbol.iof_ref.clone(),
                    what: "symbol text",
                });
            }
        }
        symbols.push(CustomSymbolText {
            symbol: symbol.iof_ref.clone(),
            show_key: symbol.show_key,
            texts,
        });
    }
    let settings = DescriptionSettings {
        standard,
        language,
        symbols,
    };
    (!settings.is_empty()).then_some(settings)
}

/// The punch pattern of a control of the file when the project can hold it; otherwise it is left out and noted.
fn punch_of(notes: &mut Vec<ImportNote>, code: &str, x: Option<&ControlExtras>) -> Option<Punch> {
    let p = x?.punch.as_ref()?;
    match Punch::from_dots(usize::from(p.size), &p.dots) {
        Ok(punch) => Some(punch),
        Err(_) => {
            notes.push(ImportNote::PunchPatternDropped {
                code: code.to_owned(),
            });
            None
        }
    }
}

/// The punch card of the file; a count the project cannot hold is left out and noted.
fn punch_card(event: &EventExtras, notes: &mut Vec<ImportNote>) -> Option<PunchCard> {
    let c = event.punch_card.as_ref()?;
    let mut keep = |what: &'static str, v: Option<u32>| match v {
        Some(n) if !(1..=MAX_PUNCH_CARD_EDGE).contains(&n) => {
            notes.push(ImportNote::PunchCardValueDropped { what });
            None
        }
        other => other,
    };
    Some(PunchCard {
        rows: keep("rows", c.rows),
        columns: keep("columns", c.columns),
        left_to_right: c.left_to_right,
        top_to_bottom: c.top_to_bottom,
    })
}

/// The appearance of the file; a value outside the ranges of the project is left out and noted. An appearance
/// with no value is none.
fn appearance(event: &EventExtras, notes: &mut Vec<ImportNote>) -> Option<Appearance> {
    use freemapper_course::ItemScaling;
    use freemapper_course::extras::PurpleBlend;
    let a = event.appearance.as_ref()?;
    let mut m = Appearance {
        circle_size_ratio: a.circle_size_ratio,
        line_width_ratio: a.line_width_ratio,
        center_dot_mm: a.center_dot_mm,
        number_size_ratio: a.number_size_ratio,
        number_bold: a.number_bold,
        number_font: a.number_font.clone(),
        number_outline_mm: a.number_outline_mm,
        auto_leg_gap_mm: a.auto_leg_gap_mm,
        scale_sizes: a.scale_sizes.map(|s| match s {
            ItemScaling::None => ScaleSizes::None,
            ItemScaling::RelativeToMap => ScaleSizes::RelativeToMap,
            ItemScaling::RelativeTo15000 => ScaleSizes::RelativeTo15000,
        }),
        blend: a.blend.map(|b| match b {
            PurpleBlend::Off => Blend::Off,
            PurpleBlend::Blend => Blend::Blend,
            PurpleBlend::Layer { map_layer } => Blend::Layer { map_layer },
        }),
        purple_cmyk: a.purple_cmyk,
        descriptions_purple: a.descriptions_purple,
        ocad_overprint: a.ocad_overprint,
    };
    for what in m.drop_invalid() {
        notes.push(ImportNote::AppearanceValueDropped { what });
    }
    Some(m).filter(|m| !m.is_empty())
}

/// A sheet text of the file when the project can hold it; otherwise it is left out and noted.
fn sheet_text(
    notes: &mut Vec<ImportNote>,
    owner: &str,
    what: &'static str,
    text: &Option<String>,
) -> Option<String> {
    let text = text.as_ref()?;
    if check_sheet_text(text).is_ok() {
        Some(text.clone())
    } else {
        notes.push(ImportNote::SheetTextDropped {
            owner: owner.to_owned(),
            what,
        });
        None
    }
}

/// The sheet texts of a control of the file.
fn sheet_of(notes: &mut Vec<ImportNote>, owner: &str, x: Option<&ControlExtras>) -> SheetText {
    let Some(x) = x else {
        return SheetText::default();
    };
    SheetText {
        text: sheet_text(notes, owner, "text", &x.description_text),
        before: sheet_text(notes, owner, "line before", &x.text_before),
        after: sheet_text(notes, owner, "line after", &x.text_after),
    }
}

/// The codes of the map issue points (core reads them as starts and says which in its notes) that become
/// controls of kind `MapIssue`: every point that some course has before its start (ADR 0131), and every other
/// one that no course starts at (ADR 0129), a point no course visits included. A point that a course begins
/// with and that has no start behind it is that course's start.
fn issue_points(event: &FittedEvent) -> HashSet<String> {
    let read_as_issue: HashSet<&str> = event
        .notes
        .iter()
        .filter_map(|n| match n {
            CourseNote::MapIssueAsStart(code) => Some(code.as_str()),
            _ => None,
        })
        .collect();
    let is_start = |code: &str| {
        event
            .controls
            .iter()
            .any(|c| c.code == code && c.kind == PKind::Start)
    };
    let mut lead = HashSet::new();
    let mut starts = HashSet::new();
    for course in &event.courses {
        if has_lead(course, &read_as_issue, is_start) {
            lead.insert(course.stops[0].control.as_str());
        } else if let Some(first) = course.stops.first() {
            starts.insert(first.control.as_str());
        }
    }
    read_as_issue
        .into_iter()
        .filter(|code| lead.contains(code) || !starts.contains(code))
        .map(str::to_owned)
        .collect()
}

/// Whether the first stop of the course is a map issue point and the second its real start, the order Purple
/// Pen writes. A map issue point with no start behind it is the start itself.
fn has_lead(
    course: &freemapper_course::Course<MapCoord>,
    read_as_issue: &HashSet<&str>,
    is_start: impl Fn(&str) -> bool,
) -> bool {
    matches!(
        course.stops.as_slice(),
        [first, second, ..]
            if read_as_issue.contains(first.control.as_str())
                && !read_as_issue.contains(second.control.as_str())
                && is_start(&second.control)
    )
}

/// A number placement read from a course: the control's place in the courses and the placement, `None`
/// when the course leaves the number to Purple Pen.
struct Numbered {
    course: usize,
    stop: usize,
    placement: Option<NumberPlacement>,
}

#[derive(Default)]
struct Builder {
    controls: Vec<Control>,
    starts_finishes: Vec<SpecialObject>,
    specials: Vec<SpecialObject>,
    courses: Vec<Course>,
    notes: Vec<ImportNote>,
    /// The kind and position of every control of the file, by code.
    kinds: HashMap<String, (PKind, MapPoint)>,
    /// Ids of special objects and control codes in use.
    used_ids: HashSet<String>,
    /// The number placements of each control code, in course order.
    numbers: HashMap<String, Vec<Numbered>>,
    /// Control codes in file order, for notes in a stable order.
    order: Vec<String>,
    /// Control codes whose clamped number gap was noted, so that each is noted once.
    clamped: HashSet<String>,
    /// The map's bounding box; special objects outside it are left out.
    bounds: Option<Bounds>,
    widths: Widths,
    /// Codes of the map issue points that are controls of kind `MapIssue`, not starts (see [`issue_points`]).
    issue: HashSet<String>,
    /// What the file keeps beyond the model, by the index of the control and of the stop in the file.
    extras: PpenExtras,
    /// The index in the file of the course being imported.
    current_course: usize,
    /// How many stops were taken off the front of the course being imported (a map issue point before
    /// the start), so that its stop `j` is the file's stop `j + stop_shift`.
    stop_shift: usize,
}

fn point(c: MapCoord) -> MapPoint {
    MapPoint {
        x: f64::from(c.x) / 1000.0,
        y: f64::from(c.y) / 1000.0,
    }
}

fn points(v: Vec<MapCoord>) -> Vec<MapPoint> {
    v.into_iter().map(point).collect()
}

/// The kind in core's note `special:<kind> without a box`, as the words of [`ImportNote`] spell it.
fn box_missing(what: &str) -> Option<&'static str> {
    match what
        .strip_prefix("special:")?
        .strip_suffix(" without a box")?
    {
        "text" => Some("text"),
        "image" => Some("image"),
        "descriptions" => Some("descriptions"),
        _ => None,
    }
}

/// The two corners of a box as the top left and the bottom right in the map frame; `None` when they
/// do not differ in both directions.
fn corners(a: MapCoord, b: MapCoord) -> Option<(MapPoint, MapPoint)> {
    let (a, b) = (point(a), point(b));
    let (from, to) = (
        MapPoint {
            x: a.x.min(b.x),
            y: a.y.min(b.y),
        },
        MapPoint {
            x: a.x.max(b.x),
            y: a.y.max(b.y),
        },
    );
    (from.x < to.x && from.y < to.y).then_some((from, to))
}

fn color_from_core(c: CoreColor) -> (SpecialColor, bool) {
    match c {
        CoreColor::Black => (SpecialColor::Black, false),
        CoreColor::Purple => (SpecialColor::Purple, false),
        CoreColor::LowerPurple => (SpecialColor::LowerPurple, false),
        CoreColor::Cmyk { c, m, y, k } => {
            let parts = [c, m, y, k];
            let ok = parts.iter().all(|v| (0.0..=1.0).contains(v));
            (
                SpecialColor::Cmyk(parts.map(|v| {
                    if v.is_finite() {
                        v.clamp(0.0, 1.0)
                    } else {
                        0.0
                    }
                })),
                !ok,
            )
        }
    }
}

/// The look of a text as the project holds it; the flag says that a value was brought into the limits.
/// Purple Pen's default font (Arial) is no value of its own, so a plain text stays a default style.
fn text_from_core(t: &CoreText) -> (TextStyle, bool) {
    let mut changed = false;
    let font: String = t
        .font
        .chars()
        .filter(|c| !c.is_control())
        .take(100)
        .collect();
    changed |= font != t.font;
    let font = (!font.is_empty() && font != "Arial").then_some(font);
    let in_range = |v: f64| (1.0..=1000.0).contains(&v);
    let (box_width_mm, box_height_mm) = match t.box_mm {
        Some((w, h)) if in_range(w) && in_range(h) => (Some(w), Some(h)),
        Some(_) => {
            changed = true;
            (None, None)
        }
        None => (None, None),
    };
    let color = t.color.map(|c| {
        let (c, fixed) = color_from_core(c);
        changed |= fixed;
        c
    });
    (
        TextStyle {
            font,
            bold: t.bold,
            italic: t.italic,
            auto_size: t.auto_size,
            box_width_mm,
            box_height_mm,
            color,
        },
        changed,
    )
}

/// The look of a line as the project holds it; the flag says that a value was brought into the limits.
fn line_from_core(a: &CoreLine) -> (LineAppearance, bool) {
    let mut changed = false;
    let kind = match a.kind {
        CoreLineKind::Single => LineKind::Single,
        CoreLineKind::Double => LineKind::Double,
        CoreLineKind::Dashed => LineKind::Dashed,
    };
    let (color, fixed) = color_from_core(a.color);
    changed |= fixed;
    let width_mm = if a.width_mm.is_finite() {
        a.width_mm.clamp(0.0, 10.0)
    } else {
        0.35
    };
    changed |= width_mm != a.width_mm;
    let mut length = |v: Option<f64>, allowed: bool| {
        let v = v?;
        if allowed && (0.05..=20.0).contains(&v) {
            Some(v)
        } else {
            changed = true;
            None
        }
    };
    let gap_mm = length(a.gap_mm, kind != LineKind::Single);
    let dash_mm = length(a.dash_mm, kind == LineKind::Dashed);
    (
        LineAppearance {
            kind,
            color,
            width_mm,
            gap_mm,
            dash_mm,
        },
        changed,
    )
}

/// A text as the project can hold it: control characters other than line breaks become spaces, the text is cut
/// at [`TEXT_MAX_CHARS`] and the size is rounded to 0.01 and brought into [`TEXT_SIZE_MM`]. The flag says
/// whether anything but the rounding changed.
fn fit_text(text: &str, size_mm: f64) -> (String, f64, bool) {
    let cleaned: String = text
        .chars()
        .map(|c| if c.is_control() && c != '\n' { ' ' } else { c })
        .take(TEXT_MAX_CHARS)
        .collect();
    let rounded = hundredths(size_mm);
    let size = if rounded.is_finite() {
        rounded.clamp(*TEXT_SIZE_MM.start(), *TEXT_SIZE_MM.end())
    } else {
        3.0
    };
    let changed = cleaned != text || (size - rounded).abs() > f64::EPSILON || !rounded.is_finite();
    (cleaned, size, changed)
}

/// Rounds to 0.01, the precision of a stored placement.
fn hundredths(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

/// The courseplan description the import makes of Purple Pen symbol ids in columns C to H.
#[cfg(test)]
pub(crate) fn import_columns(columns: [Option<String>; 6]) -> ControlDescription {
    let d = Description {
        columns,
        standard: "2018".to_owned(),
        column_f_text: None,
    };
    Builder::default().description("1", &d)
}

impl Builder {
    fn control(&mut self, c: &freemapper_course::Control<MapCoord>, x: Option<&ControlExtras>) {
        // The fit places every control it can; a control no course uses may come without a position.
        let Some(at) = c.position.map(point) else {
            self.notes.push(ImportNote::ControlWithoutPosition {
                control: c.code.clone(),
            });
            return;
        };
        self.kinds.insert(c.code.clone(), (c.kind, at.clone()));
        self.used_ids.insert(c.code.clone());
        if c.kind == PKind::Start && self.issue.contains(&c.code) {
            self.order.push(c.code.clone());
            self.controls.push(Control {
                issue_at: match x.and_then(|x| x.map_issue) {
                    Some(MapIssueAt::Middle) => IssueAt::Middle,
                    Some(MapIssueAt::End) => IssueAt::End,
                    _ => IssueAt::Beginning,
                },
                code: ControlCode(c.code.clone()),
                kind: ControlKind::MapIssue,
                map_mm: at,
                description: ControlDescription::default(),
                number: None,
                ppen_id: c.id,
                sheet: Default::default(),
                punch: None,
            });
            return;
        }
        match c.kind {
            PKind::Start | PKind::Finish => {
                let description = match &c.description {
                    Some(d) => self.description(&c.code, d),
                    None => ControlDescription::default(),
                };
                let id = c.code.clone();
                let sheet = sheet_of(&mut self.notes, &id, x);
                self.starts_finishes.push(if c.kind == PKind::Start {
                    SpecialObject::Start {
                        id,
                        ppen_id: c.id,
                        map_mm: at,
                        description,
                        sheet,
                    }
                } else {
                    SpecialObject::Finish {
                        id,
                        ppen_id: c.id,
                        map_mm: at,
                        description,
                        sheet,
                    }
                });
            }
            PKind::Control
            | PKind::CrossingPoint
            | PKind::MapExchange
            | PKind::EndOfMarkedRoute => {
                let description = match &c.description {
                    Some(d) => self.description(&c.code, d),
                    None => ControlDescription::default(),
                };
                self.order.push(c.code.clone());
                self.controls.push(Control {
                    issue_at: Default::default(),
                    code: ControlCode(c.code.clone()),
                    // The end of a marked route (IOF XML only) is a stop without number, as a crossing
                    // point is.
                    kind: match c.kind {
                        PKind::Control => ControlKind::Control,
                        PKind::MapExchange => ControlKind::MapExchange,
                        _ => ControlKind::CrossingPoint,
                    },
                    map_mm: at,
                    description,
                    number: None,
                    ppen_id: c.id,
                    sheet: sheet_of(&mut self.notes, &c.code, x),
                    punch: punch_of(&mut self.notes, &c.code, x),
                });
            }
        }
    }

    fn description(&mut self, code: &str, d: &Description) -> ControlDescription {
        let mut cols: [Option<String>; 6] = Default::default();
        let mut single = false;
        for (i, id) in d.columns.iter().enumerate() {
            let Some(id) = id else { continue };
            let column = char::from(b'C' + i as u8);
            match iof_2024(id) {
                Some(Mapped { id: new, single: s }) => {
                    single |= s;
                    // The bend was column G in 2004 and is column F since 2018.
                    if new == BEND_2024 && i == 4 && d.columns[3].is_none() {
                        cols[3] = Some(new);
                    } else {
                        cols[i] = Some(new);
                    }
                }
                None => {
                    self.notes.push(ImportNote::UnmappedSymbol {
                        control: code.to_owned(),
                        column,
                        id: id.clone(),
                    });
                    // Not kept: a 2004 number may mean another symbol in 2024 (12.3 is "West part").
                }
            }
        }
        // "Crossing", "junction" or "between" objects of the same kind: the 2024 standard names both
        // features, in columns D and E.
        if single && cols[2].is_none() {
            cols[2] = cols[1].clone();
        }
        let f_text = d.column_f_text.clone();
        let [c, d, e, f, g, h] = cols;
        ControlDescription {
            c,
            d,
            e,
            f,
            g,
            h,
            f_text,
        }
    }

    /// Imports one course; returns its name in the project, or `None` when it is skipped. A map issue point
    /// before the start (ADR 0131) is taken off first; the rest of the course reads as any other.
    fn course(
        &mut self,
        pc: &freemapper_course::Course<MapCoord>,
        kind: MapKind,
    ) -> Option<String> {
        let is_issue = |i: usize| {
            pc.stops
                .get(i)
                .is_some_and(|s| self.issue.contains(&s.control))
        };
        let is_start = |i: usize| {
            pc.stops.get(i).is_some_and(|s| {
                !self.issue.contains(&s.control)
                    && self
                        .kinds
                        .get(&s.control)
                        .is_some_and(|(k, _)| *k == PKind::Start)
            })
        };
        if !(is_issue(0) && is_start(1)) {
            return self.course_from_start(pc, kind);
        }
        let mut rest = pc.clone();
        let point = rest.stops.remove(0);
        let leg = (!rest.legs.is_empty()).then(|| rest.legs.remove(0));
        self.stop_shift = 1;
        let name = self.course_from_start(&rest, kind);
        self.stop_shift = 0;
        let name = name?;
        let (leg_gaps, cut) = leg
            .as_ref()
            .map(|l| import_leg_gaps(&l.gaps))
            .unwrap_or_default();
        if cut {
            self.notes.push(ImportNote::GapsLimited {
                course: name.clone(),
                limit: MAX_GAPS_PER_SITE,
            });
        }
        if let Some(course) = self.courses.iter_mut().find(|c| c.name == name) {
            course.map_issue = Some(IssueLead {
                code: ControlCode(point.control),
                bends: leg.map(|l| points(l.bends)).unwrap_or_default(),
                leg_gaps,
            });
        }
        Some(name)
    }

    /// A course whose first stop is its start.
    fn course_from_start(
        &mut self,
        pc: &freemapper_course::Course<MapCoord>,
        kind: MapKind,
    ) -> Option<String> {
        let skip = |notes: &mut Vec<ImportNote>, why| {
            notes.push(ImportNote::Skipped {
                course: pc.name.clone(),
                why,
            });
            None
        };
        let trimmed = pc.name.trim();
        if trimmed.is_empty() {
            return skip(&mut self.notes, "no name");
        }
        let mut name = trimmed.to_owned();
        let mut n = 1;
        while self.courses.iter().any(|c| c.name == name) {
            n += 1;
            name = format!("{trimmed} ({n})");
        }
        let stop_kind = |s: &freemapper_course::Stop| {
            self.kinds
                .get(&s.control)
                .map(|(k, _)| *k)
                .unwrap_or(PKind::Control)
        };
        let kinds: Vec<PKind> = pc.stops.iter().map(stop_kind).collect();
        if kinds.first() != Some(&PKind::Start) {
            return skip(&mut self.notes, "no start");
        }
        if kinds.len() < 2 || kinds.last() != Some(&PKind::Finish) {
            return skip(&mut self.notes, "no finish");
        }
        let inner = &pc.stops[1..pc.stops.len() - 1];
        if inner.iter().zip(&kinds[1..kinds.len() - 1]).any(|(s, k)| {
            matches!(k, PKind::Finish) || (*k == PKind::Start && !self.issue.contains(&s.control))
        }) {
            return skip(&mut self.notes, "start or finish inside the course");
        }
        if name != pc.name {
            self.notes.push(ImportNote::CourseRenamed {
                from: pc.name.clone(),
                to: name.clone(),
            });
        }

        if pc.kind == PCourseKind::Score {
            return self.score_course(name, pc, &kinds);
        }
        let data = self.course_data(&name, pc);
        let course_index = self.courses.len();
        let ratio = pc.course_obj_ratio.unwrap_or(1.0);
        let mut ccs: Vec<CourseControl> = Vec::new();
        let mut start_bends = Vec::new();
        let mut start_taped = false;
        let mut start_flag_part = None;
        // The leg leaving the last stop taken over: its bends and whether it is taped.
        let leg = |i: usize| pc.legs.get(i);
        let mut bends: Vec<MapPoint> = leg(0).map(|l| points(l.bends.clone())).unwrap_or_default();
        let mut taped = leg(0).is_some_and(|l| l.marked_route);
        let mut flag = LegFlag::of(leg(0));
        let mut limited = false;
        let take_leg_gaps = |leg: Option<&freemapper_course::Leg<MapCoord>>, limited: &mut bool| {
            let (gaps, cut) = leg.map(|l| import_leg_gaps(&l.gaps)).unwrap_or_default();
            *limited |= cut;
            gaps
        };
        let mut leg_gaps_now = take_leg_gaps(leg(0), &mut limited);
        let mut start_leg_gaps: Vec<LegGap> = Vec::new();
        let mut number = 0;
        for (j, stop) in pc.stops.iter().enumerate().take(pc.stops.len() - 1).skip(1) {
            let out = leg(j);
            let flag_part = flag.resolve(&bends, &name, ccs.last(), &mut self.notes);
            close_leg(
                &mut ccs,
                &mut start_bends,
                &mut start_taped,
                &mut start_flag_part,
                &mut start_leg_gaps,
                (bends, taped, flag_part, std::mem::take(&mut leg_gaps_now)),
            );
            if kinds[j] == PKind::Control {
                number += 1;
                // The box is as wide as the number printed in it.
                let printed = match self.widths {
                    Widths::Printed => data.first_control_number + number - 1,
                    Widths::Sequence => number,
                };
                let placement = stop.number_text_at.map(|o| {
                    let (placement, clamped) = placement(o, kind, printed, ratio);
                    if clamped && self.clamped.insert(stop.control.clone()) {
                        self.notes.push(ImportNote::NumberGapClamped {
                            control: stop.control.clone(),
                        });
                    }
                    placement
                });
                self.numbers
                    .entry(stop.control.clone())
                    .or_default()
                    .push(Numbered {
                        course: course_index,
                        stop: ccs.len(),
                        placement,
                    });
            }
            let mut cc = CourseControl::new(ControlCode(stop.control.clone()));
            let lines = self
                .extras
                .stops
                .get(&(self.current_course, j + self.stop_shift))
                .cloned()
                .unwrap_or_default();
            cc.sheet_before = sheet_text(&mut self.notes, &name, "line before", &lines.text_before);
            cc.sheet_after = sheet_text(&mut self.notes, &name, "line after", &lines.text_after);
            cc.exchange = kinds[j] == PKind::Control && stop.kind == Some(PKind::MapExchange);
            cc.flip = stop.map_flip && (cc.exchange || kinds[j] == PKind::MapExchange);
            if kinds[j] == PKind::Control {
                let (gaps, cut) = import_circle_gaps(&stop.circle_gaps);
                cc.circle_gaps = gaps;
                limited |= cut;
            }
            ccs.push(cc);
            bends = out.map(|l| points(l.bends.clone())).unwrap_or_default();
            taped = out.is_some_and(|l| l.marked_route);
            flag = LegFlag::of(out);
            leg_gaps_now = take_leg_gaps(out, &mut limited);
        }
        let flag_part = flag.resolve(&bends, &name, ccs.last(), &mut self.notes);
        close_leg(
            &mut ccs,
            &mut start_bends,
            &mut start_taped,
            &mut start_flag_part,
            &mut start_leg_gaps,
            (bends, taped, flag_part, leg_gaps_now),
        );
        let (finish_circle_gaps, cut) = pc
            .stops
            .last()
            .map(|s| import_circle_gaps(&s.circle_gaps))
            .unwrap_or_default();
        limited |= cut;
        if limited {
            self.notes.push(ImportNote::GapsLimited {
                course: name.clone(),
                limit: MAX_GAPS_PER_SITE,
            });
        }
        let (Some(start), Some(finish)) = (pc.stops.first(), pc.stops.last()) else {
            return None;
        };
        self.courses.push(Course {
            start_leg_gaps,
            finish_circle_gaps,
            name: name.clone(),
            classes: Vec::new(),
            start: start.control.clone(),
            finish: finish.control.clone(),
            start_bends,
            start_taped,
            print_area: None,
            climb_m: pc.climb_m.map(|c| c.round() as u32),
            planned_print_scale: pc.print_scale_hint,
            ppen_id: pc.id,
            kind: CourseKind::Individual { controls: ccs },
            secondary_title: data.secondary_title,
            length_override_m: data.length_override_m,
            load: data.load,
            hide_from_reports: pc.hide_from_reports,
            first_control_number: data.first_control_number,
            score_column: data.score_column,
            start_flag_part,
            map_issue: None,
        });
        Some(name)
    }

    /// Imports a score course: its controls in file order with the value each code carries. Time limit, penalty
    /// and links are not in a `.ppen` (ADR 0118), so the course gets the assumed time limit and a note.
    fn score_course(
        &mut self,
        name: String,
        pc: &freemapper_course::Course<MapCoord>,
        kinds: &[PKind],
    ) -> Option<String> {
        let data = self.course_data(&name, pc);
        let mut controls = Vec::new();
        for (stop, kind) in pc.stops.iter().zip(kinds) {
            if *kind != PKind::Control {
                continue;
            }
            let code = stop.control.clone();
            let carried = crate::score::code::value_of_code(&code).map(u32::from);
            if let (Some(points), Some(value)) = (stop.points, carried)
                && points != value
            {
                self.notes.push(ImportNote::ScorePointsIgnored {
                    course: name.clone(),
                    control: code.clone(),
                });
            }
            let value = carried.or(stop.points).filter(|v| *v > 0).unwrap_or(1);
            controls.push(ScoreControl {
                code: ControlCode(code),
                value,
            });
        }
        self.notes.push(ImportNote::ScoreDetailsAssumed {
            course: name.clone(),
        });
        let (start, finish) = (pc.stops.first()?, pc.stops.last()?);
        self.courses.push(Course {
            start_leg_gaps: Vec::new(),
            finish_circle_gaps: Vec::new(),
            name: name.clone(),
            classes: Vec::new(),
            start: start.control.clone(),
            finish: finish.control.clone(),
            start_bends: Vec::new(),
            start_taped: false,
            print_area: None,
            climb_m: None,
            planned_print_scale: pc.print_scale_hint,
            ppen_id: pc.id,
            kind: CourseKind::Score {
                time_limit_min: ASSUMED_SCORE_TIME_LIMIT_MIN,
                penalty_per_min: None,
                controls,
                links: Vec::new(),
            },
            secondary_title: data.secondary_title,
            length_override_m: None,
            load: data.load,
            hide_from_reports: pc.hide_from_reports,
            first_control_number: 1,
            score_column: data.score_column,
            start_flag_part: None,
            map_issue: None,
        });
        Some(name)
    }

    /// The course data of `pc` that a project can hold; each value outside its limits is noted and
    /// left out.
    fn course_data(&mut self, name: &str, pc: &freemapper_course::Course<MapCoord>) -> CourseData {
        let mut dropped = |field| {
            self.notes.push(ImportNote::CourseValueDropped {
                course: name.to_owned(),
                field,
            });
        };
        let secondary_title = pc.secondary_title.as_deref().and_then(|title| {
            normalise_secondary_title(title).unwrap_or_else(|_| {
                dropped("secondary title");
                None
            })
        });
        // The length stays as the file has it; only the range is checked.
        let length_override_m = pc.length_m.filter(|&m| {
            let fits = check_length_override(m).is_ok();
            if !fits {
                dropped("length");
            }
            fits
        });
        let load = pc.load.filter(|&n| {
            let fits = check_load(n).is_ok();
            if !fits {
                dropped("load");
            }
            fits
        });
        let first_control_number = check_first_control_number(pc.first_control_number)
            .unwrap_or_else(|_| {
                dropped("first control number");
                1
            });
        CourseData {
            score_column: match pc.score_column {
                freemapper_course::ScoreColumn::A => freemapper_courseplan_model::ScoreColumn::A,
                freemapper_course::ScoreColumn::B => freemapper_courseplan_model::ScoreColumn::B,
                freemapper_course::ScoreColumn::H => freemapper_courseplan_model::ScoreColumn::H,
                freemapper_course::ScoreColumn::None => {
                    freemapper_courseplan_model::ScoreColumn::None
                }
            },
            secondary_title,
            length_override_m,
            load,
            first_control_number,
        }
    }

    /// Puts each control's number placements into place: central when every course that numbers the
    /// control gives the same placement, else on the course controls.
    fn central_numbers(&mut self) {
        let index: HashMap<String, usize> = self
            .controls
            .iter()
            .enumerate()
            .map(|(i, c)| (c.code.0.clone(), i))
            .collect();
        for code in &self.order {
            let Some(list) = self.numbers.get(code) else {
                continue;
            };
            if list
                .iter()
                .any(|n| n.placement.as_ref().is_some_and(|p| p.gap_mm <= 0.0))
            {
                self.notes.push(ImportNote::NumberIntoCircle {
                    control: code.clone(),
                });
            }
            let first = list[0].placement.clone();
            if first.is_some() && list.iter().all(|n| n.placement == first) {
                if let Some(&i) = index.get(code) {
                    self.controls[i].number = first;
                }
                continue;
            }
            for n in list {
                if let CourseKind::Individual { controls } = &mut self.courses[n.course].kind {
                    controls[n.stop].number = n.placement.clone();
                }
            }
        }
    }

    /// A new special object id `prefix` plus a number, unused by controls and other specials.
    fn new_id(&mut self, prefix: &str) -> String {
        (1..)
            .map(|n| format!("{prefix}{n}"))
            .find(|id| !self.used_ids.contains(id))
            .inspect(|id| {
                self.used_ids.insert(id.clone());
            })
            .unwrap_or_default()
    }

    /// The look of the line, rectangle or ellipse at `index` of the raw event, fitted to the limits of the
    /// project; a note says when it had to change.
    fn shape_look(
        &mut self,
        styles: &SpecialStyles,
        index: usize,
        pp_kind: &'static str,
    ) -> Option<LineAppearance> {
        styles.lines.get(&index).map(|a| {
            let (a, changed) = line_from_core(a);
            if changed {
                self.fitted(pp_kind);
            }
            a
        })
    }

    fn special(
        &mut self,
        special: Special<MapCoord>,
        (styles, index): (&SpecialStyles, usize),
        names: &HashMap<&str, Vec<String>>,
    ) {
        let (pp_kind, filter) = match &special {
            Special::OutOfBounds { courses, .. } => ("out-of-bounds", courses),
            Special::Dangerous { courses, .. } => ("dangerous-area", courses),
            Special::ForbiddenRoute { courses, .. } => ("forbidden-route", courses),
            Special::Boundary { courses, .. } => ("boundary", courses),
            Special::MarkedRoute { courses, .. } => ("marked-route", courses),
            Special::FirstAid { courses, .. } => ("first-aid", courses),
            Special::Water { courses, .. } => ("water", courses),
            Special::Text { courses, .. } => ("text", courses),
            Special::Line { courses, .. } => ("line", courses),
            Special::WhiteOut { courses, .. } => ("white-out", courses),
            Special::RegistrationMark { courses, .. } => ("registration-mark", courses),
            Special::OptionalCrossing { courses, .. } => ("optional-crossing-point", courses),
            Special::TemporaryConstruction { courses, .. } => ("temporary-construction", courses),
            Special::Image { courses, .. } => ("image", courses),
            Special::Rectangle { courses, .. } => ("rectangle", courses),
            Special::Ellipse { courses, .. } => ("ellipse", courses),
            Special::Descriptions { courses, .. } => ("descriptions", courses),
        };
        if let Some(((x0, y0), (x1, y1))) = self.bounds {
            let outside = |p: &MapCoord| {
                let p = point(*p);
                !(x0 <= p.x && p.x <= x1 && y0 <= p.y && p.y <= y1)
            };
            let off = match &special {
                Special::OutOfBounds { rings: r, .. }
                | Special::Dangerous { rings: r, .. }
                | Special::TemporaryConstruction { rings: r, .. } => {
                    r.iter().flatten().any(outside)
                }
                Special::ForbiddenRoute { path, .. }
                | Special::MarkedRoute { path, .. }
                | Special::Boundary { path, .. }
                | Special::Line { path, .. } => path.iter().any(outside),
                Special::WhiteOut { rings, .. } => rings.iter().flatten().any(outside),
                Special::FirstAid { pt, .. }
                | Special::Water { pt, .. }
                | Special::Text { pt, .. }
                | Special::RegistrationMark { pt, .. }
                | Special::OptionalCrossing { pt, .. } => outside(pt),
                Special::Image { from, to, .. }
                | Special::Rectangle { from, to, .. }
                | Special::Ellipse { from, to, .. }
                | Special::Descriptions { from, to, .. } => outside(from) || outside(to),
            };
            if off {
                self.notes.push(ImportNote::SpecialOffMap { kind: pp_kind });
                return;
            }
        }
        let courses: Vec<String> = match filter {
            CourseFilter::All => Vec::new(),
            CourseFilter::Only(list) => {
                let mut kept: Vec<String> = Vec::new();
                for n in list {
                    let Some(found) = names.get(n.as_str()) else {
                        continue;
                    };
                    if found.len() > 1 {
                        self.notes.push(ImportNote::SpecialCourseAmbiguous {
                            kind: pp_kind,
                            name: n.clone(),
                        });
                    }
                    kept.extend(
                        found
                            .iter()
                            .filter(|f| !kept.contains(f))
                            .cloned()
                            .collect::<Vec<_>>(),
                    );
                }
                if kept.is_empty() {
                    // An empty list would mean all courses.
                    self.notes
                        .push(ImportNote::SpecialWithoutCourse { kind: pp_kind });
                    return;
                }
                kept
            }
        };
        match special {
            Special::OutOfBounds { rings, id: sid, .. } => {
                // One special with several rings becomes several objects; the id goes to the first.
                for (n, ring) in rings.into_iter().enumerate() {
                    let ppen_id = if n == 0 { sid } else { None };
                    let id = self.new_id("OOB");
                    self.specials.push(SpecialObject::OutOfBoundsArea {
                        id,
                        ppen_id,
                        polygon: points(ring),
                        courses: courses.clone(),
                    });
                }
            }
            Special::Dangerous { rings, id: sid, .. } => {
                for (n, ring) in rings.into_iter().enumerate() {
                    let ppen_id = if n == 0 { sid } else { None };
                    let id = self.new_id("DANGER");
                    self.specials.push(SpecialObject::DangerousArea {
                        id,
                        ppen_id,
                        polygon: points(ring),
                        courses: courses.clone(),
                    });
                }
            }
            Special::ForbiddenRoute { path, id: sid, .. } => {
                let id = self.new_id("FORBID");
                self.specials.push(SpecialObject::ForbiddenRoute {
                    id,
                    ppen_id: sid,
                    points: points(path),
                    courses,
                });
            }
            Special::MarkedRoute { path, id: sid, .. } => {
                let id = self.new_id("ROUTE");
                self.specials.push(SpecialObject::MarkedRoute {
                    id,
                    ppen_id: sid,
                    points: points(path),
                    courses,
                });
            }
            Special::FirstAid { pt, id: sid, .. } => {
                let id = self.new_id("AID");
                self.specials.push(SpecialObject::FirstAid {
                    id,
                    ppen_id: sid,
                    map_mm: point(pt),
                    courses,
                });
            }
            Special::Water { pt, id: sid, .. } => {
                let id = self.new_id("WATER");
                self.specials.push(SpecialObject::Water {
                    id,
                    ppen_id: sid,
                    map_mm: point(pt),
                    courses,
                });
            }
            Special::Boundary { path, id: sid, .. } => {
                if path.len() < 2 {
                    self.too_few_points(pp_kind);
                    return;
                }
                let id = self.new_id("BOUNDARY");
                self.specials.push(SpecialObject::Boundary {
                    id,
                    ppen_id: sid,
                    points: points(path),
                    courses,
                });
            }
            Special::Line { path, id: sid, .. } => {
                if path.len() < 2 {
                    self.too_few_points(pp_kind);
                    return;
                }
                let appearance = styles.lines.get(&index).map(|a| {
                    let (a, changed) = line_from_core(a);
                    if changed {
                        self.fitted(pp_kind);
                    }
                    a
                });
                let id = self.new_id("LINE");
                self.specials.push(SpecialObject::Line {
                    id,
                    ppen_id: sid,
                    points: points(path),
                    appearance,
                    courses,
                });
            }
            Special::WhiteOut { rings, id: sid, .. } => {
                // One special with several rings becomes several objects; the id goes to the first.
                for (n, ring) in rings.into_iter().enumerate() {
                    if ring.len() < 3 {
                        self.too_few_points(pp_kind);
                        continue;
                    }
                    let ppen_id = if n == 0 { sid } else { None };
                    let id = self.new_id("WHITEOUT");
                    self.specials.push(SpecialObject::WhiteOut {
                        id,
                        ppen_id,
                        polygon: points(ring),
                        courses: courses.clone(),
                    });
                }
            }
            Special::RegistrationMark { pt, id: sid, .. } => {
                let id = self.new_id("REGMARK");
                self.specials.push(SpecialObject::RegistrationMark {
                    id,
                    ppen_id: sid,
                    map_mm: point(pt),
                    courses,
                });
            }
            Special::OptionalCrossing {
                pt,
                orientation_deg,
                stretch,
                id: sid,
                ..
            } => {
                if !orientation_deg.is_finite()
                    || stretch.is_some_and(|v| !(v.is_finite() && v > 0.0))
                {
                    self.fitted(pp_kind);
                    return;
                }
                let id = self.new_id("OPTCROSS");
                self.specials.push(SpecialObject::OptionalCrossing {
                    id,
                    ppen_id: sid,
                    map_mm: point(pt),
                    orientation_deg,
                    stretch,
                    courses,
                });
            }
            Special::TemporaryConstruction { rings, id: sid, .. } => {
                // One ring each, like the white-out; the id goes to the first.
                for (n, ring) in rings.into_iter().enumerate() {
                    if ring.len() < 3 {
                        self.too_few_points(pp_kind);
                        continue;
                    }
                    let ppen_id = if n == 0 { sid } else { None };
                    let id = self.new_id("TEMPCON");
                    self.specials.push(SpecialObject::TemporaryConstruction {
                        id,
                        ppen_id,
                        polygon: points(ring),
                        courses: courses.clone(),
                    });
                }
            }
            Special::Image {
                from,
                to,
                format,
                data_base64,
                id: sid,
                ..
            } => {
                let Some((from, to)) = corners(from, to) else {
                    self.too_few_points(pp_kind);
                    return;
                };
                let usable = ["png", "jpg", "jpeg", "gif", "bmp"].contains(&format.as_str())
                    && data_base64.len() <= MAX_IMAGE_BASE64
                    && freemapper_courseplan_model::base64::decode_len_ok(&data_base64).is_some();
                if !usable {
                    self.notes.push(ImportNote::UnknownElement(format!(
                        "special object {pp_kind} without usable data"
                    )));
                    return;
                }
                let magic = freemapper_courseplan_model::base64::decode(&data_base64)
                    .as_deref()
                    .and_then(freemapper_courseplan_model::base64::looks_like_image);
                if magic != Some(canonical_image_format(&format)) {
                    self.notes.push(ImportNote::ImageFormatMismatch { format });
                    return;
                }
                let id = self.new_id("IMAGE");
                self.specials.push(SpecialObject::Image {
                    id,
                    ppen_id: sid,
                    from,
                    to,
                    format,
                    data_base64,
                    courses,
                });
            }
            Special::Rectangle {
                from,
                to,
                corner_radius_mm,
                id: sid,
                ..
            } => {
                let Some((from, to)) = corners(from, to) else {
                    self.too_few_points(pp_kind);
                    return;
                };
                let appearance = self.shape_look(styles, index, pp_kind);
                let radius = if corner_radius_mm.is_finite() {
                    corner_radius_mm.clamp(0.0, 50.0)
                } else {
                    0.0
                };
                if radius != corner_radius_mm {
                    self.fitted(pp_kind);
                }
                let id = self.new_id("RECT");
                self.specials.push(SpecialObject::Rectangle {
                    id,
                    ppen_id: sid,
                    from,
                    to,
                    corner_radius_mm: radius,
                    appearance,
                    courses,
                });
            }
            Special::Ellipse {
                from, to, id: sid, ..
            } => {
                let Some((from, to)) = corners(from, to) else {
                    self.too_few_points(pp_kind);
                    return;
                };
                let appearance = self.shape_look(styles, index, pp_kind);
                let id = self.new_id("ELLIPSE");
                self.specials.push(SpecialObject::Ellipse {
                    id,
                    ppen_id: sid,
                    from,
                    to,
                    appearance,
                    courses,
                });
            }
            Special::Descriptions {
                from,
                to,
                columns,
                id: sid,
                ..
            } => {
                // Purple Pen's two places are the ends of one line; they stay as the file gives them.
                let (from, to) = (point(from), point(to));
                if from == to {
                    self.too_few_points(pp_kind);
                    return;
                }
                let id = self.new_id("DESCRIPTIONS");
                self.specials.push(SpecialObject::Descriptions {
                    id,
                    ppen_id: sid,
                    from,
                    to,
                    columns,
                    courses,
                });
            }
            Special::Text {
                pt,
                text,
                size_mm,
                id: sid,
                ..
            } => {
                let (text, size_mm, changed) = fit_text(&text, size_mm);
                if check_special_text(&text, size_mm).is_err() {
                    self.notes.push(ImportNote::UnknownElement(format!(
                        "special object {pp_kind} without usable text"
                    )));
                    return;
                }
                if changed {
                    self.notes.push(ImportNote::UnknownElement(format!(
                        "special object {pp_kind} changed to fit the limits of the project"
                    )));
                }
                let style = styles
                    .texts
                    .get(&index)
                    .map_or_else(TextStyle::default, |t| {
                        let (t, changed) = text_from_core(t);
                        if changed {
                            self.fitted(pp_kind);
                        }
                        t
                    });
                let id = self.new_id("TEXT");
                self.specials.push(SpecialObject::Text {
                    id,
                    ppen_id: sid,
                    map_mm: point(pt),
                    text,
                    size_mm,
                    style,
                    courses,
                });
            }
        }
    }

    /// A look or value of a special object was changed to fit the limits of the project; says so.
    fn fitted(&mut self, pp_kind: &'static str) {
        self.notes.push(ImportNote::UnknownElement(format!(
            "special object {pp_kind} changed to fit the limits of the project"
        )));
    }

    /// A special object with too few points for its kind is left out and noted.
    fn too_few_points(&mut self, pp_kind: &'static str) {
        self.notes.push(ImportNote::UnknownElement(format!(
            "special object {pp_kind} with too few points"
        )));
    }
}

/// The name `looks_like_image` gives a format name of the file (`jpeg` is `jpg`).
fn canonical_image_format(format: &str) -> &str {
    if format == "jpeg" { "jpg" } else { format }
}

/// The values of a course that have limits.
struct CourseData {
    secondary_title: Option<String>,
    length_override_m: Option<f64>,
    load: Option<u32>,
    first_control_number: u32,
    score_column: freemapper_courseplan_model::ScoreColumn,
}

/// The partial flagging of the leg being collected.
struct LegFlag {
    part: Option<LegFlagPart<MapCoord>>,
}

impl LegFlag {
    fn of(leg: Option<&freemapper_course::Leg<MapCoord>>) -> LegFlag {
        LegFlag {
            part: leg.and_then(|l| l.flag_part),
        }
    }

    /// The part on a leg with `bends`; notes one that cannot be kept. `from` is the control the leg
    /// leaves from.
    fn resolve(
        &self,
        bends: &[MapPoint],
        course: &str,
        from: Option<&CourseControl>,
        notes: &mut Vec<ImportNote>,
    ) -> Option<FlagPart> {
        let part = self.part.and_then(|p| {
            let at = point(p.at);
            let bend = bends.iter().position(|b| *b == at)?;
            Some(FlagPart {
                kind: match p.kind {
                    LegFlagKind::Beginning => FlagKind::Beginning,
                    LegFlagKind::End => FlagKind::End,
                    LegFlagKind::IssuePointMiddle => FlagKind::Middle,
                },
                bend: u16::try_from(bend).ok()?,
            })
        });
        if part.is_none() && self.part.is_some() {
            notes.push(ImportNote::FlagPartDropped {
                course: course.to_owned(),
                control: from.map(|c| c.code.0.clone()),
            });
        }
        part
    }
}

/// Gives the leg leaving the last stop taken over its bends and flagging: the start's when no control
/// is taken over yet.
fn close_leg(
    ccs: &mut [CourseControl],
    start_bends: &mut Vec<MapPoint>,
    start_taped: &mut bool,
    start_flag_part: &mut Option<FlagPart>,
    start_leg_gaps: &mut Vec<LegGap>,
    (bends, taped, flag_part, gaps): (Vec<MapPoint>, bool, Option<FlagPart>, Vec<LegGap>),
) {
    match ccs.last_mut() {
        Some(cc) => {
            cc.bends = bends;
            cc.taped = taped;
            cc.flag_part = flag_part;
            cc.leg_gaps = gaps;
        }
        None => {
            *start_bends = bends;
            *start_taped = taped;
            *start_flag_part = flag_part;
            *start_leg_gaps = gaps;
        }
    }
}

/// The circle gaps of a stop as the model holds them. A range that is not valid is dropped; more than
/// [`MAX_GAPS_PER_SITE`] ranges are cut, and the flag says so. The input is the fitted event's, in the
/// map frame.
fn import_circle_gaps(raw: &[(f64, f64)]) -> (Vec<CircleGap>, bool) {
    let valid: Vec<CircleGap> = raw
        .iter()
        .map(|&(start, end)| CircleGap { start, end })
        .filter(|g| normalise_circle_gaps(&[*g]).is_ok())
        .collect();
    match normalise_circle_gaps(&valid) {
        Ok(gaps) => (gaps, false),
        Err(_) => (
            normalise_circle_gaps(&valid[..MAX_GAPS_PER_SITE]).unwrap_or_default(),
            true,
        ),
    }
}

/// The leg gaps of a leg as the model holds them, with the rules of [`import_circle_gaps`].
fn import_leg_gaps(raw: &[(f64, f64)]) -> (Vec<LegGap>, bool) {
    let valid: Vec<LegGap> = raw
        .iter()
        .map(|&(from, to)| LegGap { from, to })
        .filter(|g| normalise_leg_gaps(&[*g], None).is_ok())
        .collect();
    match normalise_leg_gaps(&valid, None) {
        Ok(gaps) => (gaps, false),
        Err(_) => (
            normalise_leg_gaps(&valid[..MAX_GAPS_PER_SITE], None).unwrap_or_default(),
            true,
        ),
    }
}

/// The placement of number `number` whose box centre the file puts at `offset` (map mm, y down), with
/// the overprint sizes of `kind` at nominal size and `ratio` map mm per nominal mm.
/// A gap beyond [`MAX_GAP_MM`] is shortened to it; the flag says so.
fn placement(offset: Offset, kind: MapKind, number: u32, ratio: f64) -> (NumberPlacement, bool) {
    let p = placement_from_offset(
        offset,
        circle_outer_radius_mm(kind),
        number_box_mm(kind, number),
        ratio,
    );
    let clamped = p.gap_mm > MAX_GAP_MM;
    let placement = NumberPlacement {
        direction: hundredths(normalize_direction(p.direction)) % 360.0,
        gap_mm: hundredths(p.gap_mm.min(MAX_GAP_MM)),
    };
    (placement, clamped)
}

#[cfg(test)]
mod tests;
