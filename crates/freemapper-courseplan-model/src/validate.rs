// SPDX-License-Identifier: AGPL-3.0-or-later

//! Consistency checks on an [`Event`]. These reject files that cannot be a consistent event; they do not
//! judge course quality (that is `check`).

use std::collections::{HashMap, HashSet};

use crate::base64;

use crate::{
    Appearance, ControlCode, ControlKind, Course, CourseKind, DescriptionSettings, Event,
    FORMAT_VERSION, FlagPart, FlagPartError, GapError, IssueAt, LineAppearance, LineKind,
    MAX_COORD_MM, MAX_CUSTOM_SYMBOLS, MAX_SHEET_TEXT_CHARS, MAX_SYMBOL_TEXTS, MapPoint, ModelError,
    RelayPart, ScoreControl, ScoreLink, ScoreSettings, SheetText, SpecialColor, SpecialObject,
    TextStyle, check_first_control_number, check_length_override, check_load, check_special_text,
    is_code_word, is_symbol_id, normalise_circle_gaps, normalise_leg_gaps,
    normalise_secondary_title,
};

/// Longest control code or special object id, in characters (the limit of freemapper-course).
pub const MAX_CODE_CHARS: usize = 64;
/// Longest course or class name and longest note, in characters.
pub const MAX_NAME_CHARS: usize = 200;
/// The most points one special object may hold. Generous: a realistic imported boundary has some
/// thousands; the cap only stops a file that would exhaust memory.
pub const MAX_SPECIAL_POINTS: usize = 200_000;

/// Finds every inconsistency of the event, in file order. An empty list means the event is consistent.
pub fn validate(event: &Event) -> Vec<ModelError> {
    let mut errors = Vec::new();

    if event.format > FORMAT_VERSION {
        errors.push(ModelError::UnsupportedFormat(event.format));
    }

    if let Some(date) = &event.event.date
        && (date.date.is_none() || date.time.is_some() || date.offset.is_some())
    {
        errors.push(ModelError::DateNotADate(date.to_string()));
    }

    if let Some(organizer) = &event.event.organizer {
        check_name(&mut errors, "organizer", organizer);
        check_len(&mut errors, "organizer", organizer, MAX_NAME_CHARS);
    }

    for finding in &event.accepted_findings {
        check_len(
            &mut errors,
            "accepted finding note",
            &finding.note,
            MAX_NAME_CHARS,
        );
        if finding.note.trim().is_empty() {
            errors.push(ModelError::BlankNote {
                rule: finding.rule.clone(),
            });
        }
    }

    let mut codes: HashSet<&ControlCode> = HashSet::new();
    let mut reported: HashSet<&ControlCode> = HashSet::new();
    for control in &event.controls {
        check_sheet(&mut errors, &control.sheet);
        if let Some(punch) = &control.punch
            && let Err(e) = punch.check()
        {
            errors.push(ModelError::BadPunch {
                code: control.code.0.clone(),
                reason: e,
            });
        }
        if control.issue_at != IssueAt::Beginning && control.kind != ControlKind::MapIssue {
            errors.push(ModelError::BadIssueAt {
                code: control.code.0.clone(),
            });
        }
        check_name(&mut errors, "control code", &control.code.0);
        check_len(&mut errors, "control code", &control.code.0, MAX_CODE_CHARS);
        if !codes.insert(&control.code) && reported.insert(&control.code) {
            errors.push(ModelError::DuplicateControl(control.code.clone()));
        }
    }

    // Classes are matched by name when saving, and OE needs unique names.
    let mut class_names: HashSet<&str> = HashSet::new();
    let mut reported_classes: HashSet<&str> = HashSet::new();
    for class in &event.classes {
        let name = class.name.as_str();
        check_name(&mut errors, "class name", name);
        check_len(&mut errors, "class name", name, MAX_NAME_CHARS);
        if !class_names.insert(name) && reported_classes.insert(name) {
            errors.push(ModelError::DuplicateClass(class.name.clone()));
        }
    }

    let mut starts: HashSet<&str> = HashSet::new();
    let mut finishes: HashSet<&str> = HashSet::new();
    let mut special_ids: HashSet<&str> = HashSet::new();
    let mut reported_ids: HashSet<&str> = HashSet::new();
    for special in &event.specials {
        let id = special.id();
        check_name(&mut errors, "special object id", id);
        check_len(&mut errors, "special object id", id, MAX_CODE_CHARS);
        if let SpecialObject::Start { sheet, .. } | SpecialObject::Finish { sheet, .. } = special {
            check_sheet(&mut errors, sheet);
        }
        if let Some((kind, needed, have)) = shape(special)
            && have < needed
        {
            errors.push(ModelError::TooFewPoints {
                id: id.to_owned(),
                kind,
                needed,
            });
        }
        if let Some((kind, _, have)) = shape(special)
            && have > MAX_SPECIAL_POINTS
        {
            errors.push(ModelError::TooManyPoints {
                id: id.to_owned(),
                kind,
                limit: MAX_SPECIAL_POINTS,
            });
        }
        if let SpecialObject::Text { text, size_mm, .. } = special
            && let Err(reason) = check_special_text(text, *size_mm)
        {
            errors.push(ModelError::BadSpecial {
                id: id.to_owned(),
                reason: reason.to_string(),
            });
        }
        if let Err(reason) = check_special_look(special) {
            errors.push(ModelError::BadSpecial {
                id: id.to_owned(),
                reason,
            });
        }
        let mut listed: HashSet<&str> = HashSet::new();
        let mut doubled: HashSet<&str> = HashSet::new();
        for course in special.courses() {
            if !listed.insert(course) && doubled.insert(course) {
                errors.push(ModelError::DuplicateCourseInSpecial {
                    id: id.to_owned(),
                    course: course.clone(),
                });
            }
        }
        match special {
            SpecialObject::Start { .. } => {
                starts.insert(id);
            }
            SpecialObject::Finish { .. } => {
                finishes.insert(id);
            }
            _ => {}
        }
        if !special_ids.insert(id) && reported_ids.insert(id) {
            errors.push(ModelError::DuplicateSpecialId(id.to_owned()));
        }
    }

    let mut clashes: HashSet<&ControlCode> = HashSet::new();
    for control in &event.controls {
        if special_ids.contains(control.code.0.as_str()) && clashes.insert(&control.code) {
            errors.push(ModelError::CodeClashesWithSpecial(control.code.clone()));
        }
    }

    let known_courses: HashSet<&str> = event.courses.iter().map(|c| c.name.as_str()).collect();
    for special in &event.specials {
        for course in special.courses() {
            if !known_courses.contains(course.as_str()) {
                errors.push(ModelError::UnknownCourseInSpecial {
                    id: special.id().to_owned(),
                    course: course.clone(),
                });
            }
        }
    }

    if let Some(score) = &event.score {
        check_score_settings(&mut errors, score);
    }

    if let Some(settings) = &event.descriptions {
        check_descriptions(&mut errors, settings);
    }
    if let Some(Err((what, value))) = event.punch_card.as_ref().map(|c| c.check()) {
        errors.push(ModelError::BadPunchCard { what, value });
    }
    if let Some(Err(e)) = event.appearance.as_ref().map(Appearance::check) {
        errors.push(ModelError::BadAppearance(e));
    }

    let mut course_names: HashSet<&str> = HashSet::new();
    for course in &event.courses {
        let name = &course.name;
        check_name(&mut errors, "course name", name);
        check_len(&mut errors, "course name", name, MAX_NAME_CHARS);
        if !course_names.insert(name) {
            errors.push(ModelError::DuplicateCourse(name.clone()));
        }
        if !starts.contains(course.start.as_str()) {
            errors.push(ModelError::UnknownStart {
                course: name.clone(),
                id: course.start.clone(),
            });
        }
        if !finishes.contains(course.finish.as_str()) {
            errors.push(ModelError::UnknownFinish {
                course: name.clone(),
                id: course.finish.clone(),
            });
        }

        check_course_gaps(&mut errors, course);
        check_course_data(&mut errors, course);
        check_flag_parts(&mut errors, course);
        check_exchanges(&mut errors, event, course);
        if let CourseKind::Individual { controls } = &course.kind {
            for cc in controls {
                for line in [&cc.sheet_before, &cc.sheet_after].into_iter().flatten() {
                    check_sheet_text(&mut errors, "sheet text", line);
                }
            }
        }

        let mut used: Vec<&ControlCode> = Vec::new();
        if let Some(lead) = &course.map_issue {
            used.push(&lead.code);
            let other = event
                .controls
                .iter()
                .any(|c| c.code == lead.code && c.kind != ControlKind::MapIssue);
            if other {
                errors.push(ModelError::BadIssueLead {
                    course: name.clone(),
                    code: lead.code.0.clone(),
                });
            }
        }
        match &course.kind {
            CourseKind::Individual { controls } => used.extend(controls.iter().map(|c| &c.code)),
            CourseKind::Team {
                team_size,
                mandatory,
                free,
            } => {
                if *team_size < 2 {
                    errors.push(ModelError::TeamTooSmall {
                        course: name.clone(),
                        team_size: *team_size,
                    });
                }
                used.extend(mandatory.iter().map(|c| &c.code));
                used.extend(free.iter());
                for code in free {
                    if mandatory.iter().any(|m| &m.code == code) {
                        errors.push(ModelError::FreeControlIsMandatory {
                            course: name.clone(),
                            code: code.clone(),
                        });
                    }
                }
            }
            CourseKind::Relay { parts, .. } => {
                for part in parts {
                    match part {
                        RelayPart::Common { controls } => {
                            used.extend(controls.iter().map(|c| &c.code))
                        }
                        RelayPart::Fork { variants } => {
                            for variant in variants {
                                used.extend(variant.iter().map(|c| &c.code));
                            }
                        }
                    }
                }
            }
            CourseKind::Forked { nodes, splits, .. } => {
                // The graph holds the start and the finish as course-controls too; they are special objects.
                used.extend(
                    nodes
                        .iter()
                        .map(|n| &n.control)
                        .filter(|c| c.0 != course.start && c.0 != course.finish),
                );
                let bad = nodes
                    .iter()
                    .flat_map(|n| n.next.into_iter().filter(|i| *i >= nodes.len()))
                    .chain(
                        nodes
                            .iter()
                            .filter_map(|n| n.split)
                            .filter(|i| *i >= splits.len()),
                    )
                    .chain(splits.iter().flat_map(|s| {
                        s.members
                            .iter()
                            .copied()
                            .chain([s.end])
                            .filter(|i| *i >= nodes.len())
                    }))
                    .next();
                if let Some(index) = bad {
                    errors.push(ModelError::ForkGraphIndex {
                        course: name.clone(),
                        index,
                    });
                }
            }
            CourseKind::Score {
                controls, links, ..
            } => {
                used.extend(controls.iter().map(|c| &c.code));
                check_links(&mut errors, name, controls, links);
            }
        }

        let mut unknown_reported: HashSet<&ControlCode> = HashSet::new();
        for code in used {
            if !codes.contains(code) && unknown_reported.insert(code) {
                errors.push(ModelError::UnknownControl {
                    course: name.clone(),
                    code: code.clone(),
                });
            }
        }
    }

    errors
}

/// Every stored gap list has to be valid; it does not have to be in normal form.
fn check_course_gaps(errors: &mut Vec<ModelError>, course: &Course) {
    let mut bad = |site: &str, reason: GapError| {
        errors.push(ModelError::BadGap {
            course: course.name.clone(),
            site: site.to_owned(),
            reason,
        });
    };
    if let Err(reason) = normalise_leg_gaps(&course.start_leg_gaps, None) {
        bad("start", reason);
    }
    if let Some(lead) = &course.map_issue
        && let Err(reason) = normalise_leg_gaps(&lead.leg_gaps, None)
    {
        bad(&lead.code.0, reason);
    }
    if let Err(reason) = normalise_circle_gaps(&course.finish_circle_gaps) {
        bad(&course.finish, reason);
    }
    if let CourseKind::Individual { controls } = &course.kind {
        for control in controls {
            if let Err(reason) = normalise_circle_gaps(&control.circle_gaps)
                .and(normalise_leg_gaps(&control.leg_gaps, None))
            {
                bad(&control.code.0, reason);
            }
        }
    }
}

/// A partial flagging names a bend of its leg, and its leg is not taped as a whole.
fn check_flag_parts(errors: &mut Vec<ModelError>, course: &Course) {
    let mut check = |after: usize, part: Option<FlagPart>, bends: usize, taped: bool| {
        let Some(part) = part else { return };
        let reason = if taped {
            FlagPartError::WithTaped
        } else if usize::from(part.bend) >= bends {
            FlagPartError::NoSuchBend
        } else {
            return;
        };
        errors.push(ModelError::BadFlagPart {
            course: course.name.clone(),
            after,
            reason: reason.to_string(),
        });
    };
    check(
        0,
        course.start_flag_part,
        course.start_bends.len(),
        course.start_taped,
    );
    if let CourseKind::Individual { controls } = &course.kind {
        for (i, c) in controls.iter().enumerate() {
            check(i + 1, c.flag_part, c.bends.len(), c.taped);
        }
    }
}

/// `exchange` belongs to a visit of a normal control, and `flip` to a stop that is a map exchange.
fn check_exchanges(errors: &mut Vec<ModelError>, event: &Event, course: &Course) {
    let CourseKind::Individual { controls } = &course.kind else {
        return;
    };
    for c in controls {
        let kind = event
            .controls
            .iter()
            .find(|k| k.code == c.code)
            .map(|k| k.kind);
        let flip = match kind {
            Some(k) if c.exchange && k != ControlKind::Control => false,
            Some(k) if c.flip && !c.is_exchange(k) => true,
            None if c.flip && !c.exchange => true,
            _ => continue,
        };
        errors.push(ModelError::BadExchange {
            course: course.name.clone(),
            code: c.code.0.clone(),
            flip,
        });
    }
}

/// The course data has to be within its limits; a title does not have to be trimmed.
fn check_course_data(errors: &mut Vec<ModelError>, course: &Course) {
    let title = course
        .secondary_title
        .as_deref()
        .and_then(|t| normalise_secondary_title(t).err());
    let length = course
        .length_override_m
        .and_then(|m| check_length_override(m).err());
    let load = course.load.and_then(|n| check_load(n).err());
    let first = check_first_control_number(course.first_control_number).err();
    for reason in [title, length, load, first].into_iter().flatten() {
        errors.push(ModelError::BadCourseData {
            course: course.name.clone(),
            reason: reason.to_string(),
        });
    }
}

/// Reports a text of more than `limit` characters.
/// Checks the three texts of a [`SheetText`].
fn check_sheet(errors: &mut Vec<ModelError>, sheet: &SheetText) {
    for text in [&sheet.text, &sheet.before, &sheet.after]
        .into_iter()
        .flatten()
    {
        check_sheet_text(errors, "sheet text", text);
    }
}

/// Checks one text of the description sheet: not empty, at most [`MAX_SHEET_TEXT_CHARS`] characters, no
/// control or invisible character other than a line break.
fn check_sheet_text(errors: &mut Vec<ModelError>, what: &'static str, value: &str) {
    if value.is_empty() {
        errors.push(ModelError::BlankName {
            what,
            value: String::new(),
        });
        return;
    }
    check_len(errors, what, value, MAX_SHEET_TEXT_CHARS);
    if let Some(bad) = value
        .chars()
        .find(|c| *c != '\n' && is_invisible_control(*c))
    {
        errors.push(ModelError::InvalidCharacter {
            what,
            point: format!("U+{:04X}", u32::from(bad)),
        });
    }
}

/// Checks the description settings: the language, the symbols and their texts.
fn check_descriptions(errors: &mut Vec<ModelError>, settings: &DescriptionSettings) {
    if let Some(language) = &settings.language
        && !is_code_word(language)
    {
        errors.push(ModelError::BadDescriptionSetting {
            what: "description language",
            value: language.clone(),
        });
    }
    if settings.symbols.len() > MAX_CUSTOM_SYMBOLS {
        errors.push(ModelError::TooLong {
            what: "custom symbol texts",
            limit: MAX_CUSTOM_SYMBOLS,
            len: settings.symbols.len(),
        });
    }
    let mut seen: HashSet<&str> = HashSet::new();
    for symbol in &settings.symbols {
        if !is_symbol_id(&symbol.symbol) {
            errors.push(ModelError::BadDescriptionSetting {
                what: "symbol number",
                value: symbol.symbol.clone(),
            });
        } else if !seen.insert(symbol.symbol.as_str()) {
            errors.push(ModelError::DuplicateSymbolText(symbol.symbol.clone()));
        }
        if symbol.texts.len() > MAX_SYMBOL_TEXTS {
            errors.push(ModelError::TooLong {
                what: "texts of a symbol",
                limit: MAX_SYMBOL_TEXTS,
                len: symbol.texts.len(),
            });
        }
        for entry in &symbol.texts {
            check_sheet_text(errors, "symbol text", &entry.text);
            for (what, value) in [
                ("symbol text language", &entry.lang),
                ("symbol text gender", &entry.gender),
                ("symbol text case", &entry.case),
                ("symbol text modified case", &entry.modified_case),
            ] {
                let empty_ok = what != "symbol text language" && value.is_empty();
                if !empty_ok && !is_code_word(value) {
                    errors.push(ModelError::BadDescriptionSetting {
                        what,
                        value: value.clone(),
                    });
                }
            }
        }
    }
}

fn check_len(errors: &mut Vec<ModelError>, what: &'static str, value: &str, limit: usize) {
    let len = value.chars().count();
    if len > limit {
        errors.push(ModelError::TooLong { what, limit, len });
    }
}

/// Reports a name that is empty or has white space at its start or end. Such names cannot be told
/// apart on the command line or in a list.
fn check_name(errors: &mut Vec<ModelError>, what: &'static str, value: &str) {
    if value.is_empty() || value.trim() != value {
        errors.push(ModelError::BlankName {
            what,
            value: value.to_owned(),
        });
    } else if let Some(bad) = value.chars().find(|c| is_invisible_control(*c)) {
        errors.push(ModelError::InvalidCharacter {
            what,
            point: format!("U+{:04X}", u32::from(bad)),
        });
    }
}

/// Largest base64 text of an image special object, in bytes (8 MiB).
pub const MAX_IMAGE_BASE64: usize = 8 * 1024 * 1024;

/// The rules of the five newer kinds, of the look of a text and of the look of a line (ADR 0116); the
/// reason is one English sentence. The data of an image never goes into it.
fn check_special_look(special: &SpecialObject) -> Result<(), String> {
    match special {
        SpecialObject::RegistrationMark { .. }
        | SpecialObject::OptionalCrossing { .. }
        | SpecialObject::TemporaryConstruction { .. }
        | SpecialObject::Image { .. }
        | SpecialObject::Rectangle { .. }
        | SpecialObject::Ellipse { .. }
        | SpecialObject::Descriptions { .. } => check_points_on_sheet(special)?,
        _ => {}
    }
    match special {
        SpecialObject::OptionalCrossing {
            orientation_deg,
            stretch,
            ..
        } => {
            if !orientation_deg.is_finite() {
                return Err("the orientation of the crossing point is not a number".to_owned());
            }
            if let Some(stretch) = stretch
                && !(stretch.is_finite() && *stretch > 0.0)
            {
                return Err("the stretch of the crossing point must be above 0".to_owned());
            }
            Ok(())
        }
        SpecialObject::Image {
            from,
            to,
            format,
            data_base64,
            ..
        } => {
            check_corners(from, to)?;
            if !["png", "jpg", "jpeg", "gif", "bmp"].contains(&format.as_str()) {
                return Err("the image format is not png, jpg, jpeg, gif or bmp".to_owned());
            }
            if data_base64.len() > MAX_IMAGE_BASE64 {
                return Err("the image data is larger than 8 MiB of base64".to_owned());
            }
            if base64::decode_len_ok(data_base64).is_none() {
                return Err("the image data is not padded standard base64".to_owned());
            }
            Ok(())
        }
        // Purple Pen gives the two places as the left and right end of one line, so they may share a y.
        SpecialObject::Descriptions { from, to, .. } => {
            if from == to {
                Err("the two corners must differ".to_owned())
            } else {
                Ok(())
            }
        }
        SpecialObject::Text { style, .. } => check_text_style(style),
        SpecialObject::Line {
            appearance: Some(a),
            ..
        } => check_line_appearance(a),
        SpecialObject::Rectangle {
            from,
            to,
            corner_radius_mm,
            appearance,
            ..
        } => {
            check_corners(from, to)?;
            if !(0.0..=50.0).contains(corner_radius_mm) {
                return Err("the corner radius must be from 0 to 50 mm".to_owned());
            }
            appearance.as_ref().map_or(Ok(()), check_line_appearance)
        }
        SpecialObject::Ellipse {
            from,
            to,
            appearance,
            ..
        } => {
            check_corners(from, to)?;
            appearance.as_ref().map_or(Ok(()), check_line_appearance)
        }
        _ => Ok(()),
    }
}

fn check_points_on_sheet(special: &SpecialObject) -> Result<(), String> {
    let on_sheet = |v: f64| v.is_finite() && v.abs() <= MAX_COORD_MM;
    if special
        .points()
        .iter()
        .all(|p| on_sheet(p.x) && on_sheet(p.y))
    {
        Ok(())
    } else {
        Err(format!(
            "a point is not a finite position within {MAX_COORD_MM} mm of the map origin"
        ))
    }
}

fn check_corners(from: &MapPoint, to: &MapPoint) -> Result<(), String> {
    if from.x == to.x || from.y == to.y {
        Err("the two corners must differ in both directions".to_owned())
    } else {
        Ok(())
    }
}

fn check_color(color: &SpecialColor) -> Result<(), String> {
    if let SpecialColor::Cmyk(parts) = color
        && !parts.iter().all(|v| (0.0..=1.0).contains(v))
    {
        return Err("each CMYK component must be from 0 to 1".to_owned());
    }
    Ok(())
}

fn check_text_style(style: &TextStyle) -> Result<(), String> {
    if let Some(font) = &style.font {
        let chars = font.chars().count();
        if !(1..=100).contains(&chars) || font.chars().any(char::is_control) {
            return Err(
                "the font name must be 1 to 100 characters without control characters".to_owned(),
            );
        }
    }
    let in_range = |v: f64| (1.0..=1000.0).contains(&v);
    match (style.box_width_mm, style.box_height_mm) {
        (None, None) => {}
        (Some(w), Some(h)) if in_range(w) && in_range(h) => {}
        (Some(_), Some(_)) => {
            return Err("the text box width and height must be from 1 to 1000 mm".to_owned());
        }
        _ => return Err("the text box needs both a width and a height, or neither".to_owned()),
    }
    style.color.as_ref().map_or(Ok(()), check_color)
}

fn check_line_appearance(a: &LineAppearance) -> Result<(), String> {
    if !(0.0..=10.0).contains(&a.width_mm) {
        return Err("the line width must be from 0 to 10 mm".to_owned());
    }
    check_color(&a.color)?;
    let (gap_ok, dash_ok, name) = match a.kind {
        LineKind::Single => (false, false, "single"),
        LineKind::Double => (true, false, "double"),
        LineKind::Dashed => (true, true, "dashed"),
    };
    for (value, allowed, what) in [
        (a.gap_mm, gap_ok, "gap"),
        (a.dash_mm, dash_ok, "dash length"),
    ] {
        let Some(v) = value else { continue };
        if !allowed {
            return Err(format!("a {name} line has no {what}"));
        }
        if !(0.05..=20.0).contains(&v) {
            return Err(format!("the {what} must be from 0.05 to 20 mm"));
        }
    }
    Ok(())
}

/// A control character or an invisible formatting character that no name or code may contain: it
/// makes XML ill-formed (NUL, most C0 controls) or hides what a name says (direction overrides, zero
/// width characters).
pub(crate) fn is_invisible_control(c: char) -> bool {
    c.is_control()
        || matches!(c, '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{FEFF}')
}

/// For a line or area kind: its English name, the fewest points it needs and the points it has. A
/// forbidden route of one point is a single cross, as Purple Pen places it.
fn shape(special: &SpecialObject) -> Option<(&'static str, usize, usize)> {
    match special {
        SpecialObject::MarkedRoute { points, .. } => Some(("marked route", 2, points.len())),
        SpecialObject::ForbiddenRoute { points, .. } => Some(("forbidden route", 1, points.len())),
        SpecialObject::OutOfBoundsArea { polygon, .. } => {
            Some(("out-of-bounds area", 3, polygon.len()))
        }
        SpecialObject::DangerousArea { polygon, .. } => Some(("dangerous area", 3, polygon.len())),
        SpecialObject::Boundary { points, .. } => Some(("boundary", 2, points.len())),
        SpecialObject::Line { points, .. } => Some(("line", 2, points.len())),
        SpecialObject::WhiteOut { polygon, .. } => Some(("white-out", 3, polygon.len())),
        SpecialObject::TemporaryConstruction { polygon, .. } => {
            Some(("temporary construction", 3, polygon.len()))
        }
        _ => None,
    }
}

/// Links join two different controls of the course, none twice (either direction), and at most two meet at
/// one control, so the links form chains a runner can follow.
fn check_links(
    errors: &mut Vec<ModelError>,
    course: &str,
    controls: &[ScoreControl],
    links: &[ScoreLink],
) {
    let mut seen: HashSet<(&ControlCode, &ControlCode)> = HashSet::new();
    let mut degree: HashMap<&ControlCode, usize> = HashMap::new();
    let mut parent: HashMap<&ControlCode, &ControlCode> = HashMap::new();
    for link in links {
        let missing = [&link.a, &link.b]
            .into_iter()
            .find(|code| !controls.iter().any(|c| &c.code == *code));
        let unknown = missing.is_some();
        if let Some(code) = missing {
            errors.push(ModelError::LinkToUnknownControl {
                course: course.to_owned(),
                a: link.a.clone(),
                b: link.b.clone(),
                code: code.clone(),
            });
        }
        if link.a == link.b {
            errors.push(ModelError::LinkToItself {
                course: course.to_owned(),
                code: link.a.clone(),
            });
            continue;
        }
        if unknown {
            continue;
        }
        let key = if link.a.0 <= link.b.0 {
            (&link.a, &link.b)
        } else {
            (&link.b, &link.a)
        };
        if !seen.insert(key) {
            errors.push(ModelError::DuplicateLink {
                course: course.to_owned(),
                a: link.a.clone(),
                b: link.b.clone(),
            });
            continue;
        }
        let (ra, rb) = (root(&mut parent, &link.a), root(&mut parent, &link.b));
        if ra == rb {
            errors.push(ModelError::LinkCycle {
                course: course.to_owned(),
                a: link.a.clone(),
                b: link.b.clone(),
            });
            continue;
        }
        parent.insert(ra, rb);
        for code in [&link.a, &link.b] {
            *degree.entry(code).or_default() += 1;
        }
    }
    let mut branching: Vec<&ControlCode> = degree
        .into_iter()
        .filter_map(|(code, n)| (n > 2).then_some(code))
        .collect();
    branching.sort_by(|x, y| x.0.cmp(&y.0));
    for code in branching {
        errors.push(ModelError::LinkBranches {
            course: course.to_owned(),
            code: code.clone(),
        });
    }
}

/// Union-find root of `code` among the controls joined so far.
fn root<'a>(
    parent: &mut HashMap<&'a ControlCode, &'a ControlCode>,
    code: &'a ControlCode,
) -> &'a ControlCode {
    let mut at = code;
    while let Some(next) = parent.get(at) {
        at = next;
    }
    at
}

/// Least value of `min_gap_m` in metres (ADR 0072).
const MIN_GAP_FLOOR_M: u32 = 100;

fn check_score_settings(errors: &mut Vec<ModelError>, s: &ScoreSettings) {
    let mut bad = |what: &'static str, reason: &'static str| {
        errors.push(ModelError::ScoreSettingOutOfRange { what, reason });
    };
    if !(1..=9).contains(&s.value_max) {
        bad("value_max", "must be 1 to 9");
    }
    if s.good_pace_s_per_km == 0 {
        bad("good_pace_s_per_km", "must be more than 0");
    }
    if s.very_good_pace_s_per_km == 0 {
        bad("very_good_pace_s_per_km", "must be more than 0");
    }
    if s.good_pace_s_per_km > 0
        && s.very_good_pace_s_per_km > 0
        && s.very_good_pace_s_per_km >= s.good_pace_s_per_km
    {
        bad("very_good_pace_s_per_km", "must be below the good pace");
    }
    for (what, (low, high)) in [
        ("good_band_percent", s.good_band_percent),
        ("very_good_band_percent", s.very_good_band_percent),
    ] {
        if low > high {
            bad(what, "low is above high");
        } else if high > 100 {
            bad(what, "must not exceed 100");
        }
    }
    if s.very_good_band_percent.0 < s.good_band_percent.0 {
        bad(
            "very_good_band_percent",
            "must not start below the good band",
        );
    }
    if s.band_tolerance_percent > crate::MAX_BAND_TOLERANCE_PERCENT {
        bad("band_tolerance_percent", "must be 0 to 10");
    }
    if s.mix_hard_percent > 100 {
        bad("mix_hard_percent", "must not exceed 100");
    }
    if s.value1_min_m == 0 {
        bad("value1_min_m", "must be more than 0");
    }
    if s.min_gap_m < MIN_GAP_FLOOR_M {
        bad("min_gap_m", "must be at least 100");
    }
    if s.max_reach_m == Some(0) {
        bad("max_reach_m", "must be more than 0");
    }
    if let Some(reach) = s.max_reach_m
        && reach > 0
        && s.value1_min_m > reach
    {
        bad("max_reach_m", "must not be below value1_min_m");
    }
    if s.high_value_gap_m < s.min_gap_m {
        bad("high_value_gap_m", "must not be below min_gap_m");
    }
    if !(20..=300).contains(&s.dead_end_max_m) {
        bad("dead_end_max_m", "must be 20 to 300");
    }
    if !(50..=2000).contains(&s.start_finish_max_m) {
        bad("start_finish_max_m", "must be 50 to 2000");
    }
    if s.map_margin_m > 200 {
        bad("map_margin_m", "must be 0 to 200");
    }
}
