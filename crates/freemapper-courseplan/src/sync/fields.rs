// SPDX-License-Identifier: AGPL-3.0-or-later

//! Fields of the matched objects and their classification by the three-way rule (D3 to D6, D10, D11).
//!
//! Every object of a view is cut into fields (D4). Each field has a value per side, `None` when the
//! object or the field does not exist there. [`classify`] runs the pick rule on every field. When an
//! object exists on one side only, the whole object is one outcome (`FieldKey::Object`), so a deletion
//! against an edit is one conflict on the object and never a pile of field conflicts.
//!
//! Identities (`usize`) are indices into the [`Matching`]: a control is its index in `controls`; a special
//! object, a start or a finish among them, is `controls.len()` plus its index in `specials`; a course is
//! its index in `courses`.
//!
//! Data only courseplan holds (classes, starter counts, accepted findings, `print_area`, team, relay and
//! score courses) never enters a field, so the merge cannot touch it (D10).

use std::collections::{BTreeMap, BTreeSet, HashMap};

use freemapper_courseplan_model::{
    AppearanceField, CircleGap, Control, ControlDescription, ControlKind, Course, CourseKind,
    CustomSymbolText, Event, FlagKind, FlagPart, IssueAt, LegGap, LineAppearance, MapPoint, Punch,
    PunchCard, SheetText, SpecialColor, SpecialObject, TextStyle,
};

use super::matching::{Matching, Triple};
use super::merge3::{Merged3, Pick, diff3, pick};
use super::view::Views;
use crate::ppen_import::PpenImport;

/// What kind of object an identity names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ObjectKind {
    Control,
    Special,
    Course,
}

/// A field of a control.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ControlField {
    Code,
    Kind,
    Position,
    /// One description column, `'c'` to `'h'`. Each column is merged on its own.
    Column(char),
    /// The free text of column F, merged apart from the symbol of that column.
    ColumnText,
    /// The own text of the control on the description sheet (ADR 0134).
    SheetText,
    /// The text line above the row of the control.
    SheetBefore,
    /// The text line below the row of the control.
    SheetAfter,
    /// The punch pattern of the control as its list of rows, or none (ADR 0135).
    Punch,
    /// The place of a map issue point in its leg: `middle` or `end`, none for the beginning (ADR 0137).
    IssueAt,
}

/// A field of a course.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CourseField {
    Name,
    /// Identity sequence, start and finish included.
    Stops,
    Climb,
    PrintScale,
    SecondaryTitle,
    LengthOverride,
    Load,
    HideFromReports,
    FirstNumber,
    /// The description column of a score course that shows its points (ADR 0126); only score courses.
    ScoreColumn,
    /// The shown number placement of the `visit`-th (1-based) stop at `control`.
    Number {
        control: usize,
        visit: u32,
    },
    /// The circle gaps of the `visit`-th (1-based) stop at `control`.
    CircleGaps {
        control: usize,
        visit: u32,
    },
    /// The circle gaps of the finish.
    FinishCircleGaps,
    /// The visit is a map exchange at a normal control (ADR 0129).
    Exchange {
        control: usize,
        visit: u32,
    },
    /// The map exchange of the visit turns the map over.
    Flip {
        control: usize,
        visit: u32,
    },
    /// The map issue point before the start and the leg from it (ADR 0131).
    Lead,
    /// The graph of a course with forks and loops, merged as one value (ADR 0139).
    Graph,
    /// The text line above the row of the `visit`-th (1-based) stop at `control` (ADR 0134).
    SheetBefore {
        control: usize,
        visit: u32,
    },
    /// The text line below the row of the visit.
    SheetAfter {
        control: usize,
        visit: u32,
    },
}

/// Names one field of one matched object.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FieldKey {
    Control(usize, ControlField),
    /// The layer order of the special objects that exist on all three sides (ADR 0130), as identities.
    SpecialOrder,
    /// The shape of a special object, a start or finish included.
    Special(usize),
    /// The text and size of a text special object.
    SpecialText(usize),
    /// A look or extra field of a special object.
    SpecialLook(usize, LookField),
    /// One description column (`ControlField::Column`) or the text of column F (`ControlField::ColumnText`)
    /// of a start or finish.
    SpecialColumn(usize, ControlField),
    Course(usize, CourseField),
    /// A setting of the event (ADR 0134).
    Event(EventField),
    /// The leg between two stop identities, event-wide.
    Leg(usize, usize),
    /// The gaps of the leg between two stop identities, event-wide.
    LegGaps(usize, usize),
    /// A whole object that exists on one side only, or the existence of one that does not.
    Object(ObjectKind, usize),
}

/// A setting of the whole event that sync merges: the description standard and language and the custom
/// text of one symbol (ADR 0134).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EventField {
    Standard,
    Language,
    /// The punch card of the event as one value (ADR 0135).
    PunchCard,
    /// One value of the appearance as text (ADR 0136); each merges alone.
    Appearance(AppearanceField),
    /// The symbol number as the bytes of its text, big-endian (at most 16 characters).
    SymbolText(u128),
}

/// The bytes of a symbol number as a number, so that the key stays `Copy`.
pub fn symbol_key(symbol: &str) -> u128 {
    symbol
        .bytes()
        .take(16)
        .fold(0, |n, b| (n << 8) | u128::from(b))
}

/// The symbol number a [`symbol_key`] stands for.
pub fn symbol_of_key(key: u128) -> String {
    key.to_be_bytes()
        .iter()
        .skip_while(|b| **b == 0)
        .map(|b| char::from(*b))
        .collect()
}

/// The part of a special object's look or extra data that is a field of its own (ADR 0116): the key is
/// `special/<id>/<part>`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LookField {
    /// Font, weight, box and colour of a text.
    Style,
    /// Kind, colour and width of a line.
    Appearance,
    /// Format and data of an image.
    Image,
    /// The turn of an optional crossing point.
    Orientation,
    /// The stretch of an optional crossing point.
    Stretch,
    /// The columns of a descriptions box.
    Columns,
    /// The corner radius of a rectangle.
    CornerRadius,
}

impl LookField {
    /// The last part of the key.
    pub fn name(self) -> &'static str {
        match self {
            LookField::Style => "style",
            LookField::Appearance => "appearance",
            LookField::Image => "image",
            LookField::Orientation => "orientation",
            LookField::Stretch => "stretch",
            LookField::Columns => "columns",
            LookField::CornerRadius => "corner_radius",
        }
    }
}

/// The value of a field on one side. Points are micrometres; a number is hundredths of a degree and of a
/// millimetre.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldValue {
    Code(String),
    Kind(ControlKind),
    Point(i64, i64),
    Column(Option<String>),
    /// Points and the identities of the courses the object is limited to.
    Shape(Vec<(i64, i64)>, Vec<usize>),
    /// The text of a text special object and its size in hundredths of a millimetre.
    TextBox {
        text: String,
        size_cm: i64,
    },
    /// A look field as the text that shows it; two values are equal when their texts are. Image data is
    /// shown by its length and a hash, never itself.
    Look(String),
    Name(String),
    Stops(Vec<usize>),
    /// Bends, whether the leg is a marked route, and the part of it that is flagged: a code of the kind
    /// (0 beginning, 1 end, 2 middle) and the index of its bend.
    Leg(Vec<(i64, i64)>, bool, Option<(u8, usize)>),
    Number(Option<(i64, i64)>),
    /// Gap ranges in thousandths: of a degree for a circle, of a millimetre for a leg.
    Ranges(Vec<(i64, i64)>),
    /// A whole number, or none: climb in metres, print scale, load or first control number.
    Scale(Option<u32>),
    /// A text, or none.
    OptText(Option<String>),
    /// A length in metres, or none, as the bits of the single-precision number a `.ppen` holds.
    Length(Option<u32>),
    Flag(bool),
    /// The graph of a course with forks and loops: per node the identity of its stop, its next node and
    /// its split; per split whether it is a loop, its end and its members.
    Graph(
        Vec<(Option<usize>, Option<usize>, Option<usize>)>,
        Vec<(bool, usize, Vec<usize>)>,
    ),
    /// The custom text of a symbol, none when the side has none.
    Symbol(Option<CustomSymbolText>),
    /// The identity of the map issue point before the start, none without one, then the bends and the gaps of
    /// the leg from it.
    Lead(Option<usize>, Vec<(i64, i64)>, Vec<(i64, i64)>),
    /// All field values of a whole object, for outcomes on `FieldKey::Object`.
    Object(Vec<FieldValue>),
}

/// The classification of one field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldOutcome {
    pub key: FieldKey,
    pub pick: Pick,
    pub base: Option<FieldValue>,
    pub ours: Option<FieldValue>,
    pub theirs: Option<FieldValue>,
    /// Set for `Stops` when both sides changed them and diff3 merged them cleanly.
    pub merged: Option<FieldValue>,
}

/// One view with the identity of each of its objects.
struct Side<'a> {
    imp: &'a PpenImport,
    controls: Vec<Option<usize>>,
    specials: Vec<Option<usize>>,
    courses: Vec<Option<usize>>,
    by_code: HashMap<&'a str, usize>,
    special_by_id: HashMap<&'a str, usize>,
    course_by_name: HashMap<&'a str, usize>,
    special_offset: usize,
}

fn index_ids(
    triples: &[Triple],
    len: usize,
    get: fn(&Triple) -> Option<usize>,
) -> Vec<Option<usize>> {
    let mut out = vec![None; len];
    for (identity, t) in triples.iter().enumerate() {
        if let Some(i) = get(t).filter(|&i| i < len) {
            out[i] = Some(identity);
        }
    }
    out
}

impl<'a> Side<'a> {
    fn new(imp: &'a PpenImport, m: &Matching, get: fn(&Triple) -> Option<usize>) -> Self {
        Side {
            imp,
            controls: index_ids(&m.controls, imp.controls.len(), get),
            specials: index_ids(&m.specials, imp.specials.len(), get),
            courses: index_ids(&m.courses, imp.courses.len(), get),
            by_code: imp
                .controls
                .iter()
                .enumerate()
                .map(|(i, c)| (c.code.0.as_str(), i))
                .collect(),
            special_by_id: imp
                .specials
                .iter()
                .enumerate()
                .map(|(i, s)| (s.id(), i))
                .collect(),
            course_by_name: imp
                .courses
                .iter()
                .enumerate()
                .map(|(i, c)| (c.name.as_str(), i))
                .collect(),
            special_offset: m.controls.len(),
        }
    }

    fn special_identity(&self, id: &str) -> Option<usize> {
        let i = *self.special_by_id.get(id)?;
        Some(self.special_offset + self.specials[i]?)
    }
}

fn point(p: &MapPoint) -> (i64, i64) {
    ((p.x * 1000.0).round() as i64, (p.y * 1000.0).round() as i64)
}

fn points(ps: &[MapPoint]) -> Vec<(i64, i64)> {
    ps.iter().map(point).collect()
}

fn special_points(s: &SpecialObject) -> Vec<(i64, i64)> {
    match s {
        SpecialObject::Start { map_mm, .. }
        | SpecialObject::Finish { map_mm, .. }
        | SpecialObject::FirstAid { map_mm, .. }
        | SpecialObject::Text { map_mm, .. }
        | SpecialObject::RegistrationMark { map_mm, .. }
        | SpecialObject::OptionalCrossing { map_mm, .. }
        | SpecialObject::Water { map_mm, .. } => vec![point(map_mm)],
        SpecialObject::Image { from, to, .. }
        | SpecialObject::Rectangle { from, to, .. }
        | SpecialObject::Ellipse { from, to, .. }
        | SpecialObject::Descriptions { from, to, .. } => {
            vec![point(from), point(to)]
        }
        SpecialObject::MarkedRoute { points: ps, .. }
        | SpecialObject::Boundary { points: ps, .. }
        | SpecialObject::Line { points: ps, .. }
        | SpecialObject::ForbiddenRoute { points: ps, .. } => points(ps),
        SpecialObject::OutOfBoundsArea { polygon, .. }
        | SpecialObject::TemporaryConstruction { polygon, .. }
        | SpecialObject::WhiteOut { polygon, .. }
        | SpecialObject::DangerousArea { polygon, .. } => points(polygon),
    }
}

/// The look and extra fields a special object has, with the text that shows each.
fn look_fields(s: &SpecialObject) -> Vec<(LookField, String)> {
    match s {
        SpecialObject::Text { style, .. } => vec![(LookField::Style, style_text(style))],
        SpecialObject::Line { appearance, .. } => {
            vec![(LookField::Appearance, appearance_text(appearance.as_ref()))]
        }
        SpecialObject::Rectangle {
            appearance,
            corner_radius_mm,
            ..
        } => vec![
            (LookField::Appearance, appearance_text(appearance.as_ref())),
            (LookField::CornerRadius, format!("{corner_radius_mm} mm")),
        ],
        SpecialObject::Ellipse { appearance, .. } => {
            vec![(LookField::Appearance, appearance_text(appearance.as_ref()))]
        }
        SpecialObject::Image {
            format,
            data_base64,
            ..
        } => {
            let size = freemapper_courseplan_model::base64::decode_len_ok(data_base64).unwrap_or(0);
            vec![(
                LookField::Image,
                format!(
                    "{format}, {size} bytes, {}",
                    super::base::fnv1a64(data_base64.as_bytes())
                ),
            )]
        }
        SpecialObject::OptionalCrossing {
            orientation_deg,
            stretch,
            ..
        } => vec![
            (LookField::Orientation, format!("{orientation_deg} deg")),
            (
                LookField::Stretch,
                stretch.map_or_else(|| "none".to_owned(), |v| v.to_string()),
            ),
        ],
        SpecialObject::Descriptions { columns, .. } => vec![(
            LookField::Columns,
            columns.map_or_else(|| "none".to_owned(), |n| n.to_string()),
        )],
        _ => Vec::new(),
    }
}

fn color_text(c: &SpecialColor) -> String {
    match c {
        SpecialColor::Black => "black".to_owned(),
        SpecialColor::Purple => "purple".to_owned(),
        SpecialColor::LowerPurple => "lower purple".to_owned(),
        SpecialColor::Cmyk([c, m, y, k]) => format!("cmyk {c},{m},{y},{k}"),
    }
}

fn style_text(style: &TextStyle) -> String {
    let mut parts = vec![style.font.clone().unwrap_or_else(|| "Arial".to_owned())];
    for (on, word) in [
        (style.bold, "bold"),
        (style.italic, "italic"),
        (style.auto_size, "auto size"),
    ] {
        if on {
            parts.push(word.to_owned());
        }
    }
    parts.push(match (style.box_width_mm, style.box_height_mm) {
        (Some(w), Some(h)) => format!("box {w} x {h} mm"),
        _ => "no box".to_owned(),
    });
    parts.push(
        style
            .color
            .as_ref()
            .map_or_else(|| "no colour".to_owned(), color_text),
    );
    parts.join(", ")
}

fn appearance_text(a: Option<&LineAppearance>) -> String {
    let Some(a) = a else {
        return "none".to_owned();
    };
    let mut s = format!("{:?}, {}, {} mm", a.kind, color_text(&a.color), a.width_mm).to_lowercase();
    if let Some(g) = a.gap_mm {
        s.push_str(&format!(", gap {g} mm"));
    }
    if let Some(d) = a.dash_mm {
        s.push_str(&format!(", dash {d} mm"));
    }
    s
}

fn control_fields(out: &mut BTreeMap<FieldKey, FieldValue>, identity: usize, c: &Control) {
    let key = |f| FieldKey::Control(identity, f);
    out.insert(key(ControlField::Code), FieldValue::Code(c.code.0.clone()));
    out.insert(key(ControlField::Kind), FieldValue::Kind(c.kind));
    let (x, y) = point(&c.map_mm);
    out.insert(key(ControlField::Position), FieldValue::Point(x, y));
    description_fields(out, &c.description, key);
    sheet_fields(out, &c.sheet, key);
    out.insert(
        key(ControlField::Punch),
        FieldValue::Column(c.punch.as_ref().map(Punch::list)),
    );
    if c.kind == ControlKind::MapIssue {
        let place = match c.issue_at {
            IssueAt::Beginning => None,
            IssueAt::Middle => Some("middle".to_owned()),
            IssueAt::End => Some("end".to_owned()),
        };
        out.insert(key(ControlField::IssueAt), FieldValue::Column(place));
    }
}

/// The fields of the own text and the two text lines of a control, start or finish.
fn sheet_fields(
    out: &mut BTreeMap<FieldKey, FieldValue>,
    sheet: &SheetText,
    key: impl Fn(ControlField) -> FieldKey,
) {
    for (field, text) in [
        (ControlField::SheetText, &sheet.text),
        (ControlField::SheetBefore, &sheet.before),
        (ControlField::SheetAfter, &sheet.after),
    ] {
        out.insert(key(field), FieldValue::Column(text.clone()));
    }
}

/// The punch card as the text a field holds: the values that are set, as `name=value` joined by `;`.
pub fn card_text(card: &PunchCard) -> String {
    let mut parts = Vec::new();
    if let Some(n) = card.rows {
        parts.push(format!("rows={n}"));
    }
    if let Some(n) = card.columns {
        parts.push(format!("columns={n}"));
    }
    if let Some(b) = card.left_to_right {
        parts.push(format!("left-to-right={b}"));
    }
    if let Some(b) = card.top_to_bottom {
        parts.push(format!("top-to-bottom={b}"));
    }
    parts.join(";")
}

/// Whether `card` is the punch card Purple Pen writes into every file it saves (3 rows, 8 columns, left to
/// right, top to bottom off). A project without a card and a file with this one are the same event.
fn is_default_card(card: &PunchCard) -> bool {
    *card
        == PunchCard {
            rows: Some(3),
            columns: Some(8),
            left_to_right: Some(true),
            top_to_bottom: Some(false),
        }
}

/// Whether `text` is the value Purple Pen writes into every file it saves for `field` (ADR 0136): the font
/// Roboto, an automatic leg gap of 3.5 mm, no scaling, no blend, a black description sheet and no OCAD
/// overprint colours. A project without the value and a file with this one are the same event. The other
/// values have no such default in a saved file.
fn is_purple_pen_default(field: AppearanceField, text: &str) -> bool {
    matches!(
        (field, text),
        (AppearanceField::NumberFont, "Roboto")
            | (AppearanceField::AutoLegGap, "3.5")
            | (AppearanceField::ScaleSizes, "none")
            | (AppearanceField::Blend, "off")
            | (AppearanceField::DescriptionsPurple, "false")
            | (AppearanceField::OcadOverprint, "false")
    )
}

/// The punch card a [`card_text`] stands for.
pub fn card_of_text(text: &str) -> PunchCard {
    let mut card = PunchCard::default();
    for part in text.split(';') {
        match part.split_once('=') {
            Some(("rows", v)) => card.rows = v.parse().ok(),
            Some(("columns", v)) => card.columns = v.parse().ok(),
            Some(("left-to-right", v)) => card.left_to_right = v.parse().ok(),
            Some(("top-to-bottom", v)) => card.top_to_bottom = v.parse().ok(),
            _ => {}
        }
    }
    card
}

/// The field of each description column and of the column F text, under the keys `key` makes.
fn description_fields(
    out: &mut BTreeMap<FieldKey, FieldValue>,
    d: &ControlDescription,
    key: impl Fn(ControlField) -> FieldKey,
) {
    for (letter, column) in [
        ('c', &d.c),
        ('d', &d.d),
        ('e', &d.e),
        ('f', &d.f),
        ('g', &d.g),
        ('h', &d.h),
    ] {
        out.insert(
            key(ControlField::Column(letter)),
            FieldValue::Column(column.clone()),
        );
    }
    out.insert(
        key(ControlField::ColumnText),
        FieldValue::Column(d.f_text.clone()),
    );
}

fn circle_ranges(gaps: &[CircleGap]) -> Vec<(i64, i64)> {
    gaps.iter()
        .map(|g| {
            (
                (g.start * 1000.0).round() as i64,
                (g.end * 1000.0).round() as i64,
            )
        })
        .collect()
}

fn leg_ranges(gaps: &[LegGap]) -> Vec<(i64, i64)> {
    gaps.iter()
        .map(|g| {
            (
                (g.from * 1000.0).round() as i64,
                (g.to * 1000.0).round() as i64,
            )
        })
        .collect()
}

fn flag_code(part: Option<FlagPart>) -> Option<(u8, usize)> {
    part.map(|p| {
        let kind = match p.kind {
            FlagKind::Beginning => 0,
            FlagKind::End => 1,
            FlagKind::Middle => 2,
        };
        (kind, usize::from(p.bend))
    })
}

fn course_fields(
    out: &mut BTreeMap<FieldKey, FieldValue>,
    side: &Side<'_>,
    identity: usize,
    c: &Course,
) {
    let key = |f| FieldKey::Course(identity, f);
    out.insert(key(CourseField::Name), FieldValue::Name(c.name.clone()));
    out.insert(key(CourseField::Climb), FieldValue::Scale(c.climb_m));
    out.insert(
        key(CourseField::PrintScale),
        FieldValue::Scale(c.planned_print_scale),
    );
    out.insert(
        key(CourseField::SecondaryTitle),
        FieldValue::OptText(c.secondary_title.clone()),
    );
    out.insert(
        key(CourseField::LengthOverride),
        FieldValue::Length(c.length_override_m.map(|m| (m as f32).to_bits())),
    );
    out.insert(key(CourseField::Load), FieldValue::Scale(c.load));
    out.insert(
        key(CourseField::HideFromReports),
        FieldValue::Flag(c.hide_from_reports),
    );
    out.insert(
        key(CourseField::FirstNumber),
        FieldValue::Scale(Some(c.first_control_number)),
    );
    out.insert(key(CourseField::Lead), lead_value(side, c));
    if let CourseKind::Score { controls, .. } = &c.kind {
        out.insert(
            key(CourseField::ScoreColumn),
            FieldValue::Look(c.score_column.name().to_owned()),
        );
        // A `.ppen` holds a score course as its stops; the rest is the project's alone (ADR 0120).
        let mut chain = vec![side.special_identity(&c.start)];
        chain.extend(controls.iter().map(|sc| {
            side.by_code
                .get(sc.code.0.as_str())
                .and_then(|&i| side.controls[i])
        }));
        chain.push(side.special_identity(&c.finish));
        out.insert(
            key(CourseField::Stops),
            FieldValue::Stops(chain.into_iter().flatten().collect()),
        );
        return;
    }
    if let CourseKind::Forked { nodes, splits, .. } = &c.kind {
        let stop = |code: &str| {
            side.special_identity(code)
                .or_else(|| side.by_code.get(code).and_then(|&i| side.controls[i]))
        };
        out.insert(
            key(CourseField::Graph),
            FieldValue::Graph(
                nodes
                    .iter()
                    .map(|n| (stop(&n.control.0), n.next, n.split))
                    .collect(),
                splits
                    .iter()
                    .map(|s| {
                        (
                            s.kind == freemapper_courseplan_model::ForkKind::Loop,
                            s.end,
                            s.members.clone(),
                        )
                    })
                    .collect(),
            ),
        );
        return;
    }
    let CourseKind::Individual { controls } = &c.kind else {
        return;
    };
    let start = side.special_identity(&c.start);
    let finish = side.special_identity(&c.finish);
    // The stops in order, each with the leg that leaves it.
    let mut chain: Vec<Option<usize>> = vec![start];
    let mut legs = vec![(
        points(&c.start_bends),
        c.start_taped,
        flag_code(c.start_flag_part),
    )];
    let mut leg_gaps: Vec<Vec<(i64, i64)>> = vec![leg_ranges(&c.start_leg_gaps)];
    let mut visits: HashMap<usize, u32> = HashMap::new();
    for cc in controls {
        let found = side.by_code.get(cc.code.0.as_str()).copied();
        let id = found.and_then(|i| side.controls[i]);
        chain.push(id);
        legs.push((points(&cc.bends), cc.taped, flag_code(cc.flag_part)));
        leg_gaps.push(leg_ranges(&cc.leg_gaps));
        if let (Some(i), Some(id)) = (found, id) {
            let visit = visits.entry(id).or_insert(0);
            *visit += 1;
            let shown = cc.number.as_ref().or(side.imp.controls[i].number.as_ref());
            out.insert(
                key(CourseField::Number {
                    control: id,
                    visit: *visit,
                }),
                FieldValue::Number(shown.map(|n| {
                    (
                        (n.direction * 100.0).round() as i64,
                        (n.gap_mm * 100.0).round() as i64,
                    )
                })),
            );
            out.insert(
                key(CourseField::CircleGaps {
                    control: id,
                    visit: *visit,
                }),
                FieldValue::Ranges(circle_ranges(&cc.circle_gaps)),
            );
            out.insert(
                key(CourseField::Exchange {
                    control: id,
                    visit: *visit,
                }),
                FieldValue::Flag(cc.exchange),
            );
            out.insert(
                key(CourseField::Flip {
                    control: id,
                    visit: *visit,
                }),
                FieldValue::Flag(cc.flip),
            );
            out.insert(
                key(CourseField::SheetBefore {
                    control: id,
                    visit: *visit,
                }),
                FieldValue::OptText(cc.sheet_before.clone()),
            );
            out.insert(
                key(CourseField::SheetAfter {
                    control: id,
                    visit: *visit,
                }),
                FieldValue::OptText(cc.sheet_after.clone()),
            );
        }
    }
    chain.push(finish);
    out.insert(
        key(CourseField::FinishCircleGaps),
        FieldValue::Ranges(circle_ranges(&c.finish_circle_gaps)),
    );
    out.insert(
        key(CourseField::Stops),
        FieldValue::Stops(chain.iter().flatten().copied().collect()),
    );
    for (k, (bends, taped, part)) in legs.into_iter().enumerate() {
        if let (Some(from), Some(to)) = (chain[k], chain[k + 1]) {
            out.entry(FieldKey::Leg(from, to))
                .or_insert(FieldValue::Leg(bends, taped, part));
            out.entry(FieldKey::LegGaps(from, to))
                .or_insert(FieldValue::Ranges(leg_gaps[k].clone()));
        }
    }
}

/// The map issue point before the start of `c` as a field value.
fn lead_value(side: &Side<'_>, c: &Course) -> FieldValue {
    let lead = c.map_issue.as_ref();
    let identity = lead.and_then(|l| {
        let i = *side.by_code.get(l.code.0.as_str())?;
        side.controls[i]
    });
    FieldValue::Lead(
        identity,
        lead.map_or_else(Vec::new, |l| points(&l.bends)),
        lead.map_or_else(Vec::new, |l| leg_ranges(&l.leg_gaps)),
    )
}

/// All fields of one view.
fn collect(side: &Side<'_>) -> BTreeMap<FieldKey, FieldValue> {
    let mut out = BTreeMap::new();
    for (i, c) in side.imp.controls.iter().enumerate() {
        if let Some(identity) = side.controls[i] {
            control_fields(&mut out, identity, c);
        }
    }
    for (i, s) in side.imp.specials.iter().enumerate() {
        if let Some(identity) = side.specials[i] {
            let mut courses: Vec<usize> = s
                .courses()
                .iter()
                .filter_map(|n| side.courses[*side.course_by_name.get(n.as_str())?])
                .collect();
            courses.sort_unstable();
            courses.dedup();
            out.insert(
                FieldKey::Special(identity),
                FieldValue::Shape(special_points(s), courses),
            );
            if let Some(d) = s.description() {
                description_fields(&mut out, d, |f| FieldKey::SpecialColumn(identity, f));
            }
            if let SpecialObject::Start { sheet, .. } | SpecialObject::Finish { sheet, .. } = s {
                sheet_fields(&mut out, sheet, |f| FieldKey::SpecialColumn(identity, f));
            }
            if let SpecialObject::Text { text, size_mm, .. } = s {
                out.insert(
                    FieldKey::SpecialText(identity),
                    FieldValue::TextBox {
                        text: text.clone(),
                        size_cm: (size_mm * 100.0).round() as i64,
                    },
                );
            }
            for (field, value) in look_fields(s) {
                out.insert(
                    FieldKey::SpecialLook(identity, field),
                    FieldValue::Look(value),
                );
            }
        }
    }
    for (i, c) in side.imp.courses.iter().enumerate() {
        if let Some(identity) = side.courses[i] {
            course_fields(&mut out, side, identity, c);
        }
    }
    let settings = side.imp.descriptions.as_ref();
    out.insert(
        FieldKey::Event(EventField::Standard),
        FieldValue::OptText(
            settings
                .and_then(|d| d.standard)
                .map(|s| s.as_str().to_owned()),
        ),
    );
    out.insert(
        FieldKey::Event(EventField::PunchCard),
        FieldValue::OptText(
            side.imp
                .punch_card
                .as_ref()
                .filter(|c| !is_default_card(c))
                .map(card_text),
        ),
    );
    for field in AppearanceField::ALL {
        out.insert(
            FieldKey::Event(EventField::Appearance(field)),
            FieldValue::OptText(
                side.imp
                    .appearance
                    .as_ref()
                    .and_then(|a| a.text(field))
                    .filter(|text| !is_purple_pen_default(field, text)),
            ),
        );
    }
    out.insert(
        FieldKey::Event(EventField::Language),
        FieldValue::OptText(settings.and_then(|d| d.language.clone())),
    );
    for symbol in settings.into_iter().flat_map(|d| &d.symbols) {
        out.insert(
            FieldKey::Event(EventField::SymbolText(symbol_key(&symbol.symbol))),
            FieldValue::Symbol(Some(symbol.clone())),
        );
    }
    out
}

/// The special objects with a layer (not start or finish) that exist on base, ours and theirs, in the list order
/// of each side, as the field `FieldKey::SpecialOrder` (ADR 0130). With fewer than two there is nothing to order.
fn add_order(
    base: &mut Fields,
    ours: &mut Fields,
    theirs: &mut Fields,
    sides: &(Side<'_>, Side<'_>, Side<'_>),
    m: &Matching,
    v: &Views,
) {
    let layered = |imp: &PpenImport, i: usize| {
        !matches!(
            imp.specials[i],
            SpecialObject::Start { .. } | SpecialObject::Finish { .. }
        )
    };
    let common: BTreeSet<usize> = m
        .specials
        .iter()
        .enumerate()
        .filter(|(_, t)| match (t.base, t.ours, t.theirs) {
            (Some(b), Some(o), Some(th)) => {
                layered(&v.base, b) && layered(&v.ours, o) && layered(&v.theirs, th)
            }
            _ => false,
        })
        .map(|(identity, _)| identity)
        .collect();
    if common.len() < 2 {
        return;
    }
    let list = |side: &Side<'_>| -> Vec<usize> {
        (0..side.imp.specials.len())
            .filter_map(|i| side.specials[i])
            .filter(|identity| common.contains(identity))
            .map(|identity| side.special_offset + identity)
            .collect()
    };
    base.insert(FieldKey::SpecialOrder, FieldValue::Stops(list(&sides.0)));
    ours.insert(FieldKey::SpecialOrder, FieldValue::Stops(list(&sides.1)));
    theirs.insert(FieldKey::SpecialOrder, FieldValue::Stops(list(&sides.2)));
}

/// The object a field belongs to; legs belong to none.
fn owner(key: &FieldKey) -> Option<(ObjectKind, usize)> {
    match *key {
        FieldKey::Control(i, _) => Some((ObjectKind::Control, i)),
        FieldKey::Special(i)
        | FieldKey::SpecialColumn(i, _)
        | FieldKey::SpecialText(i)
        | FieldKey::SpecialLook(i, _) => Some((ObjectKind::Special, i)),
        FieldKey::Course(i, _) => Some((ObjectKind::Course, i)),
        FieldKey::Leg(..)
        | FieldKey::LegGaps(..)
        | FieldKey::Object(..)
        | FieldKey::Event(_)
        | FieldKey::SpecialOrder => None,
    }
}

type Fields = BTreeMap<FieldKey, FieldValue>;

fn field_outcome(key: FieldKey, base: &Fields, ours: &Fields, theirs: &Fields) -> FieldOutcome {
    let (b, o, t) = (base.get(&key), ours.get(&key), theirs.get(&key));
    let mut p = pick(b, o, t);
    let mut merged = None;
    if let (
        Pick::Conflict,
        FieldKey::Course(_, CourseField::Stops),
        Some(FieldValue::Stops(bs)),
        Some(FieldValue::Stops(os)),
        Some(FieldValue::Stops(ts)),
    ) = (p, key, b, o, t)
        && let Merged3::Clean(list) = diff3(bs, os, ts)
    {
        merged = Some(FieldValue::Stops(list));
        p = Pick::Both;
    }
    FieldOutcome {
        key,
        pick: p,
        base: b.cloned(),
        ours: o.cloned(),
        theirs: t.cloned(),
        merged,
    }
}

/// All field values of an object on one side; `keys` are the object's fields on any side.
fn whole(fields: &Fields, keys: &[FieldKey]) -> FieldValue {
    FieldValue::Object(keys.iter().filter_map(|k| fields.get(k).cloned()).collect())
}

/// Classifies every field of every matched object, then the legs.
///
/// An object that exists on only one of ours and theirs is one outcome on `FieldKey::Object`; if it was
/// deleted on one side and changed on the other, that outcome is a conflict and its fields are dropped.
/// `project` is read for D9's rule only: Purple Pen deleting a course that has classes is a conflict.
pub fn classify(v: &Views, m: &Matching, project: &Event) -> Vec<FieldOutcome> {
    let sides = (
        Side::new(&v.base, m, |t| t.base),
        Side::new(&v.ours, m, |t| t.ours),
        Side::new(&v.theirs, m, |t| t.theirs),
    );
    let (mut base, mut ours, mut theirs) =
        (collect(&sides.0), collect(&sides.1), collect(&sides.2));
    add_order(&mut base, &mut ours, &mut theirs, &sides, m, v);
    let mut groups: BTreeMap<(ObjectKind, usize), Vec<FieldKey>> = BTreeMap::new();
    let mut legs = Vec::new();
    let all: BTreeSet<FieldKey> = base
        .keys()
        .chain(ours.keys())
        .chain(theirs.keys())
        .copied()
        .collect();
    for key in all {
        match owner(&key) {
            Some(object) => groups.entry(object).or_default().push(key),
            None => legs.push(key),
        }
    }
    let mut out = Vec::new();
    for (kind, triples) in [
        (ObjectKind::Control, &m.controls),
        (ObjectKind::Special, &m.specials),
        (ObjectKind::Course, &m.courses),
    ] {
        for (identity, t) in triples.iter().enumerate() {
            let object = (kind, identity);
            if t.ours.is_some() && t.theirs.is_some() {
                for &key in groups.get(&object).into_iter().flatten() {
                    out.push(field_outcome(key, &base, &ours, &theirs));
                }
                continue;
            }
            let keys = groups.get(&object).map_or(&[][..], Vec::as_slice);
            let value = |present: bool, fields: &Fields| present.then(|| whole(fields, keys));
            let (b, o, th) = (
                value(t.base.is_some(), &base),
                value(t.ours.is_some(), &ours),
                value(t.theirs.is_some(), &theirs),
            );
            let mut p = pick(b.as_ref(), o.as_ref(), th.as_ref());
            if kind == ObjectKind::Course
                && p == Pick::Theirs
                && th.is_none()
                && let Some(oi) = t.ours
            {
                let name = &v.ours.courses[oi].name;
                if project
                    .courses
                    .iter()
                    .any(|c| &c.name == name && !c.classes.is_empty())
                {
                    p = Pick::Conflict;
                }
            }
            out.push(FieldOutcome {
                key: FieldKey::Object(kind, identity),
                pick: p,
                base: b,
                ours: o,
                theirs: th,
                merged: None,
            });
        }
    }
    for key in legs {
        let mut o = field_outcome(key, &base, &ours, &theirs);
        // D6: a leg that one side removed through its stops no longer exists; the other side's bends for
        // it are dropped (`apply` notes it), so the removal wins instead of asking.
        if o.pick == Pick::Conflict
            && o.ours.is_some() != o.theirs.is_some()
            && !matches!(o.key, FieldKey::Event(_))
        {
            o.pick = if o.ours.is_none() {
                Pick::Ours
            } else {
                Pick::Theirs
            };
        }
        out.push(o);
    }
    out
}

#[cfg(test)]
mod tests {
    use freemapper_courseplan_model::{
        ControlCode, ControlDescription, CourseControl, EventMeta, NumberPlacement, Sources,
    };

    use super::*;
    use crate::sync::matching::match_sides;

    fn ctl(code: &str, x: f64) -> Control {
        Control {
            issue_at: Default::default(),
            punch: None,
            code: ControlCode(code.to_owned()),
            kind: ControlKind::Control,
            map_mm: MapPoint { x, y: 0.0 },
            description: ControlDescription::default(),
            number: None,
            ppen_id: code.parse().ok(),
            sheet: Default::default(),
        }
    }

    #[test]
    fn the_place_of_a_map_issue_point_is_a_field_of_its_own() {
        let mut point = ctl("ISSUE1", 1.0);
        point.kind = ControlKind::MapIssue;
        let mut out = BTreeMap::new();
        control_fields(&mut out, 0, &point);
        let key = FieldKey::Control(0, ControlField::IssueAt);
        assert_eq!(out.get(&key), Some(&FieldValue::Column(None)));
        point.issue_at = IssueAt::Middle;
        control_fields(&mut out, 0, &point);
        assert_eq!(
            out.get(&key),
            Some(&FieldValue::Column(Some("middle".to_owned())))
        );
        // A normal control has no such field.
        let mut normal = BTreeMap::new();
        control_fields(&mut normal, 0, &ctl("31", 1.0));
        assert!(!normal.contains_key(&key));
    }

    fn cc(code: &str) -> CourseControl {
        CourseControl {
            exchange: false,
            flip: false,
            circle_gaps: Vec::new(),
            leg_gaps: Vec::new(),
            code: ControlCode(code.to_owned()),
            number: None,
            bends: vec![],
            taped: false,
            flag_part: None,
            sheet_after: None,
            sheet_before: None,
        }
    }

    fn course(name: &str, id: u32, codes: &[&str]) -> Course {
        Course {
            start_leg_gaps: Vec::new(),
            finish_circle_gaps: Vec::new(),
            name: name.to_owned(),
            classes: vec![],
            start: "S".to_owned(),
            finish: "F".to_owned(),
            start_bends: vec![],
            start_taped: false,
            print_area: None,
            climb_m: None,
            planned_print_scale: None,
            ppen_id: Some(id),
            kind: CourseKind::Individual {
                controls: codes.iter().map(|c| cc(c)).collect(),
            },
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

    fn ends() -> Vec<SpecialObject> {
        vec![
            SpecialObject::Start {
                id: "S".to_owned(),
                ppen_id: Some(100),
                map_mm: MapPoint { x: -5.0, y: 0.0 },
                description: Default::default(),
                sheet: Default::default(),
            },
            SpecialObject::Finish {
                id: "F".to_owned(),
                ppen_id: Some(101),
                map_mm: MapPoint { x: 99.0, y: 0.0 },
                description: Default::default(),
                sheet: Default::default(),
            },
        ]
    }

    fn import(controls: Vec<Control>, courses: Vec<Course>) -> PpenImport {
        PpenImport {
            punch_card: None,
            appearance: None,
            controls,
            specials: ends(),
            courses,
            notes: vec![],
            descriptions: None,
        }
    }

    fn views(base: PpenImport, ours: PpenImport, theirs: PpenImport) -> Views {
        Views {
            base,
            ours,
            theirs,
            theirs_notes: Vec::new(),
            ours_ids: Default::default(),
            ours_names: Default::default(),
            skipped: vec![],
        }
    }

    fn project(controls: Vec<Control>, courses: Vec<Course>) -> Event {
        Event {
            punch_card: None,
            appearance: None,
            format: 1,
            event: EventMeta {
                title: "t".to_owned(),
                date: None,
                organizer: None,
                discipline: Default::default(),
                rule_profile: "wkb-2026".to_owned(),
                rule_overlays: vec![],
                start_window_min: None,
            },
            sources: Sources {
                ppen_course_data: false,
                map: "m.omap".into(),
                ppen: None,
                ppen_extras: 0,
            },
            classes: vec![],
            controls,
            specials: ends(),
            courses,
            accepted_findings: vec![],
            sync: None,
            score: None,
            rejected_sites: Vec::new(),
            descriptions: None,
        }
    }

    fn run(v: &Views, p: &Event) -> (Matching, Vec<FieldOutcome>) {
        let m = match_sides(v, true);
        let out = classify(v, &m, p);
        (m, out)
    }

    fn empty_project() -> Event {
        project(vec![], vec![])
    }

    /// Identity of the control with `code`, or of the special object `S` or `F`.
    fn ident(v: &Views, m: &Matching, name: &str) -> usize {
        if name == "S" || name == "F" {
            let at = m
                .specials
                .iter()
                .position(|t| {
                    [(&v.base, t.base), (&v.ours, t.ours), (&v.theirs, t.theirs)]
                        .iter()
                        .any(|(imp, i)| i.is_some_and(|i| imp.specials[i].id() == name))
                })
                .unwrap();
            return m.controls.len() + at;
        }
        m.controls
            .iter()
            .position(|t| {
                [(&v.base, t.base), (&v.ours, t.ours), (&v.theirs, t.theirs)]
                    .iter()
                    .any(|(imp, i)| i.is_some_and(|i| imp.controls[i].code.0 == name))
            })
            .unwrap()
    }

    fn course_ident(v: &Views, m: &Matching, name: &str) -> usize {
        m.courses
            .iter()
            .position(|t| {
                [(&v.base, t.base), (&v.ours, t.ours), (&v.theirs, t.theirs)]
                    .iter()
                    .any(|(imp, i)| i.is_some_and(|i| imp.courses[i].name == name))
            })
            .unwrap()
    }

    fn of(out: &[FieldOutcome], key: FieldKey) -> &FieldOutcome {
        out.iter().find(|o| o.key == key).unwrap()
    }

    fn base3() -> Vec<Control> {
        vec![ctl("31", 10.0), ctl("34", 20.0)]
    }

    #[test]
    fn one_side_changes_are_taken() {
        let mut ours = base3();
        ours[0].map_mm.x = 11.0;
        let mut theirs = base3();
        theirs[1].map_mm.x = 21.0;
        let v = views(
            import(base3(), vec![]),
            import(ours, vec![]),
            import(theirs, vec![]),
        );
        let (m, out) = run(&v, &empty_project());
        let pos = |c: &str| FieldKey::Control(ident(&v, &m, c), ControlField::Position);
        assert_eq!(of(&out, pos("34")).pick, Pick::Theirs);
        assert_eq!(of(&out, pos("31")).pick, Pick::Ours);
    }

    #[test]
    fn same_change_both_sides_is_both() {
        let mut moved = base3();
        moved[0].map_mm.x = 12.0;
        let v = views(
            import(base3(), vec![]),
            import(moved.clone(), vec![]),
            import(moved, vec![]),
        );
        let (m, out) = run(&v, &empty_project());
        let key = FieldKey::Control(ident(&v, &m, "31"), ControlField::Position);
        assert_eq!(of(&out, key).pick, Pick::Both);
    }

    #[test]
    fn both_moved_differently_is_a_conflict() {
        let mut ours = base3();
        ours[0].map_mm.x = 11.0;
        let mut theirs = base3();
        theirs[0].map_mm.x = 13.0;
        let v = views(
            import(base3(), vec![]),
            import(ours, vec![]),
            import(theirs, vec![]),
        );
        let (m, out) = run(&v, &empty_project());
        let o = of(
            &out,
            FieldKey::Control(ident(&v, &m, "31"), ControlField::Position),
        );
        assert_eq!(o.pick, Pick::Conflict);
        assert_eq!(o.base, Some(FieldValue::Point(10_000, 0)));
        assert_eq!(o.ours, Some(FieldValue::Point(11_000, 0)));
        assert_eq!(o.theirs, Some(FieldValue::Point(13_000, 0)));
    }

    #[test]
    fn columns_merge_separately() {
        let mut ours = base3();
        ours[0].description.g = Some("5.1".to_owned());
        let mut theirs = base3();
        theirs[0].description.d = Some("1.8".to_owned());
        let v = views(
            import(base3(), vec![]),
            import(ours, vec![]),
            import(theirs, vec![]),
        );
        let (m, out) = run(&v, &empty_project());
        let id = ident(&v, &m, "31");
        let col = |c| FieldKey::Control(id, ControlField::Column(c));
        assert_eq!(of(&out, col('g')).pick, Pick::Ours);
        assert_eq!(of(&out, col('d')).pick, Pick::Theirs);
        assert_eq!(of(&out, col('h')).pick, Pick::Unchanged);
    }

    #[test]
    fn unrepresentable_symbol_survives_ppen_column_edit() {
        // The project holds a 2024-only symbol in column e. Purple Pen cannot hold it, so base and ours
        // lack it in the view, and the symbol is not touched by an edit of column d in the file.
        let mut held = ctl("31", 10.0);
        held.description.e = Some("2024-only".to_owned());
        let mut theirs = base3();
        theirs[0].description.d = Some("1.8".to_owned());
        let v = views(
            import(base3(), vec![]),
            import(base3(), vec![]),
            import(theirs, vec![]),
        );
        let (m, out) = run(&v, &project(vec![held], vec![]));
        let id = ident(&v, &m, "31");
        let col = |c| FieldKey::Control(id, ControlField::Column(c));
        assert_eq!(of(&out, col('e')).pick, Pick::Unchanged);
        assert_eq!(of(&out, col('d')).pick, Pick::Theirs);
    }

    #[test]
    fn shown_number_moves_per_stop() {
        let courses = || vec![course("A", 1, &["31", "34"]), course("B", 2, &["31"])];
        let mut theirs_courses = courses();
        if let CourseKind::Individual { controls } = &mut theirs_courses[0].kind {
            controls[0].number = Some(NumberPlacement {
                direction: 45.0,
                gap_mm: 1.5,
            });
        }
        let v = views(
            import(base3(), courses()),
            import(base3(), courses()),
            import(base3(), theirs_courses),
        );
        let (m, out) = run(&v, &empty_project());
        let c31 = ident(&v, &m, "31");
        let number = |course: &str| {
            FieldKey::Course(
                course_ident(&v, &m, course),
                CourseField::Number {
                    control: c31,
                    visit: 1,
                },
            )
        };
        let a = of(&out, number("A"));
        assert_eq!(a.pick, Pick::Theirs);
        assert_eq!(a.theirs, Some(FieldValue::Number(Some((4500, 150)))));
        assert_eq!(of(&out, number("B")).pick, Pick::Unchanged);
    }

    #[test]
    fn stops_both_changed_without_overlap_merge() {
        let mut base = base3();
        base.push(ctl("32", 30.0));
        let mut ours_controls = base.clone();
        ours_controls.push(ctl("40", 40.0));
        let mut theirs_controls = base.clone();
        theirs_controls.push(ctl("41", 50.0));
        let v = views(
            import(base, vec![course("A", 1, &["31", "34", "32"])]),
            import(
                ours_controls,
                vec![course("A", 1, &["31", "40", "34", "32"])],
            ),
            import(
                theirs_controls,
                vec![course("A", 1, &["31", "34", "32", "41"])],
            ),
        );
        let (m, out) = run(&v, &empty_project());
        let o = of(
            &out,
            FieldKey::Course(course_ident(&v, &m, "A"), CourseField::Stops),
        );
        assert_eq!(o.pick, Pick::Both);
        let expect: Vec<usize> = ["S", "31", "40", "34", "32", "41", "F"]
            .iter()
            .map(|n| ident(&v, &m, n))
            .collect();
        assert_eq!(o.merged, Some(FieldValue::Stops(expect)));
    }

    fn with35() -> Vec<Control> {
        vec![ctl("34", 20.0), ctl("35", 25.0)]
    }

    fn only_object(out: &[FieldOutcome]) -> &FieldOutcome {
        let objects: Vec<_> = out
            .iter()
            .filter(|o| matches!(o.key, FieldKey::Object(ObjectKind::Control, _)))
            .collect();
        assert_eq!(objects.len(), 1);
        objects[0]
    }

    #[test]
    fn deleted_in_ppen_edited_here_is_a_conflict() {
        let mut ours = with35();
        ours[1].map_mm.x = 26.0;
        let v = views(
            import(with35(), vec![]),
            import(ours, vec![]),
            import(vec![ctl("34", 20.0)], vec![]),
        );
        let (m, out) = run(&v, &empty_project());
        let id = ident(&v, &m, "35");
        let o = only_object(&out);
        assert_eq!(o.key, FieldKey::Object(ObjectKind::Control, id));
        assert_eq!(o.pick, Pick::Conflict);
        assert!(o.ours.is_some() && o.theirs.is_none());
        assert!(
            !out.iter()
                .any(|o| matches!(o.key, FieldKey::Control(i, _) if i == id))
        );
    }

    #[test]
    fn deleted_here_edited_in_ppen_is_a_conflict() {
        let mut theirs = with35();
        theirs[1].map_mm.x = 26.0;
        let v = views(
            import(with35(), vec![]),
            import(vec![ctl("34", 20.0)], vec![]),
            import(theirs, vec![]),
        );
        let (m, out) = run(&v, &empty_project());
        let id = ident(&v, &m, "35");
        let o = only_object(&out);
        assert_eq!(o.key, FieldKey::Object(ObjectKind::Control, id));
        assert_eq!(o.pick, Pick::Conflict);
        assert!(o.ours.is_none() && o.theirs.is_some());
        assert!(
            !out.iter()
                .any(|o| matches!(o.key, FieldKey::Control(i, _) if i == id))
        );
    }

    #[test]
    fn deleted_both_sides_is_both() {
        let v = views(
            import(with35(), vec![]),
            import(vec![ctl("34", 20.0)], vec![]),
            import(vec![ctl("34", 20.0)], vec![]),
        );
        let (_, out) = run(&v, &empty_project());
        assert_eq!(only_object(&out).pick, Pick::Both);
    }

    #[test]
    fn ppen_deleted_course_with_classes_is_a_conflict() {
        let a = || course("A", 1, &["34"]);
        let v = views(
            import(base3(), vec![a()]),
            import(base3(), vec![a()]),
            import(base3(), vec![]),
        );
        let mut with_classes = a();
        with_classes.classes = vec!["Offen".to_owned()];
        let (m, out) = run(&v, &project(vec![], vec![with_classes]));
        let key = FieldKey::Object(ObjectKind::Course, course_ident(&v, &m, "A"));
        assert_eq!(of(&out, key).pick, Pick::Conflict);
        let (_, out) = run(&v, &project(vec![], vec![a()]));
        assert_eq!(of(&out, key).pick, Pick::Theirs);
    }

    #[test]
    fn leg_is_event_wide() {
        let courses = || vec![course("A", 1, &["31", "34"]), course("B", 2, &["31", "34"])];
        let mut theirs = courses();
        for c in &mut theirs {
            if let CourseKind::Individual { controls } = &mut c.kind {
                controls[0].bends = vec![MapPoint { x: 15.0, y: 3.0 }];
            }
        }
        let v = views(
            import(base3(), courses()),
            import(base3(), courses()),
            import(base3(), theirs),
        );
        let (m, out) = run(&v, &empty_project());
        let (a, b) = (ident(&v, &m, "31"), ident(&v, &m, "34"));
        let legs: Vec<_> = out
            .iter()
            .filter(|o| o.key == FieldKey::Leg(a, b))
            .collect();
        assert_eq!(legs.len(), 1);
        assert_eq!(legs[0].pick, Pick::Theirs);
        assert_eq!(
            legs[0].theirs,
            Some(FieldValue::Leg(vec![(15_000, 3_000)], false, None))
        );
    }

    /// D6: a leg one side removed through its stops, bent on the other side, is dropped (with a note in
    /// `apply`), not a question.
    #[test]
    fn leg_removed_on_one_side_and_bent_on_the_other_is_not_a_conflict() {
        let mut bent = vec![course("A", 1, &["31", "34"])];
        if let CourseKind::Individual { controls } = &mut bent[0].kind {
            controls[0].bends = vec![MapPoint { x: 15.0, y: 3.0 }];
        }
        let v = views(
            import(base3(), vec![course("A", 1, &["31", "34"])]),
            import(base3(), vec![course("A", 1, &["34"])]),
            import(base3(), bent),
        );
        let (m, out) = run(&v, &empty_project());
        let (a, b) = (ident(&v, &m, "31"), ident(&v, &m, "34"));
        assert_eq!(of(&out, FieldKey::Leg(a, b)).pick, Pick::Ours);
        // And the other way round.
        let mut bent = vec![course("A", 1, &["31", "34"])];
        if let CourseKind::Individual { controls } = &mut bent[0].kind {
            controls[0].bends = vec![MapPoint { x: 15.0, y: 3.0 }];
        }
        let v = views(
            import(base3(), vec![course("A", 1, &["31", "34"])]),
            import(base3(), bent),
            import(base3(), vec![course("A", 1, &["34"])]),
        );
        let (m, out) = run(&v, &empty_project());
        let (a, b) = (ident(&v, &m, "31"), ident(&v, &m, "34"));
        assert_eq!(of(&out, FieldKey::Leg(a, b)).pick, Pick::Theirs);
    }
}
