// SPDX-License-Identifier: AGPL-3.0-or-later

//! What the export gives core's writer beside the event (`PpenExtras`, core ADR 0060): the texts of the
//! description sheet and the description settings (ADR 0134).
//!
//! The keys of `PpenExtras` are positions in the event the writer gets, so they are built from the origins
//! of its controls and courses. An entry is the whole truth for its object, so an entry must carry what the
//! project does not hold but the file has: the punch pattern of a control (a later level, ADR 0134) and a
//! text the project cannot hold (more than 200 characters). Those come from the base file.

use std::collections::HashMap;

use freemapper_course::extras::{
    Appearance as CoreAppearance, ControlExtras, CustomSymbol, MapIssueAt,
    PunchCard as CorePunchCard, PunchPattern, PurpleBlend, StopExtras, SymbolText,
};
use freemapper_course::{ControlKind as PKind, ItemScaling, PpenExtras, RawEvent, read_ppen_full};
use freemapper_courseplan_model::{
    Appearance, Blend, CourseKind, DescriptionSettings, Event, IssueAt, ScaleSizes, SheetText,
    SpecialObject, check_sheet_text,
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

    /// The extras entry of the start-kind control `code` of the base, which is where a map issue point sits.
    fn issue_point(&self, code: &str) -> Option<&ControlExtras> {
        let at = self
            .raw
            .controls
            .iter()
            .position(|c| c.kind == PKind::Start && c.code == code)?;
        self.extras.controls.get(&at)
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

/// The kind of the control an origin names.
fn own_kind(event: &Event, origin: &Origin) -> Option<freemapper_courseplan_model::ControlKind> {
    match origin {
        Origin::Control(code) => event
            .controls
            .iter()
            .find(|c| &c.code == code)
            .map(|c| c.kind),
        Origin::Special(_) => None,
    }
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

/// Which levels of what the file keeps the project holds (`sources.ppen_extras`, ADR 0134, 0135). The export
/// writes the project's values for a held level and leaves the file's alone for the others.
#[derive(Debug, Clone, Copy)]
pub(super) struct Held {
    pub texts: bool,
    pub punch: bool,
    pub appearance: bool,
}

impl Held {
    pub(super) const ALL: Held = Held {
        texts: true,
        punch: true,
        appearance: true,
    };
}

/// The item scaling the project asks for, when it holds the appearance level and sets one.
pub(super) fn project_scaling(event: &Event, held: Held) -> Option<ItemScaling> {
    if !held.appearance {
        return None;
    }
    event
        .appearance
        .as_ref()
        .and_then(|a| a.scale_sizes)
        .map(|s| match s {
            ScaleSizes::None => ItemScaling::None,
            ScaleSizes::RelativeToMap => ItemScaling::RelativeToMap,
            ScaleSizes::RelativeTo15000 => ItemScaling::RelativeTo15000,
        })
}

/// The appearance of the project as core's writer takes it. Core keeps the file's value for one that is
/// absent, so a value the project has no longer stays in the file (ADR 0136).
fn core_appearance(a: &Appearance) -> CoreAppearance {
    CoreAppearance {
        circle_size_ratio: a.circle_size_ratio,
        line_width_ratio: a.line_width_ratio,
        center_dot_mm: a.center_dot_mm,
        number_size_ratio: a.number_size_ratio,
        number_bold: a.number_bold,
        number_font: a.number_font.clone(),
        number_outline_mm: a.number_outline_mm,
        auto_leg_gap_mm: a.auto_leg_gap_mm,
        scale_sizes: a.scale_sizes.map(|s| match s {
            ScaleSizes::None => ItemScaling::None,
            ScaleSizes::RelativeToMap => ItemScaling::RelativeToMap,
            ScaleSizes::RelativeTo15000 => ItemScaling::RelativeTo15000,
        }),
        blend: a.blend.map(|b| match b {
            Blend::Off => PurpleBlend::Off,
            Blend::Blend => PurpleBlend::Blend,
            Blend::Layer { map_layer } => PurpleBlend::Layer { map_layer },
        }),
        purple_cmyk: a.purple_cmyk,
        descriptions_purple: a.descriptions_purple,
        ocad_overprint: a.ocad_overprint,
    }
}

fn core_card(card: &freemapper_courseplan_model::PunchCard) -> CorePunchCard {
    CorePunchCard {
        rows: card.rows,
        columns: card.columns,
        left_to_right: card.left_to_right,
        top_to_bottom: card.top_to_bottom,
    }
}

fn core_punch(punch: &freemapper_courseplan_model::Punch) -> PunchPattern {
    PunchPattern {
        size: u8::try_from(punch.size()).unwrap_or(u8::MAX),
        dots: punch.dots(),
    }
}

/// The entries of the map issue points before a start: core writes a start-kind control as a map issue point
/// only with this entry (ADR 0137). The entry is the whole truth for the control, so what the base file holds
/// for it besides the place is carried over.
fn issue_points(
    event: &Event,
    origins: &[Origin],
    base: Option<&BaseFile>,
    extras: &mut PpenExtras,
) {
    let leads: Vec<&freemapper_courseplan_model::ControlCode> = event
        .courses
        .iter()
        .filter_map(|c| c.map_issue.as_ref().map(|l| &l.code))
        .collect();
    for (i, origin) in origins.iter().enumerate() {
        let Origin::Control(code) = origin else {
            continue;
        };
        if !leads.contains(&code) {
            continue;
        }
        let Some(control) = event.controls.iter().find(|c| &c.code == code) else {
            continue;
        };
        let mut entry = base
            .and_then(|b| b.issue_point(&code.0))
            .cloned()
            .unwrap_or_default();
        entry.map_issue = Some(match control.issue_at {
            IssueAt::Beginning => MapIssueAt::Beginning,
            IssueAt::Middle => MapIssueAt::Middle,
            IssueAt::End => MapIssueAt::End,
        });
        extras.controls.insert(i, entry);
    }
}

/// The extras of `event` for the raw event `raw`, whose controls come from `origins` and whose courses are
/// named `courses`. For a level not held there are none (the file's values stay).
pub(super) fn build(
    event: &Event,
    raw: &RawEvent,
    origins: &[Origin],
    courses: &[String],
    base: Option<&BaseFile>,
    held: Held,
) -> PpenExtras {
    let entries = held.texts;
    let mut extras = PpenExtras::default();
    if held.punch {
        // Core keeps what the file has for a value that is absent, so a card the project no longer holds
        // stays in the file (ADR 0135).
        extras.event.punch_card = event.punch_card.as_ref().map(core_card);
    }
    if held.appearance {
        extras.event.appearance = event
            .appearance
            .as_ref()
            .filter(|a| !a.is_empty())
            .map(core_appearance);
    }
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
    issue_points(event, origins, base, &mut extras);
    if !held.texts && !held.punch {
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
        // Without the texts, only a normal control gets an entry (for its punch pattern); the others have
        // nothing but texts, so the file's stay.
        if !held.texts
            && own_kind(event, origin) != Some(freemapper_courseplan_model::ControlKind::Control)
        {
            continue;
        }
        let file = base.and_then(|b| b.control(&rc.code, rc.id));
        let own_punch = match origin {
            Origin::Control(code) => event
                .controls
                .iter()
                .find(|c| &c.code == code)
                .and_then(|c| c.punch.as_ref()),
            Origin::Special(_) => None,
        };
        // A level not held keeps the file's values in the entry, which is the whole truth for the control.
        let texts = |own: &Option<String>, theirs: Option<&Option<String>>| {
            if held.texts {
                carried(own, theirs)
            } else {
                theirs.cloned().flatten()
            }
        };
        extras.controls.insert(
            i,
            ControlExtras {
                punch: if held.punch {
                    own_punch.map(core_punch)
                } else {
                    file.and_then(|f| f.punch.clone())
                },
                description_text: texts(&sheet.text, file.map(|f| &f.description_text)),
                text_before: texts(&sheet.before, file.map(|f| &f.text_before)),
                text_after: texts(&sheet.after, file.map(|f| &f.text_after)),
                map_issue: None,
            },
        );
    }
    if !held.texts {
        return extras;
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
