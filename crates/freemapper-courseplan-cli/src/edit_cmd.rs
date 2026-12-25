// SPDX-License-Identifier: AGPL-3.0-or-later

//! The edit commands: `control`, `special`, `class` and `course`. Each loads the project, applies one edit
//! from `freemapper_courseplan::edit`, saves, and prints one confirmation line from the catalog.
//! The map is read only where the operation checks a point against its extent.

use std::path::{Path, PathBuf};

use clap::{ArgGroup, Subcommand, ValueEnum};
use freemapper_courseplan::edit;
use freemapper_courseplan::numbers::{self, MAX_GAP_MM};
use freemapper_courseplan::omap::OmapError;
use freemapper_courseplan::omap::model::MapDocument;
use freemapper_courseplan::omap::read::read_map_file;
use freemapper_courseplan::text::{FluentValue, Lang, Localize, text};
use freemapper_courseplan_model::{
    ControlCode, ControlDescription, CourseControl, CourseKind, MapPoint, NumberPlacement,
    ProjectFile,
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
    Remove {
        project: PathBuf,
        code: String,
        #[arg(long)]
        json: bool,
    },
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
        #[arg(long)]
        json: bool,
    },
    /// Set or clear the texts of a control on the description sheet
    #[command(group(
        ArgGroup::new("change").required(true).multiple(true)
            .args(["text", "line_before", "line_after", "clear"])
    ))]
    Text {
        project: PathBuf,
        code: String,
        /// The own text of the control, at most 200 characters; empty clears it
        #[arg(long, value_name = "TEXT", conflicts_with = "clear")]
        text: Option<String>,
        /// The line above the row of the control; empty clears it
        #[arg(long, value_name = "TEXT", conflicts_with = "clear")]
        line_before: Option<String>,
        /// The line below the row of the control; empty clears it
        #[arg(long, value_name = "TEXT", conflicts_with = "clear")]
        line_after: Option<String>,
        /// Remove all three texts
        #[arg(long)]
        clear: bool,
        #[arg(long)]
        json: bool,
    },
    /// Set or clear the punch pattern of a control
    #[command(group(
        ArgGroup::new("mode").required(true).args(["rows", "clear"])
    ))]
    Punch {
        project: PathBuf,
        code: String,
        /// The rows of the pattern, separated by commas, each of 0 and 1
        #[arg(long, value_name = "ROWS", value_delimiter = ',')]
        rows: Option<Vec<String>>,
        /// Remove the pattern
        #[arg(long)]
        clear: bool,
        #[arg(long)]
        json: bool,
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
        #[arg(long)]
        json: bool,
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
        id: Option<String>,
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
        /// One corner of an image, a descriptions box, a rectangle or an ellipse
        #[arg(long, value_name = "X,Y", allow_hyphen_values = true)]
        from: Option<String>,
        /// The opposite corner of an image, a descriptions box, a rectangle or an ellipse
        #[arg(long, value_name = "X,Y", allow_hyphen_values = true)]
        to: Option<String>,
        /// The image file of an image (PNG, JPEG, GIF or BMP)
        #[arg(long, value_name = "FILE")]
        file: Option<PathBuf>,
        /// The angle of an optional crossing point
        #[arg(long, value_name = "DEGREES", allow_hyphen_values = true)]
        orientation: Option<String>,
        /// The stretch of an optional crossing point
        #[arg(long, value_name = "F", allow_hyphen_values = true)]
        stretch: Option<String>,
        /// The number of columns of a descriptions box
        #[arg(long, value_name = "N")]
        columns: Option<String>,
        /// The radius of the rounded corners of a rectangle, 0 to 50 mm
        #[arg(long, value_name = "MM", allow_hyphen_values = true)]
        corner_radius: Option<String>,
        #[arg(long)]
        json: bool,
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
        #[arg(long)]
        json: bool,
    },
    /// Set or clear the texts of a start or finish on the description sheet
    #[command(group(
        ArgGroup::new("change").required(true).multiple(true)
            .args(["text", "line_before", "line_after", "clear"])
    ))]
    TextLines {
        project: PathBuf,
        id: String,
        /// The own text of the start or finish, at most 200 characters; empty clears it
        #[arg(long, value_name = "TEXT", conflicts_with = "clear")]
        text: Option<String>,
        /// The line above the row; empty clears it
        #[arg(long, value_name = "TEXT", conflicts_with = "clear")]
        line_before: Option<String>,
        /// The line below the row; empty clears it
        #[arg(long, value_name = "TEXT", conflicts_with = "clear")]
        line_after: Option<String>,
        /// Remove all three texts
        #[arg(long)]
        clear: bool,
        #[arg(long)]
        json: bool,
    },
    /// Change the look of a text special object
    #[command(group(
        ArgGroup::new("change").required(true).multiple(true).args([
            "font", "bold", "italic", "auto_size", "box_width_mm", "box_height_mm", "no_box",
            "color", "no_color",
        ])
    ))]
    TextStyle {
        project: PathBuf,
        id: String,
        #[arg(long, value_name = "NAME")]
        font: Option<String>,
        #[arg(long, value_name = "BOOL")]
        bold: Option<bool>,
        #[arg(long, value_name = "BOOL")]
        italic: Option<bool>,
        #[arg(long, value_name = "BOOL")]
        auto_size: Option<bool>,
        #[arg(long, value_name = "MM", allow_hyphen_values = true)]
        box_width_mm: Option<String>,
        #[arg(long, value_name = "MM", allow_hyphen_values = true)]
        box_height_mm: Option<String>,
        #[arg(long)]
        no_box: bool,
        #[arg(long, value_name = "COLOR", conflicts_with = "no_color")]
        color: Option<String>,
        #[arg(long)]
        no_color: bool,
        #[arg(long)]
        json: bool,
    },
    /// Change the look of a line, rectangle or ellipse special object
    #[command(group(
        ArgGroup::new("change").required(true).multiple(true).args([
            "kind", "color", "width_mm", "gap_mm", "dash_mm", "corner_radius", "no_appearance",
        ])
    ))]
    LineStyle {
        project: PathBuf,
        id: String,
        #[arg(long, value_name = "KIND", value_parser = ["single", "double", "dashed"])]
        kind: Option<String>,
        #[arg(long, value_name = "COLOR")]
        color: Option<String>,
        #[arg(long, value_name = "MM", allow_hyphen_values = true)]
        width_mm: Option<String>,
        #[arg(long, value_name = "MM", allow_hyphen_values = true)]
        gap_mm: Option<String>,
        #[arg(long, value_name = "MM", allow_hyphen_values = true)]
        dash_mm: Option<String>,
        /// The radius of the rounded corners of a rectangle
        #[arg(long, value_name = "MM", allow_hyphen_values = true)]
        corner_radius: Option<String>,
        #[arg(long)]
        no_appearance: bool,
        #[arg(long)]
        json: bool,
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
    /// Move a special object in the layer order
    #[command(group(
        ArgGroup::new("place").required(true).args(["front", "back", "to"])
    ))]
    Order {
        project: PathBuf,
        id: String,
        #[arg(long)]
        front: bool,
        #[arg(long)]
        back: bool,
        #[arg(long, value_name = "N")]
        to: Option<String>,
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
    Remove {
        project: PathBuf,
        id: String,
        #[arg(long)]
        json: bool,
    },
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
        #[arg(long)]
        json: bool,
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
        #[arg(long)]
        json: bool,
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
        #[arg(long)]
        json: bool,
    },
    /// Remove a class
    Remove {
        project: PathBuf,
        name: String,
        #[arg(long)]
        json: bool,
    },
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
        #[arg(long)]
        json: bool,
    },
}

/// The part of a leg that `course leg --flag` marks.
#[derive(Clone, Copy, ValueEnum)]
pub enum FlagArg {
    Beginning,
    End,
    Middle,
}

impl FlagArg {
    /// The value of `flag` in the MCP tool `set_leg`.
    fn tool_name(self) -> &'static str {
        match self {
            FlagArg::Beginning => "beginning",
            FlagArg::End => "end",
            FlagArg::Middle => "middle",
        }
    }
}

/// The commands of `course fork` (ADR 0139).
#[derive(Subcommand)]
pub enum ForkCmd {
    /// Add a fork behind a stop
    #[command(group(
        ArgGroup::new("place").required(true).args(["from_start", "after"])
    ))]
    Add {
        project: PathBuf,
        name: String,
        #[arg(long)]
        from_start: bool,
        #[arg(long, value_name = "N")]
        after: Option<String>,
        #[arg(long, value_name = "CODES", num_args = 1, action = clap::ArgAction::Append, required = true)]
        branch: Vec<String>,
        #[arg(long)]
        json: bool,
    },
    /// Replace the controls of one branch
    Set {
        project: PathBuf,
        name: String,
        #[arg(long, value_name = "N")]
        split: String,
        #[arg(long, value_name = "N")]
        branch: String,
        #[arg(long, value_name = "CODES")]
        controls: String,
        #[arg(long)]
        json: bool,
    },
    /// Remove a fork or loop
    Remove {
        project: PathBuf,
        name: String,
        #[arg(long, value_name = "N")]
        split: String,
        #[arg(long)]
        json: bool,
    },
}

/// The commands of `course loop`.
#[derive(Subcommand)]
pub enum LoopCmd {
    /// Add a loop in front of the stop behind a position
    #[command(group(
        ArgGroup::new("place").required(true).args(["from_start", "after"])
    ))]
    Add {
        project: PathBuf,
        name: String,
        #[arg(long)]
        from_start: bool,
        #[arg(long, value_name = "N")]
        after: Option<String>,
        #[arg(long, value_name = "CODES")]
        body: String,
        #[arg(long)]
        json: bool,
    },
}

#[derive(Subcommand)]
pub enum CourseCmd {
    /// Add or change forks of a course
    Fork {
        #[command(subcommand)]
        action: ForkCmd,
    },
    /// Add loops to a course
    Loop {
        #[command(subcommand)]
        action: LoopCmd,
    },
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
        #[arg(long)]
        json: bool,
    },
    /// Rename a course
    Rename {
        project: PathBuf,
        from: String,
        to: String,
        #[arg(long)]
        json: bool,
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
    Remove {
        project: PathBuf,
        name: String,
        #[arg(long)]
        json: bool,
    },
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
        #[arg(long)]
        json: bool,
    },
    /// Add, mark or remove a map exchange of a course
    #[command(group(
        ArgGroup::new("place").required(true).args(["from_start", "after"])
    ))]
    #[command(group(
        ArgGroup::new("mode").args(["at", "unmark", "remove"])
    ))]
    Exchange {
        project: PathBuf,
        name: String,
        #[arg(long)]
        from_start: bool,
        #[arg(long, value_name = "N")]
        after: Option<String>,
        #[arg(long, value_name = "X,Y", allow_hyphen_values = true)]
        at: Option<String>,
        #[arg(long)]
        flip: bool,
        #[arg(long)]
        unmark: bool,
        #[arg(long)]
        remove: bool,
        #[arg(long)]
        json: bool,
    },
    /// Add or remove a map issue point of a course
    #[command(group(
        ArgGroup::new("place")
            .required(true)
            .args(["before_start", "after_start", "after"])
    ))]
    #[command(group(
        ArgGroup::new("mode").required(true).args(["at", "remove"])
    ))]
    Issue {
        project: PathBuf,
        name: String,
        #[arg(long)]
        before_start: bool,
        #[arg(long)]
        after_start: bool,
        #[arg(long, value_name = "N")]
        after: Option<String>,
        #[arg(long, value_name = "X,Y", allow_hyphen_values = true)]
        at: Option<String>,
        #[arg(long)]
        remove: bool,
        #[arg(long)]
        json: bool,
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
        #[arg(long)]
        json: bool,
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
        #[arg(long)]
        json: bool,
    },
    /// Set or clear the lines above and below the row of one visit of a control
    #[command(group(
        ArgGroup::new("change").required(true).multiple(true)
            .args(["line_before", "line_after", "clear"])
    ))]
    Text {
        project: PathBuf,
        name: String,
        /// The position of the visit, counted from 1 as on the map
        #[arg(long, value_name = "N")]
        after: String,
        /// The line above the row; empty clears it
        #[arg(long, value_name = "TEXT", conflicts_with = "clear")]
        line_before: Option<String>,
        /// The line below the row; empty clears it
        #[arg(long, value_name = "TEXT", conflicts_with = "clear")]
        line_after: Option<String>,
        /// Remove both lines
        #[arg(long)]
        clear: bool,
        #[arg(long)]
        json: bool,
    },
    /// Place the control numbers of a course
    Numbers {
        project: PathBuf,
        name: String,
        #[arg(long)]
        overwrite: bool,
        #[arg(long)]
        json: bool,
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
    RegistrationMark,
    OptionalCrossing,
    TemporaryConstruction,
    Image,
    Rectangle,
    Ellipse,
    Descriptions,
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
            Self::RegistrationMark => "word-special-registration-mark",
            Self::OptionalCrossing => "word-special-optional-crossing",
            Self::TemporaryConstruction => "word-special-temporary-construction",
            Self::Image => "word-special-image",
            Self::Rectangle => "word-special-rectangle",
            Self::Ellipse => "word-special-ellipse",
            Self::Descriptions => "word-special-descriptions",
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
/// The arguments of `describe_control` and `describe_special`: the columns that were given, the
/// text of column F (`--clear-f-text` is an empty text) and `clear`.
fn describe_args(
    mut args: serde_json::Value,
    columns: [Option<String>; 6],
    f_text: Option<String>,
    clear_f_text: bool,
    clear: bool,
) -> serde_json::Value {
    for (name, id) in ["c", "d", "e", "f", "g", "h"].into_iter().zip(columns) {
        if let Some(id) = id {
            args[name] = serde_json::json!(id);
        }
    }
    if clear_f_text {
        args["f_text"] = serde_json::json!("");
    } else if let Some(text) = f_text {
        args["f_text"] = serde_json::json!(text);
    }
    if clear {
        args["clear"] = serde_json::json!(true);
    }
    args
}

/// The columns of the `description` of a tool answer, as the confirmation line shows them.
fn describe_columns_of(lang: &Lang, answer: &serde_json::Value) -> String {
    let description: ControlDescription =
        serde_json::from_value(answer["description"].clone()).unwrap_or_default();
    describe_columns(lang, &description)
}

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

pub(crate) fn parse_number(lang: &Lang, value: &str) -> Result<f64, Failure> {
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
            let mut args = serde_json::json!({ "at": { "x": at.x, "y": at.y } });
            if let Some(code) = code {
                args["code"] = serde_json::json!(code);
            }
            if crossing_point {
                args["crossing_point"] = serde_json::json!(true);
            }
            let value = crate::query_cmd::run_tool(lang, &project, "add_control", args)?;
            if json {
                return crate::query_cmd::print_json(&value);
            }
            let id = if crossing_point {
                "cli-edit-crossing-point-added"
            } else {
                "cli-edit-control-added"
            };
            let code = value["code"].as_str().unwrap_or_default().to_owned();
            say(
                lang,
                id,
                &[("code", v(code)), ("x", v(fmt(at.x))), ("y", v(fmt(at.y)))],
            );
            say_warnings(lang, &value);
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
        ControlCmd::Remove {
            project,
            code,
            json,
        } => {
            let args = serde_json::json!({ "code": code });
            let value = crate::query_cmd::run_tool(lang, &project, "remove_control", args)?;
            if json {
                return crate::query_cmd::print_json(&value);
            }
            let courses: Vec<&str> = value["left_courses"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|c| c.as_str())
                .collect();
            if courses.is_empty() {
                say(lang, "cli-edit-control-removed", &[("code", v(code))]);
            } else {
                say(
                    lang,
                    "cli-edit-control-removed-from",
                    &[("code", v(code)), ("courses", v(courses.join(", ")))],
                );
            }
            say_cleared_json(lang, &value);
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
            json,
        } => {
            let args = describe_args(
                serde_json::json!({ "code": code }),
                [c, d, e, f, g, h],
                f_text,
                clear_f_text,
                clear,
            );
            let value = crate::query_cmd::run_tool(lang, &project, "describe_control", args)?;
            if json {
                return crate::query_cmd::print_json(&value);
            }
            say(
                lang,
                "cli-edit-control-described",
                &[
                    ("code", v(code)),
                    ("columns", v(describe_columns_of(lang, &value))),
                ],
            );
        }
        ControlCmd::Text {
            project,
            code,
            text,
            line_before,
            line_after,
            clear,
            json,
        } => {
            let mut args = serde_json::json!({ "code": code });
            for (key, value) in [
                ("text", text),
                ("line_before", line_before),
                ("line_after", line_after),
            ] {
                if let Some(value) = value {
                    args[key] = serde_json::json!(value);
                }
            }
            if clear {
                args["clear"] = serde_json::json!(true);
            }
            let value = crate::query_cmd::run_tool(lang, &project, "set_control_text", args)?;
            if json {
                return crate::query_cmd::print_json(&value);
            }
            say(lang, "cli-edit-control-text-set", &[("code", v(code))]);
        }
        ControlCmd::Punch {
            project,
            code,
            rows,
            clear,
            json,
        } => {
            let mut args = serde_json::json!({ "code": code });
            if let Some(rows) = rows {
                args["rows"] = serde_json::json!(rows);
            }
            if clear {
                args["clear"] = serde_json::json!(true);
            }
            let value = crate::query_cmd::run_tool(lang, &project, "set_punch_pattern", args)?;
            if json {
                return crate::query_cmd::print_json(&value);
            }
            let id = if clear {
                "cli-edit-control-punch-cleared"
            } else {
                "cli-edit-control-punch-set"
            };
            say(lang, id, &[("code", v(code))]);
        }
        ControlCmd::Number {
            project,
            code,
            direction,
            gap,
            clear,
            json,
        } => {
            let placement = match (direction, gap) {
                (Some(direction), Some(gap)) if !clear => {
                    Some(parse_placement(lang, &direction, &gap)?)
                }
                _ => None,
            };
            let args = match &placement {
                Some(p) => {
                    serde_json::json!({ "code": code, "direction": p.direction, "gap_mm": p.gap_mm })
                }
                None => serde_json::json!({ "code": code, "clear": true }),
            };
            let value = crate::query_cmd::run_tool(lang, &project, "set_control_number", args)?;
            if json {
                return crate::query_cmd::print_json(&value);
            }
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
            from,
            to,
            file,
            orientation,
            stretch,
            columns,
            corner_radius,
            json,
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
                    | SpecialKind::RegistrationMark
                    | SpecialKind::OptionalCrossing
            );
            let is_box = matches!(
                kind,
                SpecialKind::Image
                    | SpecialKind::Descriptions
                    | SpecialKind::Rectangle
                    | SpecialKind::Ellipse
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
            if is_box && (from.is_none() || to.is_none() || at.is_some() || !points.is_empty()) {
                return Err(wrong("cli-edit-kind-needs-corners"));
            }
            if !is_point && !is_box && (at.is_some() || points.is_empty()) {
                return Err(wrong("cli-edit-kind-needs-points"));
            }
            if !is_box && (from.is_some() || to.is_some()) {
                return Err(wrong("cli-edit-corners-only-for-boxes"));
            }
            if matches!(kind, SpecialKind::Start | SpecialKind::Finish) && !courses.is_empty() {
                return Err(wrong("cli-edit-no-courses-for-kind"));
            }
            let is_image = matches!(kind, SpecialKind::Image);
            if is_image && file.is_none() {
                return Err(wrong("cli-edit-image-needs-file"));
            }
            if !is_image && file.is_some() {
                return Err(wrong("cli-edit-file-only-for-image"));
            }
            if !matches!(kind, SpecialKind::OptionalCrossing)
                && (orientation.is_some() || stretch.is_some())
            {
                return Err(wrong("cli-edit-turn-only-for-optional-crossing"));
            }
            if !matches!(kind, SpecialKind::Descriptions) && columns.is_some() {
                return Err(wrong("cli-edit-columns-only-for-descriptions"));
            }
            if !matches!(kind, SpecialKind::Rectangle) && corner_radius.is_some() {
                return Err(wrong("cli-edit-corner-radius-only-for-rectangle"));
            }
            let at = at.map(|a| parse_point(lang, &a)).transpose()?;
            let from = from.map(|a| parse_point(lang, &a)).transpose()?;
            let to = to.map(|a| parse_point(lang, &a)).transpose()?;
            let points = points
                .iter()
                .map(|p| parse_point(lang, p))
                .collect::<Result<Vec<_>, _>>()?;
            let kind_name = kind
                .to_possible_value()
                .map(|p| p.get_name().replace('-', "_"))
                .unwrap_or_default();
            let mut args = serde_json::json!({ "kind": kind_name });
            if let Some(id) = &id {
                args["id"] = serde_json::json!(id);
            }
            for (key, p) in [("at", &at), ("from", &from), ("to", &to)] {
                if let Some(p) = p {
                    args[key] = serde_json::json!({ "x": p.x, "y": p.y });
                }
            }
            if !points.is_empty() {
                args["points"] = points
                    .iter()
                    .map(|p| serde_json::json!({ "x": p.x, "y": p.y }))
                    .collect();
            }
            if !courses.is_empty() {
                args["courses"] = serde_json::json!(courses);
            }
            if let Some(text) = &text_arg {
                args["text"] = serde_json::json!(text);
            }
            if let Some(size) = size_mm {
                args["size_mm"] = serde_json::json!(size);
            }
            if let Some(file) = &file {
                // The tool takes absolute paths only; a relative one is from this folder.
                let absolute = std::path::absolute(file)
                    .map_err(|e| Failure::Error(format!("{}: {e}", file.display())))?;
                args["file"] = serde_json::json!(absolute.to_string_lossy());
            }
            if let Some(degrees) = &orientation {
                args["orientation_deg"] = serde_json::json!(parse_number(lang, degrees)?);
            }
            if let Some(factor) = &stretch {
                args["stretch"] = serde_json::json!(parse_number(lang, factor)?);
            }
            if let Some(count) = &columns {
                args["columns"] = serde_json::json!(parse_count(lang, count)?);
            }
            if let Some(radius) = &corner_radius {
                args["corner_radius_mm"] = serde_json::json!(parse_number(lang, radius)?);
            }
            let count = if is_box { 2 } else { points.len() };
            let value = crate::query_cmd::run_tool(lang, &project, "add_special", args)?;
            if json {
                return crate::query_cmd::print_json(&value);
            }
            let id = value["id"].as_str().map_or_else(String::new, str::to_owned);
            let common = [("kind", v(kind_word)), ("id", v(id))];
            if is_point {
                let (x, y) = at.map_or_else(Default::default, |p| (fmt(p.x), fmt(p.y)));
                let mut args = common.to_vec();
                args.push(("x", v(x)));
                args.push(("y", v(y)));
                say(lang, "cli-edit-special-added-at", &args);
            } else {
                let mut args = common.to_vec();
                args.push(("count", FluentValue::from(count)));
                say(lang, "cli-edit-special-added-points", &args);
            }
        }
        SpecialCmd::TextStyle {
            project,
            id,
            font,
            bold,
            italic,
            auto_size,
            box_width_mm,
            box_height_mm,
            no_box,
            color,
            no_color,
            json,
        } => {
            let mut args = serde_json::json!({ "id": id });
            if let Some(font) = font {
                args["font"] = serde_json::json!(font);
            }
            for (key, value) in [("bold", bold), ("italic", italic), ("auto_size", auto_size)] {
                if let Some(value) = value {
                    args[key] = serde_json::json!(value);
                }
            }
            for (key, value) in [
                ("box_width_mm", &box_width_mm),
                ("box_height_mm", &box_height_mm),
            ] {
                if let Some(value) = value {
                    args[key] = serde_json::json!(parse_number(lang, value)?);
                }
            }
            if no_box {
                args["no_box"] = serde_json::json!(true);
            }
            if let Some(color) = color {
                args["color"] = serde_json::json!(color);
            }
            if no_color {
                args["no_color"] = serde_json::json!(true);
            }
            let value = crate::query_cmd::run_tool(lang, &project, "set_text_style", args)?;
            if json {
                return crate::query_cmd::print_json(&value);
            }
            say(lang, "cli-edit-special-text-style-set", &[("id", v(id))]);
        }
        SpecialCmd::LineStyle {
            project,
            id,
            kind,
            color,
            width_mm,
            gap_mm,
            dash_mm,
            corner_radius,
            no_appearance,
            json,
        } => {
            let mut args = serde_json::json!({ "id": id });
            if let Some(kind) = kind {
                args["kind"] = serde_json::json!(kind);
            }
            if let Some(color) = color {
                args["color"] = serde_json::json!(color);
            }
            for (key, value) in [
                ("width_mm", &width_mm),
                ("gap_mm", &gap_mm),
                ("dash_mm", &dash_mm),
                ("corner_radius_mm", &corner_radius),
            ] {
                if let Some(value) = value {
                    args[key] = serde_json::json!(parse_number(lang, value)?);
                }
            }
            if no_appearance {
                args["no_appearance"] = serde_json::json!(true);
            }
            let value = crate::query_cmd::run_tool(lang, &project, "set_line_appearance", args)?;
            if json {
                return crate::query_cmd::print_json(&value);
            }
            say(lang, "cli-edit-special-line-style-set", &[("id", v(id))]);
        }
        SpecialCmd::TextLines {
            project,
            id,
            text,
            line_before,
            line_after,
            clear,
            json,
        } => {
            let mut args = serde_json::json!({ "id": id });
            for (key, value) in [
                ("text", text),
                ("line_before", line_before),
                ("line_after", line_after),
            ] {
                if let Some(value) = value {
                    args[key] = serde_json::json!(value);
                }
            }
            if clear {
                args["clear"] = serde_json::json!(true);
            }
            let value = crate::query_cmd::run_tool(lang, &project, "set_special_text_lines", args)?;
            if json {
                return crate::query_cmd::print_json(&value);
            }
            say(lang, "cli-edit-special-text-lines-set", &[("id", v(id))]);
        }
        SpecialCmd::Text {
            project,
            id,
            text: new_text,
            size_mm,
            json,
        } => {
            let mut args = serde_json::json!({ "id": id });
            if let Some(new_text) = new_text {
                args["text"] = serde_json::json!(new_text);
            }
            if let Some(size) = size_mm {
                args["size_mm"] = serde_json::json!(size);
            }
            let value = crate::query_cmd::run_tool(lang, &project, "set_special_text", args)?;
            if json {
                return crate::query_cmd::print_json(&value);
            }
            // The library rounds the size; the answer shows what is stored.
            if let (Some(stored), Some(stored_size)) =
                (value["text"].as_str(), value["size_mm"].as_f64())
            {
                say(
                    lang,
                    "cli-edit-special-text-set",
                    &[
                        ("id", v(id)),
                        ("text", v(stored.to_owned())),
                        ("size", v(fmt(stored_size))),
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
        SpecialCmd::Order {
            project,
            id,
            front,
            back,
            to,
            json,
        } => {
            let mut args = serde_json::json!({ "id": id });
            if front {
                args["front"] = serde_json::json!(true);
            }
            if back {
                args["back"] = serde_json::json!(true);
            }
            if let Some(n) = to {
                args["to"] = serde_json::json!(parse_count(lang, &n)?);
            }
            let value = crate::query_cmd::run_tool(lang, &project, "order_special", args)?;
            if json {
                return crate::query_cmd::print_json(&value);
            }
            say(
                lang,
                "cli-edit-special-ordered",
                &[
                    ("id", v(id)),
                    ("position", v(value["position"].to_string())),
                    ("count", v(value["count"].to_string())),
                ],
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
        SpecialCmd::Remove { project, id, json } => {
            let value = crate::query_cmd::run_tool(
                lang,
                &project,
                "remove_special",
                serde_json::json!({ "id": id }),
            )?;
            if json {
                return crate::query_cmd::print_json(&value);
            }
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
            json,
        } => {
            let args = describe_args(
                serde_json::json!({ "id": id }),
                [c, d, e, f, g, h],
                f_text,
                clear_f_text,
                clear,
            );
            let value = crate::query_cmd::run_tool(lang, &project, "describe_special", args)?;
            if json {
                return crate::query_cmd::print_json(&value);
            }
            say(
                lang,
                "cli-edit-special-described",
                &[
                    ("id", v(id)),
                    ("columns", v(describe_columns_of(lang, &value))),
                ],
            );
        }
        SpecialCmd::Courses {
            project,
            id,
            courses,
            all,
            json,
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
            let args = if courses.is_empty() {
                serde_json::json!({ "id": id, "all": true })
            } else {
                serde_json::json!({ "id": id, "courses": courses })
            };
            let value = crate::query_cmd::run_tool(lang, &project, "set_special_courses", args)?;
            if json {
                return crate::query_cmd::print_json(&value);
            }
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
            json,
        } => {
            let mut args = serde_json::json!({ "name": name });
            if let Some(category) = rule_category {
                args["rule_category"] = serde_json::json!(category);
            }
            if let Some(starters) = starters {
                args["expected_starters"] = serde_json::json!(parse_count(lang, &starters)?);
            }
            let value = crate::query_cmd::run_tool(lang, &project, "add_class", args)?;
            if json {
                return crate::query_cmd::print_json(&value);
            }
            say(lang, "cli-edit-class-added", &[("name", v(name))]);
        }
        ClassCmd::Remove {
            project,
            name,
            json,
        } => {
            let args = serde_json::json!({ "name": name });
            let value = crate::query_cmd::run_tool(lang, &project, "remove_class", args)?;
            if json {
                return crate::query_cmd::print_json(&value);
            }
            say(lang, "cli-edit-class-removed", &[("name", v(name))]);
        }
        ClassCmd::Set {
            project,
            name,
            rule_category,
            no_rule_category,
            starters,
            no_starters,
            json,
        } => {
            let mut args = serde_json::json!({ "name": name });
            if let Some(category) = rule_category {
                args["rule_category"] = serde_json::json!(category);
            }
            if no_rule_category {
                args["no_rule_category"] = serde_json::json!(true);
            }
            if let Some(starters) = starters {
                args["expected_starters"] = serde_json::json!(parse_count(lang, &starters)?);
            }
            if no_starters {
                args["no_expected_starters"] = serde_json::json!(true);
            }
            let value = crate::query_cmd::run_tool(lang, &project, "set_class", args)?;
            if json {
                return crate::query_cmd::print_json(&value);
            }
            say(lang, "cli-edit-class-set", &[("name", v(name))]);
        }
    }
    Ok(())
}

pub fn course_control(code: String) -> CourseControl {
    CourseControl {
        exchange: false,
        flip: false,
        circle_gaps: Vec::new(),
        leg_gaps: Vec::new(),
        code: ControlCode(code),
        number: None,
        bends: vec![],
        taped: false,
        flag_part: None,
        sheet_after: None,
        sheet_before: None,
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

/// The comma-separated codes of one branch or body.
fn code_args(list: &str) -> Vec<String> {
    codes(list.split(',').map(str::to_owned))
}

/// The confirmation lines of a fork edit.
fn say_fork_change(lang: &Lang, name: &str, value: &serde_json::Value) {
    let kind = value["kind"].as_str().unwrap_or_default().to_owned();
    say(
        lang,
        "cli-edit-course-fork",
        &[
            ("name", v(name)),
            ("kind", v(kind)),
            (
                "variations",
                v(value["variations"].as_u64().unwrap_or_default().to_string()),
            ),
            (
                "splits",
                v(value["splits"].as_u64().unwrap_or_default().to_string()),
            ),
        ],
    );
    if value["stop_data_dropped"] == true {
        say(
            lang,
            "cli-edit-fork-stop-data-dropped",
            &[("name", v(name))],
        );
    }
}

/// Runs a fork tool and prints its answer.
fn fork_tool(
    lang: &Lang,
    project: &std::path::Path,
    tool: &str,
    name: &str,
    args: serde_json::Value,
    json: bool,
) -> Outcome {
    let value = crate::query_cmd::run_tool(lang, project, tool, args)?;
    if json {
        return crate::query_cmd::print_json(&value);
    }
    say_fork_change(lang, name, &value);
    Ok(())
}

fn fork(lang: &Lang, cmd: ForkCmd) -> Outcome {
    match cmd {
        ForkCmd::Add {
            project,
            name,
            from_start,
            after,
            branch,
            json,
        } => {
            let mut args = serde_json::json!({
                "name": name,
                "branches": branch.iter().map(|b| code_args(b)).collect::<Vec<_>>(),
            });
            place_args(lang, &mut args, from_start, after.as_deref())?;
            fork_tool(lang, &project, "add_fork", &name, args, json)
        }
        ForkCmd::Set {
            project,
            name,
            split,
            branch,
            controls,
            json,
        } => {
            let args = serde_json::json!({
                "name": name,
                "split": parse_count(lang, &split)?,
                "branch": parse_count(lang, &branch)?,
                "controls": code_args(&controls),
            });
            fork_tool(lang, &project, "set_branch", &name, args, json)
        }
        ForkCmd::Remove {
            project,
            name,
            split,
            json,
        } => {
            let args = serde_json::json!({
                "name": name,
                "split": parse_count(lang, &split)?,
            });
            fork_tool(lang, &project, "remove_split", &name, args, json)
        }
    }
}

fn fork_loop(lang: &Lang, cmd: LoopCmd) -> Outcome {
    let LoopCmd::Add {
        project,
        name,
        from_start,
        after,
        body,
        json,
    } = cmd;
    let mut args = serde_json::json!({ "name": name, "body": code_args(&body) });
    place_args(lang, &mut args, from_start, after.as_deref())?;
    fork_tool(lang, &project, "add_loop", &name, args, json)
}

pub fn course(lang: &Lang, cmd: CourseCmd) -> Outcome {
    match cmd {
        CourseCmd::Fork { action } => fork(lang, action)?,
        CourseCmd::Loop { action } => fork_loop(lang, action)?,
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
            if time_limit.is_some() || penalty.is_some() {
                return Err(Failure::Usage(text(lang, "cli-course-add-score-only", &[])));
            }
            let mut args = serde_json::json!({ "name": name, "start": start, "finish": finish });
            let controls = codes(controls);
            if !controls.is_empty() {
                args["controls"] = serde_json::json!(controls);
            }
            let classes = codes(classes);
            if !classes.is_empty() {
                args["classes"] = serde_json::json!(classes);
            }
            if let Some(climb) = climb {
                args["climb_m"] = serde_json::json!(parse_count(lang, &climb)?);
            }
            if let Some(scale) = print_scale {
                args["print_scale"] = serde_json::json!(parse_count(lang, &scale)?);
            }
            let value = crate::query_cmd::run_tool(lang, &project, "add_course", args)?;
            if json {
                return crate::query_cmd::print_json(&value);
            }
            say(lang, "cli-edit-course-added", &[("name", v(name))]);
        }
        CourseCmd::Controls {
            project,
            name,
            codes: list,
            json,
        } => {
            let list = codes(list.split(',').map(|c| c.trim().to_owned()));
            let args = serde_json::json!({ "name": name, "codes": list });
            let value = crate::query_cmd::run_tool(lang, &project, "set_course_controls", args)?;
            if json {
                return crate::query_cmd::print_json(&value);
            }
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
            say_cleared_json(lang, &value);
        }
        CourseCmd::Rename {
            project,
            from,
            to,
            json,
        } => {
            let args = serde_json::json!({ "from": from, "to": to });
            let value = crate::query_cmd::run_tool(lang, &project, "rename_course", args)?;
            if json {
                return crate::query_cmd::print_json(&value);
            }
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
        CourseCmd::Remove {
            project,
            name,
            json,
        } => {
            let args = serde_json::json!({ "name": name });
            let value = crate::query_cmd::run_tool(lang, &project, "remove_course", args)?;
            if json {
                return crate::query_cmd::print_json(&value);
            }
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
            json,
        } => {
            // The command line and the tool count from 1 as on the map. A call without a target
            // gets the position 0, which the tool refuses with the sentence for a bad position.
            let shown = after.as_deref().map(|a| parse_count(lang, a)).transpose()?;
            let bends = bend
                .iter()
                .map(|b| parse_point(lang, b))
                .collect::<Result<Vec<_>, _>>()?;
            let count = bends.len();
            let mut args = serde_json::json!({ "name": name });
            if from_start {
                args["from_start"] = serde_json::json!(true);
            } else {
                args["after"] = serde_json::json!(shown.unwrap_or(0));
            }
            if !bends.is_empty() {
                args["bends"] = bends
                    .iter()
                    .map(|p| serde_json::json!({ "x": p.x, "y": p.y }))
                    .collect();
            }
            if let Some((kind, bend)) = flag.zip(flag_bend) {
                args["flag"] = serde_json::json!(kind.tool_name());
                args["flag_bend"] = serde_json::json!(parse_count(lang, &bend)?);
            } else if taped || no_flag {
                args["taped"] = serde_json::json!(taped);
            }
            let value = crate::query_cmd::run_tool(lang, &project, "set_leg", args)?;
            if json {
                return crate::query_cmd::print_json(&value);
            }
            let flagged = match value["flag"].as_str() {
                Some(kind) => text(
                    lang,
                    "cli-edit-leg-flagged",
                    &[
                        ("kind", v(kind)),
                        (
                            "bend",
                            v(value["flag_bend"].as_u64().unwrap_or(0).to_string()),
                        ),
                    ],
                ),
                None if value["taped"] == true => text(lang, "word-taped", &[]),
                None => text(lang, "word-not-taped", &[]),
            };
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
            // Only a flag that went without being asked for is worth a line.
            if value["flag_removed"] == true && !no_flag {
                say(lang, "cli-edit-leg-flag-removed", &[("name", v(name))]);
            }
        }
        CourseCmd::Exchange {
            project,
            name,
            from_start,
            after,
            at,
            flip,
            unmark,
            remove,
            json,
        } => {
            let mut args = serde_json::json!({ "name": name });
            place_args(lang, &mut args, from_start, after.as_deref())?;
            if let Some(at) = &at {
                let p = parse_point(lang, at)?;
                args["at"] = serde_json::json!({ "x": p.x, "y": p.y });
            }
            if flip {
                args["flip"] = serde_json::json!(true);
            }
            if unmark {
                args["unmark"] = serde_json::json!(true);
            }
            if remove {
                args["remove"] = serde_json::json!(true);
            }
            let value = crate::query_cmd::run_tool(lang, &project, "set_map_exchange", args)?;
            if json {
                return crate::query_cmd::print_json(&value);
            }
            say_stop_change(lang, &name, &value);
        }
        CourseCmd::Issue {
            project,
            name,
            before_start,
            after_start,
            after,
            at,
            remove,
            json,
        } => {
            let mut args = serde_json::json!({ "name": name });
            if before_start {
                args["before_start"] = serde_json::json!(true);
            }
            if after_start {
                args["after_start"] = serde_json::json!(true);
            }
            place_args(lang, &mut args, false, after.as_deref())?;
            if let Some(at) = &at {
                let p = parse_point(lang, at)?;
                args["at"] = serde_json::json!({ "x": p.x, "y": p.y });
            }
            if remove {
                args["remove"] = serde_json::json!(true);
            }
            let value = crate::query_cmd::run_tool(lang, &project, "set_map_issue", args)?;
            if json {
                return crate::query_cmd::print_json(&value);
            }
            say_issue_change(lang, &name, &value);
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
            json,
        } => {
            let shown = control
                .as_deref()
                .or(leg_after.as_deref())
                .map(|a| parse_count(lang, a))
                .transpose()?;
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
            let circle = at_finish || control.is_some();
            let mut args = serde_json::json!({ "name": name });
            let (tool, site_word) = if circle {
                args["gaps"] = ranges
                    .iter()
                    .map(|&(start, end)| serde_json::json!({ "start": start, "end": end }))
                    .collect();
                if at_finish {
                    args["finish"] = serde_json::json!(true);
                } else {
                    args["control"] = serde_json::json!(shown.unwrap_or(0));
                }
                if no_same_scale {
                    args["same_scale"] = serde_json::json!(false);
                }
                (
                    "set_circle_gaps",
                    if at_finish { "finish" } else { "control" },
                )
            } else {
                args["gaps"] = ranges
                    .iter()
                    .map(|&(from, to)| serde_json::json!({ "from": from, "to": to }))
                    .collect();
                if leg_from_start {
                    args["from_start"] = serde_json::json!(true);
                } else {
                    args["after"] = serde_json::json!(shown.unwrap_or(0));
                }
                (
                    "set_leg_gaps",
                    if leg_from_start { "start" } else { "after" },
                )
            };
            let value = crate::query_cmd::run_tool(lang, &project, tool, args)?;
            if json {
                return crate::query_cmd::print_json(&value);
            }
            let stored = value["gaps"].as_u64().unwrap_or_default();
            let id = if circle {
                "cli-edit-course-gap-circle"
            } else {
                "cli-edit-course-gap-leg"
            };
            say(
                lang,
                id,
                &[
                    ("site", v(site_word)),
                    ("index", v(shown.unwrap_or(0).to_string())),
                    ("name", v(name)),
                    ("count", v(stored.to_string())),
                ],
            );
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
        CourseCmd::Text {
            project,
            name,
            after,
            line_before,
            line_after,
            clear,
            json,
        } => {
            let shown = parse_count(lang, &after)?;
            let mut args = serde_json::json!({ "name": name, "after": shown });
            for (key, value) in [("line_before", line_before), ("line_after", line_after)] {
                if let Some(value) = value {
                    args[key] = serde_json::json!(value);
                }
            }
            if clear {
                args["clear"] = serde_json::json!(true);
            }
            let value = crate::query_cmd::run_tool(lang, &project, "set_visit_text", args)?;
            if json {
                return crate::query_cmd::print_json(&value);
            }
            say(
                lang,
                "cli-edit-visit-text-set",
                &[("name", v(name)), ("index", v(shown.to_string()))],
            );
        }
        CourseCmd::Number {
            project,
            name,
            after,
            direction,
            gap,
            clear,
            json,
        } => {
            let shown = parse_count(lang, &after)?;
            let placement = match (direction, gap) {
                (Some(direction), Some(gap)) if !clear => {
                    Some(parse_placement(lang, &direction, &gap)?)
                }
                _ => None,
            };
            let mut args = serde_json::json!({ "name": name, "after": shown });
            match &placement {
                Some(p) => {
                    args["direction"] = serde_json::json!(p.direction);
                    args["gap_mm"] = serde_json::json!(p.gap_mm);
                }
                None => args["clear"] = serde_json::json!(true),
            }
            let value = crate::query_cmd::run_tool(lang, &project, "set_course_number", args)?;
            if json {
                return crate::query_cmd::print_json(&value);
            }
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
            json,
        } => {
            let mut args = serde_json::json!({ "name": name });
            if overwrite {
                args["overwrite"] = serde_json::json!(true);
            }
            let value = crate::query_cmd::run_tool(lang, &project, "place_numbers", args)?;
            if json {
                return crate::query_cmd::print_json(&value);
            }
            let placed = value["placed"].as_u64().unwrap_or_default() as usize;
            // Nothing placed although --overwrite would place course numbers again: say so.
            if placed == 0 && !overwrite && has_replaceable_numbers(lang, &project, &name)? {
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

/// Whether the course has numbers of its own that `--overwrite` would place again: a number on a
/// visit that no control-wide number covers.
fn has_replaceable_numbers(lang: &Lang, project: &Path, name: &str) -> Result<bool, Failure> {
    let file = load(lang, project)?;
    let replaceable = file
        .event
        .courses
        .iter()
        .find(|c| c.name == name)
        .is_some_and(|c| match &c.kind {
            CourseKind::Individual { controls } => {
                controls.iter().filter(|cc| cc.number.is_some()).any(|cc| {
                    !file
                        .event
                        .controls
                        .iter()
                        .any(|c| c.code == cc.code && c.number.is_some())
                })
            }
            _ => false,
        });
    Ok(replaceable)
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

/// `from_start` or `after` (counted from 1 as on the map) as the arguments of a tool.
fn place_args(
    lang: &Lang,
    args: &mut serde_json::Value,
    from_start: bool,
    after: Option<&str>,
) -> Result<(), Failure> {
    if from_start {
        args["from_start"] = serde_json::json!(true);
    } else if let Some(after) = after {
        args["after"] = serde_json::json!(parse_count(lang, after)?);
    }
    Ok(())
}

/// The confirmation line of `course issue`.
fn say_issue_change(lang: &Lang, name: &str, value: &serde_json::Value) {
    let word = |key: &str| value[key].as_str().unwrap_or_default().to_owned();
    let after = value["after"].as_u64().unwrap_or_default().to_string();
    say(
        lang,
        "cli-edit-course-issue",
        &[
            ("name", v(name)),
            ("action", v(word("action"))),
            ("code", v(word("code"))),
            ("place", v(word("place"))),
            ("after", v(after)),
        ],
    );
}

/// The confirmation line of `course exchange`.
fn say_stop_change(lang: &Lang, name: &str, value: &serde_json::Value) {
    let action = value["action"].as_str().unwrap_or_default().to_owned();
    let code = value["code"].as_str().unwrap_or_default().to_owned();
    let place = value["after"].as_u64().unwrap_or_default().to_string();
    say(
        lang,
        "cli-edit-course-stop",
        &[
            ("name", v(name)),
            ("action", v(action)),
            ("code", v(code)),
            ("place", v(place)),
            ("flip", v(if value["flip"] == true { "yes" } else { "no" })),
        ],
    );
}

fn say(lang: &Lang, id: &str, args: &[(&str, FluentValue)]) {
    println!("{}", text(lang, id, args));
}
