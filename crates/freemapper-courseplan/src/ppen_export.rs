// SPDX-License-Identifier: AGPL-3.0-or-later

//! Export of the project to a Purple Pen event (`.ppen`), the inverse of [`crate::ppen_import`].
//!
//! `freemapper-course` writes the file (core ADR 0014). Its writer takes a `RawEvent` in the file's frame
//! and never flips; `to_raw` maps the project onto one:
//!
//! - Frame: the project holds map mm with y down, a `.ppen` file mm with y up, both at the map scale. A
//!   point `(x, y)` becomes `(x, -y)`; there is no translation and no µm step (a `RawPoint` is mm).
//! - Controls: starts and finishes become controls of kind start and finish, coded by their special
//!   object id, first and in the project's order; then the project's controls and crossing points. Purple
//!   Pen stores a code only for normal controls; a re-import names the others `STA1`, `FIN1`, `CROSS1` …
//!   in file order. That is expected and not noted *(controller's ruling)*; [`ExportNote::CodeNotStored`]
//!   is left for a normal control whose code the reader would not give back.
//! - Courses: individual courses become normal courses with one leg per pair of stops, its bends and
//!   whether it is taped (a marked route), or else the part of it that is flagged, named by the point of
//!   its bend. Secondary title, length override, load, hiding from reports and first control number are
//!   written as the course holds them. Team, relay and score courses are skipped and named, as the IOF
//!   XML export does *(Claude's call)*. The print scale is the planned one, else the map scale, which is
//!   what the project prints at.
//! - Numbers: a stop's placement is the course control's own, else the control's central one, else none
//!   (Purple Pen places it). The offset is [`offset_from_placement`] with the circle and box sizes of the
//!   map kind ([`crate::numbers`]) at the course's `CourseObjRatio`, which [`course_obj_ratio`] gives from
//!   the item scaling, map scale and print scale written: the print scale over the map scale for item
//!   scaling `None`, which the writer uses from scratch. The core function returns the offset in the map
//!   frame (y down), so `dy_mm` changes sign. The import divides by the same ratio, so a placement comes
//!   back within its rounding.
//! - Special objects: out-of-bounds and dangerous areas, single-cross forbidden routes, first aid and water
//!   points, boundaries, lines, white-outs (one ring each), texts, registration marks, optional crossing
//!   points, temporary constructions, images and descriptions boxes. A marked route special and a forbidden
//!   route of several points have no Purple Pen counterpart and are skipped; so is an object whose course
//!   list names only courses not written. The look of texts and lines (`SpecialStyles`, core ADR 0054) is
//!   built in one place, `styles_to_raw`, from the project objects by id, so it follows its object when
//!   others are skipped, removed or added. A text that is new and has no box gets core's estimate and
//!   `ExportNote::TextBoxEstimated`; a line or text without a look of its own gets Purple Pen's default
//!   when new, and keeps the file's look in a patch. An unchanged object keeps its base bytes.
//! - Ids: the Purple Pen ids of the project only when asked, that is when the target is the file the project
//!   is linked to or a new file; ids from another file could capture unrelated objects there. Onto an
//!   unlinked base file, starts, finishes and crossing points that pair neither by id nor by name pair by
//!   their order (`kth_renames`).
//! - Descriptions: a `.ppen` stores Purple Pen's symbol ids, which are 2004 numbers with suffixes, while the
//!   project stores IOF Control Descriptions 2024 numbers. `ppen_columns` wraps the inverse of
//!   `freemapper-course` (core ADR 0017, ADR 0037), which is built from the symbol database, so it cannot
//!   drift from the import. A 2024 number that no Purple Pen id maps to has no counterpart in Purple Pen;
//!   one the file's standard lacks, or the column does not offer, is left out of the exported description
//!   and reported, never replaced by a different symbol. Where Purple Pen has several ids (9.1, 9.3), the
//!   export writes one and says so. A
//!   crossing point has one symbol in Purple Pen (column C); its other columns are left out and reported
//!   the same way. The bend's box depends on the file's description standard, so a patch maps the
//!   descriptions in the base file's standard.
//!
//! [`export_ppen`] writes the mapped event as a new file, or into an existing one (the base) through the
//! writer's patch. Before the patch, the `overlay` submodule puts the base file's own values back wherever
//! the project still equals what the import made of the base file, so that an unchanged project gives the
//! base file back byte for byte and a changed object keeps what the project does not hold. An export
//! deletes nothing: an object of the base file the project does not mention is kept and noted.
//!
//! Terms follow `docs/glossary.md`.

use std::collections::{HashMap, HashSet};

use freemapper_course::description_symbols::{
    ColumnNote, PpenColumns, Refusal, Standard, ppen_columns as core_columns, ppen_symbol,
    symbol_kind,
};
use freemapper_course::{
    Control as PControl, ControlKind as PKind, Course as PCourse, CourseFilter,
    CourseKind as PCourseKind, CourseSource, Description, DescriptionStandard, ItemScaling,
    KeptObject, Leg, LegFlagKind, LegFlagPart, LineEnding, MapStandard, PatchOptions, PpenMap,
    PpenWriteError, RawEvent, RawPoint, ScoreColumn, ScratchOptions, SourceFormat, Special, Stop,
    WriteNote, course_obj_ratio, offset_from_placement, write_ppen_full, write_ppen_patch_full,
    write_ppen_patch_variations, write_ppen_variations,
};
use freemapper_course::{
    LineAppearance as CoreLine, LineKind as CoreLineKind, SpecialColor as CoreColor, SpecialStyles,
    TextStyle as CoreText,
};
use freemapper_courseplan_model::{
    CircleGap, Control, ControlCode, ControlDescription, ControlKind, Course, CourseControl,
    CourseKind, Event, FlagKind, FlagPart, LegGap, LineKind, MapPoint, NumberPlacement,
    SpecialColor, SpecialObject, clip_leg_gaps, normalise_circle_gaps, normalise_leg_gaps,
};

pub use freemapper_course::Deletions;

use crate::course::{course_legs, number_controls};
use crate::map::{MapKind, map_kind};
use crate::numbers::{circle_outer_radius_mm, number_box_mm};
use crate::omap::MapDocument;
use crate::ppen_course_data::{inherit_flag_parts, set_flag_parts};
use crate::ppen_import::{PpenImport, PpenImportError};

/// The project mapped onto a Purple Pen event, with what the mapping left out or changed.
#[derive(Debug, Clone, PartialEq)]
pub struct ToRaw {
    pub event: RawEvent,
    pub notes: Vec<ExportNote>,
    /// For each special object of `event`, the index of the project's special object it comes from.
    pub(crate) specials_from: Vec<usize>,
}

/// Something the export did not write, or wrote differently from the project.
#[derive(Debug, Clone, PartialEq)]
pub enum ExportNote {
    /// A course of a kind Purple Pen cannot hold: "team" or "relay".
    CourseSkipped { course: String, kind: &'static str },
    /// A score course was written with its controls and points; its time limit, penalty and mandatory links
    /// have no place in a `.ppen` and stay in the project only.
    ScoreDetailsNotStored { course: String },
    /// A special object left out, and why: "marked route", "forbidden route with several points", "no
    /// course left" (it belongs only to courses that were not written).
    SpecialSkipped { id: String, why: &'static str },
    /// A text that is new in the project has no box; the box is estimated from its text and size, and Purple
    /// Pen may fit it again.
    TextBoxEstimated { id: String },
    /// A description symbol left out: a 2024 id without a Purple Pen id, or a symbol in columns D to H of
    /// a crossing point, which has one symbol (column C) in Purple Pen.
    SymbolWithoutPpenId {
        control: String,
        column: char,
        id: String,
    },
    /// A symbol the file's description standard lacks, left out: the 2018 symbols 2.10 and 15.6, say, in a
    /// 2004 file. `standard` is the one the export used: the file's `"2004"`, `"2018"` or `"2024"`, and
    /// `"2018"` for any other value.
    SymbolNotInStandard {
        control: String,
        column: char,
        id: String,
        standard: String,
    },
    /// A symbol Purple Pen has, but not in this column: its description popup does not offer it there.
    SymbolWrongColumn {
        control: String,
        column: char,
        id: String,
    },
    /// Purple Pen has several symbols for the project's `id` and the export wrote `written`: 9.1 and 9.3
    /// (height or depth, height on slope) are written as `9.1high` and `9.3high`.
    SymbolVariantChosen {
        control: String,
        column: char,
        id: String,
        written: String,
    },
    /// The text of column F on a crossing point or a finish, which Purple Pen has no field for: it is left out.
    ColumnTextDropped { control: String },
    /// A normal control whose code a re-import would not give back: one with blanks at an end, which the
    /// reader trims. Starts, finishes and crossing points get no note, although Purple Pen stores
    /// no code for them and the import names them `STA1`, `FIN1`, `CROSS1` … in file order.
    CodeNotStored { code: String },
    /// Purple Pen flags the leg on its own (into a map exchange or a finish whose symbol is 14.1), although
    /// the project's leg is not taped.
    FlaggingImplied {
        course: String,
        from: String,
        to: String,
    },
    /// The bends of a leg changed that the base file flags only in part (from or up to a bend), and the
    /// point where the flagging starts or stops is no longer a bend; the partial flagging was dropped.
    PartialFlaggingDropped {
        course: String,
        from: String,
        to: String,
    },
    /// A project linked before it could hold the value took it over from the base file.
    CourseDataAdopted { course: String, field: &'static str },
    /// A project linked before it could hold the text of column F of a control, or the description of a
    /// start or finish, took it over from the base file. `control` is the code or the id.
    DescriptionAdopted {
        control: String,
        field: &'static str,
    },
    /// A project linked before it could hold the texts of the description sheet took one over from the base
    /// file (ADR 0134). `owner` is the control, start, finish, course or symbol; `what` is "text", "line
    /// before", "line after", "standard", "language" or "symbol text".
    SheetTextAdopted { owner: String, what: &'static str },
    /// A project that holds such descriptions of its own lacks this one of the base file, so it is
    /// removed.
    DescriptionRemoved {
        control: String,
        field: &'static str,
    },
    /// The base file's gaps of a leg could not be taken over, because the project's bends differ.
    LegGapsDropped {
        course: String,
        from: String,
        to: String,
    },
    /// A project linked before gaps holds some of its own, so these of the base file are removed: those
    /// of a circle (`control` is a control, or the finish).
    CircleGapsRemoved { course: String, control: String },
    /// As [`ExportNote::CircleGapsRemoved`], for the gaps of a leg.
    LegGapsRemoved {
        course: String,
        from: String,
        to: String,
    },
    /// The linked file a new file replaces could not be read, so nothing was taken over from it.
    LinkedFileNotRead,
    /// A map issue point of the course behind the start is left out, and the leg runs past it. The writer of
    /// freemapper-core writes such a point only into a file that already has it (ADR 0129); the point before the
    /// start is always written (ADR 0137).
    MapIssueNotWritten { course: String, control: String },
    /// An object of the base file the project does not mention, kept as it was. An export deletes
    /// nothing.
    Kept(KeptObject),
}

/// A project written as a Purple Pen event.
#[derive(Debug, Clone, PartialEq)]
pub struct PpenExport {
    /// The file, byte order mark included.
    pub text: String,
    /// The Purple Pen id each written project object has in the file.
    pub ids: ExportIds,
    pub notes: Vec<ExportNote>,
    /// The number of courses written.
    pub courses: usize,
}

/// The Purple Pen ids of the written project objects: controls by code, courses by name, special
/// objects (starts and finishes too) by id.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ExportIds {
    pub controls: Vec<(ControlCode, u32)>,
    pub courses: Vec<(String, u32)>,
    pub specials: Vec<(String, u32)>,
    /// The flag parts courses took over from a leg they share (course, leg from 0 at the start, part);
    /// the project keeps them with the ids.
    pub flag_parts: Vec<(String, usize, FlagPart)>,
}

/// Why a project could not be exported to a `.ppen`.
#[derive(Debug, thiserror::Error)]
pub enum PpenExportError {
    /// The base file cannot be read or does not fit the project's map.
    #[error(transparent)]
    Base(#[from] PpenImportError),
    #[error(transparent)]
    Write(#[from] PpenWriteError),
    /// Core refused the forks and loops of a course; nothing is written.
    #[error("the forks and loops of course {course} cannot be written: {source}")]
    Fork {
        course: String,
        source: freemapper_course::variation::VariationError,
    },
    /// The stops of the project's courses would copy more circle gaps from the base file than the reader
    /// takes from a whole file. A base control's gaps go to every stop at it, so a hostile base with many
    /// gaps at a control that the project visits often would otherwise fill memory before the writer's
    /// own limit check.
    #[error("the courses would copy more than {limit} circle gaps from the base file")]
    CircleGapLimit { limit: usize },
}

/// Where an export goes.
#[derive(Debug, Clone)]
pub struct Target<'a> {
    /// The existing `.ppen` to write into, `None` for a new file.
    pub base: Option<&'a [u8]>,
    /// The base is the file the project is linked to (`sources.ppen`), or the new file becomes it: the
    /// project's Purple Pen ids belong to it and are sent.
    pub linked: bool,
    /// The map path a new file names, as Purple Pen stores it.
    pub map_path: String,
    /// The language of the descriptions of a new file, such as "de".
    pub lang: &'a str,
    /// Objects of the base file to delete, by Purple Pen id (the sync's deletions; empty for an export).
    pub delete: Deletions,
}

/// Writes the project's courses as a Purple Pen event: into `target.base`, keeping everything the
/// project does not change byte for byte, or as a new file.
///
/// A patch reads the base file, imports it onto `map` and puts the base file's own values back wherever the
/// project still equals what the import made of them (see the `overlay` module), so that an unchanged
/// project gives the base file back. Objects of the base file the project does not mention are kept and
/// noted; nothing is deleted. The project's Purple Pen ids are used only when `target.linked`.
///
/// A new file names `target.map_path` as an OCAD map (Purple Pen reads `.omap` and `.xmap` maps so), states
/// ISSprOM 2019 for sprint and schoolyard maps and ISOM 2017 for forest maps, IOF 2018 descriptions in
/// `target.lang`, and has CRLF line ends, as Purple Pen 3.x on Windows writes.
///
/// # Errors
/// [`PpenExportError::Base`] for a base file that cannot be read or does not fit the map,
/// [`PpenExportError::Write`] for an event the writer refuses (a base file of an unknown Purple Pen
/// version, two courses drawing one leg differently, a limit).
pub fn export_ppen(
    event: &Event,
    map: &MapDocument,
    target: Target<'_>,
) -> Result<PpenExport, PpenExportError> {
    export_ppen_as(event, map, map_kind(map), target)
}

/// Like [`export_ppen`], with the map kind decided by the caller (see `map_kind_for_file`).
///
/// # Errors
/// As [`export_ppen`].
pub fn export_ppen_as(
    event: &Event,
    map: &MapDocument,
    kind: MapKind,
    target: Target<'_>,
) -> Result<PpenExport, PpenExportError> {
    let map_scale = map.georef.scale_denominator;
    // A map issue point behind the start goes into a file only where the base file has it; one before the start is written from scratch (ADR 0137).
    let base_starts: HashSet<String> = match target.base {
        Some(bytes) => crate::ppen_import::read(bytes)?
            .controls
            .into_iter()
            .filter(|c| c.kind == PKind::Start)
            .map(|c| c.code)
            .collect(),
        None => HashSet::new(),
    };
    let (event, issue_notes) = without_unwritable_issue_points(event, &base_starts);
    let event = &event;
    // Project names of starts, finishes and crossing points paired by their order, by the base file's name.
    let mut back: HashMap<String, String> = HashMap::new();
    let (overlaid, written, mut notes, inherited) = match target.base {
        None => {
            let mut event = event.clone();
            let inherited = inherit_flag_parts(&mut event, None, target.linked);
            let event = &event;
            let settings = event.descriptions.as_ref();
            let standard = settings
                .and_then(|d| d.standard)
                .map_or(DESCRIPTION_STANDARD, |s| s.as_str());
            let mapped = to_raw_in(
                event,
                kind,
                map_scale,
                extras::project_scaling(event, extras::Held::ALL).unwrap_or(ItemScaling::None),
                standard,
                target.linked,
            );
            let mut mapped = mapped;
            overlay::add_leads(event, &mut mapped.event);
            let (controls, courses, specials) = overlay::origins(event, &mapped);
            let styles = styles_to_raw(event, &specials, &[]);
            let options = ScratchOptions {
                map: PpenMap::Ocad {
                    path: target.map_path.clone(),
                },
                map_standard: match kind {
                    MapKind::Sprint | MapKind::Schoolyard => MapStandard::Issprom2019,
                    MapKind::Forest => MapStandard::Isom2017,
                },
                description_standard: if standard == "2004" {
                    DescriptionStandard::Iof2004
                } else {
                    DescriptionStandard::Iof2018
                },
                description_lang: settings
                    .and_then(|d| d.language.clone())
                    .unwrap_or_else(|| target.lang.to_owned()),
                line_ending: LineEnding::Crlf,
            };
            let extras = extras::build(
                event,
                &mapped.event,
                &controls,
                &courses,
                None,
                extras::Held::ALL,
            );
            let variations = forks::variation_courses(event, &mapped.event, map_scale, None, true)
                .map_err(fork_refused)?;
            let written = if variations.is_empty() {
                write_ppen_full(&mapped.event, &styles, &extras, &options)?
            } else {
                write_ppen_variations(&mapped.event, &variations, &styles, &extras, &options)?
            };
            let overlaid = overlay::Overlaid {
                event: mapped.event,
                controls,
                courses,
                specials,
            };
            (overlaid, written, mapped.notes, inherited)
        }
        Some(bytes) => {
            let base = crate::ppen_import::read(bytes)?;
            let import = crate::ppen_import::import_ppen_as(bytes, map, kind)?;
            let renames = if target.linked {
                HashMap::new()
            } else {
                kth_renames(event, &import)
            };
            let renamed;
            let event = if renames.is_empty() {
                event
            } else {
                renamed = rename(event, &renames);
                back = renames.into_iter().map(|(p, b)| (b, p)).collect();
                &renamed
            };
            let mut event = event.clone();
            let inherited = inherit_flag_parts(&mut event, Some(&import), target.linked);
            let event = &event;
            let standard = event
                .descriptions
                .as_ref()
                .and_then(|d| d.standard)
                .map_or_else(|| base_standard(&base, bytes), |s| s.as_str().to_owned());
            // The texts, the punch and the appearance are the project's when it holds them, or when the base is
            // not the linked file; a linked project that does not hold them yet leaves the file's alone
            // (ADR 0134, 0135, 0136).
            let held = extras::Held {
                texts: !target.linked
                    || event.sources.ppen_extras & crate::ppen_course_data::SHEET_TEXT_LEVEL != 0
                    || crate::ppen_course_data::holds_sheet_texts(
                        &event.controls,
                        &event.specials,
                        &event.courses,
                        event.descriptions.as_ref(),
                    ),
                punch: !target.linked
                    || event.sources.ppen_extras & crate::ppen_course_data::PUNCH_LEVEL != 0
                    || crate::ppen_course_data::holds_punch(
                        &event.controls,
                        event.punch_card.as_ref(),
                    ),
                appearance: !target.linked
                    || event.sources.ppen_extras & crate::ppen_course_data::APPEARANCE_LEVEL != 0
                    || crate::ppen_course_data::holds_appearance(event.appearance.as_ref()),
            };
            // The scaling of the project decides the sizes of the numbers and the key of the circle gaps, so
            // it is the one the file is written with; the file's own holds where the project names none.
            let scaling = extras::project_scaling(event, held)
                .unwrap_or_else(|| base.source.item_scaling.unwrap_or_default());
            let mapped = to_raw_in(event, kind, map_scale, scaling, &standard, target.linked);
            let notes = mapped.notes.clone();
            let frame = overlay::Frame {
                kind,
                linked: target.linked,
                rescaled: scaling != base.source.item_scaling.unwrap_or_default(),
            };
            let overlaid = overlay::overlay(mapped, event, &base, &import, &frame)?;
            let styles = styles_to_raw(event, &overlaid.specials, &import.specials);
            let options = PatchOptions {
                delete: target.delete.clone(),
                ids_from_base: target.linked,
            };
            let file = extras::BaseFile::read(bytes);
            let extras = extras::build(
                event,
                &overlaid.event,
                &overlaid.controls,
                &overlaid.courses,
                file.as_ref(),
                held,
            );
            let variations = forks::variation_courses(
                event,
                &overlaid.event,
                map_scale,
                Some((bytes, &import)),
                target.linked,
            )
            .map_err(fork_refused)?;
            let written = if variations.is_empty() {
                write_ppen_patch_full(bytes, &overlaid.event, &styles, &extras, &options)?
            } else {
                write_ppen_patch_variations(
                    bytes,
                    &overlaid.event,
                    &variations,
                    &styles,
                    &extras,
                    &options,
                )?
            };
            (overlaid, written, notes, inherited)
        }
    };

    notes.extend(issue_notes);
    for note in &written.notes {
        notes.push(match note.clone() {
            WriteNote::FlaggingImplied { course, from, to } => {
                ExportNote::FlaggingImplied { course, from, to }
            }
            WriteNote::PartialFlaggingDropped { course, from, to } => {
                ExportNote::PartialFlaggingDropped { course, from, to }
            }
        });
    }
    notes.extend(written.kept.iter().cloned().map(ExportNote::Kept));
    // Only the linked file's project keeps the parts, so only there is something taken over into it.
    let mut noted = HashSet::new();
    notes.extend(
        inherited
            .iter()
            .filter(|_| target.linked)
            .filter(|(course, _, _)| noted.insert(course.clone()))
            .map(|(course, _, _)| ExportNote::CourseDataAdopted {
                course: course.clone(),
                field: "partial flagging",
            }),
    );

    let mut ids = ExportIds {
        flag_parts: inherited,
        ..ExportIds::default()
    };
    for (origin, id) in overlaid.controls.iter().zip(&written.ids.controls) {
        match origin {
            overlay::Origin::Control(code) => ids.controls.push((code.clone(), *id)),
            overlay::Origin::Special(s) => ids.specials.push((s.clone(), *id)),
        }
    }
    ids.courses = overlaid
        .courses
        .iter()
        .cloned()
        .zip(written.ids.courses.iter().copied())
        .collect();
    ids.courses.extend(
        event
            .courses
            .iter()
            .filter(|c| matches!(c.kind, CourseKind::Forked { .. }))
            .map(|c| c.name.clone())
            .zip(written.ids.variation_courses.iter().copied()),
    );
    ids.specials.extend(
        overlaid
            .specials
            .iter()
            .cloned()
            .zip(written.ids.specials.iter().copied()),
    );
    if !back.is_empty() {
        let name = |s: &mut String| {
            if let Some(p) = back.get(s.as_str()) {
                s.clone_from(p);
            }
        };
        ids.controls.iter_mut().for_each(|(c, _)| name(&mut c.0));
        ids.specials.iter_mut().for_each(|(s, _)| name(s));
        for note in &mut notes {
            match note {
                ExportNote::SymbolWithoutPpenId { control, .. }
                | ExportNote::SymbolNotInStandard { control, .. }
                | ExportNote::SymbolWrongColumn { control, .. }
                | ExportNote::ColumnTextDropped { control }
                | ExportNote::SheetTextAdopted { owner: control, .. }
                | ExportNote::SymbolVariantChosen { control, .. } => name(control),
                ExportNote::FlaggingImplied { from, to, .. }
                | ExportNote::PartialFlaggingDropped { from, to, .. }
                | ExportNote::LegGapsDropped { from, to, .. }
                | ExportNote::LegGapsRemoved { from, to, .. } => {
                    name(from);
                    name(to);
                }
                _ => {}
            }
        }
    }
    // The patch keeps the base file's element order; the layer order of the project goes in afterwards.
    let text = if target.base.is_some() {
        let order: Vec<u32> = overlaid
            .specials
            .iter()
            .zip(&written.ids.specials)
            .map(|(_, id)| *id)
            .collect();
        order::special_objects(&written.text, &order)
    } else {
        written.text
    };
    Ok(PpenExport {
        text,
        ids,
        notes,
        courses: overlaid.event.courses.len() + written.ids.variation_courses.len(),
    })
}

fn fork_refused(e: forks::ForkRefused) -> PpenExportError {
    PpenExportError::Fork {
        course: e.course,
        source: e.source,
    }
}

/// `event` without the map issue stops that the export cannot write, and a note for each course stop that
/// went. A map issue point before the start is always written (core takes it as a start with the extras
/// entry `map_issue`, ADR 0137). A stop behind the start is written when the export patches a file that has a start-kind control of that
/// code (the reader gives a map issue point as a start, and core's writer keeps it one there); the course
/// keeps one leg across any other, with the bends of both legs.
fn without_unwritable_issue_points(
    event: &Event,
    base_starts: &HashSet<String>,
) -> (Event, Vec<ExportNote>) {
    // The point before the start is always written (ADR 0137); only a stop behind the start needs the base.
    let leads: HashSet<&ControlCode> = event
        .courses
        .iter()
        .filter_map(|c| c.map_issue.as_ref().map(|l| &l.code))
        .collect();
    let unwritable =
        |c: &Control| c.kind == ControlKind::MapIssue && !base_starts.contains(&c.code.0);
    let gone: HashSet<ControlCode> = event
        .controls
        .iter()
        .filter(|c| unwritable(c))
        .map(|c| c.code.clone())
        .collect();
    if gone.is_empty() {
        return (event.clone(), Vec::new());
    }
    let mut out = event.clone();
    let mut notes = Vec::new();
    out.controls
        .retain(|c| !gone.contains(&c.code) || leads.contains(&c.code));
    for course in &mut out.courses {
        let name = course.name.clone();
        let Course {
            start_bends,
            start_taped,
            start_flag_part,
            start_leg_gaps,
            kind,
            ..
        } = course;
        let CourseKind::Individual { controls } = kind else {
            continue;
        };
        let mut kept: Vec<CourseControl> = Vec::with_capacity(controls.len());
        for cc in controls.drain(..) {
            if !gone.contains(&cc.code) {
                kept.push(cc);
                continue;
            }
            notes.push(ExportNote::MapIssueNotWritten {
                course: name.clone(),
                control: cc.code.0.clone(),
            });
            match kept.last_mut() {
                Some(prev) => {
                    prev.bends.extend(cc.bends);
                    prev.taped &= cc.taped;
                    prev.flag_part = None;
                    prev.leg_gaps.clear();
                }
                None => {
                    start_bends.extend(cc.bends);
                    *start_taped &= cc.taped;
                    *start_flag_part = None;
                    start_leg_gaps.clear();
                }
            }
        }
        *controls = kept;
    }
    (out, notes)
}

/// Puts the Purple Pen ids the export assigned into `event`, and the flag parts its courses took over;
/// returns how many objects had no id before.
pub fn store_ids(event: &mut Event, ids: &ExportIds) -> usize {
    set_flag_parts(event, &ids.flag_parts);
    let mut new = 0;
    let mut put = |slot: Option<u32>, id: u32| -> Option<u32> {
        new += usize::from(slot.is_none());
        Some(id)
    };
    let controls: HashMap<ControlCode, usize> = event
        .controls
        .iter()
        .enumerate()
        .map(|(i, c)| (c.code.clone(), i))
        .collect();
    for (code, id) in &ids.controls {
        if let Some(&i) = controls.get(code) {
            let c = &mut event.controls[i];
            c.ppen_id = put(c.ppen_id, *id);
        }
    }
    let courses: HashMap<String, usize> = event
        .courses
        .iter()
        .enumerate()
        .map(|(i, c)| (c.name.clone(), i))
        .collect();
    for (name, id) in &ids.courses {
        if let Some(&i) = courses.get(name) {
            let c = &mut event.courses[i];
            c.ppen_id = put(c.ppen_id, *id);
        }
    }
    let specials: HashMap<String, usize> = event
        .specials
        .iter()
        .enumerate()
        .map(|(i, s)| (s.id().to_owned(), i))
        .collect();
    for (special_id, id) in &ids.specials {
        if let Some(&i) = specials.get(special_id) {
            let s = &mut event.specials[i];
            let id = put(s.ppen_id(), *id);
            s.set_ppen_id(id);
        }
    }
    new
}

/// The description standard of a base file: that of its descriptions, else the `description` attribute
/// of its first `standards` element, else 2004, the reader's default.
///
/// The attribute comes from an XML parse, so comments, blanks around `=` and line breaks inside the tag
/// are read as XML reads them. The bytes have passed the reader's size, DOCTYPE and depth guards already;
/// a parse error ends the search with the default.
fn base_standard(base: &RawEvent, bytes: &[u8]) -> String {
    use quick_xml::events::Event as Xml;
    if let Some(d) = base.controls.iter().find_map(|c| c.description.as_ref()) {
        return d.standard.clone();
    }
    let text = String::from_utf8_lossy(bytes);
    let mut reader = quick_xml::Reader::from_str(&text);
    loop {
        match reader.read_event() {
            Ok(Xml::Start(e) | Xml::Empty(e)) if e.name().as_ref() == "standards" => {
                return match e.try_get_attribute("description") {
                    Ok(Some(a)) => a.value.trim().to_owned(),
                    _ => "2004".to_owned(),
                };
            }
            Ok(Xml::Eof) | Err(_) => return "2004".to_owned(),
            Ok(_) => {}
        }
    }
}

/// Renames that pair the project's starts, finishes and crossing points with those of an unlinked base
/// file by their order, from project name to the import's name.
///
/// Purple Pen stores no code for these objects, and the import names them `STA1`, `FIN1`, `CROSS1` … in
/// file order, while a project that did not come from the file has its own names (`S1`, `F1`, its own
/// code). Without a link there is no Purple Pen id either, so nothing pairs them, and every export would
/// add a moved start once more. The fallback, per kind: when the project has as many of the kind as the
/// import, and not one of them pairs by name, the k-th of the project is the k-th of the import, in file
/// order, the order in which the import gives the names *(controller's ruling)*. The kind is left alone
/// when a counterpart name is in use in the project for something else.
pub(crate) fn kth_renames(event: &Event, import: &PpenImport) -> HashMap<String, String> {
    let starts = |specials: &[SpecialObject], start: bool| -> Vec<String> {
        specials
            .iter()
            .filter(|s| match s {
                SpecialObject::Start { .. } => start,
                SpecialObject::Finish { .. } => !start,
                _ => false,
            })
            .map(|s| s.id().to_owned())
            .collect()
    };
    let crossings = |controls: &[Control]| -> Vec<String> {
        controls
            .iter()
            .filter(|c| c.kind == ControlKind::CrossingPoint)
            .map(|c| c.code.0.clone())
            .collect()
    };
    let used: HashSet<&str> = event
        .controls
        .iter()
        .map(|c| c.code.0.as_str())
        .chain(event.specials.iter().map(SpecialObject::id))
        .collect();
    let kinds = [
        (
            starts(&event.specials, true),
            starts(&import.specials, true),
        ),
        (
            starts(&event.specials, false),
            starts(&import.specials, false),
        ),
        (crossings(&event.controls), crossings(&import.controls)),
    ];
    let mut out = HashMap::new();
    for (project, base) in kinds {
        let fits = !project.is_empty()
            && project.len() == base.len()
            && !project.iter().any(|p| base.contains(p))
            && !base.iter().any(|b| used.contains(b.as_str()));
        if fits {
            out.extend(project.into_iter().zip(base));
        }
    }
    out
}

/// `event` with the starts, finishes and crossing points of `renames` under their new names, in the
/// courses too.
fn rename(event: &Event, renames: &HashMap<String, String>) -> Event {
    let name = |s: &mut String| {
        if let Some(n) = renames.get(s.as_str()) {
            s.clone_from(n);
        }
    };
    let mut out = event.clone();
    for c in &mut out.controls {
        name(&mut c.code.0);
    }
    for s in &mut out.specials {
        if let SpecialObject::Start { id, .. } | SpecialObject::Finish { id, .. } = s {
            name(id);
        }
    }
    for c in &mut out.courses {
        name(&mut c.start);
        name(&mut c.finish);
        if let Some(lead) = &mut c.map_issue {
            name(&mut lead.code.0);
        }
        if let CourseKind::Individual { controls } = &mut c.kind {
            for cc in controls {
                name(&mut cc.code.0);
            }
        }
    }
    out
}

/// The description standard the export states. Purple Pen 3.x knows 2004 and 2018 and stores 2004 ids
/// for both; courseplan's descriptions are 2024, closest to 2018.
pub(crate) const DESCRIPTION_STANDARD: &str = "2018";

/// Maps `event` onto a Purple Pen event at map scale 1:`map_scale` with the course symbols scaled by
/// `scaling`, for the overprint sizes of `kind`. `use_ids` sends the project's Purple Pen ids; without it
/// every id is `None` and the writer assigns new ones. See the module for the rules.
#[cfg(test)]
pub(crate) fn to_raw(
    event: &Event,
    kind: MapKind,
    map_scale: u32,
    scaling: ItemScaling,
    use_ids: bool,
) -> ToRaw {
    to_raw_in(
        event,
        kind,
        map_scale,
        scaling,
        DESCRIPTION_STANDARD,
        use_ids,
    )
}

/// `to_raw` for descriptions of the given standard (`"2004"`, `"2018"`), the base file's in a patch.
fn to_raw_in(
    event: &Event,
    kind: MapKind,
    map_scale: u32,
    scaling: ItemScaling,
    standard: &str,
    use_ids: bool,
) -> ToRaw {
    let id = |id: Option<u32>| id.filter(|_| use_ids);
    let mut notes = Vec::new();
    let mut controls = Vec::with_capacity(event.specials.len() + event.controls.len());
    for s in &event.specials {
        let (pk, code, ppen_id, at, described) = match s {
            SpecialObject::Start {
                id,
                ppen_id,
                map_mm,
                description,
                ..
            } => (PKind::Start, id, ppen_id, map_mm, description),
            SpecialObject::Finish {
                id,
                ppen_id,
                map_mm,
                description,
                ..
            } => (PKind::Finish, id, ppen_id, map_mm, description),
            _ => continue,
        };
        // Purple Pen shows all six columns for a start, but only one symbol, the directive, for a finish (as for
        // a crossing point), so a finish is written with the column rules of a crossing point.
        let kind = if pk == PKind::Start {
            ControlKind::Control
        } else {
            ControlKind::CrossingPoint
        };
        controls.push(PControl {
            id: id(*ppen_id),
            code: code.clone(),
            kind: pk,
            position: Some(raw_point(at)),
            geo: None,
            map_issue: None,
            description: description(
                code,
                described,
                kind,
                pk == PKind::Finish,
                standard,
                &mut notes,
            ),
        });
    }
    for c in &event.controls {
        controls.push(PControl {
            id: id(c.ppen_id),
            code: c.code.0.clone(),
            kind: match c.kind {
                ControlKind::Control => PKind::Control,
                ControlKind::CrossingPoint => PKind::CrossingPoint,
                ControlKind::MapExchange => PKind::MapExchange,
                ControlKind::MapIssue => PKind::Start,
            },
            position: Some(raw_point(&c.map_mm)),
            geo: None,
            map_issue: None,
            description: description(
                &c.code.0,
                &c.description,
                c.kind,
                false,
                standard,
                &mut notes,
            ),
        });
    }
    notes.extend(
        codes_not_stored(&controls)
            .into_iter()
            .map(|code| ExportNote::CodeNotStored { code }),
    );

    let by_code: HashMap<&str, &Control> = event
        .controls
        .iter()
        .map(|c| (c.code.0.as_str(), c))
        .collect();
    let mut courses = Vec::with_capacity(event.courses.len());
    for course in &event.courses {
        let label = match &course.kind {
            CourseKind::Individual { .. } => None,
            CourseKind::Team { .. } => Some("team"),
            CourseKind::Relay { .. } => Some("relay"),
            CourseKind::Forked { .. } => continue,
            CourseKind::Score { .. } => None,
        };
        if let Some(kind) = label {
            notes.push(ExportNote::CourseSkipped {
                course: course.name.clone(),
                kind,
            });
            continue;
        }
        let print = PrintScale::of(course, map_scale, scaling);
        if let CourseKind::Score { .. } = &course.kind {
            notes.push(ExportNote::ScoreDetailsNotStored {
                course: course.name.clone(),
            });
            courses.push(raw_score_course(course, print, id(course.ppen_id)));
            continue;
        }
        courses.push(raw_course(
            &by_code,
            course,
            kind,
            print,
            id(course.ppen_id),
            &leg_lengths(event, course),
        ));
    }

    share_circle_gaps_with_score_courses(&mut courses);

    // A course with forks goes in as a variation course, so the special objects that name it count as written.
    let written: HashSet<&str> = courses
        .iter()
        .map(|c| c.name.as_str())
        .chain(
            event
                .courses
                .iter()
                .filter(|c| matches!(c.kind, CourseKind::Forked { .. }))
                .map(|c| c.name.as_str()),
        )
        .collect();
    let mut specials = Vec::new();
    let mut specials_from = Vec::new();
    for (i, s) in event.specials.iter().enumerate() {
        if let Some(special) = raw_special(s, &written, id(s.ppen_id()), &mut notes) {
            specials.push(special);
            specials_from.push(i);
        }
    }

    ToRaw {
        event: RawEvent {
            controls,
            courses,
            specials,
            source: CourseSource {
                format: SourceFormat::PurplePen,
                event_name: Some(event.event.title.clone()),
                map_scale: Some(map_scale),
                item_scaling: Some(scaling),
                event_date: None,
                organiser: None,
            },
            notes: Vec::new(),
        },
        notes,
        specials_from,
    }
}

/// The look of the texts, lines, rectangles and ellipses of the raw event, keyed by their index in it (core ADR 0054). `special_ids`
/// runs parallel to the raw event's specials and names the project object of each, so this is the one place
/// where a look is tied to an index: whatever was skipped, reordered or replaced by the base file's object
/// before, the look follows its object. An object with no look of its own has no entry.
fn styles_to_raw(event: &Event, special_ids: &[String], base: &[SpecialObject]) -> SpecialStyles {
    let by_id: HashMap<&str, &SpecialObject> = event.specials.iter().map(|s| (s.id(), s)).collect();
    // The look the base file holds, by Purple Pen id. A look reset to the default has no entry of its own, and
    // a patch keeps what the file has when there is none; so a default is written out when the file differs.
    let base_text: HashMap<u32, &freemapper_courseplan_model::TextStyle> = base
        .iter()
        .filter_map(|s| match s {
            SpecialObject::Text {
                ppen_id: Some(id),
                style,
                ..
            } => Some((*id, style)),
            _ => None,
        })
        .collect();
    let base_line: HashMap<u32, Option<freemapper_courseplan_model::LineAppearance>> = base
        .iter()
        .filter_map(|s| match s {
            SpecialObject::Line {
                ppen_id: Some(id),
                appearance,
                ..
            }
            | SpecialObject::Rectangle {
                ppen_id: Some(id),
                appearance,
                ..
            }
            | SpecialObject::Ellipse {
                ppen_id: Some(id),
                appearance,
                ..
            } => Some((*id, *appearance)),
            _ => None,
        })
        .collect();
    let mut styles = SpecialStyles::default();
    for (index, id) in special_ids.iter().enumerate() {
        match by_id.get(id.as_str()) {
            Some(SpecialObject::Text { style, ppen_id, .. })
                if !style.is_default()
                    || ppen_id
                        .and_then(|p| base_text.get(&p))
                        .is_some_and(|b| !b.is_default()) =>
            {
                styles.texts.insert(
                    index,
                    CoreText {
                        font: style.font.clone().unwrap_or_else(|| "Arial".to_owned()),
                        bold: style.bold,
                        italic: style.italic,
                        auto_size: style.auto_size,
                        box_mm: style.box_width_mm.zip(style.box_height_mm),
                        // No colour means Purple Pen's purple; with an entry the file's colour would stay.
                        color: style.color.map(raw_color).or_else(|| {
                            ppen_id
                                .filter(|p| base_text.contains_key(p))
                                .map(|_| CoreColor::Purple)
                        }),
                    },
                );
            }
            Some(
                SpecialObject::Line {
                    appearance,
                    ppen_id,
                    ..
                }
                | SpecialObject::Rectangle {
                    appearance,
                    ppen_id,
                    ..
                }
                | SpecialObject::Ellipse {
                    appearance,
                    ppen_id,
                    ..
                },
            ) => {
                let reset = appearance.is_none()
                    && ppen_id
                        .and_then(|p| base_line.get(&p))
                        .is_some_and(|b| b.is_some());
                let Some(a) = appearance.or_else(|| reset.then(default_line_look)) else {
                    continue;
                };
                styles.lines.insert(
                    index,
                    CoreLine {
                        kind: match a.kind {
                            LineKind::Single => CoreLineKind::Single,
                            LineKind::Double => CoreLineKind::Double,
                            LineKind::Dashed => CoreLineKind::Dashed,
                        },
                        color: raw_color(a.color),
                        width_mm: a.width_mm,
                        gap_mm: a.gap_mm,
                        dash_mm: a.dash_mm,
                    },
                );
            }
            _ => {}
        }
    }
    styles
}

/// What Purple Pen gives a new line: single, purple, 0.35 mm.
fn default_line_look() -> freemapper_courseplan_model::LineAppearance {
    freemapper_courseplan_model::LineAppearance {
        kind: LineKind::Single,
        color: SpecialColor::Purple,
        width_mm: 0.35,
        gap_mm: None,
        dash_mm: None,
    }
}

fn raw_color(c: SpecialColor) -> CoreColor {
    match c {
        SpecialColor::Black => CoreColor::Black,
        SpecialColor::Purple => CoreColor::Purple,
        SpecialColor::LowerPurple => CoreColor::LowerPurple,
        SpecialColor::Cmyk([c, m, y, k]) => CoreColor::Cmyk { c, m, y, k },
    }
}

/// Map mm with y down to file mm with y up.
fn raw_point(p: &MapPoint) -> RawPoint {
    RawPoint {
        x_mm: p.x,
        y_mm: -p.y,
    }
}

fn raw_points(points: &[MapPoint]) -> Vec<RawPoint> {
    points.iter().map(raw_point).collect()
}

/// The symbols Purple Pen offers for the one description symbol of a finish (`14.3` is the default).
pub const FINISH_SYMBOLS: [&str; 3] = ["14.3", "14.1", "14.2"];

/// The Purple Pen description of a control, start or finish (`kind` picks the column rules), `None` when no column has a symbol Purple Pen knows.
fn description(
    code: &str,
    d: &ControlDescription,
    kind: ControlKind,
    finish: bool,
    standard: &str,
    notes: &mut Vec<ExportNote>,
) -> Option<Description> {
    let PpenColumns {
        mut columns,
        notes: mut column_notes,
    } = ppen_columns(d, standard, kind);
    if kind == ControlKind::CrossingPoint {
        // Purple Pen keeps one symbol for a crossing point: box "all", read back as column C.
        let given = [&d.d, &d.e, &d.f, &d.g, &d.h];
        for (i, id) in given.into_iter().enumerate() {
            let column = char::from(b'D' + i as u8);
            if let Some(id) = id
                && !column_notes
                    .iter()
                    .any(|n| matches!(n, ColumnNote::Refused { column: col, .. } if *col == column))
            {
                column_notes.push(ColumnNote::Refused {
                    column,
                    id: id.clone(),
                    reason: Refusal::NoPurplePenId,
                });
            }
        }
        // Columns D to H are not written, so a variant chosen there did not happen either.
        column_notes.retain(|n| match n {
            ColumnNote::VariantChosen { column, .. } => *column == 'C',
            ColumnNote::Refused { .. } => true,
        });
        column_notes.sort_by_key(|n| match n {
            ColumnNote::Refused { column, .. } | ColumnNote::VariantChosen { column, .. } => {
                *column
            }
        });
        columns[1..].fill(None);
    }
    if finish && let Some(id) = columns[0].take_if(|id| !FINISH_SYMBOLS.contains(&id.as_str())) {
        // Purple Pen offers three symbols for a finish and fails on any other one once the file is open.
        column_notes.push(ColumnNote::Refused {
            column: 'C',
            id,
            reason: Refusal::WrongColumn,
        });
    }
    notes.extend(
        column_notes
            .into_iter()
            .map(|n| export_note(code, standard, n)),
    );
    let keeps_text = kind != ControlKind::CrossingPoint && !finish;
    if !keeps_text && d.f_text.is_some() {
        notes.push(ExportNote::ColumnTextDropped {
            control: code.to_owned(),
        });
    }
    let column_f_text = keeps_text.then(|| d.f_text.clone()).flatten();
    (columns.iter().any(Option::is_some) || column_f_text.is_some()).then(|| Description {
        columns,
        standard: standard.to_owned(),
        column_f_text,
    })
}

/// The codes of normal controls that a re-import would not give back: the reader trims a code, so one
/// with blanks at an end comes back otherwise.
///
/// Starts, finishes and crossing points are left out on purpose *(controller's ruling)*: Purple Pen stores
/// no code for them, a re-import names them `STA1`, `FIN1`, `CROSS1` … in file order, and an export onto
/// the file pairs them again (by Purple Pen id, else by that name, else by their order; see
/// `kth_renames`). A note for each would only be noise.
fn codes_not_stored(controls: &[PControl<RawPoint>]) -> Vec<String> {
    controls
        .iter()
        .filter(|c| c.kind == PKind::Control && c.code.trim() != c.code)
        .map(|c| c.code.clone())
        .collect()
}

/// The print scale a course states in the file and the `CourseObjRatio` the reader computes from it.
#[derive(Debug, Clone, Copy, PartialEq)]
struct PrintScale {
    hint: Option<u32>,
    ratio: f64,
}

impl PrintScale {
    /// The project's: the planned print scale, else the map scale, which is what the project prints at.
    fn of(course: &Course, map_scale: u32, scaling: ItemScaling) -> PrintScale {
        let hint = course.planned_print_scale.unwrap_or(map_scale);
        PrintScale {
            hint: Some(hint),
            ratio: course_obj_ratio(scaling, Some(f64::from(map_scale)), Some(f64::from(hint))),
        }
    }
}

/// An individual course as a normal Purple Pen course, its number offsets at `print`.
///
/// `lengths` holds the length in map mm of each leg, in course order, so that leg gaps can be cut to them;
/// empty when the course has no geometry.
fn raw_course(
    by_code: &HashMap<&str, &Control>,
    course: &Course,
    kind: MapKind,
    print: PrintScale,
    id: Option<u32>,
    lengths: &[f64],
) -> PCourse<RawPoint> {
    let CourseKind::Individual { controls: ccs } = &course.kind else {
        unreachable!("only individual courses are written");
    };
    let ratio = print.ratio;
    let stop = |control: &str, number_text_at, gaps: &[CircleGap]| Stop {
        control: control.to_owned(),
        kind: None,
        number: None,
        number_text_at,
        circle_gaps: file_circle_gaps(gaps),
        map_flip: false,
        points: None,
    };
    // A map exchange at a normal control is a stop kind; at a map exchange control the control says it.
    let course_stop = |cc: &CourseControl, number_text_at| {
        let mut s = stop(&cc.code.0, number_text_at, &cc.circle_gaps);
        if cc.exchange {
            s.kind = Some(PKind::MapExchange);
        }
        s.map_flip = cc.flip;
        s
    };
    let leg_gaps = |k: usize, gaps: &[LegGap]| file_leg_gaps(gaps, lengths.get(k).copied());
    let mut stops = vec![stop(&course.start, None, &[])];
    let mut legs = vec![Leg {
        bends: raw_points(&course.start_bends),
        gaps: leg_gaps(0, &course.start_leg_gaps),
        marked_route: course.start_taped,
        flag_part: file_flag_part(
            course.start_taped,
            course.start_flag_part,
            &course.start_bends,
        ),
    }];
    // The number box is as wide as the number printed in it.
    let numbers = number_controls(course.first_control_number, ccs, |code| {
        !by_code
            .get(code.0.as_str())
            .is_some_and(|c| c.kind == ControlKind::Control)
    });
    for (k, (cc, number)) in ccs.iter().zip(numbers).enumerate() {
        let offset = number.and_then(|number| {
            let control = by_code.get(cc.code.0.as_str())?;
            cc.number
                .as_ref()
                .or(control.number.as_ref())
                .map(|p| file_offset(p, kind, number, ratio))
        });
        stops.push(course_stop(cc, offset));
        legs.push(Leg {
            bends: raw_points(&cc.bends),
            gaps: leg_gaps(k + 1, &cc.leg_gaps),
            marked_route: cc.taped,
            flag_part: file_flag_part(cc.taped, cc.flag_part, &cc.bends),
        });
    }
    stops.push(stop(&course.finish, None, &course.finish_circle_gaps));
    PCourse {
        id,
        name: course.name.clone(),
        family: None,
        part: None,
        kind: PCourseKind::Normal,
        legs,
        stops,
        climb_m: course.climb_m.map(f64::from),
        length_m: course.length_override_m,
        print_scale_hint: print.hint,
        course_obj_ratio: Some(ratio),
        secondary_title: course.secondary_title.clone(),
        load: course.load,
        hide_from_reports: course.hide_from_reports,
        first_control_number: course.first_control_number,
        score_column: ScoreColumn::A,
    }
}

/// Purple Pen keeps the circle gaps of a control once for every course at one print scale. A score course
/// has none of its own, so each of its stops takes the gaps of the same control in an individual course at
/// the same scale; otherwise the file would hold two answers for one circle.
fn share_circle_gaps_with_score_courses(courses: &mut [PCourse<RawPoint>]) {
    /// Print scale, control code and circle gaps of one stop.
    type Shared = (Option<u32>, String, Vec<(f64, f64)>);
    let others: Vec<Shared> = courses
        .iter()
        .filter(|c| c.kind != PCourseKind::Score)
        .flat_map(|c| {
            c.stops
                .iter()
                .filter(|s| !s.circle_gaps.is_empty())
                .map(|s| (c.print_scale_hint, s.control.clone(), s.circle_gaps.clone()))
        })
        .collect();
    for course in courses.iter_mut().filter(|c| c.kind == PCourseKind::Score) {
        let scale = course.print_scale_hint;
        for stop in &mut course.stops {
            stop.circle_gaps = others
                .iter()
                .find(|(s, code, _)| *s == scale && *code == stop.control)
                .map(|(_, _, gaps)| gaps.clone())
                .unwrap_or_default();
        }
    }
}

/// A score course in Purple Pen's form: start, the controls in the order the project lists them with their
/// values as `points`, and the finish, joined by plain legs. Purple Pen has no field for the time limit, the
/// penalty or the links, so they are not written.
fn raw_score_course(course: &Course, print: PrintScale, id: Option<u32>) -> PCourse<RawPoint> {
    let CourseKind::Score { controls, .. } = &course.kind else {
        unreachable!("only score courses come here");
    };
    let stop = |control: &str, points: Option<u32>| Stop {
        control: control.to_owned(),
        kind: None,
        number: None,
        number_text_at: None,
        circle_gaps: Vec::new(),
        map_flip: false,
        points,
    };
    let mut stops = vec![stop(&course.start, None)];
    stops.extend(controls.iter().map(|c| stop(&c.code.0, Some(c.value))));
    stops.push(stop(&course.finish, None));
    let legs = (1..stops.len())
        .map(|_| Leg {
            bends: Vec::new(),
            gaps: Vec::new(),
            marked_route: false,
            flag_part: None,
        })
        .collect();
    PCourse {
        id,
        name: course.name.clone(),
        family: None,
        part: None,
        kind: PCourseKind::Score,
        legs,
        stops,
        climb_m: None,
        length_m: None,
        print_scale_hint: print.hint,
        course_obj_ratio: Some(print.ratio),
        secondary_title: course.secondary_title.clone(),
        load: course.load,
        hide_from_reports: course.hide_from_reports,
        first_control_number: course.first_control_number,
        score_column: core_column(course.score_column),
    }
}

/// The description column of the project in the core's type.
fn core_column(column: freemapper_courseplan_model::ScoreColumn) -> ScoreColumn {
    use freemapper_courseplan_model::ScoreColumn as M;
    match column {
        M::A => ScoreColumn::A,
        M::B => ScoreColumn::B,
        M::H => ScoreColumn::H,
        M::None => ScoreColumn::None,
    }
}

/// The partial flagging of a leg in Purple Pen's form, which names the bend by its point. A leg taped as
/// a whole has none.
fn file_flag_part(
    taped: bool,
    part: Option<FlagPart>,
    bends: &[MapPoint],
) -> Option<LegFlagPart<RawPoint>> {
    let part = part.filter(|_| !taped)?;
    let at = bends.get(usize::from(part.bend));
    debug_assert!(at.is_some(), "a flag part without its bend is not valid");
    Some(LegFlagPart {
        kind: match part.kind {
            FlagKind::Beginning => LegFlagKind::Beginning,
            FlagKind::End => LegFlagKind::End,
            FlagKind::Middle => LegFlagKind::IssuePointMiddle,
        },
        at: raw_point(at?),
    })
}

/// The circle gaps of a stop in Purple Pen's form: degrees counter-clockwise from +x on paper, `(start, stop)`
/// with `stop` in 0..360, rounded to hundredths. The model holds them on the map (y down, clockwise), so the
/// angles are mirrored; a whole circle is `(-360, 0)`.
fn file_circle_gaps(gaps: &[CircleGap]) -> Vec<(f64, f64)> {
    let round = |x: f64| (x * 100.0).round() / 100.0;
    let gaps = normalise_circle_gaps(gaps).unwrap_or_else(|_| gaps.to_vec());
    gaps.iter()
        .map(|g| {
            let stop = (-g.start).rem_euclid(360.0);
            (round(stop - (g.end - g.start)), round(stop))
        })
        .collect()
}

/// The leg gaps as the file holds them, `(from, to)` in map mm along the leg; cut to `length_mm` when it is
/// known.
fn file_leg_gaps(gaps: &[LegGap], length_mm: Option<f64>) -> Vec<(f64, f64)> {
    let gaps = normalise_leg_gaps(gaps, None).unwrap_or_else(|_| gaps.to_vec());
    let gaps = match length_mm {
        Some(length) => clip_leg_gaps(&gaps, length),
        None => gaps,
    };
    gaps.iter().map(|g| (g.from, g.to)).collect()
}

/// The length of each leg of `course` in map mm, in course order; empty when the event cannot measure it.
fn leg_lengths(event: &Event, course: &Course) -> Vec<f64> {
    course_legs(event, course)
        .map(|legs| legs.iter().map(|l| l.length_mm).collect())
        .unwrap_or_default()
}

/// The file offset (mm, y up) of number `number` at `placement`, at `ratio` map mm per nominal mm.
fn file_offset(
    placement: &NumberPlacement,
    kind: MapKind,
    number: u32,
    ratio: f64,
) -> freemapper_course::model::Offset {
    let o = offset_from_placement(
        freemapper_course::NumberPlacement {
            direction: placement.direction,
            gap_mm: placement.gap_mm,
        },
        circle_outer_radius_mm(kind),
        number_box_mm(kind, number),
        ratio,
    );
    // offset_from_placement works in the map frame, y down; the file has y up.
    freemapper_course::model::Offset {
        dx_mm: o.dx_mm,
        dy_mm: -o.dy_mm,
    }
}

/// A special object other than start and finish as a Purple Pen special, `None` when it is skipped.
fn raw_special(
    s: &SpecialObject,
    written: &HashSet<&str>,
    id: Option<u32>,
    notes: &mut Vec<ExportNote>,
) -> Option<Special<RawPoint>> {
    if matches!(
        s,
        SpecialObject::Start { .. } | SpecialObject::Finish { .. }
    ) {
        // Written as controls.
        return None;
    }
    let mut skip = |why| {
        notes.push(ExportNote::SpecialSkipped {
            id: s.id().to_owned(),
            why,
        });
        None
    };
    let courses = match s.courses() {
        [] => CourseFilter::All,
        list => {
            let kept: Vec<String> = list
                .iter()
                .filter(|c| written.contains(c.as_str()))
                .cloned()
                .collect();
            if kept.is_empty() {
                // An empty list would mean all courses.
                return skip("no course left");
            }
            CourseFilter::Only(kept)
        }
    };
    Some(match s {
        SpecialObject::Start { .. } | SpecialObject::Finish { .. } => unreachable!("handled above"),
        SpecialObject::MarkedRoute { .. } => return skip("marked route"),
        SpecialObject::Boundary { points, .. } => Special::Boundary {
            id,
            path: raw_points(points),
            courses,
        },
        SpecialObject::Line { points, .. } => Special::Line {
            id,
            path: raw_points(points),
            courses,
        },
        SpecialObject::WhiteOut { polygon, .. } => Special::WhiteOut {
            id,
            rings: vec![raw_points(polygon)],
            courses,
        },
        SpecialObject::Text {
            map_mm,
            text,
            size_mm,
            style,
            ..
        } => {
            // A new text without a box gets core's estimate; say so.
            if style.box_width_mm.is_none() && s.ppen_id().is_none() {
                notes.push(ExportNote::TextBoxEstimated {
                    id: s.id().to_owned(),
                });
            }
            Special::Text {
                id,
                pt: raw_point(map_mm),
                text: text.clone(),
                size_mm: *size_mm,
                courses,
            }
        }
        SpecialObject::ForbiddenRoute { points, .. } => match points.as_slice() {
            [p] => Special::ForbiddenRoute {
                id,
                path: vec![raw_point(p)],
                courses,
            },
            _ => return skip("forbidden route with several points"),
        },
        SpecialObject::OutOfBoundsArea { polygon, .. } => Special::OutOfBounds {
            id,
            rings: vec![raw_points(polygon)],
            courses,
        },
        SpecialObject::DangerousArea { polygon, .. } => Special::Dangerous {
            id,
            rings: vec![raw_points(polygon)],
            courses,
        },
        SpecialObject::FirstAid { map_mm, .. } => Special::FirstAid {
            id,
            pt: raw_point(map_mm),
            courses,
        },
        SpecialObject::Water { map_mm, .. } => Special::Water {
            id,
            pt: raw_point(map_mm),
            courses,
        },
        SpecialObject::RegistrationMark { map_mm, .. } => Special::RegistrationMark {
            id,
            pt: raw_point(map_mm),
            courses,
        },
        SpecialObject::OptionalCrossing {
            map_mm,
            orientation_deg,
            stretch,
            ..
        } => Special::OptionalCrossing {
            id,
            pt: raw_point(map_mm),
            orientation_deg: *orientation_deg,
            stretch: *stretch,
            courses,
        },
        SpecialObject::TemporaryConstruction { polygon, .. } => Special::TemporaryConstruction {
            id,
            rings: vec![raw_points(polygon)],
            courses,
        },
        SpecialObject::Image {
            from,
            to,
            format,
            data_base64,
            ..
        } => Special::Image {
            id,
            from: raw_point(from),
            to: raw_point(to),
            format: format.clone(),
            data_base64: data_base64.clone(),
            courses,
        },
        SpecialObject::Rectangle {
            from,
            to,
            corner_radius_mm,
            ..
        } => Special::Rectangle {
            id,
            from: raw_point(from),
            to: raw_point(to),
            corner_radius_mm: *corner_radius_mm,
            courses,
        },
        SpecialObject::Ellipse { from, to, .. } => Special::Ellipse {
            id,
            from: raw_point(from),
            to: raw_point(to),
            courses,
        },
        SpecialObject::Descriptions {
            from, to, columns, ..
        } => Special::Descriptions {
            id,
            from: raw_point(from),
            to: raw_point(to),
            columns: *columns,
            courses,
        },
    })
}

/// The Purple Pen symbol ids for boxes C..H of one courseplan description, and what the core mapping
/// left out or chose on the way (core ADR 0017).
///
/// A thin wrapper on [`core_columns`]: it turns the description into the column array and the file's
/// standard string into a [`Standard`]. The core mapping does not know the control kind, so the wrapper
/// keeps the instruction rows (15.x, 16.x) out of column C of a normal control, as `write_ppen` does; only a
/// crossing point keeps them there.
pub(crate) fn ppen_columns(
    d: &ControlDescription,
    standard: &str,
    kind: ControlKind,
) -> PpenColumns {
    let standard = Standard::from_description(standard).unwrap_or(Standard::Iof2018);
    let mut given = [&d.c, &d.d, &d.e, &d.f, &d.g, &d.h].map(Clone::clone);
    let mut notes = Vec::new();
    if kind == ControlKind::Control
        && let Some(id) = given[0].as_deref()
        && let Ok(inverse) = ppen_symbol(id, standard)
        && symbol_kind(&inverse.id, standard).is_some_and(|k| ('V'..='Z').contains(&k))
    {
        notes.push(ColumnNote::Refused {
            column: 'C',
            id: id.to_owned(),
            reason: Refusal::WrongColumn,
        });
        given[0] = None;
    }
    let mut out = core_columns(&given, standard);
    notes.append(&mut out.notes);
    notes.sort_by_key(|n| match n {
        ColumnNote::Refused { column, .. } | ColumnNote::VariantChosen { column, .. } => *column,
    });
    out.notes = notes;
    out
}

/// The export note for what the core mapping reported about one symbol of `control`.
fn export_note(control: &str, standard: &str, note: ColumnNote) -> ExportNote {
    let control = control.to_owned();
    // Name the standard `ppen_columns` used, which is 2018 for a value it does not know.
    let standard = if Standard::from_description(standard).is_some() {
        standard.trim()
    } else {
        "2018"
    };
    match note {
        ColumnNote::Refused {
            column,
            id,
            reason: Refusal::NoPurplePenId,
        } => ExportNote::SymbolWithoutPpenId {
            control,
            column,
            id,
        },
        ColumnNote::Refused {
            column,
            id,
            reason: Refusal::NotInStandard(_),
        } => ExportNote::SymbolNotInStandard {
            control,
            column,
            id,
            standard: standard.to_owned(),
        },
        ColumnNote::Refused {
            column,
            id,
            reason: Refusal::WrongColumn,
        } => ExportNote::SymbolWrongColumn {
            control,
            column,
            id,
        },
        ColumnNote::VariantChosen {
            column,
            id,
            written,
        } => ExportNote::SymbolVariantChosen {
            control,
            column,
            id,
            written,
        },
    }
}

mod extras;
pub(crate) mod forks;
mod order;
mod overlay;

#[cfg(test)]
mod tests;
