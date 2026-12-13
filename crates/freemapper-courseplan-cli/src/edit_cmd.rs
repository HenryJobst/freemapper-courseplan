// SPDX-License-Identifier: AGPL-3.0-or-later

//! The edit commands: `control`, `special`, `class` and `course`. Each loads the project, applies one edit
//! from `freemapper_courseplan::edit`, saves, and prints one confirmation line from the catalog.
//! The map is read only where the operation checks a point against its extent.

use std::path::{Path, PathBuf};

use clap::{ArgGroup, Subcommand, ValueEnum};
use freemapper_courseplan::edit::{self, LegStart};
use freemapper_courseplan::map::{MapIndex, map_kind_for_file};
use freemapper_courseplan::numbers::{self, MAX_GAP_MM};
use freemapper_courseplan::omap::OmapError;
use freemapper_courseplan::omap::model::MapDocument;
use freemapper_courseplan::omap::read::read_map_file;
use freemapper_courseplan::rules::print_scale_of;
use freemapper_courseplan::text::{FluentValue, Lang, Localize, text};
use freemapper_courseplan_model::{
    Class, ControlCode, ControlDescription, ControlKind, Course, CourseControl, CourseKind,
    FlagKind, FlagPart, Flagging, MapPoint, NumberPlacement, ProjectFile, SpecialObject,
};

/// Why a command failed: a wrong call (exit code 2), a refused operation (exit code 1), or a
/// `check` that found an error (exit code 1; the findings are already printed).
#[derive(Debug)]
pub enum Failure {
    Usage(String),
    Error(String),
    Findings,
}

type Outcome = Result<(), Failure>;

// The help texts come from the catalog (see `localize_groups`), not from doc comments.
#[derive(Subcommand)]
pub enum ControlCmd {
    /// Add a control
    Add {
        project: PathBuf,
        #[arg(long, value_name = "X,Y", allow_hyphen_values = true)]
        at: String,
        #[arg(long)]
        code: Option<String>,
        #[arg(long)]
        crossing_point: bool,
        #[arg(long)]
        json: bool,
    },
    /// Move a control
    Move {
        project: PathBuf,
        code: String,
        #[arg(long, value_name = "X,Y", allow_hyphen_values = true)]
        at: String,
        #[arg(long, value_name = "NAME")]
        course: Option<String>,
        #[arg(long, value_name = "CODE", requires = "course")]
        new_code: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Change the code of a control
    Code {
        project: PathBuf,
        from: String,
        to: String,
        #[arg(long)]
        swap: bool,
        #[arg(long)]
        json: bool,
    },
    /// Remove a control
    Remove { project: PathBuf, code: String },
    /// Remove the controls no course uses
    Prune {
        project: PathBuf,
        #[arg(long)]
        dry_run: bool,
        #[arg(long)]
        json: bool,
    },
    /// Number the controls automatically
    Renumber {
        project: PathBuf,
        // Not called `start`: the catalog texts and the trimmed ids of the special objects use that name.
        #[arg(long = "start", value_name = "N")]
        first: Option<u32>,
        #[arg(long)]
        keep_invertible: bool,
        #[arg(long)]
        dry_run: bool,
        #[arg(long)]
        json: bool,
    },
    /// Set the description symbols of a control
    #[command(group(
        ArgGroup::new("change")
            .required(true)
            .multiple(true)
            .args(["c", "d", "e", "f", "g", "h", "f_text", "clear_f_text", "clear"])
    ))]
    Describe {
        project: PathBuf,
        code: String,
        #[arg(long, value_name = "ID")]
        c: Option<String>,
        #[arg(long, value_name = "ID")]
        d: Option<String>,
        #[arg(long, value_name = "ID")]
        e: Option<String>,
        #[arg(long, value_name = "ID")]
        f: Option<String>,
        #[arg(long, value_name = "ID")]
        g: Option<String>,
        #[arg(long, value_name = "ID")]
        h: Option<String>,
        #[arg(long, value_name = "TEXT", conflicts_with = "clear_f_text")]
        f_text: Option<String>,
        #[arg(long)]
        clear_f_text: bool,
        #[arg(long)]
        clear: bool,
    },
    /// Set or clear the number placement of a control
    #[command(group(
        ArgGroup::new("mode").required(true).args(["direction", "clear"])
    ))]
    Number {
        project: PathBuf,
        code: String,
        #[arg(long, value_name = "DEG", requires = "gap", allow_hyphen_values = true)]
        direction: Option<String>,
        #[arg(
            long,
            value_name = "MM",
            requires = "direction",
            allow_hyphen_values = true
        )]
        gap: Option<String>,
        #[arg(long, conflicts_with_all = ["direction", "gap"])]
        clear: bool,
    },
}

#[derive(Subcommand)]
pub enum SpecialCmd {
    /// Add a special object
    Add {
        project: PathBuf,
        #[arg(long, value_enum)]
        kind: SpecialKind,
        #[arg(long)]
        id: String,
        #[arg(
            long,
            value_name = "X,Y",
            allow_hyphen_values = true,
            conflicts_with = "point"
        )]
        at: Option<String>,
        #[arg(
            long,
            value_name = "X,Y",
            num_args = 1,
            action = clap::ArgAction::Append,
            allow_hyphen_values = true,
        )]
        point: Vec<String>,
        #[arg(long, value_name = "A,B", value_delimiter = ',')]
        courses: Vec<String>,
        #[arg(long, value_name = "TEXT")]
        text: Option<String>,
        #[arg(long, value_name = "MM")]
        size_mm: Option<f64>,
    },
    /// Change the text or the size of a text special object
    #[command(group(
        ArgGroup::new("change").required(true).multiple(true).args(["text", "size_mm"])
    ))]
    Text {
        project: PathBuf,
        id: String,
        #[arg(long, value_name = "TEXT")]
        text: Option<String>,
        #[arg(long, value_name = "MM")]
        size_mm: Option<f64>,
    },
    /// Move a special object
    Move {
        project: PathBuf,
        id: String,
        #[arg(long, value_name = "DX,DY", allow_hyphen_values = true)]
        by: String,
        #[arg(long)]
        json: bool,
    },
    /// Rotate a special object
    Rotate {
        project: PathBuf,
        id: String,
        #[arg(long, value_name = "DEGREES", allow_hyphen_values = true)]
        degrees: String,
        #[arg(long, value_name = "X,Y", allow_hyphen_values = true)]
        pivot: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Stretch a special object
    #[command(group(
        ArgGroup::new("factors").required(true).multiple(true).args(["factor", "factor_x", "factor_y"])
    ))]
    Stretch {
        project: PathBuf,
        id: String,
        #[arg(long, value_name = "F", allow_hyphen_values = true, conflicts_with_all = ["factor_x", "factor_y"])]
        factor: Option<String>,
        #[arg(long, value_name = "FX", allow_hyphen_values = true)]
        factor_x: Option<String>,
        #[arg(long, value_name = "FY", allow_hyphen_values = true)]
        factor_y: Option<String>,
        #[arg(long, value_name = "X,Y", allow_hyphen_values = true)]
        pivot: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Remove a special object
    Remove { project: PathBuf, id: String },
    /// Set the description of a start or finish
    #[command(group(
        ArgGroup::new("change")
            .required(true)
            .multiple(true)
            .args(["c", "d", "e", "f", "g", "h", "f_text", "clear_f_text", "clear"])
    ))]
    Describe {
        project: PathBuf,
        id: String,
        #[arg(long, value_name = "ID")]
        c: Option<String>,
        #[arg(long, value_name = "ID")]
        d: Option<String>,
        #[arg(long, value_name = "ID")]
        e: Option<String>,
        #[arg(long, value_name = "ID")]
        f: Option<String>,
        #[arg(long, value_name = "ID")]
        g: Option<String>,
        #[arg(long, value_name = "ID")]
        h: Option<String>,
        #[arg(long, value_name = "TEXT", conflicts_with = "clear_f_text")]
        f_text: Option<String>,
        #[arg(long)]
        clear_f_text: bool,
        #[arg(long)]
        clear: bool,
    },
    /// Set the courses a special object belongs to
    #[command(group(
        ArgGroup::new("target").required(true).args(["courses", "all"])
    ))]
    Courses {
        project: PathBuf,
        id: String,
        #[arg(value_name = "A,B")]
        courses: Option<String>,
        #[arg(long)]
        all: bool,
    },
}

#[derive(Subcommand)]
pub enum ClassCmd {
    /// Add a class
    Add {
        project: PathBuf,
        name: String,
        #[arg(long, value_name = "CAT")]
        rule_category: Option<String>,
        #[arg(long, value_name = "N")]
        starters: Option<String>,
    },
    /// Remove a class
    Remove { project: PathBuf, name: String },
    /// Change the rule category or the expected starters of a class
    #[command(group(
        ArgGroup::new("change")
            .required(true)
            .multiple(true)
            .args(["rule_category", "no_rule_category", "starters", "no_starters"])
    ))]
    Set {
        project: PathBuf,
        name: String,
        #[arg(long, value_name = "CAT", conflicts_with = "no_rule_category")]
        rule_category: Option<String>,
        #[arg(long)]
        no_rule_category: bool,
        #[arg(long, value_name = "N", conflicts_with = "no_starters")]
        starters: Option<String>,
        #[arg(long)]
        no_starters: bool,
    },
}

/// The part of a leg that `course leg --flag` marks.
#[derive(Clone, Copy, ValueEnum)]
pub enum FlagArg {
    Beginning,
    End,
    Middle,
}

impl From<FlagArg> for FlagKind {
    fn from(arg: FlagArg) -> Self {
        match arg {
            FlagArg::Beginning => FlagKind::Beginning,
            FlagArg::End => FlagKind::End,
            FlagArg::Middle => FlagKind::Middle,
        }
    }
}

#[derive(Subcommand)]
pub enum CourseCmd {
    /// Add an individual or a score course
    Add {
        project: PathBuf,
        name: String,
        #[arg(long, value_enum, default_value = "individual")]
        kind: CourseKindArg,
        #[arg(long, value_name = "MIN")]
        time_limit: Option<String>,
        #[arg(long, value_name = "N")]
        penalty: Option<String>,
        #[arg(long)]
        json: bool,
        #[arg(long, value_name = "ID")]
        start: String,
        #[arg(long, value_name = "ID")]
        finish: String,
        #[arg(long, value_name = "31,32", value_delimiter = ',')]
        controls: Vec<String>,
        #[arg(long, value_name = "A,B", value_delimiter = ',')]
        classes: Vec<String>,
        #[arg(long, value_name = "M")]
        climb: Option<String>,
        #[arg(long, value_name = "N")]
        print_scale: Option<String>,
    },
    /// Replace the controls of a course
    Controls {
        project: PathBuf,
        name: String,
        /// Codes in running order, separated by commas
        codes: String,
    },
    /// Rename a course
    Rename {
        project: PathBuf,
        from: String,
        to: String,
    },
    /// Copy a course under a new name
    Duplicate {
        project: PathBuf,
        from: String,
        to: String,
        #[arg(long)]
        json: bool,
    },
    /// Remove a course
    Remove { project: PathBuf, name: String },
    /// Set the bends and the flagging of one leg
    #[command(group(
        ArgGroup::new("leg").required(true).args(["from_start", "after"])
    ))]
    Leg {
        project: PathBuf,
        name: String,
        #[arg(long)]
        from_start: bool,
        #[arg(long, value_name = "N")]
        after: Option<String>,
        #[arg(
            long,
            value_name = "X,Y",
            num_args = 1,
            action = clap::ArgAction::Append,
            allow_hyphen_values = true,
        )]
        bend: Vec<String>,
        #[arg(long, conflicts_with = "flag")]
        taped: bool,
        #[arg(long, value_enum, requires = "flag_bend")]
        flag: Option<FlagArg>,
        #[arg(long, value_name = "N", requires = "flag", allow_hyphen_values = true)]
        flag_bend: Option<String>,
        #[arg(long, conflicts_with_all = ["taped", "flag"])]
        no_flag: bool,
    },
    /// Set the circle gaps or the leg gaps of a course
    #[command(group(
        ArgGroup::new("target")
            .required(true)
            .args(["control", "at_finish", "leg_after", "leg_from_start"])
    ))]
    #[command(group(ArgGroup::new("what").required(true).args(["range", "clear"])))]
    Gap {
        project: PathBuf,
        name: String,
        #[arg(long, value_name = "N")]
        control: Option<String>,
        #[arg(long = "finish")]
        at_finish: bool,
        #[arg(long, value_name = "N")]
        leg_after: Option<String>,
        #[arg(long)]
        leg_from_start: bool,
        #[arg(
            long,
            value_name = "A,B",
            num_args = 1,
            action = clap::ArgAction::Append,
            allow_hyphen_values = true,
        )]
        range: Vec<String>,
        #[arg(long)]
        clear: bool,
        #[arg(long, conflicts_with_all = ["leg_after", "leg_from_start"])]
        no_same_scale: bool,
    },
    /// Change classes, climb or print scale of a course
    #[command(group(
        ArgGroup::new("change")
            .required(true)
            .multiple(true)
            .args([
                "classes", "climb", "no_climb", "print_scale", "no_print_scale",
                "secondary_title", "no_secondary_title", "length", "no_length", "load",
                "no_load", "hide_from_reports", "show_in_reports", "first_number",
            ])
    ))]
    Set {
        project: PathBuf,
        name: String,
        #[arg(long, value_name = "A,B", value_delimiter = ',')]
        classes: Option<Vec<String>>,
        #[arg(long, value_name = "M", conflicts_with = "no_climb")]
        climb: Option<String>,
        #[arg(long)]
        no_climb: bool,
        #[arg(long, value_name = "N", conflicts_with = "no_print_scale")]
        print_scale: Option<String>,
        #[arg(long)]
        no_print_scale: bool,
        #[arg(
            long,
            value_name = "TEXT",
            conflicts_with = "no_secondary_title",
            allow_hyphen_values = true
        )]
        secondary_title: Option<String>,
        #[arg(long)]
        no_secondary_title: bool,
        #[arg(
            long,
            value_name = "M",
            conflicts_with = "no_length",
            allow_hyphen_values = true
        )]
        length: Option<String>,
        #[arg(long)]
        no_length: bool,
        #[arg(
            long,
            value_name = "N",
            conflicts_with = "no_load",
            allow_hyphen_values = true
        )]
        load: Option<String>,
        #[arg(long)]
        no_load: bool,
        #[arg(long, conflicts_with = "show_in_reports")]
        hide_from_reports: bool,
        #[arg(long)]
        show_in_reports: bool,
        #[arg(long, value_name = "N", allow_hyphen_values = true)]
        first_number: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Set or clear the number placement of one control of a course
    #[command(group(
        ArgGroup::new("mode").required(true).args(["direction", "clear"])
    ))]
    Number {
        project: PathBuf,
        name: String,
        #[arg(long, value_name = "N")]
        after: String,
        #[arg(long, value_name = "DEG", requires = "gap", allow_hyphen_values = true)]
        direction: Option<String>,
        #[arg(
            long,
            value_name = "MM",
            requires = "direction",
            allow_hyphen_values = true
        )]
        gap: Option<String>,
        #[arg(long, conflicts_with_all = ["direction", "gap"])]
        clear: bool,
    },
    /// Place the control numbers of a course
    Numbers {
        project: PathBuf,
        name: String,
        #[arg(long)]
        overwrite: bool,
    },
}

/// The kinds of `course add`, named as on the command line.
#[derive(Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum CourseKindArg {
    Individual,
    Score,
}

/// The kinds of `special add`, named as on the command line.
#[derive(Clone, Copy, ValueEnum)]
pub enum SpecialKind {
    Start,
    Finish,
    MarkedRoute,
    OutOfBounds,
    ForbiddenRoute,
    DangerousArea,
    FirstAid,
    Water,
    Boundary,
    Line,
    #[value(alias = "white_out")]
    WhiteOut,
    Text,
}

impl SpecialKind {
    fn word_id(self) -> &'static str {
        match self {
            Self::Start => "word-special-start",
            Self::Finish => "word-special-finish",
            Self::MarkedRoute => "word-special-marked-route",
            Self::OutOfBounds => "word-special-out-of-bounds",
            Self::ForbiddenRoute => "word-special-forbidden-route",
            Self::DangerousArea => "word-special-dangerous-area",
            Self::FirstAid => "word-special-first-aid",
            Self::Water => "word-special-water",
            Self::Boundary => "word-special-boundary",
            Self::Line => "word-special-line",
            Self::WhiteOut => "word-special-white-out",
            Self::Text => "word-special-text",
        }
    }
}

/// Arguments that hold codes, ids or names, or lists of them. Their values lose surrounding white
/// space, each list item on its own, so `--controls "31, 32"` means 31 and 32.
const TRIMMED: [&str; 18] = [
    "code", "id", "name", "start", "finish", "controls", "classes", "courses", "rule", "course",
    "leg", "base", "overlay", "from", "to", "a", "b", "codes",
];

fn trimmed(value: &str) -> Result<String, std::convert::Infallible> {
    Ok(value.trim().to_owned())
}

/// The command groups whose texts [`localize_groups`] sets.
pub const GROUPS: [&str; 10] = [
    "control", "special", "class", "course", "score", "finding", "event", "list", "report", "map",
];

/// Sets the catalog texts on the command groups and everything below them, and the trimming
/// value parser on the arguments in [`TRIMMED`].
pub fn localize_groups(root: clap::Command, lang: &Lang) -> clap::Command {
    let mut root = root;
    for group in GROUPS {
        root = root.mut_subcommand(group, |g| {
            let g = g.about(text(lang, &format!("cli-help-{group}"), &[]));
            localize_subcommands(g, lang, group, group)
        });
    }
    root
}

/// Sets the catalog texts on the subcommands of `parent`, whose path in the catalog is `path`
/// (`score-link`), and recurses into groups of the second level.
fn localize_subcommands(
    parent: clap::Command,
    lang: &Lang,
    group: &str,
    path: &str,
) -> clap::Command {
    let subs: Vec<String> = parent
        .get_subcommands()
        .map(|s| s.get_name().to_owned())
        .collect();
    let mut parent = parent;
    for sub in subs {
        let path = format!("{path}-{sub}");
        parent = parent.mut_subcommand(&sub, |s| {
            let s = s
                .about(text(lang, &format!("cli-help-{path}"), &[]))
                .mut_args(|a| {
                    let a = if TRIMMED.contains(&a.get_id().as_str()) {
                        a.value_parser(trimmed)
                    } else {
                        a
                    };
                    let id = match a.get_id().as_str() {
                        "project" => "cli-arg-info-project".to_owned(),
                        "code" if path != "control-add" => "cli-arg-edit-code".to_owned(),
                        "name" if group == "course" || group == "score" => {
                            "cli-arg-edit-course".to_owned()
                        }
                        "json" if group == "score" => "cli-arg-score-json".to_owned(),
                        "a" | "b" if group == "score" => {
                            format!("cli-arg-score-link-{}", a.get_id())
                        }
                        name => format!("cli-arg-{path}-{}", name.replace('_', "-")),
                    };
                    a.help(text(lang, &id, &[]))
                });
            localize_subcommands(s, lang, group, &path)
        });
    }
    parent
}

/// One line per code warning of a tool answer (`warnings: [{code, rule}]`).
fn say_warnings(lang: &Lang, value: &serde_json::Value) {
    for warning in value["warnings"].as_array().into_iter().flatten() {
        let code = warning["code"].as_str().unwrap_or_default().to_owned();
        let rule = warning["rule"]
            .as_str()
            .unwrap_or_default()
            .replace('_', "-");
        say(
            lang,
            &format!("cli-edit-code-warning-{rule}"),
            &[("code", v(code))],
        );
    }
}

/// The columns of a description for the confirmation line: `C 1.3, D 5.2, F text 5x5`, or the word for none.
fn describe_columns(lang: &Lang, description: &ControlDescription) -> String {
    let columns: Vec<String> = [
        ("C", &description.c),
        ("D", &description.d),
        ("E", &description.e),
        ("F", &description.f),
        ("G", &description.g),
        ("H", &description.h),
    ]
    .into_iter()
    .filter_map(|(name, id)| id.as_ref().map(|id| format!("{name} {id}")))
    .chain(
        description
            .f_text
            .as_ref()
            .map(|t| format!("{} {t}", text(lang, "word-f-text", &[]))),
    )
    .collect();
    if columns.is_empty() {
        text(lang, "word-empty", &[])
    } else {
        columns.join(", ")
    }
}

fn v(value: impl Into<String>) -> FluentValue<'static> {
    FluentValue::from(value.into())
}

/// A number without trailing zeros: `12.5`, `-30`, `0`.
fn fmt(x: f64) -> String {
    if x == 0.0 {
        "0".to_owned()
    } else {
        x.to_string()
    }
}

fn parse_number(lang: &Lang, value: &str) -> Result<f64, Failure> {
    match value.parse::<f64>() {
        Ok(x) if x.is_finite() => Ok(x),
        _ => Err(Failure::Usage(text(
            lang,
            "cli-edit-bad-number",
            &[("value", v(value))],
        ))),
    }
}

/// A number placement from `--direction` and `--gap`: the direction brought into [0, 360), the gap
/// more than 0 and at most [`MAX_GAP_MM`] print mm.
fn parse_placement(lang: &Lang, direction: &str, gap: &str) -> Result<NumberPlacement, Failure> {
    let direction = numbers::normalize_direction(parse_number(lang, direction)?);
    let gap_mm = parse_number(lang, gap)?;
    if !numbers::gap_in_range(gap_mm) {
        return Err(Failure::Usage(text(
            lang,
            "cli-edit-bad-gap",
            &[("value", v(gap)), ("max", v(fmt(MAX_GAP_MM)))],
        )));
    }
    Ok(NumberPlacement { direction, gap_mm })
}

pub fn parse_count(lang: &Lang, value: &str) -> Result<u32, Failure> {
    value
        .parse::<u32>()
        .map_err(|_| Failure::Usage(text(lang, "cli-edit-bad-count", &[("value", v(value))])))
}

/// `X,Y` in map millimetres with a dot as decimal separator.
pub(crate) fn parse_point(lang: &Lang, value: &str) -> Result<MapPoint, Failure> {
    let parsed = value.split_once(',').and_then(|(x, y)| {
        let x = x.parse::<f64>().ok().filter(|x| x.is_finite())?;
        let y = y.parse::<f64>().ok().filter(|y| y.is_finite())?;
        Some(MapPoint { x, y })
    });
    parsed.ok_or_else(|| Failure::Usage(text(lang, "cli-edit-bad-point", &[("value", v(value))])))
}

pub fn load(lang: &Lang, path: &Path) -> Result<ProjectFile, Failure> {
    ProjectFile::load(path).map_err(|e| Failure::Error(e.localize(lang)))
}

/// Projects the in-process test hook touches (debug builds, tests only).
#[cfg(debug_assertions)]
pub(crate) static TEST_TOUCH: std::sync::Mutex<Vec<std::path::PathBuf>> =
    std::sync::Mutex::new(Vec::new());

/// The test hook of debug builds: appends a comment to the project file between the load and the
/// save, as another program writing at that moment would. Set by the environment variable
/// `FREEMAPPER_TEST_TOUCH_PROJECT` (CLI tests) or by a path in [`TEST_TOUCH`] (editor tests). It does
/// not exist in release builds.
#[cfg(debug_assertions)]
pub(crate) fn test_touch_project(path: &Path) {
    use std::io::Write;
    let listed = TEST_TOUCH
        .lock()
        .is_ok_and(|paths| paths.iter().any(|p| p == path));
    if (listed || std::env::var_os("FREEMAPPER_TEST_TOUCH_PROJECT").is_some())
        && let Ok(mut file) = std::fs::OpenOptions::new().append(true).open(path)
    {
        let _ = file.write_all(b"\n# touched\n");
    }
}

#[cfg(not(debug_assertions))]
pub(crate) fn test_touch_project(_path: &Path) {}

pub fn save(lang: &Lang, project: &mut ProjectFile) -> Outcome {
    test_touch_project(&project.path);
    project.save().map_err(|e| Failure::Error(e.localize(lang)))
}

/// The project's map.
pub fn read_map(lang: &Lang, project: &ProjectFile) -> Result<MapDocument, Failure> {
    let map_path = project.map_path();
    read_map_file(&map_path).map_err(|e| Failure::Error(map_load_error(lang, &map_path, e)))
}

/// The text for a map that cannot be read.
pub fn map_load_error(lang: &Lang, map_path: &Path, error: OmapError) -> String {
    text(
        lang,
        "error-init-map",
        &[
            ("path", v(map_path.display().to_string())),
            ("source", v(error.localize(lang))),
        ],
    )
}

/// The extent of the project's map, for checking points against it.
pub fn map_extent(
    lang: &Lang,
    project: &ProjectFile,
) -> Result<Option<(MapPoint, MapPoint)>, Failure> {
    Ok(MapIndex::from_document(&read_map(lang, project)?).extent())
}

fn refused(lang: &Lang, e: edit::EditError) -> Failure {
    Failure::Error(e.localize(lang))
}

pub fn control(lang: &Lang, cmd: ControlCmd) -> Outcome {
    match cmd {
        ControlCmd::Add {
            project,
            at,
            code,
            crossing_point,
            json,
        } => {
            let at = parse_point(lang, &at)?;
            let mut file = load(lang, &project)?;
            let extent = map_extent(lang, &file)?;
            let kind = if crossing_point {
                ControlKind::CrossingPoint
            } else {
                ControlKind::Control
            };
            let (x, y) = (fmt(at.x), fmt(at.y));
            let code = edit::add_control(&mut file.event, extent, at, code.map(ControlCode), kind)
                .map_err(|e| refused(lang, e))?;
            save(lang, &mut file)?;
            let warnings = edit::code_warnings(&code);
            if json {
                let value = serde_json::json!({
                    "ok": true,
                    "code": code.0,
                    "warnings": crate::mcp::warnings_json(&warnings),
                });
                return crate::query_cmd::print_json(&value);
            }
            let id = if crossing_point {
                "cli-edit-crossing-point-added"
            } else {
                "cli-edit-control-added"
            };
            say(lang, id, &[("code", v(code.0)), ("x", v(x)), ("y", v(y))]);
            say_warnings(
                lang,
                &serde_json::json!({
                    "warnings": crate::mcp::warnings_json(&warnings),
                }),
            );
        }
        ControlCmd::Move {
            project,
            code,
            at,
            course,
            new_code,
            json,
        } => {
            let point = parse_point(lang, &at)?;
            let (x, y) = (fmt(point.x), fmt(point.y));
            let mut args = serde_json::json!({
                "code": code,
                "at": { "x": point.x, "y": point.y },
            });
            if let Some(name) = &course {
                args["course"] = serde_json::json!(name);
            }
            if let Some(new_code) = &new_code {
                args["new_code"] = serde_json::json!(new_code);
            }
            let value = crate::query_cmd::run_tool(lang, &project, "move_control", args)?;
            if json {
                return crate::query_cmd::print_json(&value);
            }
            if value["split"].as_bool() == Some(true) {
                say(
                    lang,
                    "cli-edit-control-moved-split",
                    &[
                        ("name", v(course.unwrap_or_default())),
                        ("from", v(code)),
                        (
                            "code",
                            v(value["code"].as_str().unwrap_or_default().to_owned()),
                        ),
                        ("x", v(x)),
                        ("y", v(y)),
                    ],
                );
            } else {
                say(
                    lang,
                    "cli-edit-control-moved",
                    &[("code", v(code)), ("x", v(x)), ("y", v(y))],
                );
            }
            say_cleared_json(lang, &value);
        }
        ControlCmd::Code {
            project,
            from,
            to,
            swap,
            json,
        } => {
            let mut args = serde_json::json!({ "from": from, "to": to });
            if swap {
                args["swap"] = serde_json::json!(true);
            }
            let value = crate::query_cmd::run_tool(lang, &project, "set_control_code", args)?;
            if json {
                return crate::query_cmd::print_json(&value);
            }
            if let Some(other) = value["swapped_with"].as_str() {
                say(
                    lang,
                    "cli-edit-control-code-swapped",
                    &[("from", v(from)), ("to", v(other.to_owned()))],
                );
            } else {
                let id = if from == to {
                    "cli-edit-control-code-unchanged"
                } else {
                    "cli-edit-control-code-changed"
                };
                say(lang, id, &[("from", v(from)), ("to", v(to))]);
            }
            say_warnings(lang, &value);
        }
        ControlCmd::Remove { project, code } => {
            let mut file = load(lang, &project)?;
            let removed = edit::remove_control(&mut file.event, &ControlCode(code.clone()))
                .map_err(|e| refused(lang, e))?;
            save(lang, &mut file)?;
            if removed.courses.is_empty() {
                say(lang, "cli-edit-control-removed", &[("code", v(code))]);
            } else {
                let courses = removed.courses.join(", ");
                say(
                    lang,
                    "cli-edit-control-removed-from",
                    &[("code", v(code)), ("courses", v(courses))],
                );
            }
            say_cleared(lang, &removed.cleared);
            say_dropped(lang, &removed.dropped);
        }
        ControlCmd::Prune {
            project,
            dry_run,
            json,
        } => {
            let args = serde_json::json!({ "dry_run": dry_run });
            let value = crate::query_cmd::run_tool(lang, &project, "remove_unused_controls", args)?;
            if json {
                return crate::query_cmd::print_json(&value);
            }
            let codes: Vec<&str> = value["removed"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|c| c.as_str())
                .collect();
            if codes.is_empty() {
                say(lang, "cli-edit-prune-none", &[]);
            } else {
                let id = if dry_run {
                    "cli-edit-prune-would"
                } else {
                    "cli-edit-pruned"
                };
                say(lang, id, &[("codes", v(codes.join(", ")))]);
            }
        }
        ControlCmd::Renumber {
            project,
            first,
            keep_invertible,
            dry_run,
            json,
        } => {
            let mut args = serde_json::json!({ "dry_run": dry_run });
            if let Some(first) = first {
                args["start"] = serde_json::json!(first);
            }
            if keep_invertible {
                args["keep_invertible"] = serde_json::json!(true);
            }
            let value = crate::query_cmd::run_tool(lang, &project, "renumber_controls", args)?;
            if json {
                return crate::query_cmd::print_json(&value);
            }
            let changes = value["changes"].as_array().cloned().unwrap_or_default();
            if changes.is_empty() {
                say(lang, "cli-edit-renumber-none", &[]);
            } else {
                let id = if dry_run {
                    "cli-edit-renumber-would"
                } else {
                    "cli-edit-renumbered"
                };
                say(lang, id, &[]);
                for change in &changes {
                    let side = |key: &str| v(change[key].as_str().unwrap_or_default().to_owned());
                    say(
                        lang,
                        "cli-edit-renumber-change",
                        &[("from", side("from")), ("to", side("to"))],
                    );
                }
            }
        }
        ControlCmd::Describe {
            project,
            code,
            c,
            d,
            e,
            f,
            g,
            h,
            f_text,
            clear_f_text,
            clear,
        } => {
            let mut file = load(lang, &project)?;
            let key = ControlCode(code.clone());
            let current = file
                .event
                .controls
                .iter()
                .find(|x| x.code == key)
                .map(|x| x.description.clone());
            // An unknown code is reported by the edit operation below.
            let mut description = if clear {
                ControlDescription::default()
            } else {
                current.unwrap_or_default()
            };
            for (slot, new) in [
                (&mut description.c, c),
                (&mut description.d, d),
                (&mut description.e, e),
                (&mut description.f, f),
                (&mut description.g, g),
                (&mut description.h, h),
            ] {
                if new.is_some() {
                    *slot = new;
                }
            }
            if clear_f_text {
                description.f_text = None;
            } else if f_text.is_some() {
                description.f_text = f_text;
            }
            edit::describe_control(&mut file.event, &key, description.clone())
                .map_err(|e| refused(lang, e))?;
            save(lang, &mut file)?;
            // The library trims the text and drops an empty one; show what is stored.
            let stored = file
                .event
                .controls
                .iter()
                .find(|x| x.code == key)
                .map_or(description, |x| x.description.clone());
            let description = stored;
            let columns = describe_columns(lang, &description);
            say(
                lang,
                "cli-edit-control-described",
                &[("code", v(code)), ("columns", v(columns))],
            );
        }
        ControlCmd::Number {
            project,
            code,
            direction,
            gap,
            clear,
        } => {
            let placement = match (direction, gap) {
                (Some(direction), Some(gap)) if !clear => {
                    Some(parse_placement(lang, &direction, &gap)?)
                }
                _ => None,
            };
            let mut file = load(lang, &project)?;
            edit::set_central_number(
                &mut file.event,
                &ControlCode(code.clone()),
                placement.clone(),
            )
            .map_err(|e| refused(lang, e))?;
            save(lang, &mut file)?;
            match placement {
                Some(p) => say(
                    lang,
                    "cli-edit-number-set",
                    &[
                        ("code", v(code)),
                        ("direction", v(fmt(p.direction))),
                        ("gap", v(fmt(p.gap_mm))),
                    ],
                ),
                None => say(lang, "cli-edit-number-cleared", &[("code", v(code))]),
            }
        }
    }
    Ok(())
}

pub fn special(lang: &Lang, cmd: SpecialCmd) -> Outcome {
    match cmd {
        SpecialCmd::Add {
            project,
            kind,
            id,
            at,
            point: points,
            courses,
            text: text_arg,
            size_mm,
        } => {
            let courses = codes(courses);
            let kind_word = text(lang, kind.word_id(), &[]);
            let wrong =
                |id: &str| Failure::Usage(text(lang, id, &[("kind", v(kind_word.clone()))]));
            let is_point = matches!(
                kind,
                SpecialKind::Start
                    | SpecialKind::Finish
                    | SpecialKind::FirstAid
                    | SpecialKind::Water
                    | SpecialKind::Text
            );
            let is_text = matches!(kind, SpecialKind::Text);
            if is_text && text_arg.is_none() {
                return Err(wrong("cli-edit-text-needs-text"));
            }
            if !is_text && (text_arg.is_some() || size_mm.is_some()) {
                return Err(wrong("cli-edit-text-only-for-text"));
            }
            if is_point && (at.is_none() || !points.is_empty()) {
                return Err(wrong("cli-edit-kind-needs-at"));
            }
            if !is_point && (at.is_some() || points.is_empty()) {
                return Err(wrong("cli-edit-kind-needs-points"));
            }
            if matches!(kind, SpecialKind::Start | SpecialKind::Finish) && !courses.is_empty() {
                return Err(wrong("cli-edit-no-courses-for-kind"));
            }
            let at = at.map(|a| parse_point(lang, &a)).transpose()?;
            let points = points
                .iter()
                .map(|p| parse_point(lang, p))
                .collect::<Result<Vec<_>, _>>()?;
            let shown = match &at {
                Some(p) => (fmt(p.x), fmt(p.y)),
                None => (String::new(), String::new()),
            };
            let count = points.len();
            let id_copy = id.clone();
            let map_mm = || at.clone().unwrap_or(MapPoint { x: 0.0, y: 0.0 });
            let special = match kind {
                SpecialKind::Start => SpecialObject::Start {
                    id,
                    ppen_id: None,
                    map_mm: map_mm(),
                    description: Default::default(),
                },
                SpecialKind::Finish => SpecialObject::Finish {
                    id,
                    ppen_id: None,
                    map_mm: map_mm(),
                    description: Default::default(),
                },
                SpecialKind::FirstAid => SpecialObject::FirstAid {
                    id,
                    ppen_id: None,
                    map_mm: map_mm(),
                    courses,
                },
                SpecialKind::Water => SpecialObject::Water {
                    id,
                    ppen_id: None,
                    map_mm: map_mm(),
                    courses,
                },
                SpecialKind::MarkedRoute => SpecialObject::MarkedRoute {
                    id,
                    ppen_id: None,
                    points,
                    courses,
                },
                SpecialKind::ForbiddenRoute => SpecialObject::ForbiddenRoute {
                    id,
                    ppen_id: None,
                    points,
                    courses,
                },
                SpecialKind::OutOfBounds => SpecialObject::OutOfBoundsArea {
                    id,
                    ppen_id: None,
                    polygon: points,
                    courses,
                },
                SpecialKind::DangerousArea => SpecialObject::DangerousArea {
                    id,
                    ppen_id: None,
                    polygon: points,
                    courses,
                },
                SpecialKind::Boundary => SpecialObject::Boundary {
                    id,
                    ppen_id: None,
                    points,
                    courses,
                },
                SpecialKind::Line => SpecialObject::Line {
                    id,
                    ppen_id: None,
                    points,
                    courses,
                },
                SpecialKind::WhiteOut => SpecialObject::WhiteOut {
                    id,
                    ppen_id: None,
                    polygon: points,
                    courses,
                },
                SpecialKind::Text => SpecialObject::Text {
                    id,
                    ppen_id: None,
                    map_mm: map_mm(),
                    text: text_arg.unwrap_or_default(),
                    size_mm: size_mm.unwrap_or(edit::DEFAULT_TEXT_SIZE_MM),
                    courses,
                },
            };
            let mut file = load(lang, &project)?;
            let extent = map_extent(lang, &file)?;
            edit::add_special(&mut file.event, extent, special).map_err(|e| refused(lang, e))?;
            save(lang, &mut file)?;
            let common = [("kind", v(kind_word)), ("id", v(id_copy))];
            if is_point {
                let mut args = common.to_vec();
                args.push(("x", v(shown.0)));
                args.push(("y", v(shown.1)));
                say(lang, "cli-edit-special-added-at", &args);
            } else {
                let mut args = common.to_vec();
                args.push(("count", FluentValue::from(count)));
                say(lang, "cli-edit-special-added-points", &args);
            }
        }
        SpecialCmd::Text {
            project,
            id,
            text: new_text,
            size_mm,
        } => {
            let mut file = load(lang, &project)?;
            edit::set_special_text(&mut file.event, &id, new_text, size_mm)
                .map_err(|e| refused(lang, e))?;
            save(lang, &mut file)?;
            // The library rounds the size; show what is stored.
            if let Some(SpecialObject::Text {
                text: stored,
                size_mm: stored_size,
                ..
            }) = file.event.specials.iter().find(|s| s.id() == id)
            {
                say(
                    lang,
                    "cli-edit-special-text-set",
                    &[
                        ("id", v(id.clone())),
                        ("text", v(stored.clone())),
                        ("size", v(fmt(*stored_size))),
                    ],
                );
            }
        }
        SpecialCmd::Move {
            project,
            id,
            by,
            json,
        } => {
            let by = parse_point(lang, &by)?;
            let value = crate::query_cmd::run_tool(
                lang,
                &project,
                "move_special",
                serde_json::json!({ "id": id, "dx": by.x, "dy": by.y }),
            )?;
            if json {
                return crate::query_cmd::print_json(&value);
            }
            say(
                lang,
                "cli-edit-special-moved",
                &[("id", v(id)), ("dx", v(fmt(by.x))), ("dy", v(fmt(by.y)))],
            );
        }
        SpecialCmd::Rotate {
            project,
            id,
            degrees,
            pivot,
            json,
        } => {
            let degrees = parse_number(lang, &degrees)?;
            let mut args = serde_json::json!({ "id": id, "degrees": degrees });
            if let Some(pivot) = pivot {
                let pivot = parse_point(lang, &pivot)?;
                args["pivot"] = serde_json::json!({ "x": pivot.x, "y": pivot.y });
            }
            let value = crate::query_cmd::run_tool(lang, &project, "rotate_special", args)?;
            if json {
                return crate::query_cmd::print_json(&value);
            }
            say(
                lang,
                "cli-edit-special-rotated",
                &[("id", v(id)), ("degrees", v(fmt(degrees)))],
            );
        }
        SpecialCmd::Stretch {
            project,
            id,
            factor,
            factor_x,
            factor_y,
            pivot,
            json,
        } => {
            let parse = |value: Option<String>| value.map(|f| parse_number(lang, &f)).transpose();
            let factor = parse(factor)?;
            let (fx, fy) = match factor {
                Some(f) => (f, f),
                None => (
                    parse(factor_x)?.unwrap_or(1.0),
                    parse(factor_y)?.unwrap_or(1.0),
                ),
            };
            let mut args = serde_json::json!({ "id": id, "factor_x": fx, "factor_y": fy });
            if let Some(pivot) = pivot {
                let pivot = parse_point(lang, &pivot)?;
                args["pivot"] = serde_json::json!({ "x": pivot.x, "y": pivot.y });
            }
            let value = crate::query_cmd::run_tool(lang, &project, "stretch_special", args)?;
            if json {
                return crate::query_cmd::print_json(&value);
            }
            say(
                lang,
                "cli-edit-special-stretched",
                &[("id", v(id)), ("fx", v(fmt(fx))), ("fy", v(fmt(fy)))],
            );
        }
        SpecialCmd::Remove { project, id } => {
            let mut file = load(lang, &project)?;
            edit::remove_special(&mut file.event, &id).map_err(|e| refused(lang, e))?;
            save(lang, &mut file)?;
            say(lang, "cli-edit-special-removed", &[("id", v(id))]);
        }
        SpecialCmd::Describe {
            project,
            id,
            c,
            d,
            e,
            f,
            g,
            h,
            f_text,
            clear_f_text,
            clear,
        } => {
            let mut file = load(lang, &project)?;
            let current = file
                .event
                .specials
                .iter()
                .find(|s| s.id() == id)
                .and_then(|s| s.description().cloned());
            // An unknown id, or an object without a description, is reported by the edit operation below.
            let mut description = if clear {
                ControlDescription::default()
            } else {
                current.unwrap_or_default()
            };
            for (slot, new) in [
                (&mut description.c, c),
                (&mut description.d, d),
                (&mut description.e, e),
                (&mut description.f, f),
                (&mut description.g, g),
                (&mut description.h, h),
            ] {
                if new.is_some() {
                    *slot = new;
                }
            }
            if clear_f_text {
                description.f_text = None;
            } else if f_text.is_some() {
                description.f_text = f_text;
            }
            edit::describe_special(&mut file.event, &id, description.clone())
                .map_err(|e| refused(lang, e))?;
            save(lang, &mut file)?;
            // The library trims the text and drops an empty one; show what is stored.
            let description = file
                .event
                .specials
                .iter()
                .find(|s| s.id() == id)
                .and_then(|s| s.description().cloned())
                .unwrap_or(description);
            let columns = describe_columns(lang, &description);
            say(
                lang,
                "cli-edit-special-described",
                &[("id", v(id)), ("columns", v(columns))],
            );
        }
        SpecialCmd::Courses {
            project,
            id,
            courses,
            all,
        } => {
            let courses = match courses {
                Some(list) if !all => {
                    let names = split_list(&list);
                    if names.is_empty() {
                        return Err(Failure::Usage(text(lang, "cli-edit-no-course-names", &[])));
                    }
                    names
                }
                _ => Vec::new(),
            };
            let mut file = load(lang, &project)?;
            edit::set_special_courses(&mut file.event, &id, courses.clone())
                .map_err(|e| refused(lang, e))?;
            save(lang, &mut file)?;
            if courses.is_empty() {
                say(lang, "cli-edit-special-all-courses", &[("id", v(id))]);
            } else {
                say(
                    lang,
                    "cli-edit-special-courses",
                    &[("id", v(id)), ("courses", v(courses.join(", ")))],
                );
            }
        }
    }
    Ok(())
}

pub fn class(lang: &Lang, cmd: ClassCmd) -> Outcome {
    match cmd {
        ClassCmd::Add {
            project,
            name,
            rule_category,
            starters,
        } => {
            let expected_starters = starters
                .map(|s| {
                    s.parse::<u32>().map_err(|_| {
                        Failure::Usage(text(lang, "cli-edit-bad-count", &[("value", v(s.clone()))]))
                    })
                })
                .transpose()?;
            let mut file = load(lang, &project)?;
            let class = Class {
                name: name.clone(),
                rule_category,
                expected_starters,
            };
            edit::add_class(&mut file.event, class).map_err(|e| refused(lang, e))?;
            save(lang, &mut file)?;
            say(lang, "cli-edit-class-added", &[("name", v(name))]);
        }
        ClassCmd::Remove { project, name } => {
            let mut file = load(lang, &project)?;
            edit::remove_class(&mut file.event, &name).map_err(|e| refused(lang, e))?;
            save(lang, &mut file)?;
            say(lang, "cli-edit-class-removed", &[("name", v(name))]);
        }
        ClassCmd::Set {
            project,
            name,
            rule_category,
            no_rule_category,
            starters,
            no_starters,
        } => {
            let category = match (rule_category, no_rule_category) {
                (Some(c), _) => Some(Some(c)),
                (None, true) => Some(None),
                (None, false) => None,
            };
            let starters = match (starters, no_starters) {
                (Some(n), _) => Some(Some(parse_count(lang, &n)?)),
                (None, true) => Some(None),
                (None, false) => None,
            };
            let mut file = load(lang, &project)?;
            edit::set_class(&mut file.event, &name, category, starters)
                .map_err(|e| refused(lang, e))?;
            save(lang, &mut file)?;
            say(lang, "cli-edit-class-set", &[("name", v(name))]);
        }
    }
    Ok(())
}

pub fn course_control(code: String) -> CourseControl {
    CourseControl {
        circle_gaps: Vec::new(),
        leg_gaps: Vec::new(),
        code: ControlCode(code),
        number: None,
        bends: vec![],
        taped: false,
        flag_part: None,
    }
}

/// The items of a comma-separated list, each without surrounding white space; empty items are
/// left out.
pub fn split_list(list: &str) -> Vec<String> {
    codes(list.split(',').map(str::to_owned))
}

/// Codes or names from a list, each without surrounding white space; empty items are left out.
pub fn codes(list: impl IntoIterator<Item = String>) -> Vec<String> {
    list.into_iter()
        .map(|c| c.trim().to_owned())
        .filter(|c| !c.is_empty())
        .collect()
}

pub fn course(lang: &Lang, cmd: CourseCmd) -> Outcome {
    match cmd {
        CourseCmd::Add {
            project,
            name,
            kind: CourseKindArg::Score,
            time_limit,
            penalty,
            json,
            start,
            finish,
            controls,
            classes,
            climb,
            print_scale,
        } => {
            if !controls.is_empty()
                || !classes.is_empty()
                || climb.is_some()
                || print_scale.is_some()
            {
                return Err(Failure::Usage(text(
                    lang,
                    "cli-course-add-individual-only",
                    &[],
                )));
            }
            let Some(time_limit) = time_limit else {
                return Err(Failure::Usage(text(
                    lang,
                    "cli-course-add-needs-time-limit",
                    &[],
                )));
            };
            let time_limit = parse_count(lang, &time_limit)?;
            let penalty = penalty.map(|p| parse_count(lang, &p)).transpose()?;
            crate::score_cmd::add_course(
                lang,
                crate::score_cmd::NewScoreCourse {
                    project,
                    name,
                    start,
                    finish,
                    time_limit,
                    penalty,
                },
                json,
            )?;
        }
        CourseCmd::Add {
            project,
            name,
            time_limit,
            penalty,
            json,
            start,
            finish,
            controls,
            classes,
            climb,
            print_scale,
            ..
        } => {
            if time_limit.is_some() || penalty.is_some() || json {
                return Err(Failure::Usage(text(lang, "cli-course-add-score-only", &[])));
            }
            let climb_m = climb.map(|c| parse_count(lang, &c)).transpose()?;
            let planned_print_scale = print_scale.map(|c| parse_count(lang, &c)).transpose()?;
            let controls: Vec<CourseControl> =
                codes(controls).into_iter().map(course_control).collect();
            let mut file = load(lang, &project)?;
            let course = Course {
                start_leg_gaps: Vec::new(),
                finish_circle_gaps: Vec::new(),
                ppen_id: None,
                name: name.clone(),
                classes: codes(classes),
                start,
                finish,
                start_bends: vec![],
                start_taped: false,
                print_area: None,
                climb_m,
                planned_print_scale,
                kind: CourseKind::Individual { controls },
                secondary_title: None,
                length_override_m: None,
                load: None,
                hide_from_reports: false,
                first_control_number: 1,
                start_flag_part: None,
            };
            edit::add_course(&mut file.event, course).map_err(|e| refused(lang, e))?;
            save(lang, &mut file)?;
            say(lang, "cli-edit-course-added", &[("name", v(name))]);
        }
        CourseCmd::Controls {
            project,
            name,
            codes: list,
        } => {
            let list = codes(list.split(',').map(|c| c.trim().to_owned()));
            let mut file = load(lang, &project)?;
            let sequence: Vec<ControlCode> = list.iter().cloned().map(ControlCode).collect();
            let stops = edit::set_course_controls(&mut file.event, &name, &sequence)
                .map_err(|e| refused(lang, e))?;
            save(lang, &mut file)?;
            let shown = if list.is_empty() {
                text(lang, "word-empty", &[])
            } else {
                list.join(", ")
            };
            say(
                lang,
                "cli-edit-course-controls",
                &[("name", v(name)), ("codes", v(shown))],
            );
            say_cleared(lang, &stops.cleared);
            say_dropped(lang, &stops.dropped);
        }
        CourseCmd::Rename { project, from, to } => {
            let mut file = load(lang, &project)?;
            edit::change_course_name(&mut file.event, &from, &to).map_err(|e| refused(lang, e))?;
            save(lang, &mut file)?;
            let id = if from == to {
                "cli-edit-course-unchanged"
            } else {
                "cli-edit-course-renamed"
            };
            say(lang, id, &[("from", v(from)), ("to", v(to))]);
        }
        CourseCmd::Duplicate {
            project,
            from,
            to,
            json,
        } => {
            let args = serde_json::json!({ "from": from, "to": to });
            let value = crate::query_cmd::run_tool(lang, &project, "duplicate_course", args)?;
            if json {
                return crate::query_cmd::print_json(&value);
            }
            say(
                lang,
                "cli-edit-course-duplicated",
                &[("from", v(from)), ("to", v(to))],
            );
        }
        CourseCmd::Remove { project, name } => {
            let mut file = load(lang, &project)?;
            edit::remove_course(&mut file.event, &name).map_err(|e| refused(lang, e))?;
            save(lang, &mut file)?;
            say(lang, "cli-edit-course-removed", &[("name", v(name))]);
        }
        CourseCmd::Leg {
            project,
            name,
            from_start,
            after,
            bend,
            taped,
            flag,
            flag_bend,
            no_flag,
        } => {
            // The command line counts from 1 as on the map; the library counts from 0.
            let shown = after.as_deref().map(|a| parse_count(lang, a)).transpose()?;
            let bad_index = |index: u32| {
                refused(
                    lang,
                    edit::EditError::BadIndex {
                        course: name.clone(),
                        index: index as usize,
                    },
                )
            };
            let leg = match shown {
                _ if from_start => LegStart::Start,
                Some(0) | None => return Err(bad_index(0)),
                Some(n) => LegStart::After(n as usize - 1),
            };
            let bends = bend
                .iter()
                .map(|b| parse_point(lang, b))
                .collect::<Result<Vec<_>, _>>()?;
            let count = bends.len();
            let mut file = load(lang, &project)?;
            let extent = if bends.is_empty() {
                None
            } else {
                map_extent(lang, &file)?
            };
            let part = match flag.zip(flag_bend) {
                Some((kind, bend)) => {
                    let bend = parse_count(lang, &bend)?;
                    let index = bend.checked_sub(1).and_then(|i| u16::try_from(i).ok());
                    let Some(index) = index else {
                        // No index can say this, so the sentence of the library is built here.
                        return Err(Failure::Error(text(
                            lang,
                            "error-flag-bend-out-of-range",
                            &[
                                ("course", v(name.clone())),
                                ("bend", v(bend.to_string())),
                                ("bends", v(count.to_string())),
                            ],
                        )));
                    };
                    Some(FlagPart {
                        kind: kind.into(),
                        bend: index,
                    })
                }
                None => None,
            };
            let had_part = matches!(
                edit::leg_flagging(&file.event, &name, leg),
                Flagging::Part(_)
            );
            let set = match part {
                Some(part) => {
                    let flagging = Flagging::Part(part);
                    edit::set_leg(&mut file.event, extent, &name, leg, bends, flagging)
                }
                None if taped || no_flag => {
                    let flagging = if taped { Flagging::All } else { Flagging::None };
                    edit::set_leg(&mut file.event, extent, &name, leg, bends, flagging)
                }
                None => edit::set_leg_bends(&mut file.event, extent, &name, leg, bends),
            };
            set.map_err(|e| match e {
                edit::EditError::BadIndex { .. } => bad_index(shown.unwrap_or(0)),
                other => refused(lang, other),
            })?;
            let stored = edit::leg_flagging(&file.event, &name, leg);
            save(lang, &mut file)?;
            let flagged = match stored {
                Flagging::None => text(lang, "word-not-taped", &[]),
                Flagging::All => text(lang, "word-taped", &[]),
                Flagging::Part(part) => {
                    let kind = match part.kind {
                        FlagKind::Beginning => "beginning",
                        FlagKind::End => "end",
                        FlagKind::Middle => "middle",
                    };
                    text(
                        lang,
                        "cli-edit-leg-flagged",
                        &[
                            ("kind", v(kind)),
                            ("bend", v((u32::from(part.bend) + 1).to_string())),
                        ],
                    )
                }
            };
            // Only a flag that went without being asked for is worth a line.
            let removed = had_part && !taped && !no_flag && !matches!(stored, Flagging::Part(_));
            let mut args = vec![
                ("name", v(name.clone())),
                ("bends", v(count.to_string())),
                ("taped", v(flagged)),
            ];
            match shown {
                Some(index) if !from_start => {
                    args.push(("index", v(index.to_string())));
                    say(lang, "cli-edit-course-leg-after", &args);
                }
                _ => say(lang, "cli-edit-course-leg-start", &args),
            }
            if removed {
                say(lang, "cli-edit-leg-flag-removed", &[("name", v(name))]);
            }
        }
        CourseCmd::Gap {
            project,
            name,
            control,
            at_finish,
            leg_after,
            leg_from_start,
            range,
            clear: _,
            no_same_scale,
        } => {
            let same_scale = !no_same_scale;
            // The command line counts from 1 as on the map; the library counts from 0.
            let shown = control
                .as_deref()
                .or(leg_after.as_deref())
                .map(|a| parse_count(lang, a))
                .transpose()?;
            let bad_index = |index: u32| {
                refused(
                    lang,
                    edit::EditError::BadIndex {
                        course: name.clone(),
                        index: index as usize,
                    },
                )
            };
            let ranges = range
                .iter()
                .map(|r| {
                    let parsed = r.split_once(',').and_then(|(a, b)| {
                        Some((
                            a.parse::<f64>().ok().filter(|x| x.is_finite())?,
                            b.parse::<f64>().ok().filter(|x| x.is_finite())?,
                        ))
                    });
                    parsed.ok_or_else(|| {
                        Failure::Usage(text(
                            lang,
                            "cli-edit-bad-range",
                            &[("value", v(r.as_str()))],
                        ))
                    })
                })
                .collect::<Result<Vec<_>, _>>()?;
            let index = match shown {
                Some(0) => return Err(bad_index(0)),
                Some(n) => n as usize - 1,
                None => 0,
            };
            let mut file = load(lang, &project)?;
            let circle_site = if at_finish {
                Some(edit::CircleSite::Finish)
            } else if control.is_some() {
                Some(edit::CircleSite::Control(index))
            } else {
                None
            };
            let find =
                |file: &ProjectFile| file.event.courses.iter().find(|c| c.name == name).cloned();
            let (stored, args): (usize, Vec<(&str, FluentValue)>) = if let Some(site) = circle_site
            {
                let scale = if same_scale {
                    read_map(lang, &file)?.georef.scale_denominator
                } else {
                    0
                };
                let gaps = ranges
                    .iter()
                    .map(|&(start, end)| freemapper_courseplan_model::CircleGap { start, end })
                    .collect();
                edit::set_circle_gaps(&mut file.event, scale, &name, site, gaps, same_scale)
                    .map_err(|e| match e {
                        edit::EditError::BadIndex { .. } => bad_index(shown.unwrap_or(0)),
                        other => refused(lang, other),
                    })?;
                let course = find(&file);
                let stored = match (&course, site) {
                    (Some(c), edit::CircleSite::Finish) => c.finish_circle_gaps.len(),
                    (Some(c), edit::CircleSite::Control(i)) => match &c.kind {
                        freemapper_courseplan_model::CourseKind::Individual { controls } => {
                            controls.get(i).map_or(0, |cc| cc.circle_gaps.len())
                        }
                        _ => 0,
                    },
                    _ => 0,
                };
                let site_word = if at_finish { "finish" } else { "control" };
                (
                    stored,
                    vec![
                        ("site", v(site_word)),
                        ("index", v(shown.unwrap_or(0).to_string())),
                    ],
                )
            } else {
                let leg = if leg_from_start {
                    LegStart::Start
                } else {
                    LegStart::After(index)
                };
                let gaps = ranges
                    .iter()
                    .map(|&(from, to)| freemapper_courseplan_model::LegGap { from, to })
                    .collect();
                edit::set_leg_gaps(&mut file.event, &name, leg, gaps).map_err(|e| match e {
                    edit::EditError::BadIndex { .. } => bad_index(shown.unwrap_or(0)),
                    other => refused(lang, other),
                })?;
                let course = find(&file);
                let stored = match (&course, leg) {
                    (Some(c), LegStart::Start) => c.start_leg_gaps.len(),
                    (Some(c), LegStart::After(i)) => match &c.kind {
                        freemapper_courseplan_model::CourseKind::Individual { controls } => {
                            controls.get(i).map_or(0, |cc| cc.leg_gaps.len())
                        }
                        _ => 0,
                    },
                    _ => 0,
                };
                let site_word = if leg_from_start { "start" } else { "after" };
                (
                    stored,
                    vec![
                        ("site", v(site_word)),
                        ("index", v(shown.unwrap_or(0).to_string())),
                    ],
                )
            };
            save(lang, &mut file)?;
            let mut args = args;
            args.push(("name", v(name)));
            args.push(("count", v(stored.to_string())));
            let id = if circle_site.is_some() {
                "cli-edit-course-gap-circle"
            } else {
                "cli-edit-course-gap-leg"
            };
            say(lang, id, &args);
        }
        CourseCmd::Set {
            project,
            name,
            classes,
            climb,
            no_climb,
            print_scale,
            no_print_scale,
            secondary_title,
            no_secondary_title,
            length,
            no_length,
            load,
            no_load,
            hide_from_reports,
            show_in_reports,
            first_number,
            json,
        } => {
            // The arguments of the MCP tool `set_course_details`, which does the change.
            let mut args = serde_json::Map::new();
            let mut set = |key: &str, value: serde_json::Value| {
                args.insert(key.to_owned(), value);
            };
            set("name", name.clone().into());
            if let Some(classes) = classes {
                set("classes", codes(classes).into());
            }
            if let Some(climb) = climb {
                set("climb_m", parse_count(lang, &climb)?.into());
            }
            if let Some(scale) = print_scale {
                set("print_scale", parse_count(lang, &scale)?.into());
            }
            if let Some(title) = secondary_title {
                set("secondary_title", title.into());
            }
            if let Some(length) = length {
                let metres: f64 = length.parse().map_err(|_| {
                    Failure::Usage(text(
                        lang,
                        "cli-edit-bad-number",
                        &[("value", v(length.clone()))],
                    ))
                })?;
                // JSON has no NaN or infinity. 0 is as far out of range, so the library
                // refuses it after the course checks, as it does any other bad length.
                let metres = if metres.is_finite() { metres } else { 0.0 };
                set("length_override_m", metres.into());
            }
            if let Some(load) = load {
                set("load", parse_count(lang, &load)?.into());
            }
            if let Some(first) = first_number {
                // Negative and huge numbers go on, so that they get the library's sentence.
                let first: i64 = first.parse().map_err(|_| {
                    Failure::Usage(text(
                        lang,
                        "cli-edit-bad-count",
                        &[("value", v(first.clone()))],
                    ))
                })?;
                set("first_control_number", first.into());
            }
            for (key, on) in [
                ("no_climb", no_climb),
                ("no_print_scale", no_print_scale),
                ("no_secondary_title", no_secondary_title),
                ("no_length_override", no_length),
                ("no_load", no_load),
            ] {
                if on {
                    set(key, true.into());
                }
            }
            if hide_from_reports || show_in_reports {
                set("hide_from_reports", hide_from_reports.into());
            }
            let value =
                crate::query_cmd::run_tool(lang, &project, "set_course_details", args.into())?;
            if json {
                return crate::query_cmd::print_json(&value);
            }
            say(lang, "cli-edit-course-set", &[("name", v(name))]);
        }
        CourseCmd::Number {
            project,
            name,
            after,
            direction,
            gap,
            clear,
        } => {
            // The command line counts from 1 as on the map; the library counts from 0.
            let shown = parse_count(lang, &after)?;
            let placement = match (direction, gap) {
                (Some(direction), Some(gap)) if !clear => {
                    Some(parse_placement(lang, &direction, &gap)?)
                }
                _ => None,
            };
            let bad_index = || {
                refused(
                    lang,
                    edit::EditError::BadIndex {
                        course: name.clone(),
                        index: shown as usize,
                    },
                )
            };
            if shown == 0 {
                return Err(bad_index());
            }
            let mut file = load(lang, &project)?;
            edit::set_course_number(
                &mut file.event,
                &name,
                shown as usize - 1,
                placement.clone(),
            )
            .map_err(|e| match e {
                edit::EditError::BadIndex { .. } => bad_index(),
                other => refused(lang, other),
            })?;
            save(lang, &mut file)?;
            let index = ("index", v(shown.to_string()));
            match placement {
                Some(p) => say(
                    lang,
                    "cli-edit-course-number-set",
                    &[
                        ("name", v(name)),
                        index,
                        ("direction", v(fmt(p.direction))),
                        ("gap", v(fmt(p.gap_mm))),
                    ],
                ),
                None => say(
                    lang,
                    "cli-edit-course-number-cleared",
                    &[("name", v(name)), index],
                ),
            }
        }
        CourseCmd::Numbers {
            project,
            name,
            overwrite,
        } => {
            let mut file = load(lang, &project)?;
            let doc = read_map(lang, &file)?;
            // The course must exist first; an unknown name keeps the not-found error of the edit.
            let gaps = match file.event.courses.iter().find(|c| c.name == name) {
                Some(course) => {
                    let rules = crate::check_cmd::rule_set(lang, &file.event)?;
                    numbers::gap_range(
                        &rules,
                        map_kind_for_file(&doc, &file.map_path()),
                        file.event.event.discipline,
                        print_scale_of(course, doc.georef.scale_denominator),
                    )
                }
                None => numbers::GapRange::DEFAULT,
            };
            let kind = map_kind_for_file(&doc, &file.map_path());
            let placed = numbers::place_numbers(
                &mut file.event,
                &name,
                &MapIndex::from_document(&doc),
                doc.georef.scale_denominator,
                kind,
                gaps,
                overwrite,
            )
            .map_err(|e| refused(lang, e))?;
            save(lang, &mut file)?;
            // Nothing placed although --overwrite would place course numbers again: say so.
            let replaceable = file
                .event
                .courses
                .iter()
                .find(|c| c.name == name)
                .map_or(0, |c| match &c.kind {
                    CourseKind::Individual { controls } => controls
                        .iter()
                        .filter(|cc| cc.number.is_some())
                        .filter(|cc| {
                            !file
                                .event
                                .controls
                                .iter()
                                .any(|c| c.code == cc.code && c.number.is_some())
                        })
                        .count(),
                    _ => 0,
                });
            if placed == 0 && !overwrite && replaceable > 0 {
                say(lang, "cli-edit-course-numbers-none", &[("name", v(name))]);
            } else {
                say(
                    lang,
                    "cli-edit-course-numbers",
                    &[("count", FluentValue::from(placed)), ("name", v(name))],
                );
            }
        }
    }
    Ok(())
}

/// One line per leg that lost its bends, flagging or gaps (ruling R12).
fn say_cleared(lang: &Lang, cleared: &[edit::ClearedLeg]) {
    for leg in cleared {
        let name = ("name", v(leg.course.clone()));
        match leg.after {
            0 => say(lang, "cli-edit-start-leg-cleared", &[name]),
            after => say(
                lang,
                "cli-edit-leg-cleared",
                &[name, ("index", v(after.to_string()))],
            ),
        }
    }
}

/// The lines for `cleared_legs` and `dropped_acceptances` of a tool answer.
fn say_cleared_json(lang: &Lang, value: &serde_json::Value) {
    let text_of =
        |item: &serde_json::Value, key: &str| item[key].as_str().unwrap_or_default().to_owned();
    for leg in value["cleared_legs"].as_array().into_iter().flatten() {
        let cleared = edit::ClearedLeg {
            course: text_of(leg, "course"),
            after: leg["after"].as_u64().unwrap_or_default() as usize,
        };
        say_cleared(lang, &[cleared]);
    }
    for leg in value["dropped_acceptances"]
        .as_array()
        .into_iter()
        .flatten()
    {
        say(
            lang,
            "cli-edit-acceptance-dropped",
            &[
                ("name", v(text_of(leg, "course"))),
                ("from", v(text_of(leg, "from"))),
                ("to", v(text_of(leg, "to"))),
            ],
        );
    }
}

/// One line per accepted finding that an edit dropped because its leg no longer exists.
fn say_dropped(lang: &Lang, dropped: &[freemapper_courseplan_model::LegRef]) {
    for leg in dropped {
        say(
            lang,
            "cli-edit-acceptance-dropped",
            &[
                ("name", v(leg.course.clone())),
                ("from", v(leg.from.clone())),
                ("to", v(leg.to.clone())),
            ],
        );
    }
}

fn say(lang: &Lang, id: &str, args: &[(&str, FluentValue)]) {
    println!("{}", text(lang, id, args));
}
