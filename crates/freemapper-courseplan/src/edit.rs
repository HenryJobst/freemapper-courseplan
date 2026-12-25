// SPDX-License-Identifier: AGPL-3.0-or-later

//! Edit operations on an event: controls, special objects, courses and classes.
//!
//! Every operation works on a clone of the event and validates the clone. Only a consistent result
//! is written back, so a failed operation leaves the event as it was. Only individual courses are
//! edited in M2a; score courses have their own operations (ADR 0067). Terms follow `docs/glossary.md`.

use freemapper_courseplan_model::{
    AcceptedFinding, AppearanceField, Blend, CircleGap, Class, Control, ControlCode,
    ControlDescription, ControlKind, Course, CourseControl, CourseDataError, CourseKind,
    CustomSymbolText, DescriptionSettings, DescriptionStandard, Event, FindingKey, FlagPart,
    Flagging, GapError, IssueLead, LegGap, LegRef, MapPoint, ModelError, NumberPlacement, Punch,
    PunchError, ScaleSizes, SheetText, SheetTextError, SpecialObject, SymbolTextEntry,
    check_first_control_number, check_length_override, check_load, check_sheet_text, is_code_word,
    is_symbol_id, normalise_circle_gaps, normalise_leg_gaps, normalise_secondary_title, validate,
};

mod score;
pub use score::{
    PenaltyChange, ScoreControlInput, ScoreControlsEdit, ScoreLimits, ScoreSettingsChange,
    add_score_course, add_score_link, limits_of, reject_site, remove_score_link, set_control_value,
    set_score_controls, set_score_course_details, set_score_settings, unreject_site,
};

use crate::check::{Place, check_of};
use crate::rules::{RuleSet, RulesError, load_rule_set};
use crate::transform::{
    ANGLE_RANGE, FACTOR_RANGE, TransformError, bbox_centre, rotate_point, round_mm, scale_point,
};

/// Why an edit was refused.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum EditError {
    /// The edited event would be inconsistent.
    #[error("the change would make the event inconsistent: {}", join_errors(.0))]
    Invalid(Vec<ModelError>),
    /// The named control, special object, course or class does not exist.
    #[error("there is no {what} {id}")]
    NotFound { what: &'static str, id: String },
    /// Another control already has this code.
    #[error("control {0} already exists")]
    CodeTaken(ControlCode),
    /// Another control already has the new code; `swap` would exchange the two codes.
    #[error("control {0} already exists; pass swap to exchange the codes of the two controls")]
    CodeTakenSwap(ControlCode),
    /// The code has white space or a control character inside (code rules, ADR 0114).
    #[error("the control code \"{}\" must not contain white space or control characters", .0.0)]
    BadCode(ControlCode),
    /// The course has no visit of the control, so a move limited to it has nothing to change.
    #[error("course {course} does not visit control {}", .code.0)]
    NotVisited { course: String, code: ControlCode },
    /// Another special object already has this id.
    #[error("special object {0} already exists")]
    IdTaken(String),
    /// Another course already has this name.
    #[error("course {0} already exists")]
    NameTaken(String),
    /// A point lies outside the map.
    #[error(
        "point ({:.1}, {:.1}) is outside the map, which spans ({:.1}, {:.1}) to ({:.1}, {:.1})",
        at.x, at.y, min.x, min.y, max.x, max.y
    )]
    OutsideMap {
        at: MapPoint,
        min: MapPoint,
        max: MapPoint,
    },
    /// Courses still use the object.
    #[error("{id} is still used by {}; change those first", courses.join(", "))]
    InUse { id: String, courses: Vec<String> },
    /// The course kind cannot be edited yet.
    #[error(
        "course {course} is not an individual course; only individual and score courses can be edited yet"
    )]
    NotSupported { course: String },
    /// A score course has no running order, legs or control numbers; this change is for individual courses.
    #[error("course {course} is a score course; this change works on individual courses only")]
    ScoreCourse { course: String },
    /// A score operation named a course of another kind.
    #[error("course {course} is not a score course")]
    NotScoreCourse { course: String },
    /// A score control carries a value its code does not carry (ADR 0060, ADR 0067).
    #[error(
        "control {code} carries the value {expected} in its code, not {value}; change the code instead, and the value follows"
    )]
    ValueDisagreesWithCode {
        code: ControlCode,
        value: u32,
        expected: u8,
    },
    /// The code carries no value, so the call has to give one.
    #[error("the code of control {0} carries no value; give one")]
    CodeCarriesNoValue(ControlCode),
    /// A control twice in the list of a score course.
    #[error("control {0} appears twice in the score course")]
    DuplicateScoreControl(ControlCode),
    /// A time limit of 0 minutes leaves no time to score.
    #[error("the time limit must be at least 1 minute")]
    BadTimeLimit,
    /// The new highest value is below the value of a control that a score course holds.
    #[error(
        "The highest value cannot be {value_max}: control {code} is worth {value}. Recode or remove that control first."
    )]
    ValueMaxBelowControl {
        value_max: u8,
        code: ControlCode,
        value: u32,
    },
    /// A score value is out of range, or a score search failed.
    #[error(transparent)]
    Score(#[from] crate::score::ScoreError),
    /// The position is beyond the controls of the course. The library passes its 0-based index;
    /// the CLI and the MCP server pass the position counted from 1, as the user gave it.
    #[error("course {course} has no control at position {index}")]
    BadIndex { course: String, index: usize },
    /// The stop is not of a kind the change works on (a map exchange, a map issue point or a normal
    /// control); `code` is empty when the kind asked for is the problem.
    #[error("{}", bad_stop_kind_text(code))]
    BadStopKind { code: String },
    /// A course has one map issue point, before its start or directly after it (ADR 0131).
    #[error("course {course} already has a map issue point")]
    MapIssueTwice { course: String },
    #[error(
        "a map issue point belongs to the start of course {course}: before it or directly after it"
    )]
    MapIssueNotAtStart { course: String },
    #[error("course {course} has no map issue point before its start")]
    NoMapIssueBeforeStart { course: String },
    /// Removing the course would empty the course list of these special objects, and an empty
    /// list means all courses (ruling R5, amended).
    #[error("{}", cover_all_text(course, specials))]
    SpecialWouldCoverAllCourses {
        course: String,
        specials: Vec<String>,
    },
    /// Start and finish have no course list; each course names its own.
    #[error(
        "special object {0} is a start or finish; each course names its start and finish itself"
    )]
    StartOrFinishHasNoCourses(String),
    /// A start or finish has no layer; it cannot be ordered (ADR 0130).
    #[error("special object {0} is a start or finish and has no layer")]
    NoLayer(String),
    /// The layer position lies outside 1 to the number of layered special objects.
    #[error("layer position {to} is outside 1 to {count}")]
    OrderOutOfRange { to: usize, count: usize },
    /// A selection of special objects that is empty or names an object twice.
    #[error("the selection is empty or names a special object twice")]
    BadSelection,
    /// The special object is no text, so it has no text or font size to change.
    #[error("special object {id} is not a text")]
    NotAText { id: String },
    /// The image is no PNG, JPEG, GIF or BMP file (judged by its first bytes).
    #[error("the file is not a PNG, JPEG, GIF or BMP image")]
    ImageFormat,
    /// The image file is larger than [`MAX_IMAGE_BYTES`].
    #[error(
        "the image file has {bytes} bytes; the limit is {} bytes",
        MAX_IMAGE_BYTES
    )]
    ImageTooLarge { bytes: usize },
    /// An axis-aligned box (image, descriptions) cannot be rotated.
    #[error(
        "special object {id} ({kind}) is an axis-aligned box and cannot be rotated; move or stretch it instead"
    )]
    NotRotatable { id: String, kind: &'static str },
    /// The object has no extent to stretch (a registration mark).
    #[error("special object {id} ({kind}) has no extent and cannot be stretched; move it instead")]
    NotStretchable { id: String, kind: &'static str },
    /// The change works on another kind of special object.
    #[error("special object {id} is a {kind}; this change works on {expected} only")]
    WrongKind {
        id: String,
        kind: &'static str,
        expected: &'static str,
    },
    /// A descriptions box on one line has no height, so a vertical factor has nothing to scale.
    #[error(
        "descriptions box {id} lies on one line and has no height; stretch it with a vertical factor of 1"
    )]
    FlatBox { id: String },
    /// Core refused the forks and loops of a course (ADR 0139).
    #[error("the forks and loops of course {course} are not valid: {source}")]
    Fork {
        course: String,
        source: freemapper_course::variation::VariationError,
    },
    /// A fork needs at least two branches.
    #[error("a fork needs at least two branches")]
    ForkTooFewBranches,
    /// A branch or a loop body without a control.
    #[error("a branch or loop body needs at least one control")]
    ForkEmptyBranch,
    /// The change works on a course with forks and loops, and this one has none.
    #[error("course {course} has no forks or loops")]
    NotForked { course: String },
    /// The course has no fork or loop with this number.
    #[error("course {course} has no fork or loop number {split}")]
    NoSuchSplit { course: String, split: usize },
    /// The fork or loop has no branch with this number.
    #[error("fork or loop {split} of course {course} has no branch number {branch}")]
    NoSuchBranch {
        course: String,
        split: usize,
        branch: usize,
    },
    /// The branch holds a fork or loop of its own; change or remove that one first.
    #[error(
        "a branch of course {course} holds another fork or loop; change or remove that one first"
    )]
    ForkNested { course: String },
    /// A course with a map issue point cannot take forks yet.
    #[error("course {course} has a map issue point; remove it before adding forks")]
    ForkIssuePoint { course: String },
    /// A change that names nothing to change.
    #[error("nothing to change; give at least one value")]
    NothingToChange,
    /// The event has no control and no special object, so there is nothing to move, scale or rotate.
    #[error("the event has no control and no special object, so there is nothing to transform")]
    NothingToTransform,
    /// The new map has another scale than the old one (ADR 0128).
    #[error(
        "the new map is drawn for 1:{new}, the event for 1:{old}; a map of another scale cannot take the event over"
    )]
    MapScaleDiffers { old: u32, new: u32 },
    /// A position of the event lies outside the new map (ADR 0128).
    #[error(
        "{id} at ({:.1}, {:.1}) lies outside the new map, which spans ({:.1}, {:.1}) to ({:.1}, {:.1})",
        at.x, at.y, min.x, min.y, max.x, max.y
    )]
    OutsideNewMap {
        id: String,
        at: MapPoint,
        min: MapPoint,
        max: MapPoint,
    },
    /// The object has no extent (one point), so rotating or stretching it needs a pivot.
    #[error("special object {id} has no extent; give a pivot to rotate or stretch it")]
    NoExtent { id: String },
    /// The numbers of a move, rotation or stretch are not usable.
    #[error("{0}")]
    BadTransform(TransformError),
    /// The rule is not active in the event's rule profile and overlays.
    #[error("rule {rule} is not an active rule of rule profile {profile}")]
    UnknownRule { rule: String, profile: String },
    /// An accepted finding without course, controls and legs is a finding of the whole event,
    /// which this rule never reports.
    #[error(
        "findings of rule {rule} sit at {}; name that place",
        place_list(places)
    )]
    FindingNeedsPlace { rule: String, places: Vec<Place> },
    /// A finding sits at one place, so its key names at most one of course, controls and legs,
    /// and its legs belong to one course.
    #[error(
        "a finding of rule {rule} has one place: give a course, controls or legs of one course"
    )]
    FindingHasOnePlace { rule: String },
    /// The rule's findings never sit at this kind of place, so the acceptance could never match.
    #[error("findings of rule {rule} sit at {}, never at {}", place_list(places), place_words(*place))]
    FindingWrongPlace {
        rule: String,
        place: Place,
        places: Vec<Place>,
    },
    /// No accepted finding has this key.
    #[error("there is no accepted finding of rule {rule} at this place")]
    AcceptedNotFound { rule: String },
    /// A start window of 0 minutes means no window; the start capacity check needs at least 1.
    #[error("the start window must be at least 1 minute")]
    StartWindowZero,
    /// An organizer must not be empty; clear it instead.
    #[error("the organizer is empty; give a name or clear it")]
    BlankOrganizer,
    /// A leg carries at most [`MAX_BENDS`] bends.
    #[error("a leg of course {course} may have at most {limit} bends")]
    TooManyBends { course: String, limit: usize },
    /// A rule category must not be empty; clear it instead.
    #[error("the rule category of class {class} is empty; give a category or clear it")]
    BlankRuleCategory { class: String },
    /// A control description symbol that cannot go in its column (unknown, or another column's symbol).
    #[error(
        "symbol {id} cannot be used in column {column} of a control description; pick a symbol that column offers"
    )]
    BadSymbol { column: char, id: String },
    /// The text of column F is too long, holds control characters, or the control takes no text.
    #[error(
        "the text of column F of {control} must be at most 200 characters, without line breaks or tabs; a crossing point and a finish take no text"
    )]
    BadColumnText { control: ControlCode },
    /// The special object is no start or finish, so it has no description.
    #[error("{id} is not a start or finish, so it has no description")]
    NoDescription { id: String },
    /// A text of the description sheet that cannot be stored; `what` is "text", "line before" or "line after".
    #[error("the {what} of the description sheet is refused: {reason}")]
    BadSheetText {
        what: &'static str,
        reason: SheetTextError,
    },
    /// A punch pattern belongs to a normal control, not to a crossing point, a map exchange or a map issue
    /// point.
    #[error("{code} is not a normal control, so it takes no punch pattern")]
    PunchNeedsControl { code: String },
    /// A punch pattern that is not a square of `0` and `1` of 1 to 32 rows.
    #[error("{0}")]
    BadPunch(PunchError),
    /// A punch card with rows or columns outside 1 to 16.
    #[error("the punch card has {value} {what}; use 1 to 16")]
    BadPunchCard { what: &'static str, value: u32 },
    /// An appearance value outside its range (ADR 0136).
    #[error("{0}")]
    BadAppearance(freemapper_courseplan_model::AppearanceError),
    /// A word for the scaling or the blend that is none of the offered ones.
    #[error("{value} is not a value of {what}")]
    BadAppearanceChoice { what: &'static str, value: String },
    /// The blend `layer` needs the number of the map layer.
    #[error("the blend layer needs the number of the map layer")]
    BlendNeedsLayer,
    /// A map layer number without the blend `layer`.
    #[error("a map layer number belongs to the blend layer only")]
    LayerNeedsBlend,
    /// A value given and the same value to take back in one change.
    #[error("{what} is given and is to be taken back in one change; give only one")]
    UnsetAndSet { what: &'static str },
    /// A purple and the default purple in one change.
    #[error("give either a purple or the default purple, not both")]
    PurpleBothWays,
    /// A map issue point is never written with texts, so it takes none.
    #[error("{code} is a map issue point and takes no description sheet text")]
    MapIssueHasNoText { code: String },
    /// A visit of a course has two text lines but no text of its own; that belongs to the control.
    #[error("a visit of a course has no text of its own; give the text to the control")]
    VisitHasNoOwnText,
    /// A description language or a standard that is none, or a symbol text that cannot be stored.
    #[error("the description setting {what} \"{value}\" is not valid")]
    BadDescriptionSetting { what: &'static str, value: String },
    /// No custom text of this symbol (and language) to remove.
    #[error("there is no custom text of symbol {symbol} to remove")]
    NoSymbolText { symbol: String },
    /// A list of circle gaps or leg gaps that cannot be stored.
    #[error("course {course} cannot take these gaps: {reason}")]
    BadGap { course: String, reason: GapError },
    /// A crossing point has no control circle, so no circle gaps.
    #[error("{code} is a crossing point and has no circle gaps")]
    NoCircleGaps { code: String },
    /// A value of the course data is out of its limits.
    #[error("course {course}: invalid course data: {reason}")]
    BadCourseData {
        course: String,
        reason: CourseDataError,
    },
    /// The partial flagging names a bend that the leg does not have. `bend` is the index into the
    /// bends, from 0, as in [`FlagPart`]; the message counts from 1.
    #[error(
        "course {course}: the flagging names bend {}, but the number of bends on the leg is {bends}",
        bend + 1
    )]
    FlagBendOutOfRange {
        course: String,
        bend: usize,
        bends: usize,
    },
    /// A score course shows codes and is measured by `score length`, so it takes neither a length
    /// override nor a first control number.
    #[error("course {course} is a score course; it takes no {what}")]
    NotForScoreCourse { course: String, what: &'static str },
    /// The rule profile or an overlay cannot be loaded.
    #[error(transparent)]
    Rules(#[from] RulesError),
}

fn bad_stop_kind_text(code: &str) -> String {
    if code.is_empty() {
        "only a map exchange or a map issue point can be added".to_owned()
    } else {
        format!("the stop {code} is not of a kind this change works on")
    }
}

fn cover_all_text(course: &str, specials: &[String]) -> String {
    let list = specials.join(", ");
    if specials.len() == 1 {
        format!(
            "course {course} is the only course of {list}; without it, {list} would apply to all \
             courses. Assign {list} to another course first or remove it"
        )
    } else {
        format!(
            "course {course} is the only course of {list}; without it, they would apply to all \
             courses. Assign them to another course first or remove them"
        )
    }
}

fn join_errors(errors: &[ModelError]) -> String {
    errors
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("; ")
}

/// The most bends one leg may carry.
pub const MAX_BENDS: usize = 200;

/// Where a leg begins: at the start, or after the control at the given 0-based index.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LegStart {
    Start,
    /// Index into the controls of the course. The leg after the last control runs to the finish.
    After(usize),
}

/// A leg whose bends, flagging (whole or partial) or gaps an edit removed, because the leg now
/// runs to another stop (ruling R12).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClearedLeg {
    pub course: String,
    /// Position of the stop the leg leaves, counted from 1 as on the map; 0 is the leg from the
    /// start.
    pub after: usize,
}

/// What [`remove_control`] changed besides the control list.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RemovedControl {
    /// The courses that lost a visit.
    pub courses: Vec<String>,
    /// The legs that lost their bends and taped flag.
    pub cleared: Vec<ClearedLeg>,
    /// Accepted findings dropped because the leg they sit on no longer exists, by the leg's old
    /// course, position and ends.
    pub dropped: Vec<LegRef>,
}

/// What [`set_course_controls`] changed besides the control list.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StopsEdit {
    /// The legs that lost their bends and taped flag.
    pub cleared: Vec<ClearedLeg>,
    /// Accepted findings dropped because the leg they sit on no longer exists, by the leg's old
    /// course, position and ends.
    pub dropped: Vec<LegRef>,
}

/// The ids of the stops of an individual course in running order: start, controls, finish.
fn stop_ids(course: &Course) -> Vec<String> {
    let CourseKind::Individual { controls } = &course.kind else {
        return Vec::new();
    };
    let mut ids = vec![course.start.clone()];
    ids.extend(controls.iter().map(|c| c.code.0.clone()));
    ids.push(course.finish.clone());
    ids
}

/// After the stops of `course` changed from `old` to `new` (see [`stop_ids`]): moves the legs of
/// accepted findings to where the leg between the same two stops now runs (the n-th occurrence of
/// a pair stays the n-th), and drops a finding whose leg is gone. Legs without ends, and legs that
/// did not match the old stops, stay as they are. Returns the legs that were lost.
fn remap_accepted_legs(
    event: &mut Event,
    course: &str,
    old: &[String],
    new: &[String],
) -> Vec<LegRef> {
    let pair = |ids: &[String], i: usize| (ids.get(i).cloned(), ids.get(i + 1).cloned());
    let mut lost = Vec::new();
    event.accepted_findings.retain_mut(|finding| {
        let mut keep = true;
        for leg in finding
            .legs
            .iter_mut()
            .filter(|l| l.course == course && !l.from.is_empty())
        {
            let at = leg.after as usize;
            if pair(old, at) != (Some(leg.from.clone()), Some(leg.to.clone())) {
                continue;
            }
            let ordinal = (0..at).filter(|&i| pair(old, i) == pair(old, at)).count();
            let found = (0..new.len().saturating_sub(1))
                .filter(|&i| pair(new, i) == pair(old, at))
                .nth(ordinal);
            match found {
                Some(i) => leg.after = u32::try_from(i).unwrap_or(u32::MAX),
                None => {
                    lost.push(leg.clone());
                    keep = false;
                }
            }
        }
        keep
    });
    lost
}

/// After a change of an individual course's sequence: clears the bends, flagging and gaps of every
/// leg whose next stop changed and returns the legs that had any (ruling R12). `old_first` is the
/// first stop before the change; `old_next[j]` is the stop that the leg leaving new position `j`
/// ran to before. `None` stands for the finish, and also for new visits, which carry no leg data.
fn clear_changed_legs(
    course: &mut Course,
    old_first: Option<ControlCode>,
    old_next: &[Option<ControlCode>],
) -> Vec<ClearedLeg> {
    let Course {
        name,
        start_bends,
        start_taped,
        start_flag_part,
        start_leg_gaps,
        kind,
        ..
    } = course;
    let CourseKind::Individual { controls } = kind else {
        return Vec::new();
    };
    let mut cleared = Vec::new();
    let mut clear = |bends: &mut Vec<MapPoint>,
                     taped: &mut bool,
                     part: &mut Option<FlagPart>,
                     gaps: &mut Vec<LegGap>,
                     after: usize| {
        if !bends.is_empty() || *taped || part.is_some() || !gaps.is_empty() {
            bends.clear();
            *taped = false;
            *part = None;
            gaps.clear();
            cleared.push(ClearedLeg {
                course: name.clone(),
                after,
            });
        }
    };
    if controls.first().map(|c| &c.code) != old_first.as_ref() {
        clear(start_bends, start_taped, start_flag_part, start_leg_gaps, 0);
    }
    let next: Vec<Option<ControlCode>> = (0..controls.len())
        .map(|j| controls.get(j + 1).map(|c| c.code.clone()))
        .collect();
    for (j, cc) in controls.iter_mut().enumerate() {
        if next[j] != old_next.get(j).cloned().flatten() {
            clear(
                &mut cc.bends,
                &mut cc.taped,
                &mut cc.flag_part,
                &mut cc.leg_gaps,
                j + 1,
            );
        }
    }
    cleared
}

/// Runs `change` on a clone of the event and writes the clone back when it is consistent.
pub(crate) fn apply<T>(
    event: &mut Event,
    change: impl FnOnce(&mut Event) -> Result<T, EditError>,
) -> Result<T, EditError> {
    let mut draft = event.clone();
    let out = change(&mut draft)?;
    let errors = validate(&draft);
    if !errors.is_empty() {
        return Err(EditError::Invalid(errors));
    }
    *event = draft;
    Ok(out)
}

pub(crate) fn check_inside(
    extent: &Option<(MapPoint, MapPoint)>,
    at: &MapPoint,
) -> Result<(), EditError> {
    if let Some((min, max)) = extent
        && !(min.x <= at.x && at.x <= max.x && min.y <= at.y && at.y <= max.y)
    {
        return Err(EditError::OutsideMap {
            at: at.clone(),
            min: min.clone(),
            max: max.clone(),
        });
    }
    use freemapper_courseplan_model::MAX_COORD_MM;
    if !(at.x.is_finite() && at.y.is_finite()) {
        return Err(EditError::BadTransform(TransformError::NotFinite));
    }
    if at.x.abs() > MAX_COORD_MM || at.y.abs() > MAX_COORD_MM {
        return Err(EditError::BadTransform(TransformError::OutOfRange));
    }
    Ok(())
}

fn place_words(place: Place) -> &'static str {
    match place {
        Place::Event => "the event as a whole",
        Place::Course => "a course",
        Place::Control => "one control",
        Place::Controls => "two or more controls",
        Place::Leg => "a leg",
        Place::Legs => "two or more legs of one course",
    }
}

fn place_list(places: &[Place]) -> String {
    let words: Vec<&str> = places.iter().map(|p| place_words(*p)).collect();
    match words.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} or {last}", rest.join(", ")),
        _ => words.join(""),
    }
}

pub(crate) fn not_found(what: &'static str, id: impl Into<String>) -> EditError {
    EditError::NotFound {
        what,
        id: id.into(),
    }
}

fn control_mut<'a>(event: &'a mut Event, code: &ControlCode) -> Result<&'a mut Control, EditError> {
    event
        .controls
        .iter_mut()
        .find(|c| &c.code == code)
        .ok_or_else(|| not_found("control", code.0.clone()))
}

pub(crate) fn course_mut<'a>(
    event: &'a mut Event,
    name: &str,
) -> Result<&'a mut Course, EditError> {
    event
        .courses
        .iter_mut()
        .find(|c| c.name == name)
        .ok_or_else(|| not_found("course", name))
}

pub(crate) fn individual_mut(course: &mut Course) -> Result<&mut Vec<CourseControl>, EditError> {
    match &mut course.kind {
        CourseKind::Individual { controls } => Ok(controls),
        CourseKind::Score { .. } => Err(EditError::ScoreCourse {
            course: course.name.clone(),
        }),
        _ => Err(EditError::NotSupported {
            course: course.name.clone(),
        }),
    }
}

/// Individual and score courses take the course details; team and relay courses do not.
fn individual_or_score(course: &Course) -> Result<(), EditError> {
    match course.kind {
        CourseKind::Individual { .. } | CourseKind::Score { .. } => Ok(()),
        _ => Err(EditError::NotSupported {
            course: course.name.clone(),
        }),
    }
}

fn special_courses_mut(special: &mut SpecialObject) -> Option<&mut Vec<String>> {
    match special {
        SpecialObject::Start { .. } | SpecialObject::Finish { .. } => None,
        SpecialObject::MarkedRoute { courses, .. }
        | SpecialObject::OutOfBoundsArea { courses, .. }
        | SpecialObject::ForbiddenRoute { courses, .. }
        | SpecialObject::DangerousArea { courses, .. }
        | SpecialObject::FirstAid { courses, .. }
        | SpecialObject::Boundary { courses, .. }
        | SpecialObject::Line { courses, .. }
        | SpecialObject::WhiteOut { courses, .. }
        | SpecialObject::Text { courses, .. }
        | SpecialObject::RegistrationMark { courses, .. }
        | SpecialObject::OptionalCrossing { courses, .. }
        | SpecialObject::TemporaryConstruction { courses, .. }
        | SpecialObject::Image { courses, .. }
        | SpecialObject::Rectangle { courses, .. }
        | SpecialObject::Ellipse { courses, .. }
        | SpecialObject::Descriptions { courses, .. }
        | SpecialObject::Water { courses, .. } => Some(courses),
    }
}

/// The lowest integer code from 31 up that no control uses. Codes that are not numbers are ignored.
pub fn next_free_code(event: &Event) -> ControlCode {
    let used: std::collections::HashSet<u64> = event
        .controls
        .iter()
        .filter_map(|c| c.code.0.parse().ok())
        .collect();
    let free = (31u64..).find(|n| !used.contains(n)).unwrap_or(31);
    ControlCode(free.to_string())
}

/// Adds a control at `at`. Without a code the next free code is taken. `extent` comes from
/// `MapIndex::extent`; `None` skips the map check. Returns the code of the new control.
pub fn add_control(
    event: &mut Event,
    extent: Option<(MapPoint, MapPoint)>,
    at: MapPoint,
    code: Option<ControlCode>,
    kind: ControlKind,
) -> Result<ControlCode, EditError> {
    apply(event, |e| {
        check_inside(&extent, &at)?;
        let code = code.unwrap_or_else(|| next_free_code(e));
        check_code(&code)?;
        if e.controls.iter().any(|c| c.code == code) {
            return Err(EditError::CodeTaken(code));
        }
        e.controls.push(Control {
            issue_at: Default::default(),
            ppen_id: None,
            code: code.clone(),
            kind,
            map_mm: at,
            description: ControlDescription::default(),
            number: None,
            sheet: Default::default(),
            punch: None,
        });
        Ok(code)
    })
}

/// Where a move of a control takes effect.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MoveScope {
    /// The control moves for every course that visits it.
    Everywhere,
    /// Only the named individual course visits the control at the new place. When other courses
    /// visit it too, a new control is made for the visits of that course: it has `new_code` or the
    /// next free code, and copies kind, description and number placement of the original.
    Course {
        name: String,
        new_code: Option<ControlCode>,
    },
}

/// What [`move_control`] did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MovedControl {
    /// The control now at the new position: the same code, or the code of the new control.
    pub code: ControlCode,
    /// A new control was made because other courses visit the original.
    pub split: bool,
    /// The legs that lost their bends, flagging and gaps because they now run to or from another
    /// stop.
    pub cleared: Vec<ClearedLeg>,
    /// Accepted findings dropped because the leg they sit on no longer exists.
    pub dropped: Vec<LegRef>,
}

/// Moves a control to `at`, for every course or, with [`MoveScope::Course`], for one individual
/// course only (ADR 0114). A control that other courses visit is split then: the course gets a new
/// control at `at` in place of every visit of the original (a butterfly course replaces all of
/// them), and the other courses keep the original. A control that only the named course visits is
/// moved as it is. Legs to or from a replaced visit lose their bends, flagging and gaps
/// (ruling R12), accepted findings of the course follow the new code, and those on a leg that no
/// longer exists are dropped. A score, team or relay course that visits the control refuses the
/// course scope.
pub fn move_control(
    event: &mut Event,
    extent: Option<(MapPoint, MapPoint)>,
    code: &ControlCode,
    at: MapPoint,
    scope: MoveScope,
) -> Result<MovedControl, EditError> {
    apply(event, |e| {
        let control = control_mut(e, code)?;
        check_inside(&extent, &at)?;
        let MoveScope::Course { name, new_code } = scope else {
            control.map_mm = at;
            return Ok(MovedControl {
                code: code.clone(),
                split: false,
                cleared: Vec::new(),
                dropped: Vec::new(),
            });
        };
        let original = control.clone();
        let course = course_mut(e, &name)?;
        individual_mut(course)?;
        if !course_uses(course, code) {
            return Err(EditError::NotVisited {
                course: name,
                code: code.clone(),
            });
        }
        let other_users: Vec<(String, bool)> = e
            .courses
            .iter()
            .filter(|c| c.name != name)
            .filter(|c| course_uses(c, code))
            .map(|c| {
                // A score course that only hands out the map at the point can share it.
                let movable = matches!(c.kind, CourseKind::Individual { .. })
                    || !course_kind_uses(&c.kind, code);
                (c.name.clone(), movable)
            })
            .collect();
        if let Some((course, _)) = other_users.iter().find(|(_, individual)| !individual) {
            return Err(EditError::NotSupported {
                course: course.clone(),
            });
        }
        if other_users.is_empty() {
            control_mut(e, code)?.map_mm = at;
            return Ok(MovedControl {
                code: code.clone(),
                split: false,
                cleared: Vec::new(),
                dropped: Vec::new(),
            });
        }
        let fresh = new_code.unwrap_or_else(|| next_free_code(e));
        check_code(&fresh)?;
        if e.controls.iter().any(|c| c.code == fresh) {
            return Err(EditError::CodeTaken(fresh));
        }
        e.controls.push(Control {
            issue_at: Default::default(),
            ppen_id: None,
            code: fresh.clone(),
            kind: original.kind,
            map_mm: at,
            description: original.description,
            number: original.number,
            sheet: original.sheet.clone(),
            punch: original.punch.clone(),
        });
        let course = course_mut(e, &name)?;
        if let Some(lead) = course.map_issue.as_mut().filter(|l| &l.code == code) {
            lead.code = fresh.clone();
        }
        let old_ids = stop_ids(course);
        let CourseKind::Individual { controls } = &mut course.kind else {
            unreachable!("checked above");
        };
        let old_first = controls.first().map(|c| c.code.clone());
        // A replaced visit gets a sentinel as its old next stop, so the leg that leaves it clears
        // even when its next stop stays the same; the leg that arrives clears on its own.
        let sentinel = Some(ControlCode(String::new()));
        let old_next: Vec<Option<ControlCode>> = (0..controls.len())
            .map(|k| {
                if &controls[k].code == code {
                    sentinel.clone()
                } else {
                    controls.get(k + 1).map(|c| c.code.clone())
                }
            })
            .collect();
        for visit in controls.iter_mut().filter(|c| &c.code == code) {
            visit.code = fresh.clone();
        }
        let cleared = clear_changed_legs(course, old_first, &old_next);
        let new_ids = stop_ids(course);
        let dropped = remap_accepted_legs(e, &name, &old_ids, &new_ids);
        for finding in e
            .accepted_findings
            .iter_mut()
            .filter(|f| f.course.as_deref() == Some(name.as_str()))
        {
            for c in finding.controls.iter_mut().filter(|c| *c == code) {
                *c = fresh.clone();
            }
        }
        Ok(MovedControl {
            code: fresh,
            split: true,
            cleared,
            dropped,
        })
    })
}

/// Whether the course names the control, as a stop or as its map issue point before the start.
fn course_uses(course: &Course, code: &ControlCode) -> bool {
    course.map_issue.as_ref().is_some_and(|l| &l.code == code)
        || course_kind_uses(&course.kind, code)
}

/// Whether the controls of a course kind name the control.
fn course_kind_uses(kind: &CourseKind, code: &ControlCode) -> bool {
    let uses = |controls: &[CourseControl]| controls.iter().any(|c| &c.code == code);
    match kind {
        CourseKind::Individual { controls } => uses(controls),
        CourseKind::Team {
            mandatory, free, ..
        } => uses(mandatory) || free.contains(code),
        CourseKind::Relay { parts, .. } => parts.iter().any(|p| match p {
            freemapper_courseplan_model::RelayPart::Common { controls } => uses(controls),
            freemapper_courseplan_model::RelayPart::Fork { variants } => {
                variants.iter().any(|v| uses(v))
            }
        }),
        CourseKind::Score { controls, .. } => controls.iter().any(|c| &c.code == code),
        CourseKind::Forked { nodes, .. } => nodes.iter().any(|n| &n.control == code),
    }
}

/// Removes a control and every visit of it in individual courses. A leg that ran to a removed
/// visit now runs to the next stop, so it loses its bends and taped flag (ruling R12). Returns the
/// courses that lost a visit and the cleared legs. A team, relay or score course that uses the
/// control refuses the removal.
pub fn remove_control(event: &mut Event, code: &ControlCode) -> Result<RemovedControl, EditError> {
    apply(event, |e| {
        if !e.controls.iter().any(|c| &c.code == code) {
            return Err(not_found("control", code.0.clone()));
        }
        let uses = |controls: &[CourseControl]| controls.iter().any(|c| &c.code == code);
        let blocked: Vec<String> = e
            .courses
            .iter()
            .filter(|course| match &course.kind {
                CourseKind::Individual { .. } => false,
                CourseKind::Team {
                    mandatory, free, ..
                } => uses(mandatory) || free.contains(code),
                CourseKind::Relay { parts, .. } => parts.iter().any(|p| match p {
                    freemapper_courseplan_model::RelayPart::Common { controls } => uses(controls),
                    freemapper_courseplan_model::RelayPart::Fork { variants } => {
                        variants.iter().any(|v| uses(v))
                    }
                }),
                CourseKind::Score { controls, .. } => controls.iter().any(|c| &c.code == code),
                CourseKind::Forked { nodes, .. } => nodes.iter().any(|n| &n.control == code),
            })
            .map(|c| c.name.clone())
            .collect();
        if !blocked.is_empty() {
            return Err(EditError::InUse {
                id: code.0.clone(),
                courses: blocked,
            });
        }
        let mut removed = RemovedControl::default();
        let mut remaps = Vec::new();
        for course in &mut e.courses {
            let led = course.map_issue.take_if(|l| &l.code == code).is_some();
            if led {
                removed.courses.push(course.name.clone());
            }
            let CourseKind::Individual { controls } = &mut course.kind else {
                continue;
            };
            if !uses(controls) {
                continue;
            }
            let old_first = controls.first().map(|c| c.code.clone());
            let old_next: Vec<Option<ControlCode>> = (0..controls.len())
                .filter(|&k| &controls[k].code != code)
                .map(|k| controls.get(k + 1).map(|c| c.code.clone()))
                .collect();
            let old_ids = stop_ids(course);
            let CourseKind::Individual { controls } = &mut course.kind else {
                continue;
            };
            controls.retain(|c| &c.code != code);
            if !led {
                removed.courses.push(course.name.clone());
            }
            removed
                .cleared
                .extend(clear_changed_legs(course, old_first, &old_next));
            remaps.push((course.name.clone(), old_ids, stop_ids(course)));
        }
        for (name, old_ids, new_ids) in remaps {
            removed
                .dropped
                .extend(remap_accepted_legs(e, &name, &old_ids, &new_ids));
        }
        e.controls.retain(|c| &c.code != code);
        Ok(removed)
    })
}

/// Removes every control that no course of any kind uses, crossing points included (ADR 0114).
/// Start and finish are special objects and stay. With `dry_run` nothing changes. Returns the
/// removed (or, on a dry run, removable) codes in the order of the control list.
pub fn remove_unused_controls(
    event: &mut Event,
    dry_run: bool,
) -> Result<Vec<ControlCode>, EditError> {
    let unused: Vec<ControlCode> = event
        .controls
        .iter()
        .filter(|c| !event.courses.iter().any(|k| course_uses(k, &c.code)))
        .map(|c| c.code.clone())
        .collect();
    if dry_run || unused.is_empty() {
        return Ok(unused);
    }
    apply(event, |e| {
        e.controls.retain(|c| !unused.contains(&c.code));
        Ok(())
    })?;
    Ok(unused)
}

/// One code change of [`renumber_controls`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeRename {
    pub from: ControlCode,
    pub to: ControlCode,
}

/// The mapping [`renumber_controls`] would apply, without the controls that keep their code.
fn renumber_plan(
    event: &Event,
    start: u64,
    keep_invertible: bool,
) -> Result<Vec<CodeRename>, EditError> {
    let crossing: std::collections::HashSet<&ControlCode> = event
        .controls
        .iter()
        .filter(|c| c.kind.ends_no_leg())
        .map(|c| &c.code)
        .collect();
    for control in event.controls.iter().filter(|c| c.kind.is_control()) {
        let blocked: Vec<String> = event
            .courses
            .iter()
            .filter(|k| {
                !matches!(k.kind, CourseKind::Individual { .. })
                    && course_kind_uses(&k.kind, &control.code)
            })
            .map(|k| k.name.clone())
            .collect();
        if !blocked.is_empty() {
            return Err(EditError::InUse {
                id: control.code.0.clone(),
                courses: blocked,
            });
        }
    }
    // Order of first visit, then the controls no course visits in their current order.
    let mut order: Vec<&ControlCode> = Vec::new();
    let mut seen: std::collections::HashSet<&ControlCode> = std::collections::HashSet::new();
    let visits = event.courses.iter().filter_map(|k| match &k.kind {
        CourseKind::Individual { controls } => Some(controls),
        _ => None,
    });
    for controls in visits {
        for stop in controls {
            if !crossing.contains(&stop.code) && seen.insert(&stop.code) {
                order.push(&stop.code);
            }
        }
    }
    for control in &event.controls {
        if !crossing.contains(&control.code) && seen.insert(&control.code) {
            order.push(&control.code);
        }
    }
    let mut next = start;
    let mut plan = Vec::new();
    for from in order {
        let to = loop {
            let candidate = ControlCode(next.to_string());
            next += 1;
            if crossing.contains(&candidate) {
                continue;
            }
            if !keep_invertible
                && code_warnings(&candidate)
                    .iter()
                    .any(|w| w.rule == CodeRule::Invertible)
            {
                continue;
            }
            break candidate;
        };
        if &to != from {
            plan.push(CodeRename {
                from: from.clone(),
                to,
            });
        }
    }
    Ok(plan)
}

/// Numbers the controls automatically (ADR 0114): `start`, `start` + 1 and so on in the order
/// the individual courses first visit them (courses in event order, stops in running order);
/// controls no individual course visits follow in their current order. A crossing point keeps its
/// code, and no control gets that code. Codes that read as another number when turned are skipped
/// unless `keep_invertible`. A score, team or relay course that uses a control refuses the call,
/// because the code of a score control carries its value. The renames go through temporary codes,
/// so no step collides with a code that is still in use. With `dry_run` nothing changes. Returns
/// the changes, left out where a control keeps its code.
pub fn renumber_controls(
    event: &mut Event,
    start: u64,
    keep_invertible: bool,
    dry_run: bool,
) -> Result<Vec<CodeRename>, EditError> {
    let plan = renumber_plan(event, start, keep_invertible)?;
    if dry_run || plan.is_empty() {
        return Ok(plan);
    }
    apply(event, |e| {
        let mut n = 0usize;
        let prefix = loop {
            let probe = format!("~renum{n}-");
            if !e.controls.iter().any(|c| c.code.0.starts_with(&probe)) {
                break probe;
            }
            n += 1;
        };
        let temp = |i: usize| ControlCode(format!("{prefix}{i}"));
        for (i, change) in plan.iter().enumerate() {
            rename_control(e, &change.from, &temp(i));
        }
        for (i, change) in plan.iter().enumerate() {
            rename_control(e, &temp(i), &change.to);
        }
        Ok(())
    })?;
    Ok(plan)
}

/// Replaces the description of a control. Each symbol that differs from the control's current one must
/// exist for its column, by the rules of the Purple Pen export (`ppen_columns`: D takes D, E takes E or D,
/// and so on). Ids already in the file and left as they are stay unchecked, so an old project still loads and
/// edits.
pub fn describe_control(
    event: &mut Event,
    code: &ControlCode,
    description: ControlDescription,
) -> Result<(), EditError> {
    apply(event, |e| {
        let control = control_mut(e, code)?;
        let description = check_description(
            &control.code,
            &control.description,
            description,
            control.kind,
            false,
        )?;
        control.description = description;
        Ok(())
    })
}

/// Replaces the description of a start or finish, by the same rules as [`describe_control`]. A start takes all six
/// columns and the text of column F. A finish takes one symbol in column C, one of the three Purple Pen offers
/// for it, and no text, as a crossing point does. Any other special object refuses with
/// [`EditError::NoDescription`].
pub fn describe_special(
    event: &mut Event,
    id: &str,
    description: ControlDescription,
) -> Result<(), EditError> {
    apply(event, |e| {
        let special = e
            .specials
            .iter_mut()
            .find(|s| s.id() == id)
            .ok_or_else(|| not_found("special object", id))?;
        let finish = matches!(special, SpecialObject::Finish { .. });
        let Some(old) = special.description().cloned() else {
            return Err(EditError::NoDescription { id: id.to_owned() });
        };
        let kind = if finish {
            ControlKind::CrossingPoint
        } else {
            ControlKind::Control
        };
        let description =
            check_description(&ControlCode(id.to_owned()), &old, description, kind, finish)?;
        if let Some(slot) = special.description_mut() {
            *slot = description;
        }
        Ok(())
    })
}

/// The new description with a changed text of column F trimmed (empty becomes `None`), after the checks of
/// [`check_f_text`] and [`check_symbols`].
fn check_description(
    name: &ControlCode,
    old: &ControlDescription,
    mut new: ControlDescription,
    kind: ControlKind,
    finish: bool,
) -> Result<ControlDescription, EditError> {
    // A text that is as stored passes unchecked, so an imported or hand-edited text that breaks the rules
    // does not block a change of the symbols.
    if new.f_text != old.f_text {
        new.f_text = check_f_text(name, kind, new.f_text.take())?;
    }
    check_symbols(old, &new, kind, finish)?;
    Ok(new)
}

/// Trims the text of column F; empty becomes `None`. Refuses more than 200 characters, control characters, and
/// any text on a crossing point or finish (one symbol).
fn check_f_text(
    name: &ControlCode,
    kind: ControlKind,
    text: Option<String>,
) -> Result<Option<String>, EditError> {
    let Some(text) = text else { return Ok(None) };
    let text = text.trim();
    if text.is_empty() {
        return Ok(None);
    }
    if kind == ControlKind::CrossingPoint
        || text.chars().count() > 200
        || text.chars().any(char::is_control)
    {
        return Err(EditError::BadColumnText {
            control: name.clone(),
        });
    }
    Ok(Some(text.to_owned()))
}

/// Refuses the first changed symbol that the export would leave out of its column. A `finish` takes only the
/// symbols Purple Pen offers for it, and only in column C.
fn check_symbols(
    old: &ControlDescription,
    new: &ControlDescription,
    kind: ControlKind,
    finish: bool,
) -> Result<(), EditError> {
    let pairs = [
        ('C', &old.c, &new.c),
        ('D', &old.d, &new.d),
        ('E', &old.e, &new.e),
        ('F', &old.f, &new.f),
        ('G', &old.g, &new.g),
        ('H', &old.h, &new.h),
    ];
    for (i, (column, before, after)) in pairs.into_iter().enumerate() {
        let Some(id) = after else { continue };
        if before == after {
            continue;
        }
        // The column alone, in Purple Pen's current standard: the symbol must survive the mapping.
        let mut probe = ControlDescription::default();
        match i {
            0 => probe.c = Some(id.clone()),
            1 => probe.d = Some(id.clone()),
            2 => probe.e = Some(id.clone()),
            3 => probe.f = Some(id.clone()),
            4 => probe.g = Some(id.clone()),
            _ => probe.h = Some(id.clone()),
        }
        let mapped = crate::ppen_export::ppen_columns(&probe, "2018", kind);
        let allowed = mapped.columns[i].as_deref().is_some_and(|p| {
            !finish || (i == 0 && crate::ppen_export::FINISH_SYMBOLS.contains(&p))
        });
        if !allowed {
            return Err(EditError::BadSymbol {
                column,
                id: id.clone(),
            });
        }
    }
    Ok(())
}

/// What [`set_control_text`], [`set_special_text_lines`] and [`set_visit_text`] change: a `Some` sets the text
/// (an empty string clears it), a `None` leaves it, `clear` removes all of them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SheetPatch {
    /// The own text of a control, start or finish; a visit has none.
    pub text: Option<String>,
    /// The line above the row.
    pub before: Option<String>,
    /// The line below the row.
    pub after: Option<String>,
    pub clear: bool,
}

impl SheetPatch {
    fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

/// The new value of one sheet text after `change`: kept, cleared by an empty string, or checked and set.
fn patched_text(
    what: &'static str,
    old: &Option<String>,
    change: &Option<String>,
    clear: bool,
) -> Result<Option<String>, EditError> {
    if clear {
        return Ok(None);
    }
    match change {
        None => Ok(old.clone()),
        Some(text) if text.is_empty() => Ok(None),
        Some(text) => {
            check_sheet_text(text).map_err(|reason| EditError::BadSheetText { what, reason })?;
            Ok(Some(text.clone()))
        }
    }
}

fn patched_sheet(old: &SheetText, change: &SheetPatch) -> Result<SheetText, EditError> {
    if change.is_empty() {
        return Err(EditError::NothingToChange);
    }
    Ok(SheetText {
        text: patched_text("text", &old.text, &change.text, change.clear)?,
        before: patched_text("line before", &old.before, &change.before, change.clear)?,
        after: patched_text("line after", &old.after, &change.after, change.clear)?,
    })
}

/// Sets (`Some`) or clears (`None`) the punch pattern of a normal control (ADR 0135).
///
/// # Errors
/// [`EditError::NotFound`] for an unknown control and [`EditError::PunchNeedsControl`] for a control that
/// is not a normal one.
pub fn set_punch_pattern(
    event: &mut Event,
    code: &ControlCode,
    punch: Option<Punch>,
) -> Result<(), EditError> {
    apply(event, |e| {
        let control = control_mut(e, code)?;
        if punch.is_some() && control.kind != ControlKind::Control {
            return Err(EditError::PunchNeedsControl {
                code: code.0.clone(),
            });
        }
        control.punch = punch;
        Ok(())
    })
}

/// The values of the punch card to change; a field left `None` stays as it is.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PunchCardChange {
    pub rows: Option<u32>,
    pub columns: Option<u32>,
    pub left_to_right: Option<bool>,
    pub top_to_bottom: Option<bool>,
}

/// Sets the given values of the punch card of the event and leaves the others as they are, so an absent
/// value stays absent (ADR 0135).
///
/// # Errors
/// [`EditError::NothingToChange`] when no value is given and [`EditError::BadPunchCard`] for rows or
/// columns outside 1 to 16.
pub fn set_punch_card(event: &mut Event, change: &PunchCardChange) -> Result<(), EditError> {
    if *change == PunchCardChange::default() {
        return Err(EditError::NothingToChange);
    }
    apply(event, |e| {
        let mut card = e.punch_card.take().unwrap_or_default();
        card.rows = change.rows.or(card.rows);
        card.columns = change.columns.or(card.columns);
        card.left_to_right = change.left_to_right.or(card.left_to_right);
        card.top_to_bottom = change.top_to_bottom.or(card.top_to_bottom);
        if let Err((what, value)) = card.check() {
            return Err(EditError::BadPunchCard { what, value });
        }
        e.punch_card = Some(card);
        Ok(())
    })
}

/// The values of the appearance to change; a field left `None` stays as it is (ADR 0136).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AppearanceChange {
    pub circle_size_ratio: Option<f64>,
    pub line_width_ratio: Option<f64>,
    pub center_dot_mm: Option<f64>,
    pub number_size_ratio: Option<f64>,
    pub number_bold: Option<bool>,
    pub number_font: Option<String>,
    pub number_outline_mm: Option<f64>,
    pub auto_leg_gap_mm: Option<f64>,
    pub scale_sizes: Option<ScaleSizes>,
    pub blend: Option<Blend>,
    /// The purple as cyan, magenta, yellow and black.
    pub purple_cmyk: Option<[f64; 4]>,
    /// Remove the purple, so that Purple Pen's own stays.
    pub default_purple: bool,
    pub descriptions_purple: Option<bool>,
    pub ocad_overprint: Option<bool>,
    /// Fields to take back to not set, one by one.
    pub unset: Vec<AppearanceField>,
}

/// The fields a list of names stands for.
///
/// # Errors
/// [`EditError::BadAppearanceChoice`] for a name that is no field of the appearance.
pub fn parse_unset(names: &[String]) -> Result<Vec<AppearanceField>, EditError> {
    names
        .iter()
        .map(|n| {
            AppearanceField::parse(n).ok_or_else(|| EditError::BadAppearanceChoice {
                what: "unset",
                value: n.clone(),
            })
        })
        .collect()
}

/// Whether the change gives a value for the field.
fn gives(change: &AppearanceChange, field: AppearanceField) -> bool {
    use AppearanceField as F;
    match field {
        F::CircleSizeRatio => change.circle_size_ratio.is_some(),
        F::LineWidthRatio => change.line_width_ratio.is_some(),
        F::CenterDot => change.center_dot_mm.is_some(),
        F::NumberSizeRatio => change.number_size_ratio.is_some(),
        F::NumberBold => change.number_bold.is_some(),
        F::NumberFont => change.number_font.is_some(),
        F::NumberOutline => change.number_outline_mm.is_some(),
        F::AutoLegGap => change.auto_leg_gap_mm.is_some(),
        F::ScaleSizes => change.scale_sizes.is_some(),
        F::Blend => change.blend.is_some(),
        F::PurpleCmyk => change.purple_cmyk.is_some() || change.default_purple,
        F::DescriptionsPurple => change.descriptions_purple.is_some(),
        F::OcadOverprint => change.ocad_overprint.is_some(),
    }
}

/// The scaling a word names.
///
/// # Errors
/// [`EditError::BadAppearanceChoice`] for a word that is none of `none`, `relative_to_map` and
/// `relative_to_15000`.
pub fn parse_scale_sizes(word: &str) -> Result<ScaleSizes, EditError> {
    ScaleSizes::parse(word).ok_or_else(|| EditError::BadAppearanceChoice {
        what: "scale_sizes",
        value: word.to_owned(),
    })
}

/// The blend a word and a layer number name: `off`, `blend`, or `layer` with the map layer.
///
/// # Errors
/// [`EditError::BadAppearanceChoice`] for another word, [`EditError::BlendNeedsLayer`] for `layer` without a
/// number and [`EditError::LayerNeedsBlend`] for a number with any other blend or none.
pub fn parse_blend(word: Option<&str>, layer: Option<i32>) -> Result<Option<Blend>, EditError> {
    match (word, layer) {
        (None, None) => Ok(None),
        (None, Some(_)) | (Some("off" | "blend"), Some(_)) => Err(EditError::LayerNeedsBlend),
        (Some("off"), None) => Ok(Some(Blend::Off)),
        (Some("blend"), None) => Ok(Some(Blend::Blend)),
        (Some("layer"), Some(map_layer)) => Ok(Some(Blend::Layer { map_layer })),
        (Some("layer"), None) => Err(EditError::BlendNeedsLayer),
        (Some(other), _) => Err(EditError::BadAppearanceChoice {
            what: "blend",
            value: other.to_owned(),
        }),
    }
}

/// Sets the given values of the appearance of the event and leaves the others as they are, so an absent value
/// stays absent (ADR 0136). One value out of range refuses the whole change.
///
/// # Errors
/// [`EditError::NothingToChange`] when no value is given, [`EditError::PurpleBothWays`] for a purple with the
/// default purple, and [`EditError::BadAppearance`] for a value outside its range.
pub fn set_appearance(event: &mut Event, change: &AppearanceChange) -> Result<(), EditError> {
    if *change == AppearanceChange::default() {
        return Err(EditError::NothingToChange);
    }
    if change.purple_cmyk.is_some() && change.default_purple {
        return Err(EditError::PurpleBothWays);
    }
    if let Some(field) = change.unset.iter().find(|f| gives(change, **f)) {
        return Err(EditError::UnsetAndSet { what: field.name() });
    }
    apply(event, |e| {
        let mut a = e.appearance.take().unwrap_or_default();
        a.circle_size_ratio = change.circle_size_ratio.or(a.circle_size_ratio);
        a.line_width_ratio = change.line_width_ratio.or(a.line_width_ratio);
        a.center_dot_mm = change.center_dot_mm.or(a.center_dot_mm);
        a.number_size_ratio = change.number_size_ratio.or(a.number_size_ratio);
        a.number_bold = change.number_bold.or(a.number_bold);
        a.number_font = change.number_font.clone().or(a.number_font);
        a.number_outline_mm = change.number_outline_mm.or(a.number_outline_mm);
        a.auto_leg_gap_mm = change.auto_leg_gap_mm.or(a.auto_leg_gap_mm);
        a.scale_sizes = change.scale_sizes.or(a.scale_sizes);
        a.blend = change.blend.or(a.blend);
        a.purple_cmyk = if change.default_purple {
            None
        } else {
            change.purple_cmyk.or(a.purple_cmyk)
        };
        a.descriptions_purple = change.descriptions_purple.or(a.descriptions_purple);
        a.ocad_overprint = change.ocad_overprint.or(a.ocad_overprint);
        for field in &change.unset {
            a.set_text(*field, None);
        }
        a.check().map_err(EditError::BadAppearance)?;
        e.appearance = (!a.is_empty()).then_some(a);
        Ok(())
    })
}

/// Removes the appearance of the event. A value that the linked Purple Pen file holds stays in the file
/// (ADR 0136).
pub fn clear_appearance(event: &mut Event) {
    event.appearance = None;
}

/// Removes the punch card of the event.
pub fn clear_punch_card(event: &mut Event) {
    event.punch_card = None;
}

/// Sets, clears or leaves the own text and the two text lines of a control on the description sheet.
///
/// # Errors
/// [`EditError::NothingToChange`] when `change` changes nothing, [`EditError::BadSheetText`] for a text over
/// 200 characters or with a control character, and [`EditError::NotFound`] for an unknown control.
pub fn set_control_text(
    event: &mut Event,
    code: &ControlCode,
    change: &SheetPatch,
) -> Result<(), EditError> {
    apply(event, |e| {
        let control = control_mut(e, code)?;
        if control.kind == ControlKind::MapIssue {
            return Err(EditError::MapIssueHasNoText {
                code: code.0.clone(),
            });
        }
        control.sheet = patched_sheet(&control.sheet, change)?;
        Ok(())
    })
}

/// Like [`set_control_text`], for a start or a finish. Any other special object refuses with
/// [`EditError::NoDescription`].
pub fn set_special_text_lines(
    event: &mut Event,
    id: &str,
    change: &SheetPatch,
) -> Result<(), EditError> {
    apply(event, |e| {
        let special = e
            .specials
            .iter_mut()
            .find(|s| s.id() == id)
            .ok_or_else(|| not_found("special object", id))?;
        match special {
            SpecialObject::Start { sheet, .. } | SpecialObject::Finish { sheet, .. } => {
                *sheet = patched_sheet(sheet, change)?;
                Ok(())
            }
            _ => Err(EditError::NoDescription { id: id.to_owned() }),
        }
    })
}

/// A change of the description standard and language of an event. `None` leaves a field as it is,
/// `Some(None)` clears it and `Some(Some(v))` sets it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DescriptionChange {
    pub standard: Option<Option<DescriptionStandard>>,
    pub language: Option<Option<String>>,
}

/// Sets or clears the description standard and language of the event.
///
/// # Errors
/// [`EditError::NothingToChange`] when no field is given and [`EditError::BadDescriptionSetting`] for a
/// language that is no code word.
pub fn set_description_settings(
    event: &mut Event,
    change: &DescriptionChange,
) -> Result<(), EditError> {
    if change.standard.is_none() && change.language.is_none() {
        return Err(EditError::NothingToChange);
    }
    apply(event, |e| {
        let mut settings = e.descriptions.take().unwrap_or_default();
        if let Some(standard) = change.standard {
            settings.standard = standard;
        }
        if let Some(language) = &change.language {
            if let Some(value) = language
                && !is_code_word(value)
            {
                return Err(EditError::BadDescriptionSetting {
                    what: "description language",
                    value: value.clone(),
                });
            }
            settings.language.clone_from(language);
        }
        e.descriptions = keep_settings(settings);
        Ok(())
    })
}

fn keep_settings(settings: DescriptionSettings) -> Option<DescriptionSettings> {
    (settings != DescriptionSettings::default()).then_some(settings)
}

/// Adds or replaces the custom text of a symbol in one language (and plural, gender and case) and sets
/// whether the symbol key shows it. A text is replaced when entry and stored text agree in language, plural,
/// gender and cases.
///
/// # Errors
/// [`EditError::NothingToChange`] when neither `entry` nor `show_key` is given,
/// [`EditError::BadDescriptionSetting`] for an unknown symbol number or a word that is no code word, and
/// [`EditError::BadSheetText`] for a text that is empty, too long or has a control character.
pub fn set_symbol_text(
    event: &mut Event,
    symbol: &str,
    entry: Option<SymbolTextEntry>,
    show_key: Option<bool>,
) -> Result<(), EditError> {
    if entry.is_none() && show_key.is_none() {
        return Err(EditError::NothingToChange);
    }
    let bad = |what, value: &str| EditError::BadDescriptionSetting {
        what,
        value: value.to_owned(),
    };
    apply(event, |e| {
        if !is_symbol_id(symbol) || !known_symbol(symbol) {
            return Err(bad("symbol number", symbol));
        }
        if let Some(entry) = &entry {
            check_sheet_text(&entry.text).map_err(|reason| EditError::BadSheetText {
                what: "symbol text",
                reason,
            })?;
            if !is_code_word(&entry.lang) {
                return Err(bad("symbol text language", &entry.lang));
            }
            for (what, value) in [
                ("symbol text gender", &entry.gender),
                ("symbol text case", &entry.case),
                ("symbol text modified case", &entry.modified_case),
            ] {
                if !value.is_empty() && !is_code_word(value) {
                    return Err(bad(what, value));
                }
            }
        }
        let settings = e.descriptions.get_or_insert_with(Default::default);
        let at = match settings.symbols.iter().position(|s| s.symbol == symbol) {
            Some(at) => at,
            None => {
                settings.symbols.push(CustomSymbolText {
                    symbol: symbol.to_owned(),
                    show_key: false,
                    texts: Vec::new(),
                });
                settings.symbols.len() - 1
            }
        };
        let target = &mut settings.symbols[at];
        if let Some(show) = show_key {
            target.show_key = show;
        }
        if let Some(entry) = entry {
            let same = |t: &SymbolTextEntry| {
                (&t.lang, t.plural, &t.gender, &t.case, &t.modified_case)
                    == (
                        &entry.lang,
                        entry.plural,
                        &entry.gender,
                        &entry.case,
                        &entry.modified_case,
                    )
            };
            match target.texts.iter_mut().find(|t| same(t)) {
                Some(old) => *old = entry,
                None => target.texts.push(entry),
            }
        }
        Ok(())
    })
}

/// Removes the custom text of a symbol in one language, or the whole custom text of the symbol without
/// `lang`. The symbol goes when no text is left, and the settings when nothing is left in them.
///
/// # Errors
/// [`EditError::NoSymbolText`] when there is nothing to remove.
pub fn remove_symbol_text(
    event: &mut Event,
    symbol: &str,
    lang: Option<&str>,
) -> Result<(), EditError> {
    let none = || EditError::NoSymbolText {
        symbol: symbol.to_owned(),
    };
    apply(event, |e| {
        let settings = e.descriptions.as_mut().ok_or_else(none)?;
        let at = settings
            .symbols
            .iter()
            .position(|s| s.symbol == symbol)
            .ok_or_else(none)?;
        match lang {
            None => {
                settings.symbols.remove(at);
            }
            Some(lang) => {
                let target = &mut settings.symbols[at];
                let before = target.texts.len();
                target.texts.retain(|t| t.lang != lang);
                if target.texts.len() == before {
                    return Err(none());
                }
                if target.texts.is_empty() {
                    settings.symbols.remove(at);
                }
            }
        }
        if let Some(settings) = e.descriptions.take() {
            e.descriptions = keep_settings(settings);
        }
        Ok(())
    })
}

/// Removes the one custom text of a symbol that has the language, plural, gender and cases of `form` (its
/// text is not compared). The symbol goes when no text is left, and the settings when nothing is left in them.
///
/// # Errors
/// [`EditError::NoSymbolText`] when no text has that form.
pub fn remove_symbol_entry(
    event: &mut Event,
    symbol: &str,
    form: &SymbolTextEntry,
) -> Result<(), EditError> {
    let none = || EditError::NoSymbolText {
        symbol: symbol.to_owned(),
    };
    apply(event, |e| {
        let settings = e.descriptions.as_mut().ok_or_else(none)?;
        let at = settings
            .symbols
            .iter()
            .position(|s| s.symbol == symbol)
            .ok_or_else(none)?;
        let target = &mut settings.symbols[at];
        let same = |t: &SymbolTextEntry| {
            (&t.lang, t.plural, &t.gender, &t.case, &t.modified_case)
                == (
                    &form.lang,
                    form.plural,
                    &form.gender,
                    &form.case,
                    &form.modified_case,
                )
        };
        let before = target.texts.len();
        target.texts.retain(|t| !same(t));
        if target.texts.len() == before {
            return Err(none());
        }
        if target.texts.is_empty() {
            settings.symbols.remove(at);
        }
        if let Some(settings) = e.descriptions.take() {
            e.descriptions = keep_settings(settings);
        }
        Ok(())
    })
}

/// Whether one of the standards of Purple Pen defines the symbol.
fn known_symbol(symbol: &str) -> bool {
    use freemapper_course::description_symbols::{Standard, exists};
    [Standard::Iof2004, Standard::Iof2018]
        .into_iter()
        .any(|standard| exists(symbol, standard))
}

/// Sets, clears or leaves the two text lines of the control at `index` (from 0) in an individual course. The
/// own text belongs to the control, so a `text` in `change` is refused with [`EditError::VisitHasNoOwnText`].
pub fn set_visit_text(
    event: &mut Event,
    name: &str,
    index: usize,
    change: &SheetPatch,
) -> Result<(), EditError> {
    apply(event, |e| {
        if change.text.is_some() {
            return Err(EditError::VisitHasNoOwnText);
        }
        let course = course_mut(e, name)?;
        let course_name = course.name.clone();
        let cc = individual_mut(course)?
            .get_mut(index)
            .ok_or(EditError::BadIndex {
                course: course_name,
                index,
            })?;
        let old = SheetText {
            text: None,
            before: cc.sheet_before.clone(),
            after: cc.sheet_after.clone(),
        };
        let new = patched_sheet(&old, change)?;
        cc.sheet_before = new.before;
        cc.sheet_after = new.after;
        Ok(())
    })
}

/// Sets or clears the default number placement of a control.
pub fn set_central_number(
    event: &mut Event,
    code: &ControlCode,
    number: Option<NumberPlacement>,
) -> Result<(), EditError> {
    apply(event, |e| {
        control_mut(e, code)?.number = number;
        Ok(())
    })
}

/// Adds a special object. Its id must be new and all its points must lie on the map.
pub fn add_special(
    event: &mut Event,
    extent: Option<(MapPoint, MapPoint)>,
    special: SpecialObject,
) -> Result<(), EditError> {
    apply(event, |e| {
        if e.specials.iter().any(|s| s.id() == special.id()) {
            return Err(EditError::IdTaken(special.id().to_owned()));
        }
        for p in special.points() {
            check_inside(&extent, p)?;
        }
        e.specials.push(special);
        Ok(())
    })
}

/// Largest image file an edit takes, in bytes (6 MiB; its base64 text stays under the 8 MiB of the model).
pub const MAX_IMAGE_BYTES: usize = 6 * 1024 * 1024;

/// The format name and the base64 text of the image `bytes`; the format comes from the magic bytes.
/// Neither error holds the data.
pub fn image_from_bytes(bytes: &[u8]) -> Result<(&'static str, String), EditError> {
    if bytes.len() > MAX_IMAGE_BYTES {
        return Err(EditError::ImageTooLarge { bytes: bytes.len() });
    }
    let format = freemapper_courseplan_model::base64::looks_like_image(bytes)
        .ok_or(EditError::ImageFormat)?;
    Ok((format, freemapper_courseplan_model::base64::encode(bytes)))
}

/// [`image_from_bytes`] for a file on disk. A file that cannot be read is reported as an image
/// that is none, because the caller names the path itself.
pub fn image_from_file(path: &std::path::Path) -> Result<(&'static str, String), EditError> {
    let size = std::fs::metadata(path)
        .map_err(|_| EditError::ImageFormat)?
        .len();
    if size > MAX_IMAGE_BYTES as u64 {
        return Err(EditError::ImageTooLarge {
            bytes: usize::try_from(size).unwrap_or(usize::MAX),
        });
    }
    image_from_bytes(&std::fs::read(path).map_err(|_| EditError::ImageFormat)?)
}

/// The next free id `<prefix><n>` among the special objects, counting from 1.
pub fn next_special_id(event: &Event, prefix: &str) -> String {
    (1..)
        .map(|n| format!("{prefix}{n}"))
        .find(|id| !event.specials.iter().any(|s| s.id() == id))
        .expect("an unused number exists")
}

/// Fields of a text special object that [`set_text_style`] changes; `None` and `false` leave a field.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TextStylePatch {
    pub font: Option<String>,
    pub bold: Option<bool>,
    pub italic: Option<bool>,
    pub auto_size: Option<bool>,
    pub box_width_mm: Option<f64>,
    pub box_height_mm: Option<f64>,
    /// Removes the box (width and height).
    pub no_box: bool,
    pub color: Option<freemapper_courseplan_model::SpecialColor>,
    /// Back to the colour Purple Pen picks.
    pub no_color: bool,
}

/// Fields of a line special object that [`set_line_appearance`] changes.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LineAppearancePatch {
    pub kind: Option<freemapper_courseplan_model::LineKind>,
    pub color: Option<freemapper_courseplan_model::SpecialColor>,
    pub width_mm: Option<f64>,
    pub gap_mm: Option<f64>,
    pub dash_mm: Option<f64>,
    /// The radius of the rounded corners of a rectangle, in mm (0 to 50).
    pub corner_radius_mm: Option<f64>,
    /// Removes the look of its own.
    pub no_appearance: bool,
}

fn special_mut<'a>(event: &'a mut Event, id: &str) -> Result<&'a mut SpecialObject, EditError> {
    event
        .specials
        .iter_mut()
        .find(|s| s.id() == id)
        .ok_or_else(|| not_found("special object", id))
}

/// Changes the look of a text special object; given fields only. The rules of the model apply (a box
/// needs width and height); a refused change leaves the event as it was.
pub fn set_text_style(event: &mut Event, id: &str, patch: TextStylePatch) -> Result<(), EditError> {
    apply(event, |e| {
        let special = special_mut(e, id)?;
        let kind = special.kind_name();
        let SpecialObject::Text { style, .. } = special else {
            return Err(EditError::WrongKind {
                id: id.to_owned(),
                kind,
                expected: "text",
            });
        };
        let nothing = patch == TextStylePatch::default();
        if nothing {
            return Err(EditError::NothingToChange);
        }
        if let Some(font) = patch.font {
            style.font = Some(font);
        }
        style.bold = patch.bold.unwrap_or(style.bold);
        style.italic = patch.italic.unwrap_or(style.italic);
        style.auto_size = patch.auto_size.unwrap_or(style.auto_size);
        if patch.no_box {
            style.box_width_mm = None;
            style.box_height_mm = None;
        }
        style.box_width_mm = patch.box_width_mm.or(style.box_width_mm);
        style.box_height_mm = patch.box_height_mm.or(style.box_height_mm);
        if patch.no_color {
            style.color = None;
        }
        style.color = patch.color.or(style.color);
        Ok(())
    })
}

/// Changes the look of a line, rectangle or ellipse special object; given fields only. A line without a look gets Purple
/// Pen's default (single, purple, 0.35 mm) first. A new kind drops the gap and dash it does not
/// have; the rules of the model apply to the rest.
pub fn set_line_appearance(
    event: &mut Event,
    id: &str,
    patch: LineAppearancePatch,
) -> Result<(), EditError> {
    use freemapper_courseplan_model::{LineAppearance, LineKind, SpecialColor};
    apply(event, |e| {
        let special = special_mut(e, id)?;
        let kind = special.kind_name();
        let (appearance, radius) = match special {
            SpecialObject::Line { appearance, .. } | SpecialObject::Ellipse { appearance, .. } => {
                (appearance, None)
            }
            SpecialObject::Rectangle {
                appearance,
                corner_radius_mm,
                ..
            } => (appearance, Some(corner_radius_mm)),
            _ => {
                return Err(EditError::WrongKind {
                    id: id.to_owned(),
                    kind,
                    expected: "line, rectangle or ellipse",
                });
            }
        };
        if patch == LineAppearancePatch::default() {
            return Err(EditError::NothingToChange);
        }
        match (patch.corner_radius_mm, radius) {
            (Some(new), Some(radius)) => *radius = new,
            (Some(_), None) => {
                return Err(EditError::WrongKind {
                    id: id.to_owned(),
                    kind,
                    expected: "rectangle",
                });
            }
            _ => {}
        }
        if patch.no_appearance {
            *appearance = None;
        }
        let touches = patch.kind.is_some()
            || patch.color.is_some()
            || patch.width_mm.is_some()
            || patch.gap_mm.is_some()
            || patch.dash_mm.is_some();
        if !touches {
            return Ok(());
        }
        let mut a = appearance.unwrap_or(LineAppearance {
            kind: LineKind::Single,
            color: SpecialColor::Purple,
            width_mm: 0.35,
            gap_mm: None,
            dash_mm: None,
        });
        if let Some(kind) = patch.kind {
            a.kind = kind;
            if kind == LineKind::Single {
                a.gap_mm = None;
            }
            if kind != LineKind::Dashed {
                a.dash_mm = None;
            }
        }
        a.color = patch.color.unwrap_or(a.color);
        a.width_mm = patch.width_mm.unwrap_or(a.width_mm);
        a.gap_mm = patch.gap_mm.or(a.gap_mm);
        a.dash_mm = patch.dash_mm.or(a.dash_mm);
        *appearance = Some(a);
        Ok(())
    })
}

/// Removes a special object. A start or finish that a course uses stays.
pub fn remove_special(event: &mut Event, id: &str) -> Result<(), EditError> {
    apply(event, |e| {
        if !e.specials.iter().any(|s| s.id() == id) {
            return Err(not_found("special object", id));
        }
        let courses: Vec<String> = e
            .courses
            .iter()
            .filter(|c| c.start == id || c.finish == id)
            .map(|c| c.name.clone())
            .collect();
        if !courses.is_empty() {
            return Err(EditError::InUse {
                id: id.to_owned(),
                courses,
            });
        }
        e.specials.retain(|s| s.id() != id);
        Ok(())
    })
}

/// Where a special object goes in the layer order (ADR 0130).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpecialOrder {
    /// On top of every other special object.
    Front,
    /// Below every other special object.
    Back,
    /// At this 1-based layer position, back to front.
    To(usize),
}

/// The layer position of an ordered special object and the number of layered objects.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OrderAnswer {
    pub position: usize,
    pub count: usize,
}

fn has_layer(s: &SpecialObject) -> bool {
    !matches!(
        s,
        SpecialObject::Start { .. } | SpecialObject::Finish { .. }
    )
}

/// Moves a special object in the layer order. The layer order is the list order of the special objects, back
/// to front; start and finish have no layer and keep their slots in the list.
pub fn order_special(
    event: &mut Event,
    id: &str,
    order: SpecialOrder,
) -> Result<OrderAnswer, EditError> {
    apply(event, |e| {
        let index = e
            .specials
            .iter()
            .position(|s| s.id() == id)
            .ok_or_else(|| not_found("special object", id))?;
        if !has_layer(&e.specials[index]) {
            return Err(EditError::NoLayer(id.to_owned()));
        }
        let slots: Vec<usize> = (0..e.specials.len())
            .filter(|&i| has_layer(&e.specials[i]))
            .collect();
        let count = slots.len();
        let target = match order {
            SpecialOrder::Front => count,
            SpecialOrder::Back => 1,
            SpecialOrder::To(n) if (1..=count).contains(&n) => n,
            SpecialOrder::To(to) => return Err(EditError::OrderOutOfRange { to, count }),
        };
        let mut layered: Vec<SpecialObject> =
            slots.iter().map(|&i| e.specials[i].clone()).collect();
        let from = slots.iter().position(|&i| i == index).unwrap_or(0);
        let moved = layered.remove(from);
        layered.insert(target - 1, moved);
        for (slot, s) in slots.into_iter().zip(layered) {
            e.specials[slot] = s;
        }
        Ok(OrderAnswer {
            position: target,
            count,
        })
    })
}

fn check_selection(ids: &[String]) -> Result<(), EditError> {
    let mut seen = std::collections::HashSet::new();
    if ids.is_empty() || !ids.iter().all(|i| seen.insert(i.as_str())) {
        return Err(EditError::BadSelection);
    }
    Ok(())
}

/// Moves several special objects by the same distance, all or nothing.
pub fn move_specials(
    event: &mut Event,
    extent: Option<(MapPoint, MapPoint)>,
    ids: &[String],
    dx: f64,
    dy: f64,
) -> Result<(), EditError> {
    check_selection(ids)?;
    let mut work = event.clone();
    for id in ids {
        move_special(&mut work, extent.clone(), id, dx, dy)?;
    }
    *event = work;
    Ok(())
}

/// Removes several special objects, all or nothing.
pub fn remove_specials(event: &mut Event, ids: &[String]) -> Result<(), EditError> {
    check_selection(ids)?;
    let mut work = event.clone();
    for id in ids {
        remove_special(&mut work, id)?;
    }
    *event = work;
    Ok(())
}

/// Sets the courses a special object belongs to; an empty list means all courses. Start and
/// finish have no course list. Unknown and repeated course names make the event inconsistent.
pub fn set_special_courses(
    event: &mut Event,
    id: &str,
    courses: Vec<String>,
) -> Result<(), EditError> {
    apply(event, |e| {
        let special = e
            .specials
            .iter_mut()
            .find(|s| s.id() == id)
            .ok_or_else(|| not_found("special object", id))?;
        let list = special_courses_mut(special)
            .ok_or_else(|| EditError::StartOrFinishHasNoCourses(id.to_owned()))?;
        *list = courses;
        Ok(())
    })
}

/// Applies `map` to every point of the special object `id`. All new points are rounded to 0.001 mm
/// and checked against the map; `extra` carries what is not a point (ADR 0116). Nothing changes when
/// any point or value is refused.
fn transform_special(
    event: &mut Event,
    extent: &Option<(MapPoint, MapPoint)>,
    id: &str,
    map: impl Fn(&MapPoint) -> MapPoint,
    extra: Extra,
) -> Result<(), EditError> {
    apply(event, |e| {
        let special = e
            .specials
            .iter_mut()
            .find(|s| s.id() == id)
            .ok_or_else(|| not_found("special object", id))?;
        // Check before rounding: `round_mm` multiplies by 1000 and would overflow to infinity.
        let mut new: Vec<MapPoint> = Vec::new();
        for p in special.points() {
            let q = map(p);
            check_inside(extent, &q)?;
            new.push(MapPoint {
                x: round_mm(q.x),
                y: round_mm(q.y),
            });
        }
        for p in &new {
            check_inside(extent, p)?;
        }
        for (slot, p) in special.points_mut().into_iter().zip(new) {
            *slot = p;
        }
        apply_extra(special, extra)?;
        Ok(())
    })
}

/// What a rotation or stretch changes besides the points.
#[derive(Clone, Copy)]
pub(crate) enum Extra {
    None,
    Rotate(f64),
    Stretch(f64, f64),
}

fn round_to(value: f64, per_unit: f64) -> f64 {
    (value * per_unit).round() / per_unit
}

pub(crate) fn apply_extra(special: &mut SpecialObject, extra: Extra) -> Result<(), EditError> {
    match (extra, special) {
        (
            Extra::Rotate(degrees),
            SpecialObject::OptionalCrossing {
                orientation_deg, ..
            },
        ) => {
            *orientation_deg = round_to((*orientation_deg + degrees).rem_euclid(360.0), 1000.0);
        }
        (Extra::Stretch(fx, _), SpecialObject::OptionalCrossing { stretch, .. }) => {
            *stretch = Some(round_to(stretch.unwrap_or(1.0) * fx, 1000.0));
        }
        (Extra::Stretch(fx, fy), SpecialObject::Text { size_mm, style, .. }) => {
            let size = round_to(*size_mm * (fx * fy).sqrt(), 100.0);
            if !freemapper_courseplan_model::TEXT_SIZE_MM.contains(&size) {
                return Err(EditError::BadTransform(TransformError::TextSizeOutOfRange));
            }
            *size_mm = size;
            style.box_width_mm = style.box_width_mm.map(|w| round_to(w * fx, 100.0));
            style.box_height_mm = style.box_height_mm.map(|h| round_to(h * fy, 100.0));
        }
        _ => {}
    }
    Ok(())
}

fn all_finite(values: &[f64]) -> Result<(), EditError> {
    if values.iter().all(|v| v.is_finite()) {
        Ok(())
    } else {
        Err(EditError::BadTransform(TransformError::NotFinite))
    }
}

/// The pivot of a rotation or stretch: the given one (which must lie on the map) or the centre of
/// the bounding box, which a single point does not have.
fn pivot_of(
    event: &Event,
    extent: &Option<(MapPoint, MapPoint)>,
    id: &str,
    pivot: Option<MapPoint>,
) -> Result<MapPoint, EditError> {
    let special = event
        .specials
        .iter()
        .find(|s| s.id() == id)
        .ok_or_else(|| not_found("special object", id))?;
    match pivot {
        Some(p) => {
            all_finite(&[p.x, p.y])?;
            check_inside(extent, &p)?;
            Ok(p)
        }
        None => {
            let points = special.points();
            let spread = points
                .iter()
                .any(|p| p.x != points[0].x || p.y != points[0].y);
            match bbox_centre(&points) {
                Some(c) if spread => Ok(c),
                _ => Err(EditError::NoExtent { id: id.to_owned() }),
            }
        }
    }
}

/// An image, a descriptions box, a rectangle and an ellipse are axis-aligned boxes between two corners
/// (ADR 0116, 0133).
fn refuse_rotation_of_boxes(event: &Event, id: &str) -> Result<(), EditError> {
    match event.specials.iter().find(|s| s.id() == id) {
        Some(s) if is_axis_aligned_box(s) => Err(EditError::NotRotatable {
            id: id.to_owned(),
            kind: s.kind_name(),
        }),
        _ => Ok(()),
    }
}

/// A special object that is a box between two corners and cannot turn.
pub(crate) fn is_axis_aligned_box(s: &SpecialObject) -> bool {
    matches!(
        s,
        SpecialObject::Image { .. }
            | SpecialObject::Descriptions { .. }
            | SpecialObject::Rectangle { .. }
            | SpecialObject::Ellipse { .. }
    )
}

/// A registration mark has no extent; a descriptions box on one line has no height to scale.
fn refuse_stretch_of_marks(event: &Event, id: &str, fy: f64) -> Result<(), EditError> {
    match event.specials.iter().find(|s| s.id() == id) {
        Some(s @ SpecialObject::RegistrationMark { .. }) => Err(EditError::NotStretchable {
            id: id.to_owned(),
            kind: s.kind_name(),
        }),
        Some(SpecialObject::Descriptions { from, to, .. }) if from.y == to.y && fy != 1.0 => {
            Err(EditError::FlatBox { id: id.to_owned() })
        }
        _ => Ok(()),
    }
}

/// Moves every point of a special object by `(dx, dy)` map millimetres (y down). A result outside
/// the map is refused and the event stays as it was.
pub fn move_special(
    event: &mut Event,
    extent: Option<(MapPoint, MapPoint)>,
    id: &str,
    dx: f64,
    dy: f64,
) -> Result<(), EditError> {
    all_finite(&[dx, dy])?;
    transform_special(
        event,
        &extent,
        id,
        |p| MapPoint {
            x: p.x + dx,
            y: p.y + dy,
        },
        Extra::None,
    )
}

/// Rotates a special object by `degrees` clockwise on the paper about `pivot`, or about the centre
/// of its bounding box. A text moves its corner only; its lettering stays horizontal.
pub fn rotate_special(
    event: &mut Event,
    extent: Option<(MapPoint, MapPoint)>,
    id: &str,
    degrees: f64,
    pivot: Option<MapPoint>,
) -> Result<(), EditError> {
    all_finite(&[degrees])?;
    if !ANGLE_RANGE.contains(&degrees) {
        return Err(EditError::BadTransform(TransformError::AngleOutOfRange));
    }
    refuse_rotation_of_boxes(event, id)?;
    let pivot = pivot_of(event, &extent, id, pivot)?;
    transform_special(
        event,
        &extent,
        id,
        |p| rotate_point(p.clone(), pivot.clone(), degrees),
        Extra::Rotate(degrees),
    )
}

/// Stretches a special object by `fx` and `fy` about `pivot`, or about the centre of its bounding
/// box. A text gets the font height times the square root of `fx * fy`.
pub fn stretch_special(
    event: &mut Event,
    extent: Option<(MapPoint, MapPoint)>,
    id: &str,
    fx: f64,
    fy: f64,
    pivot: Option<MapPoint>,
) -> Result<(), EditError> {
    all_finite(&[fx, fy])?;
    if !FACTOR_RANGE.contains(&fx) || !FACTOR_RANGE.contains(&fy) {
        return Err(EditError::BadTransform(TransformError::FactorOutOfRange));
    }
    if fx == 1.0 && fy == 1.0 {
        return Err(EditError::BadTransform(TransformError::NoChange));
    }
    refuse_stretch_of_marks(event, id, fy)?;
    let pivot = pivot_of(event, &extent, id, pivot)?;
    transform_special(
        event,
        &extent,
        id,
        |p| scale_point(p.clone(), pivot.clone(), fx, fy),
        Extra::Stretch(fx, fy),
    )
}

/// The font height of a new text special object when the caller gives none, in millimetres.
pub const DEFAULT_TEXT_SIZE_MM: f64 = 3.0;

/// Changes the text, the font height or both of a text special object. The size is rounded to
/// 0.01 mm; the text and size rules of the model apply, and a refused change leaves the event as it was.
pub fn set_special_text(
    event: &mut Event,
    id: &str,
    text: Option<String>,
    size_mm: Option<f64>,
) -> Result<(), EditError> {
    apply(event, |e| {
        let special = e
            .specials
            .iter_mut()
            .find(|s| s.id() == id)
            .ok_or_else(|| not_found("special object", id))?;
        let SpecialObject::Text {
            text: old_text,
            size_mm: old_size,
            ..
        } = special
        else {
            return Err(EditError::NotAText { id: id.to_owned() });
        };
        if text.is_none() && size_mm.is_none() {
            return Err(EditError::NothingToChange);
        }
        if let Some(text) = text {
            *old_text = text;
        }
        if let Some(size) = size_mm {
            *old_size = (size * 100.0).round() / 100.0;
        }
        Ok(())
    })
}

/// Adds an individual course.
pub fn add_course(event: &mut Event, course: Course) -> Result<(), EditError> {
    apply(event, |e| {
        if !matches!(course.kind, CourseKind::Individual { .. }) {
            return Err(EditError::NotSupported {
                course: course.name,
            });
        }
        check_issue_places(e, &course, &[])?;
        e.courses.push(course);
        Ok(())
    })
}

/// Removes a course of any kind and its name from the course lists of special objects. A special
/// object that would be left with an empty list (meaning all courses) stays and refuses the removal.
pub fn remove_course(event: &mut Event, name: &str) -> Result<(), EditError> {
    apply(event, |e| {
        course_mut(e, name)?;
        let widened: Vec<String> = e
            .specials
            .iter()
            .filter(|s| !s.courses().is_empty() && s.courses().iter().all(|c| c == name))
            .map(|s| s.id().to_owned())
            .collect();
        if !widened.is_empty() {
            return Err(EditError::SpecialWouldCoverAllCourses {
                course: name.to_owned(),
                specials: widened,
            });
        }
        for special in &mut e.specials {
            if let Some(list) = special_courses_mut(special) {
                list.retain(|c| c != name);
            }
        }
        e.courses.retain(|c| c.name != name);
        Ok(())
    })
}

/// Replaces the sequence of an individual course. The n-th visit of a code in the new sequence keeps
/// the number of the n-th visit of that code in the old sequence, and its bends and `taped` flag
/// only while its leg runs to the same next stop as before (ruling R12); new visits start empty.
/// The leg from the start keeps its bends only while the first stop stays. Returns the legs that
/// lost bends or the taped flag. Accepted findings on legs follow the legs between the same two
/// stops; those whose leg is gone are dropped and returned.
pub fn set_course_controls(
    event: &mut Event,
    name: &str,
    codes: &[ControlCode],
) -> Result<StopsEdit, EditError> {
    apply(event, |e| {
        let known: Vec<ControlCode> = e.controls.iter().map(|c| c.code.clone()).collect();
        individual_mut(course_mut(e, name)?)?;
        if let Some(unknown) = codes.iter().find(|code| !known.contains(code)) {
            return Err(not_found("control", unknown.0.clone()));
        }
        let old_ids = stop_ids(course_mut(e, name)?);
        let controls = individual_mut(course_mut(e, name)?)?;
        let old = std::mem::take(controls);
        let old_first = old.first().map(|c| c.code.clone());
        let mut old_next = Vec::with_capacity(codes.len());
        let mut seen: std::collections::HashMap<&ControlCode, usize> = Default::default();
        for code in codes {
            let n = seen.entry(code).or_insert(0);
            let previous = old
                .iter()
                .enumerate()
                .filter(|(_, c)| &c.code == code)
                .nth(*n);
            *n += 1;
            old_next.push(previous.and_then(|(k, _)| old.get(k + 1).map(|c| c.code.clone())));
            controls.push(
                previous
                    .map(|(_, c)| c.clone())
                    .unwrap_or_else(|| CourseControl {
                        exchange: false,
                        flip: false,
                        circle_gaps: Vec::new(),
                        leg_gaps: Vec::new(),
                        code: code.clone(),
                        number: None,
                        bends: vec![],
                        taped: false,
                        flag_part: None,
                        sheet_after: None,
                        sheet_before: None,
                    }),
            );
        }
        let before: Vec<ControlCode> = old.iter().map(|c| c.code.clone()).collect();
        let course = course_mut(e, name)?.clone();
        check_issue_places(e, &course, &before)?;
        let course = course_mut(e, name)?;
        let cleared = clear_changed_legs(course, old_first, &old_next);
        let new_ids = stop_ids(course);
        let dropped = remap_accepted_legs(e, name, &old_ids, &new_ids);
        Ok(StopsEdit { cleared, dropped })
    })
}

/// A map exchange or map issue point that [`add_passage`] made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddedPassage {
    /// The code of the new control (`XCHG1`, `ISSUE1`, ...).
    pub code: ControlCode,
    /// The leg the point split had gaps, and they were dropped: a gap is a distance along one leg.
    pub gaps_dropped: bool,
}

/// The position of the stop at `index` of an individual course: 0 is the start, `k` the control `k - 1`,
/// the last one the finish.
fn stop_point(event: &Event, course: &Course, index: usize) -> Option<MapPoint> {
    let CourseKind::Individual { controls } = &course.kind else {
        return None;
    };
    let special = |id: &str| {
        event
            .specials
            .iter()
            .find(|s| s.id() == id)
            .and_then(|s| match s {
                SpecialObject::Start { map_mm, .. } | SpecialObject::Finish { map_mm, .. } => {
                    Some(map_mm.clone())
                }
                _ => None,
            })
    };
    match index {
        0 => special(&course.start),
        i if i == controls.len() + 1 => special(&course.finish),
        i => {
            let code = &controls.get(i - 1)?.code;
            event
                .controls
                .iter()
                .find(|c| &c.code == code)
                .map(|c| c.map_mm.clone())
        }
    }
}

/// The squared distance of `p` from the segment `a` to `b`.
fn segment_distance_sq(p: &MapPoint, a: &MapPoint, b: &MapPoint) -> f64 {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let len_sq = dx * dx + dy * dy;
    let t = if len_sq == 0.0 {
        0.0
    } else {
        (((p.x - a.x) * dx + (p.y - a.y) * dy) / len_sq).clamp(0.0, 1.0)
    };
    let (qx, qy) = (a.x + t * dx, a.y + t * dy);
    (p.x - qx).powi(2) + (p.y - qy).powi(2)
}

/// The lowest free code `<prefix><n>` among control codes and special object ids.
fn next_passage_code(event: &Event, prefix: &str) -> ControlCode {
    let taken = |code: &str| {
        event.controls.iter().any(|c| c.code.0 == code)
            || event.specials.iter().any(|s| s.id() == code)
    };
    let n = (1u32..)
        .find(|n| !taken(&format!("{prefix}{n}")))
        .unwrap_or(1);
    ControlCode(format!("{prefix}{n}"))
}

fn bad_stop_kind(code: &ControlCode) -> EditError {
    EditError::BadStopKind {
        code: code.0.clone(),
    }
}

/// Adds a map exchange or a map issue point (`kind`) to an individual course, on the leg that leaves `leg`,
/// at `at` (ADR 0129). The point becomes a control of its own (`XCHG<n>`, `ISSUE<n>`) and a stop of the
/// course. The bends of the split leg go to the side of the point they lie on, a taped leg stays taped on
/// both sides, and gaps of that leg are dropped. `flip` turns the map at an exchange.
pub fn add_passage(
    event: &mut Event,
    extent: Option<(MapPoint, MapPoint)>,
    name: &str,
    leg: LegStart,
    kind: ControlKind,
    at: MapPoint,
    flip: bool,
) -> Result<AddedPassage, EditError> {
    apply(event, |e| {
        let prefix = match kind {
            ControlKind::MapExchange => "XCHG",
            ControlKind::MapIssue => "ISSUE",
            _ => {
                return Err(EditError::BadStopKind {
                    code: String::new(),
                });
            }
        };
        if flip && kind != ControlKind::MapExchange {
            return Err(EditError::BadStopKind {
                code: String::new(),
            });
        }
        check_inside(&extent, &at)?;
        individual_mut(course_mut(e, name)?)?;
        if kind == ControlKind::MapIssue {
            let course = course_mut(e, name)?.clone();
            if leg != LegStart::Start {
                return Err(EditError::MapIssueNotAtStart {
                    course: course.name,
                });
            }
            refuse_second_issue_point(e, &course)?;
        }
        let code = next_passage_code(e, prefix);
        let index = match leg {
            LegStart::Start => 0,
            LegStart::After(i) => i + 1,
        };
        let course = course_mut(e, name)?;
        let course_name = course.name.clone();
        let count = individual_mut(course)?.len();
        if index > count {
            return Err(EditError::BadIndex {
                course: course_name,
                index: index - 1,
            });
        }
        let old_ids = stop_ids(course_mut(e, name)?);
        let snapshot = course_mut(e, name)?.clone();
        let from = stop_point(e, &snapshot, index);
        let to = stop_point(e, &snapshot, index + 1);
        let course = course_mut(e, name)?;
        let (bends, taped, flag_part, gaps_dropped) = match leg {
            LegStart::Start => (
                std::mem::take(&mut course.start_bends),
                std::mem::take(&mut course.start_taped),
                course.start_flag_part.take(),
                !std::mem::take(&mut course.start_leg_gaps).is_empty(),
            ),
            LegStart::After(i) => {
                let cc = &mut individual_mut(course)?[i];
                (
                    std::mem::take(&mut cc.bends),
                    std::mem::take(&mut cc.taped),
                    cc.flag_part.take(),
                    !std::mem::take(&mut cc.leg_gaps).is_empty(),
                )
            }
        };
        // The point splits the polyline at the segment nearest to it.
        let mut path: Vec<MapPoint> = Vec::new();
        let has_from = from.is_some();
        path.extend(from);
        path.extend(bends.iter().cloned());
        path.extend(to);
        let split = if path.len() < 2 {
            0
        } else {
            let offset = usize::from(has_from);
            let near = (0..path.len() - 1)
                .min_by(|&a, &b| {
                    segment_distance_sq(&at, &path[a], &path[a + 1])
                        .total_cmp(&segment_distance_sq(&at, &path[b], &path[b + 1]))
                })
                .unwrap_or(0);
            // `near` counts segments of the full path; the bends before it stay on the first leg.
            (near + 1).saturating_sub(offset).min(bends.len())
        };
        let (first, second) = bends.split_at(split);
        let part = |kept: Option<FlagPart>, range: std::ops::Range<usize>| {
            kept.filter(|p| range.contains(&usize::from(p.bend)))
                .map(|p| FlagPart {
                    bend: p.bend - u16::try_from(range.start).unwrap_or(0),
                    ..p
                })
        };
        let first_part = part(flag_part, 0..first.len());
        let second_part = part(flag_part, split..bends.len());
        // Purple Pen tapes the leg into a map exchange on its own.
        let into_exchange = kind == ControlKind::MapExchange;
        let mut new = CourseControl::new(code.clone());
        new.flip = flip;
        new.bends = second.to_vec();
        new.taped = taped;
        new.flag_part = second_part;
        let course = course_mut(e, name)?;
        match leg {
            LegStart::Start => {
                course.start_bends = first.to_vec();
                course.start_taped = taped || into_exchange;
                course.start_flag_part = first_part;
            }
            LegStart::After(i) => {
                let cc = &mut individual_mut(course)?[i];
                cc.bends = first.to_vec();
                cc.taped = taped || into_exchange;
                cc.flag_part = first_part.filter(|_| !into_exchange);
            }
        }
        individual_mut(course)?.insert(index, new);
        e.controls.push(Control {
            issue_at: Default::default(),
            ppen_id: None,
            code: code.clone(),
            kind,
            map_mm: at,
            description: ControlDescription::default(),
            number: None,
            sheet: Default::default(),
            punch: None,
        });
        let new_ids = stop_ids(course_mut(e, name)?);
        remap_accepted_legs(e, name, &old_ids, &new_ids);
        Ok(AddedPassage { code, gaps_dropped })
    })
}

/// The codes of the individual course's stops that are map issue points, with their positions.
fn issue_stops(event: &Event, codes: &[ControlCode]) -> Vec<usize> {
    codes
        .iter()
        .enumerate()
        .filter(|(_, code)| {
            event
                .controls
                .iter()
                .any(|c| &c.code == *code && c.kind == ControlKind::MapIssue)
        })
        .map(|(i, _)| i)
        .collect()
}

/// Refuses a change of the sequence of `course` from `before` that puts a map issue point further back than
/// the first stop, or gives the course a second one. Points an older project already has there stay.
fn check_issue_places(
    event: &Event,
    course: &Course,
    before: &[ControlCode],
) -> Result<(), EditError> {
    let CourseKind::Individual { controls } = &course.kind else {
        return Ok(());
    };
    let now: Vec<ControlCode> = controls.iter().map(|c| c.code.clone()).collect();
    let (was, is) = (issue_stops(event, before), issue_stops(event, &now));
    let back = |stops: &[usize]| stops.iter().filter(|&&i| i > 0).count();
    if back(&is) > back(&was) {
        return Err(EditError::MapIssueNotAtStart {
            course: course.name.clone(),
        });
    }
    let lead = usize::from(course.map_issue.is_some());
    if lead + is.len() > 1 && is.len() > was.len() {
        return Err(EditError::MapIssueTwice {
            course: course.name.clone(),
        });
    }
    Ok(())
}

fn refuse_second_issue_point(event: &Event, course: &Course) -> Result<(), EditError> {
    let has_stop = match &course.kind {
        CourseKind::Individual { controls } => {
            let codes: Vec<ControlCode> = controls.iter().map(|c| c.code.clone()).collect();
            !issue_stops(event, &codes).is_empty()
        }
        _ => false,
    };
    if course.map_issue.is_some() || has_stop {
        return Err(EditError::MapIssueTwice {
            course: course.name.clone(),
        });
    }
    Ok(())
}

/// Puts a map issue point before the start of an individual or score course, as Purple Pen does, at `at`
/// (ADR 0131). The point becomes a control of its own (`ISSUE<n>`); the leg from it to the start is a marked
/// route and no part of the course length.
pub fn add_issue_lead(
    event: &mut Event,
    extent: Option<(MapPoint, MapPoint)>,
    name: &str,
    at: MapPoint,
) -> Result<ControlCode, EditError> {
    apply(event, |e| {
        check_inside(&extent, &at)?;
        let course = course_mut(e, name)?.clone();
        individual_or_score(&course)?;
        refuse_second_issue_point(e, &course)?;
        let code = next_passage_code(e, "ISSUE");
        course_mut(e, name)?.map_issue = Some(IssueLead::new(code.clone()));
        e.controls.push(Control {
            issue_at: Default::default(),
            ppen_id: None,
            code: code.clone(),
            kind: ControlKind::MapIssue,
            map_mm: at,
            description: ControlDescription::default(),
            number: None,
            sheet: Default::default(),
            punch: None,
        });
        Ok(code)
    })
}

/// Removes the map issue point before the start of a course; returns its code. The control goes with it when
/// no course uses it.
pub fn remove_issue_lead(event: &mut Event, name: &str) -> Result<ControlCode, EditError> {
    apply(event, |e| {
        let course = course_mut(e, name)?;
        let lead = course
            .map_issue
            .take()
            .ok_or_else(|| EditError::NoMapIssueBeforeStart {
                course: course.name.clone(),
            })?;
        if !e.courses.iter().any(|c| course_uses(c, &lead.code)) {
            e.controls.retain(|c| c.code != lead.code);
        }
        Ok(lead.code)
    })
}

/// Removes the map exchange or map issue stop at `index` (0-based, into the controls) of an individual
/// course and joins the two legs around it: the bends of both stay, a leg stays taped only when both were,
/// partial flagging and gaps of the two legs are dropped. The control goes with it when no course uses it.
pub fn remove_passage(event: &mut Event, name: &str, index: usize) -> Result<(), EditError> {
    apply(event, |e| {
        let course = course_mut(e, name)?;
        let course_name = course.name.clone();
        let code = individual_mut(course)?
            .get(index)
            .ok_or(EditError::BadIndex {
                course: course_name,
                index,
            })?
            .code
            .clone();
        let passage =
            e.controls.iter().find(|c| c.code == code).is_some_and(|c| {
                matches!(c.kind, ControlKind::MapExchange | ControlKind::MapIssue)
            });
        if !passage {
            return Err(bad_stop_kind(&code));
        }
        let old_ids = stop_ids(course_mut(e, name)?);
        let course = course_mut(e, name)?;
        let removed = individual_mut(course)?.remove(index);
        if index == 0 {
            course.start_bends.extend(removed.bends);
            course.start_taped &= removed.taped;
            course.start_flag_part = None;
            course.start_leg_gaps.clear();
        } else {
            let prev = &mut individual_mut(course)?[index - 1];
            prev.bends.extend(removed.bends);
            prev.taped &= removed.taped;
            prev.flag_part = None;
            prev.leg_gaps.clear();
        }
        let new_ids = stop_ids(course_mut(e, name)?);
        remap_accepted_legs(e, name, &old_ids, &new_ids);
        if !e.courses.iter().any(|c| course_uses(c, &code)) {
            e.controls.retain(|c| c.code != code);
        }
        Ok(())
    })
}

/// Sets or clears the map exchange mark of the stop at `index` (0-based, into the controls) of an
/// individual course. `Some(flip)` makes a normal control a map exchange too, or sets the flip of a map
/// exchange control; `None` clears the mark and the flip. A crossing point or map issue point refuses.
pub fn set_stop_exchange(
    event: &mut Event,
    name: &str,
    index: usize,
    mark: Option<bool>,
) -> Result<(), EditError> {
    apply(event, |e| {
        let course = course_mut(e, name)?;
        let course_name = course.name.clone();
        let code = individual_mut(course)?
            .get(index)
            .ok_or(EditError::BadIndex {
                course: course_name,
                index,
            })?
            .code
            .clone();
        let kind = e
            .controls
            .iter()
            .find(|c| c.code == code)
            .map(|c| c.kind)
            .ok_or_else(|| not_found("control", code.0.clone()))?;
        if !matches!(kind, ControlKind::Control | ControlKind::MapExchange) {
            return Err(bad_stop_kind(&code));
        }
        let cc = &mut individual_mut(course_mut(e, name)?)?[index];
        cc.exchange = mark.is_some() && kind == ControlKind::Control;
        cc.flip = mark == Some(true);
        Ok(())
    })
}

/// Sets the bends and the flagging of one leg of an individual course. Every bend must lie on the
/// map (when its `extent` is known), a leg takes at most [`MAX_BENDS`] bends, and a partial flagging
/// must name one of the bends given here.
pub fn set_leg(
    event: &mut Event,
    extent: Option<(MapPoint, MapPoint)>,
    name: &str,
    leg: LegStart,
    bends: Vec<MapPoint>,
    flagging: Flagging,
) -> Result<(), EditError> {
    apply(event, |e| {
        if bends.len() > MAX_BENDS {
            return Err(EditError::TooManyBends {
                course: name.to_owned(),
                limit: MAX_BENDS,
            });
        }
        for bend in &bends {
            check_inside(&extent, bend)?;
        }
        let (taped, part) = match flagging {
            Flagging::None => (false, None),
            Flagging::All => (true, None),
            Flagging::Part(part) => (false, Some(part)),
        };
        let missing_bend = part
            .map(|p| usize::from(p.bend))
            .filter(|&bend| bend >= bends.len())
            .map(|bend| EditError::FlagBendOutOfRange {
                course: name.to_owned(),
                bend,
                bends: bends.len(),
            });
        let course = course_mut(e, name)?;
        match leg {
            LegStart::Start => {
                individual_mut(course)?;
                if let Some(error) = missing_bend {
                    return Err(error);
                }
                course.start_bends = bends;
                course.start_taped = taped;
                course.start_flag_part = part;
            }
            LegStart::After(index) => {
                let course_name = course.name.clone();
                let cc = individual_mut(course)?
                    .get_mut(index)
                    .ok_or(EditError::BadIndex {
                        course: course_name,
                        index,
                    })?;
                if let Some(error) = missing_bend {
                    return Err(error);
                }
                cc.bends = bends;
                cc.taped = taped;
                cc.flag_part = part;
            }
        }
        Ok(())
    })
}

/// How close a new bend must be to the flagged one to count as the same point: half of the
/// 0.001 mm step in which coordinates are shown, rounded up.
const SAME_BEND_MM: f64 = 0.001;

/// What is taped of one leg of an individual course; [`Flagging::None`] for a leg that does not
/// exist.
pub fn leg_flagging(event: &Event, name: &str, leg: LegStart) -> Flagging {
    let Some(course) = event.courses.iter().find(|c| c.name == name) else {
        return Flagging::None;
    };
    match (leg, &course.kind) {
        (LegStart::Start, CourseKind::Individual { .. }) => course.start_flagging(),
        (LegStart::After(i), CourseKind::Individual { controls }) => controls
            .get(i)
            .map_or(Flagging::None, CourseControl::flagging),
        _ => Flagging::None,
    }
}

/// Sets the bends of one leg without naming a flagging, as [`set_leg`] does with
/// [`Flagging::None`], except that a partial flagging stays when its bend point is still one of
/// the bends. Its index follows the point.
///
/// # Errors
/// As for [`set_leg`].
pub fn set_leg_bends(
    event: &mut Event,
    extent: Option<(MapPoint, MapPoint)>,
    name: &str,
    leg: LegStart,
    bends: Vec<MapPoint>,
) -> Result<(), EditError> {
    let flagging = match leg_flagging(event, name, leg) {
        Flagging::Part(part) => kept_part(event, name, leg, part, &bends),
        Flagging::All | Flagging::None => None,
    }
    .map_or(Flagging::None, Flagging::Part);
    set_leg(event, extent, name, leg, bends, flagging)
}

/// `part` with the index its bend point has among `bends`, or `None` when the point is gone. Of
/// two bends at the point, the one closer to the old index wins.
fn kept_part(
    event: &Event,
    name: &str,
    leg: LegStart,
    part: FlagPart,
    bends: &[MapPoint],
) -> Option<FlagPart> {
    let course = event.courses.iter().find(|c| c.name == name)?;
    let old = match (leg, &course.kind) {
        (LegStart::Start, _) => &course.start_bends,
        (LegStart::After(i), CourseKind::Individual { controls }) => &controls.get(i)?.bends,
        _ => return None,
    };
    let old_index = usize::from(part.bend);
    let point = old.get(old_index)?;
    let (index, _) = bends
        .iter()
        .enumerate()
        .filter(|(_, b)| {
            (b.x - point.x).abs() <= SAME_BEND_MM && (b.y - point.y).abs() <= SAME_BEND_MM
        })
        .min_by_key(|(i, _)| i.abs_diff(old_index))?;
    Some(FlagPart {
        bend: u16::try_from(index).ok()?,
        ..part
    })
}

/// Where circle gaps sit: at a control visit of an individual course (0-based index into its controls), or
/// at its finish.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CircleSite {
    Control(usize),
    Finish,
}

fn bad_gap(course: &str, reason: GapError) -> EditError {
    EditError::BadGap {
        course: course.to_owned(),
        reason,
    }
}

/// The other individual courses that `same_scale` copies circle gaps to: those at the same effective print
/// scale that visit the control of `site`, or end at the same finish.
///
/// # Errors
/// The course is unknown, not an individual course, or `site` does not exist in it.
pub fn same_scale_courses(
    event: &Event,
    map_scale: u32,
    name: &str,
    site: CircleSite,
) -> Result<Vec<String>, EditError> {
    let course = event
        .courses
        .iter()
        .find(|c| c.name == name)
        .ok_or_else(|| not_found("course", name))?;
    let CourseKind::Individual { controls } = &course.kind else {
        return Err(individual_error(course));
    };
    let target = match site {
        CircleSite::Control(index) => Some(
            controls
                .get(index)
                .ok_or(EditError::BadIndex {
                    course: name.to_owned(),
                    index,
                })?
                .code
                .clone(),
        ),
        CircleSite::Finish => None,
    };
    let scale = crate::rules::print_scale_of(course, map_scale);
    Ok(event
        .courses
        .iter()
        .filter(|other| {
            other.name != name && crate::rules::print_scale_of(other, map_scale) == scale
        })
        .filter(|other| match (&other.kind, &target) {
            (CourseKind::Individual { controls }, Some(code)) => {
                controls.iter().any(|c| &c.code == code)
            }
            (CourseKind::Individual { .. }, None) => other.finish == course.finish,
            _ => false,
        })
        .map(|other| other.name.clone())
        .collect())
}

fn individual_error(course: &Course) -> EditError {
    match course.kind {
        CourseKind::Score { .. } => EditError::ScoreCourse {
            course: course.name.clone(),
        },
        _ => EditError::NotSupported {
            course: course.name.clone(),
        },
    }
}

/// Replaces the circle gaps at a control visit or at the finish of an individual course; an empty list clears
/// them. The list is stored in normal form. With `same_scale` the same ranges go to every other individual
/// course at the same print scale that visits the control (every visit) or ends at the finish, because Purple
/// Pen shares circle gaps by control and scale.
pub fn set_circle_gaps(
    event: &mut Event,
    map_scale: u32,
    name: &str,
    site: CircleSite,
    gaps: Vec<CircleGap>,
    same_scale: bool,
) -> Result<(), EditError> {
    apply(event, |e| {
        let gaps = normalise_circle_gaps(&gaps).map_err(|reason| bad_gap(name, reason))?;
        let others = if same_scale {
            same_scale_courses(e, map_scale, name, site)?
        } else {
            Vec::new()
        };
        let code = match site {
            CircleSite::Finish => {
                individual_mut(course_mut(e, name)?)?;
                None
            }
            CircleSite::Control(index) => {
                let course = course_mut(e, name)?;
                let course_name = course.name.clone();
                let code = individual_mut(course)?
                    .get(index)
                    .ok_or(EditError::BadIndex {
                        course: course_name,
                        index,
                    })?
                    .code
                    .clone();
                if e.controls
                    .iter()
                    .any(|c| c.code == code && c.kind.ends_no_leg())
                {
                    return Err(EditError::NoCircleGaps { code: code.0 });
                }
                Some(code)
            }
        };
        let course = course_mut(e, name)?;
        match site {
            CircleSite::Finish => course.finish_circle_gaps = gaps.clone(),
            CircleSite::Control(_) => {
                // Purple Pen shares circle gaps by control and scale, so every visit of the control in
                // this course gets them, or the export would see two lists for one circle.
                if let Some(code) = &code {
                    for cc in individual_mut(course)?
                        .iter_mut()
                        .filter(|c| &c.code == code)
                    {
                        cc.circle_gaps = gaps.clone();
                    }
                }
            }
        }
        for other in others {
            let other = course_mut(e, &other)?;
            match &code {
                None => other.finish_circle_gaps = gaps.clone(),
                Some(code) => {
                    for cc in individual_mut(other)?
                        .iter_mut()
                        .filter(|c| &c.code == code)
                    {
                        cc.circle_gaps = gaps.clone();
                    }
                }
            }
        }
        Ok(())
    })
}

/// Replaces the gaps of one leg of an individual course (distances in map millimetres along the leg from the
/// centre of its first control); an empty list clears them. The list is stored in normal form, and a gap that
/// ends beyond the leg is refused. Bends and the marked-route flag stay as they are.
pub fn set_leg_gaps(
    event: &mut Event,
    name: &str,
    leg: LegStart,
    gaps: Vec<LegGap>,
) -> Result<(), EditError> {
    apply(event, |e| {
        let course = course_mut(e, name)?;
        let count = individual_mut(course)?.len();
        let position = match leg {
            LegStart::Start => 0,
            LegStart::After(index) if index < count => index + 1,
            LegStart::After(index) => {
                return Err(EditError::BadIndex {
                    course: name.to_owned(),
                    index,
                });
            }
        };
        let length = e
            .courses
            .iter()
            .find(|c| c.name == name)
            .and_then(|c| crate::course::course_legs(e, c).ok())
            .and_then(|legs| legs.get(position).map(|l| l.length_mm));
        let gaps = normalise_leg_gaps(&gaps, length).map_err(|reason| bad_gap(name, reason))?;
        let course = course_mut(e, name)?;
        match leg {
            LegStart::Start => course.start_leg_gaps = gaps,
            LegStart::After(index) => individual_mut(course)?[index].leg_gaps = gaps,
        }
        Ok(())
    })
}

/// Sets or clears the number placement of the control at `index` in an individual course.
pub fn set_course_number(
    event: &mut Event,
    name: &str,
    index: usize,
    number: Option<NumberPlacement>,
) -> Result<(), EditError> {
    apply(event, |e| {
        let course = course_mut(e, name)?;
        let course_name = course.name.clone();
        let cc = individual_mut(course)?
            .get_mut(index)
            .ok_or(EditError::BadIndex {
                course: course_name,
                index,
            })?;
        cc.number = number;
        Ok(())
    })
}

/// What [`set_course_details`] changes. `None` leaves a value as it is; `Some(None)` clears it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CourseDetails {
    pub classes: Option<Vec<String>>,
    pub climb_m: Option<Option<u32>>,
    pub planned_print_scale: Option<Option<u32>>,
    /// Trimmed; a blank title is none.
    pub secondary_title: Option<Option<String>>,
    /// In metres, rounded to 0.1 m. Individual courses only.
    pub length_override_m: Option<Option<f64>>,
    pub load: Option<Option<u32>>,
    pub hide_from_reports: Option<bool>,
    /// Individual courses only.
    pub first_control_number: Option<u32>,
}

/// Changes the course data of an individual or score course. A refused value leaves the event as
/// it was.
///
/// # Errors
/// [`EditError::NothingToChange`] when every field of `change` is `None`,
/// [`EditError::NotForScoreCourse`] for a length override or first control number on a score
/// course, and [`EditError::BadCourseData`] for a value out of its limits.
pub fn set_course_details(
    event: &mut Event,
    name: &str,
    change: CourseDetails,
) -> Result<(), EditError> {
    apply(event, |e| {
        let course = course_mut(e, name)?;
        individual_or_score(course)?;
        if change == CourseDetails::default() {
            return Err(EditError::NothingToChange);
        }
        if matches!(course.kind, CourseKind::Score { .. }) {
            let refused = |what| EditError::NotForScoreCourse {
                course: name.to_owned(),
                what,
            };
            if matches!(change.length_override_m, Some(Some(_))) {
                return Err(refused("length override"));
            }
            if change.first_control_number.is_some() {
                return Err(refused("first control number"));
            }
        }
        let bad = |reason| EditError::BadCourseData {
            course: name.to_owned(),
            reason,
        };
        if let Some(title) = change.secondary_title {
            course.secondary_title = match title {
                Some(title) => normalise_secondary_title(&title).map_err(bad)?,
                None => None,
            };
        }
        if let Some(length) = change.length_override_m {
            course.length_override_m =
                length.map(check_length_override).transpose().map_err(bad)?;
        }
        if let Some(load) = change.load {
            course.load = load.map(check_load).transpose().map_err(bad)?;
        }
        if let Some(hide) = change.hide_from_reports {
            course.hide_from_reports = hide;
        }
        if let Some(first) = change.first_control_number {
            course.first_control_number = check_first_control_number(first).map_err(bad)?;
        }
        if let Some(classes) = change.classes {
            course.classes = classes;
        }
        if let Some(climb) = change.climb_m {
            course.climb_m = climb;
        }
        if let Some(scale) = change.planned_print_scale {
            course.planned_print_scale = scale;
        }
        Ok(())
    })
}

/// Adds a class.
pub fn add_class(event: &mut Event, class: Class) -> Result<(), EditError> {
    apply(event, |e| {
        e.classes.push(class);
        Ok(())
    })
}

/// Removes a class and its name from every course.
pub fn remove_class(event: &mut Event, name: &str) -> Result<(), EditError> {
    apply(event, |e| {
        if !e.classes.iter().any(|c| c.name == name) {
            return Err(not_found("class", name));
        }
        e.classes.retain(|c| c.name != name);
        for course in &mut e.courses {
            course.classes.retain(|c| c != name);
        }
        Ok(())
    })
}

/// Sets the start window of the event: the minutes from the first to the last start, at least 1.
pub fn set_start_window(event: &mut Event, minutes: u32) -> Result<(), EditError> {
    if minutes == 0 {
        return Err(EditError::StartWindowZero);
    }
    apply(event, |e| {
        e.event.start_window_min = Some(minutes);
        Ok(())
    })
}

/// Sets or, with `None`, clears the date of the event. The text is `YYYY-MM-DD`, without time or offset
/// (ADR 0090).
pub fn set_event_date(event: &mut Event, date: Option<&str>) -> Result<(), EditError> {
    let parsed = match date {
        None => None,
        Some(text) => {
            let text = text.trim();
            let bad = || EditError::Invalid(vec![ModelError::DateNotADate(text.to_owned())]);
            let parsed: toml::value::Datetime = text.parse().map_err(|_| bad())?;
            if parsed.date.is_none() || parsed.time.is_some() || parsed.offset.is_some() {
                return Err(bad());
            }
            Some(parsed)
        }
    };
    apply(event, |e| {
        e.event.date = parsed;
        Ok(())
    })
}

/// Sets or, with `None`, clears the organizer of the event. The name is trimmed; an empty one is refused
/// (ADR 0090).
pub fn set_organizer(event: &mut Event, organizer: Option<&str>) -> Result<(), EditError> {
    let organizer = match organizer.map(str::trim) {
        Some("") => return Err(EditError::BlankOrganizer),
        other => other.map(str::to_owned),
    };
    apply(event, |e| {
        e.event.organizer = organizer;
        Ok(())
    })
}

/// Removes the start window of the event; the start capacity check is skipped without one.
pub fn clear_start_window(event: &mut Event) -> Result<(), EditError> {
    apply(event, |e| {
        e.event.start_window_min = None;
        Ok(())
    })
}

/// Changes the rule category or the expected number of starters of a class. `None` leaves a
/// value as it is; `Some(None)` clears it. A category is trimmed, and an empty one is refused.
pub fn set_class(
    event: &mut Event,
    name: &str,
    rule_category: Option<Option<String>>,
    expected_starters: Option<Option<u32>>,
) -> Result<(), EditError> {
    apply(event, |e| {
        let class = e
            .classes
            .iter_mut()
            .find(|c| c.name == name)
            .ok_or_else(|| not_found("class", name))?;
        if let Some(category) = rule_category {
            let category = category.map(|c| c.trim().to_owned());
            if category.as_deref() == Some("") {
                return Err(EditError::BlankRuleCategory {
                    class: name.to_owned(),
                });
            }
            class.rule_category = category;
        }
        if let Some(starters) = expected_starters {
            class.expected_starters = starters;
        }
        Ok(())
    })
}

/// Whether the findings of this check name legs from control to control.
fn merges_legs(check: &str) -> bool {
    check == "repeated_control"
}

/// Sets `from` and `to` of each leg to the ends the leg has in its course now (ruling R24). With
/// `merged`, for a rule that sees legs from control to control, a crossing point does not end a
/// leg: either part names the whole leg, and its position is the one the leg leaves (ADR 0112).
fn fill_leg_ends(event: &Event, legs: &mut [LegRef], merged: bool) -> Result<(), EditError> {
    for leg in legs {
        let course = event
            .courses
            .iter()
            .find(|c| c.name == leg.course)
            .ok_or_else(|| not_found("course", leg.course.clone()))?;
        let CourseKind::Individual { controls } = &course.kind else {
            return Err(EditError::NotSupported {
                course: course.name.clone(),
            });
        };
        let mut after = leg.after as usize;
        if after > controls.len() {
            return Err(EditError::BadIndex {
                course: leg.course.clone(),
                index: after,
            });
        }
        // Whether the stop at this position (from 1) is a crossing point inside a merged leg.
        let passes = |position: usize| {
            merged
                && position
                    .checked_sub(1)
                    .and_then(|i| controls.get(i))
                    .is_some_and(|stop| {
                        event
                            .controls
                            .iter()
                            .any(|c| c.kind.ends_no_leg() && c.code == stop.code)
                    })
        };
        while passes(after) {
            after -= 1;
        }
        let mut next = after + 1;
        while passes(next) {
            next += 1;
        }
        leg.after = after as u32;
        leg.from = match after {
            0 => course.start.clone(),
            n => controls[n - 1].code.0.clone(),
        };
        leg.to = controls
            .get(next - 1)
            .map_or_else(|| course.finish.clone(), |c| c.code.0.clone());
    }
    Ok(())
}

/// What [`accept_finding`] did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Accepted {
    Added,
    /// An accepted finding with the same key existed; its note is replaced.
    NoteReplaced,
}

/// Marks a finding as an intended exception. The rule must be active in `rules`; the course,
/// controls and legs must exist. The key names one place: nothing for a finding of the whole
/// event (only for rules whose findings can sit there), a course, one control, several controls,
/// one leg or several legs of one course. A place kind the rule's check never reports is refused
/// (`Check::places`, ADR 0026). A control may also be a start or finish id, for every rule.
/// A leg is named by course and position; its ends (`LegRef::from`, `to`) are taken from the
/// course as it is now, whatever the caller passed (ruling R24). Controls and legs are stored in
/// the order of their key. Accepting a key again replaces the note. Returns what it did and the
/// stored entry, whose legs carry the ends; an older entry at the same position with other ends
/// is a different key and stays as it is.
pub fn accept_finding(
    event: &mut Event,
    rules: &RuleSet,
    mut finding: AcceptedFinding,
) -> Result<(Accepted, AcceptedFinding), EditError> {
    let Some(set_rule) = rules.rule(&finding.rule) else {
        let mut profile = vec![rules.base.as_str()];
        profile.extend(rules.overlays.iter().map(String::as_str));
        return Err(EditError::UnknownRule {
            rule: finding.rule,
            profile: profile.join(" + "),
        });
    };
    let places = usize::from(finding.course.is_some())
        + usize::from(!finding.controls.is_empty())
        + usize::from(!finding.legs.is_empty());
    let one_place = || EditError::FindingHasOnePlace {
        rule: finding.rule.clone(),
    };
    let leg_courses = finding.legs.iter().map(|l| &l.course);
    let mixed_courses = leg_courses
        .clone()
        .zip(leg_courses.skip(1))
        .any(|(a, b)| a != b);
    if places > 1 || mixed_courses {
        return Err(one_place());
    }
    fill_leg_ends(event, &mut finding.legs, merges_legs(&set_rule.rule.key))?;
    let key = finding.key();
    if let Some(check) = check_of(&set_rule.rule.key) {
        let place = Place::of_key(&key);
        if place == Place::Event && !check.reports_at(place) {
            return Err(EditError::FindingNeedsPlace {
                rule: finding.rule,
                places: check.places.to_vec(),
            });
        }
        if !check.reports_at(place) {
            return Err(EditError::FindingWrongPlace {
                rule: finding.rule,
                place,
                places: check.places.to_vec(),
            });
        }
    }
    apply(event, |e| {
        if let Some(name) = &key.course {
            course_mut(e, name)?;
        }
        for code in &key.controls {
            // A start or finish can be one of the places of a distance finding.
            let stop = e.specials.iter().any(|s| {
                matches!(
                    s,
                    SpecialObject::Start { .. } | SpecialObject::Finish { .. }
                ) && s.id() == code.0
            });
            if !stop {
                control_mut(e, code)?;
            }
        }
        if let Some(existing) = e.accepted_findings.iter_mut().find(|a| a.key() == key) {
            existing.note = finding.note;
            return Ok((Accepted::NoteReplaced, existing.clone()));
        }
        let stored = AcceptedFinding {
            rule: key.rule.clone(),
            controls: key.controls.clone(),
            course: key.course.clone(),
            legs: key.legs.clone(),
            note: finding.note,
        };
        e.accepted_findings.push(stored.clone());
        Ok((Accepted::Added, stored))
    })
}

/// Removes the accepted findings with this key, so the finding is reported again, and returns
/// them. Legs are named by course and position. The entry whose leg ends are the leg's ends in
/// the course now is removed if there is one. Only without such an exact match do legs compare
/// by course and position ([`FindingKey::by_position`]), so an acceptance whose leg now runs
/// between other stops, or whose course is gone, can still be removed; if that finds several
/// stale entries, all of them go, since none of them matches the course as it is.
pub fn remove_accepted_finding(
    event: &mut Event,
    key: &FindingKey,
) -> Result<Vec<AcceptedFinding>, EditError> {
    // The rule's key is not known without the rule set, so both readings of the position are
    // tried: the leg between two stops, then the leg from control to control.
    let exact = [false, true].into_iter().find_map(|merged| {
        let mut legs = key.legs.clone();
        fill_leg_ends(event, &mut legs, merged).ok()?;
        let filled = AcceptedFinding {
            rule: key.rule.clone(),
            controls: key.controls.clone(),
            course: key.course.clone(),
            legs,
            note: String::new(),
        }
        .key();
        event
            .accepted_findings
            .iter()
            .any(|a| a.key() == filled)
            .then_some(filled)
    });
    let wanted = key.by_position();
    apply(event, |e| {
        let (removed, kept): (Vec<AcceptedFinding>, Vec<AcceptedFinding>) =
            std::mem::take(&mut e.accepted_findings)
                .into_iter()
                .partition(|a| match &exact {
                    Some(k) => &a.key() == k,
                    None => a.key().by_position() == wanted,
                });
        e.accepted_findings = kept;
        if removed.is_empty() {
            return Err(EditError::AcceptedNotFound {
                rule: key.rule.clone(),
            });
        }
        Ok(removed)
    })
}

/// Sets the base rule profile and the overlays of the event, after loading them together with
/// [`load_rule_set`]. An overlay named twice counts once. Returns the loaded rule set.
pub fn set_rule_profile(
    event: &mut Event,
    base: &str,
    overlays: &[String],
) -> Result<RuleSet, EditError> {
    let mut unique: Vec<String> = Vec::new();
    for overlay in overlays {
        if !unique.contains(overlay) {
            unique.push(overlay.clone());
        }
    }
    let set = load_rule_set(base, &unique)?;
    apply(event, |e| {
        e.event.rule_profile = base.to_owned();
        e.event.rule_overlays = unique;
        Ok(())
    })?;
    Ok(set)
}

/// The code rule a warning names (ADR 0114).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodeRule {
    /// More than 3 characters.
    TooLong,
    /// A leading zero on a code other than "0".
    LeadingZero,
    /// The code reads as another number when the control flag is turned by 180 degrees.
    Invertible,
}

impl CodeRule {
    /// The rule's name in answers: `too_long`, `leading_zero`, `invertible`.
    pub fn as_str(self) -> &'static str {
        match self {
            CodeRule::TooLong => "too_long",
            CodeRule::LeadingZero => "leading_zero",
            CodeRule::Invertible => "invertible",
        }
    }
}

/// A code that is allowed but breaks a rule of thumb for control codes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeWarning {
    pub code: ControlCode,
    pub rule: CodeRule,
}

/// The warnings a code earns: too long, leading zero, invertible. Refuses nothing.
pub fn code_warnings(code: &ControlCode) -> Vec<CodeWarning> {
    let text = code.0.as_str();
    let mut rules = Vec::new();
    if text.chars().count() > 3 {
        rules.push(CodeRule::TooLong);
    }
    if text.len() > 1 && text.starts_with('0') {
        rules.push(CodeRule::LeadingZero);
    }
    if crate::check::codes::rotated(text).is_some_and(|r| r != text) {
        rules.push(CodeRule::Invertible);
    }
    rules
        .into_iter()
        .map(|rule| CodeWarning {
            code: code.clone(),
            rule,
        })
        .collect()
}

/// The code rules for a code the user adds or changes: white space or a control character inside is
/// refused; everything else is allowed and comes back as warnings. Empty codes and white space at
/// the ends are left to the model's validation. Codes already in a file are never tested.
pub fn check_code(code: &ControlCode) -> Result<Vec<CodeWarning>, EditError> {
    if code
        .0
        .trim()
        .chars()
        .any(|c| c.is_whitespace() || c.is_control())
    {
        return Err(EditError::BadCode(code.clone()));
    }
    Ok(code_warnings(code))
}

/// What [`change_code`] did besides the rename.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeChange {
    /// The code `to` had a control, which now carries `from` (only with `swap`).
    pub swapped_with: Option<ControlCode>,
    /// The code rules the new code breaks.
    pub warnings: Vec<CodeWarning>,
}

/// Changes the code of a control, and with it every place that names the control (see
/// [`rename_control`]). The new code must be valid; the same code is no change. When another
/// control has the new code the call is refused, unless `swap` is set: then the two controls
/// exchange their codes everywhere, through a temporary code that no control uses.
pub fn change_code(
    event: &mut Event,
    from: &ControlCode,
    to: &ControlCode,
    swap: bool,
) -> Result<CodeChange, EditError> {
    apply(event, |e| {
        control_mut(e, from)?;
        if from == to {
            return Ok(CodeChange {
                swapped_with: None,
                warnings: Vec::new(),
            });
        }
        let warnings = check_code(to)?;
        let taken = e.controls.iter().any(|c| &c.code == to);
        if !taken {
            rename_control(e, from, to);
            return Ok(CodeChange {
                swapped_with: None,
                warnings,
            });
        }
        if !swap {
            return Err(EditError::CodeTakenSwap(to.clone()));
        }
        let mut n = 0usize;
        let temp = loop {
            let candidate = ControlCode(format!("~swap{n}"));
            if !e.controls.iter().any(|c| c.code == candidate) {
                break candidate;
            }
            n += 1;
        };
        rename_control(e, from, &temp);
        rename_control(e, to, from);
        rename_control(e, &temp, to);
        Ok(CodeChange {
            swapped_with: Some(to.clone()),
            warnings,
        })
    })
}

/// Changes the name of a course, and with it every place that names the course (see
/// [`rename_course`]). The new name must be free, not empty, without white space at its ends and
/// within the length limit; the same name is no change.
pub fn change_course_name(event: &mut Event, from: &str, to: &str) -> Result<(), EditError> {
    apply(event, |e| {
        course_mut(e, from)?;
        if from != to && e.courses.iter().any(|c| c.name == to) {
            return Err(EditError::NameTaken(to.to_owned()));
        }
        rename_course(e, from, to);
        Ok(())
    })
}

/// Copies an individual or score course under a new name: controls, legs, flags, gaps, climb, print
/// scale, course data and number placements. Classes stay with the source (a class belongs to one
/// course), accepted findings and the `.ppen` id are not copied. The copy joins the course list of
/// every special object that lists the source; an empty list (all courses) stays empty. The name
/// rules are those of [`change_course_name`].
pub fn duplicate_course(event: &mut Event, from: &str, to: &str) -> Result<(), EditError> {
    apply(event, |e| {
        let source = course_mut(e, from)?;
        individual_or_score(source)?;
        let mut copy = source.clone();
        if e.courses.iter().any(|c| c.name == to) {
            return Err(EditError::NameTaken(to.to_owned()));
        }
        to.clone_into(&mut copy.name);
        copy.classes.clear();
        copy.ppen_id = None;
        e.courses.push(copy);
        for special in &mut e.specials {
            if let Some(list) = special_courses_mut(special)
                && list.iter().any(|name| name == from)
            {
                list.push(to.to_owned());
            }
        }
        Ok(())
    })
}

/// Rewrites the stored sync decisions whose key names `from` as a control or a course (the key
/// forms of `sync::decide::conflict_key`), so they keep matching after a rename.
fn rename_decision_keys(event: &mut Event, is_control: bool, from: &str, to: &str) {
    use crate::sync::decide::escape;
    let Some(sync) = event.sync.as_mut() else {
        return;
    };
    let (from, to) = (escape(from), escape(to));
    let swap = |seg: &str| -> String {
        // A number key's control segment may end in `#visit`.
        match seg.split_once('#') {
            Some((name, visit)) if name == from => format!("{to}#{visit}"),
            None if seg == from => to.clone(),
            _ => seg.to_owned(),
        }
    };
    for decision in &mut sync.decisions {
        let parts: Vec<&str> = decision.key.split('/').collect();
        let mut out: Vec<String> = parts.iter().map(|p| (*p).to_owned()).collect();
        match parts.as_slice() {
            ["control", name, ..] if is_control => out[1] = swap(name),
            ["course", name, ..] if !is_control => out[1] = swap(name),
            ["course", _, "number" | "circle-gaps", c] if is_control => out[3] = swap(c),
            ["course", _, "sheet", c, "before" | "after"] if is_control => out[3] = swap(c),
            ["leg", ends] | ["leg", ends, "gaps"] if is_control => {
                if let Some((a, b)) = ends.split_once('-') {
                    out[1] = format!("{}-{}", swap(a), swap(b));
                }
            }
            _ => {}
        }
        decision.key = out.join("/");
    }
}

/// Renames a control everywhere the project names it: the control, the stops of courses of every kind (a score
/// control also takes the value its new code carries),
/// and the controls and legs of accepted findings, and the stored sync decisions. Used by the sync when Purple Pen recodes a control.
/// It does not check that `to` is free.
pub fn rename_control(event: &mut Event, from: &ControlCode, to: &ControlCode) {
    rename_decision_keys(event, true, &from.0, &to.0);
    let fix = |code: &mut ControlCode| {
        if code == from {
            code.clone_from(to);
        }
    };
    for control in &mut event.controls {
        fix(&mut control.code);
    }
    for course in &mut event.courses {
        if let Some(lead) = &mut course.map_issue {
            fix(&mut lead.code);
        }
        match &mut course.kind {
            CourseKind::Individual { controls } => {
                controls.iter_mut().for_each(|c| fix(&mut c.code))
            }
            CourseKind::Team {
                mandatory, free, ..
            } => {
                mandatory.iter_mut().for_each(|c| fix(&mut c.code));
                free.iter_mut().for_each(fix);
            }
            CourseKind::Relay { parts, .. } => {
                for part in parts {
                    match part {
                        freemapper_courseplan_model::RelayPart::Common { controls } => {
                            controls.iter_mut().for_each(|c| fix(&mut c.code));
                        }
                        freemapper_courseplan_model::RelayPart::Fork { variants } => {
                            variants.iter_mut().flatten().for_each(|c| fix(&mut c.code))
                        }
                    }
                }
            }
            CourseKind::Forked { nodes, .. } => nodes.iter_mut().for_each(|n| fix(&mut n.control)),
            CourseKind::Score {
                controls, links, ..
            } => {
                for c in controls.iter_mut() {
                    // The code carries the value: a recoded control takes the value of its new code. A code
                    // that carries none keeps the old value, and `check` reports it.
                    if &c.code == from
                        && let Some(value) = crate::score::code::value_of_code(&to.0)
                    {
                        c.value = u32::from(value);
                    }
                    fix(&mut c.code);
                }
                for link in links {
                    fix(&mut link.a);
                    fix(&mut link.b);
                }
            }
        }
    }
    for finding in &mut event.accepted_findings {
        finding.controls.iter_mut().for_each(fix);
        for leg in &mut finding.legs {
            if leg.from == from.0 {
                leg.from.clone_from(&to.0);
            }
            if leg.to == from.0 {
                leg.to.clone_from(&to.0);
            }
        }
    }
}

/// Renames a course everywhere the project names it: the course, the course lists of special objects, and
/// the course and legs of accepted findings, and the stored sync decisions. Classes stay with the course. It does not check that `to` is
/// free.
pub fn rename_course(event: &mut Event, from: &str, to: &str) {
    rename_decision_keys(event, false, from, to);
    for course in &mut event.courses {
        if course.name == from {
            to.clone_into(&mut course.name);
        }
    }
    for special in &mut event.specials {
        if let Some(list) = special_courses_mut(special) {
            for name in list {
                if name == from {
                    to.clone_into(name);
                }
            }
        }
    }
    for finding in &mut event.accepted_findings {
        if finding.course.as_deref() == Some(from) {
            finding.course = Some(to.to_owned());
        }
        for leg in &mut finding.legs {
            if leg.course == from {
                to.clone_into(&mut leg.course);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use freemapper_courseplan_model::{LegRef, RelayPart, ScoreControl};

    use super::*;

    fn code(s: &str) -> ControlCode {
        ControlCode(s.to_owned())
    }

    fn cc(s: &str) -> CourseControl {
        CourseControl {
            exchange: false,
            flip: false,
            circle_gaps: Vec::new(),
            leg_gaps: Vec::new(),
            code: code(s),
            number: None,
            bends: vec![],
            taped: false,
            flag_part: None,
            sheet_after: None,
            sheet_before: None,
        }
    }

    fn course(name: &str, kind: CourseKind) -> Course {
        Course {
            start_leg_gaps: Vec::new(),
            finish_circle_gaps: Vec::new(),
            name: name.to_owned(),
            classes: vec!["Offen".to_owned()],
            start: "S".to_owned(),
            finish: "F".to_owned(),
            start_bends: vec![],
            start_taped: false,
            print_area: None,
            climb_m: None,
            planned_print_scale: None,
            ppen_id: None,
            kind,
            secondary_title: None,
            length_override_m: None,
            load: None,
            hide_from_reports: false,
            first_control_number: 1,
            score_column: Default::default(),
            start_flag_part: None,
            map_issue: None,
        }
    }

    fn event() -> Event {
        let mut e: Event = toml::from_str(
            r#"
format = 1
[event]
title = "t"
[sources]
map = "m.omap"
"#,
        )
        .unwrap();
        e.courses = vec![
            course(
                "A",
                CourseKind::Individual {
                    controls: vec![cc("36"), cc("37")],
                },
            ),
            course(
                "T",
                CourseKind::Team {
                    team_size: 2,
                    mandatory: vec![cc("36")],
                    free: vec![code("36"), code("37")],
                },
            ),
            course(
                "R",
                CourseKind::Relay {
                    legs: 2,
                    parts: vec![
                        RelayPart::Common {
                            controls: vec![cc("36")],
                        },
                        RelayPart::Fork {
                            variants: vec![vec![cc("36")], vec![cc("37")]],
                        },
                    ],
                },
            ),
            course(
                "Sc",
                CourseKind::Score {
                    time_limit_min: 30,
                    penalty_per_min: Some(1),
                    controls: vec![ScoreControl {
                        code: code("36"),
                        value: 10,
                    }],
                    links: vec![],
                },
            ),
        ];
        e.accepted_findings = vec![freemapper_courseplan_model::AcceptedFinding {
            rule: "r".to_owned(),
            controls: vec![code("36")],
            course: Some("A".to_owned()),
            legs: vec![LegRef {
                course: "A".to_owned(),
                after: 1,
                from: "36".to_owned(),
                to: "37".to_owned(),
            }],
            note: "n".to_owned(),
        }];
        e
    }

    #[test]
    fn rename_control_follows_into_every_course_kind_and_finding() {
        let mut e = event();
        rename_control(&mut e, &code("36"), &code("46"));
        let CourseKind::Individual { controls } = &e.courses[0].kind else {
            unreachable!()
        };
        assert_eq!(controls[0].code, code("46"));
        assert_eq!(controls[1].code, code("37"));
        let CourseKind::Team {
            mandatory, free, ..
        } = &e.courses[1].kind
        else {
            unreachable!()
        };
        assert_eq!(mandatory[0].code, code("46"));
        assert_eq!(free, &vec![code("46"), code("37")]);
        let CourseKind::Relay { parts, .. } = &e.courses[2].kind else {
            unreachable!()
        };
        assert!(
            matches!(&parts[0], RelayPart::Common { controls } if controls[0].code == code("46"))
        );
        assert!(
            matches!(&parts[1], RelayPart::Fork { variants } if variants[0][0].code == code("46") && variants[1][0].code == code("37"))
        );
        let CourseKind::Score { controls, .. } = &e.courses[3].kind else {
            unreachable!()
        };
        assert_eq!(controls[0].code, code("46"));
        assert_eq!(e.accepted_findings[0].controls, vec![code("46")]);
        assert_eq!(e.accepted_findings[0].legs[0].from, "46");
        assert_eq!(e.accepted_findings[0].legs[0].to, "37");
    }

    #[test]
    fn rename_course_keeps_classes_and_follows_references() {
        let mut e = event();
        e.specials = vec![SpecialObject::Water {
            id: "W1".to_owned(),
            ppen_id: None,
            map_mm: MapPoint { x: 0.0, y: 0.0 },
            courses: vec!["A".to_owned(), "T".to_owned()],
        }];
        rename_course(&mut e, "A", "Lang");
        assert_eq!(e.courses[0].name, "Lang");
        assert_eq!(e.courses[0].classes, vec!["Offen".to_owned()]);
        assert_eq!(e.specials[0].courses(), ["Lang".to_owned(), "T".to_owned()]);
        assert_eq!(e.accepted_findings[0].course.as_deref(), Some("Lang"));
        assert_eq!(e.accepted_findings[0].legs[0].course, "Lang");
    }
}
