// SPDX-License-Identifier: AGPL-3.0-or-later

//! What the export gives core's writer beside the event (`PpenExtras`, core ADR 0060): the texts of the
//! description sheet and the description settings (ADR 0134).
//!
//! The keys of `PpenExtras` are positions in the event the writer gets, so they are built from the origins
//! of its controls and courses. An entry is the whole truth for its object, so an entry must carry what the
//! project does not hold but the file has: the punch pattern of a control (a later level, ADR 0134) and a
//! text the project cannot hold (more than 200 characters). Those come from the base file.

use std::collections::HashMap;

use freemapper_course::extras::{ControlExtras, CustomSymbol, StopExtras, SymbolText};
use freemapper_course::{ControlKind as PKind, PpenExtras, RawEvent, read_ppen_full};
use freemapper_courseplan_model::{
    CourseKind, DescriptionSettings, Event, SheetText, SpecialObject, check_sheet_text,
};

use super::overlay::Origin;

/// The base file as the reader sees it, for the values an entry carries over.
pub(super) struct BaseFile {
    raw: RawEvent,
    extras: PpenExtras,
}

impl BaseFile {
    /// Reads the base; `None` when it cannot be read with extras (the patch then fails on its own).
    pub(super) fn read(bytes: &[u8]) -> Option<Self> {
        let (raw, _, extras) = read_ppen_full(bytes).ok()?;
        Some(Self { raw, extras })
    }

    /// The extras of the base control that the event control `code` (with `id` when the ids are the
    /// file's) matches, among the normal controls.
    fn control(&self, code: &str, id: Option<u32>) -> Option<&ControlExtras> {
        let by_code = self
            .raw
            .controls
            .iter()
            .position(|c| c.kind == PKind::Control && c.code == code);
        let found = by_code.or_else(|| {
            let id = id?;
            self.raw
                .controls
                .iter()
                .position(|c| c.kind == PKind::Control && c.id == Some(id))
        })?;
        self.extras.controls.get(&found)
    }

    fn stop(&self, course: &str, index: usize, control: &str) -> Option<&StopExtras> {
        let (ci, c) = self
            .raw
            .courses
            .iter()
            .enumerate()
            .find(|(_, c)| c.name == course)?;
        let stop = c.stops.get(index)?;
        (stop.control == control).then_some(())?;
        self.extras.stops.get(&(ci, index))
    }
}

fn symbol_texts(settings: &DescriptionSettings) -> Vec<CustomSymbol> {
    settings
        .symbols
        .iter()
        .map(|s| CustomSymbol {
            iof_ref: s.symbol.clone(),
            show_key: s.show_key,
            texts: s
                .texts
                .iter()
                .map(|t| SymbolText {
                    lang: t.lang.clone(),
                    plural: t.plural,
                    gender: t.gender.clone(),
                    case: t.case.clone(),
                    modified_case: t.modified_case.clone(),
                    text: t.text.clone(),
                })
                .collect(),
        })
        .collect()
}

/// Whether the project can hold `text`.
fn holdable(text: &Option<String>) -> bool {
    text.as_deref().is_none_or(|t| check_sheet_text(t).is_ok())
}

/// The text the entry carries: the project's, or else the file's when the project cannot hold it.
fn carried(own: &Option<String>, file: Option<&Option<String>>) -> Option<String> {
    match (own, file) {
        (Some(text), _) => Some(text.clone()),
        (None, Some(theirs)) if !holdable(theirs) => theirs.clone(),
        _ => None,
    }
}

/// The extras of the texts of `event` for the raw event `raw`, whose controls come from `origins` and whose
/// courses are named `courses`. With `entries` false there are none (the file's texts stay).
pub(super) fn build(
    event: &Event,
    raw: &RawEvent,
    origins: &[Origin],
    courses: &[String],
    base: Option<&BaseFile>,
    entries: bool,
) -> PpenExtras {
    let mut extras = PpenExtras::default();
    if let Some(settings) = &event.descriptions {
        // The standard and the language are the project's when it has them; otherwise the file's stay.
        extras.event.description_standard = settings.standard.map(|s| s.as_str().to_owned());
        extras.event.description_lang.clone_from(&settings.language);
        if entries {
            extras.event.symbol_texts = Some(symbol_texts(settings));
        }
    } else if entries {
        extras.event.symbol_texts = Some(Vec::new());
    }
    if !entries {
        return extras;
    }
    let sheet_of = |origin: &Origin| -> Option<&SheetText> {
        match origin {
            Origin::Control(code) => event
                .controls
                .iter()
                .find(|c| &c.code == code)
                .filter(|c| c.kind != freemapper_courseplan_model::ControlKind::MapIssue)
                .map(|c| &c.sheet),
            Origin::Special(id) => event.specials.iter().find_map(|s| match s {
                SpecialObject::Start { id: i, sheet, .. }
                | SpecialObject::Finish { id: i, sheet, .. }
                    if i == id =>
                {
                    Some(sheet)
                }
                _ => None,
            }),
        }
    };
    for (i, origin) in origins.iter().enumerate() {
        let Some(sheet) = sheet_of(origin) else {
            continue;
        };
        let Some(rc) = raw.controls.get(i) else {
            continue;
        };
        let file = base.and_then(|b| b.control(&rc.code, rc.id));
        extras.controls.insert(
            i,
            ControlExtras {
                // Held by a later level (ADR 0134): the file's stay.
                punch: file.and_then(|f| f.punch.clone()),
                description_text: carried(&sheet.text, file.map(|f| &f.description_text)),
                text_before: carried(&sheet.before, file.map(|f| &f.text_before)),
                text_after: carried(&sheet.after, file.map(|f| &f.text_after)),
                map_issue: None,
            },
        );
    }
    let by_name: HashMap<&str, &freemapper_courseplan_model::Course> =
        event.courses.iter().map(|c| (c.name.as_str(), c)).collect();
    for (ci, name) in courses.iter().enumerate() {
        let (Some(course), Some(rc)) = (by_name.get(name.as_str()), raw.courses.get(ci)) else {
            continue;
        };
        let CourseKind::Individual { controls } = &course.kind else {
            continue;
        };
        // The raw stops are [issue point,] start, the controls, finish.
        let lead = usize::from(course.map_issue.is_some());
        for (k, cc) in controls.iter().enumerate() {
            let si = lead + 1 + k;
            if si + 1 >= rc.stops.len() {
                break;
            }
            let file = base.and_then(|b| b.stop(name, si, &cc.code.0));
            extras.stops.insert(
                (ci, si),
                StopExtras {
                    text_before: carried(&cc.sheet_before, file.map(|f| &f.text_before)),
                    text_after: carried(&cc.sheet_after, file.map(|f| &f.text_after)),
                },
            );
        }
    }
    extras
}
