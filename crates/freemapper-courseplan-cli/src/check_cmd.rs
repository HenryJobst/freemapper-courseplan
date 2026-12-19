// SPDX-License-Identifier: AGPL-3.0-or-later

//! `check`, `finding accept`/`remove`, `event profile`, `event start-window` and `event set`. `check` prints
//! the findings grouped by course and a summary; it exits with 1 when a finding that is not
//! accepted is an error.

use std::path::{Path, PathBuf};

use clap::{ArgGroup, Subcommand};
use freemapper_courseplan::check::{
    CheckReport, Finding, Location, Skipped, check_event_as, source_text,
};
use freemapper_courseplan::map::map_kind_for_file;
use freemapper_courseplan::rules::{RuleSet, Severity, load_rule_set};
use freemapper_courseplan::text::{FluentValue, Lang, Localize, text};
use freemapper_courseplan_model::{AcceptedFinding, ControlCode, Event, LegRef};

use crate::edit_cmd::parse_count;
use crate::print::layout::{self, LayoutNote, layout_notes};

use crate::edit_cmd::{Failure, codes, load, read_map};
use crate::query_cmd::{print_json, run_tool};

type Outcome = Result<(), Failure>;

// The help texts come from the catalog (see `edit_cmd::localize_groups`), not from doc comments.
#[derive(Subcommand)]
pub enum FindingCmd {
    /// Accept a finding as an intended exception
    Accept {
        project: PathBuf,
        rule: String,
        #[arg(long, value_name = "31,32", value_delimiter = ',')]
        controls: Vec<String>,
        #[arg(
            long,
            value_name = "COURSE:N",
            num_args = 1,
            action = clap::ArgAction::Append
        )]
        leg: Vec<String>,
        #[arg(long, value_name = "NAME")]
        course: Option<String>,
        #[arg(long)]
        note: String,
        #[arg(long)]
        json: bool,
    },
    /// Remove an accepted finding
    Remove {
        project: PathBuf,
        rule: String,
        #[arg(long, value_name = "31,32", value_delimiter = ',')]
        controls: Vec<String>,
        #[arg(
            long,
            value_name = "COURSE:N",
            num_args = 1,
            action = clap::ArgAction::Append
        )]
        leg: Vec<String>,
        #[arg(long, value_name = "NAME")]
        course: Option<String>,
        #[arg(long)]
        json: bool,
    },
}

#[derive(Subcommand)]
pub enum EventCmd {
    /// Set the rule profile and its overlays
    Profile {
        project: PathBuf,
        base: String,
        #[arg(
            long,
            value_name = "ID",
            num_args = 1,
            action = clap::ArgAction::Append
        )]
        overlay: Vec<String>,
        #[arg(long)]
        json: bool,
    },
    /// Set or remove the start window
    #[command(group(
        ArgGroup::new("mode").required(true).args(["minutes", "none"])
    ))]
    StartWindow {
        project: PathBuf,
        minutes: Option<String>,
        #[arg(long)]
        none: bool,
        #[arg(long)]
        json: bool,
    },
    /// Move, scale and rotate every position of the event
    #[command(group(
        ArgGroup::new("what").required(true).multiple(true)
            .args(["move_by", "scale", "rotate", "pivot"])
    ))]
    Transform {
        project: PathBuf,
        #[arg(long = "move", value_name = "DX,DY", allow_hyphen_values = true)]
        move_by: Option<String>,
        #[arg(long, allow_hyphen_values = true)]
        scale: Option<String>,
        #[arg(long, allow_hyphen_values = true)]
        rotate: Option<String>,
        #[arg(long, value_name = "X,Y", allow_hyphen_values = true)]
        pivot: Option<String>,
        #[arg(long)]
        dry_run: bool,
        #[arg(long)]
        json: bool,
    },
    /// Set or remove the description standard and language
    #[command(group(
        ArgGroup::new("what").required(true).multiple(true)
            .args(["standard", "language", "no_standard", "no_language"])
    ))]
    Descriptions {
        project: PathBuf,
        /// The description standard, 2004 or 2018
        #[arg(long, value_name = "2004|2018", conflicts_with = "no_standard")]
        standard: Option<String>,
        /// The language of the descriptions, a language code such as en or de
        #[arg(long, value_name = "CODE", conflicts_with = "no_language")]
        language: Option<String>,
        #[arg(long)]
        no_standard: bool,
        #[arg(long)]
        no_language: bool,
        #[arg(long)]
        json: bool,
    },
    /// Set or remove the punch card of the event
    #[command(group(
        ArgGroup::new("what").required(true).multiple(true)
            .args(["rows", "columns", "left_to_right", "top_to_bottom", "none"])
    ))]
    PunchCard {
        project: PathBuf,
        /// The rows of the card, 1 to 16
        #[arg(long, value_name = "N", conflicts_with = "none")]
        rows: Option<u32>,
        /// The columns of the card, 1 to 16
        #[arg(long, value_name = "N", conflicts_with = "none")]
        columns: Option<u32>,
        /// Number the boxes from left to right
        #[arg(long, value_name = "BOOL", conflicts_with = "none")]
        left_to_right: Option<bool>,
        /// Number the boxes from top to bottom
        #[arg(long, value_name = "BOOL", conflicts_with = "none")]
        top_to_bottom: Option<bool>,
        /// Remove the card
        #[arg(long)]
        none: bool,
        #[arg(long)]
        json: bool,
    },
    /// Set or reset the appearance of the event
    #[command(group(
        ArgGroup::new("what").required(true).multiple(true).args([
            "circle_size",
            "line_width",
            "center_dot",
            "number_size",
            "number_bold",
            "number_font",
            "number_outline",
            "leg_gap",
            "scale_sizes",
            "blend",
            "purple",
            "default_purple",
            "descriptions_purple",
            "ocad_overprint",
            "unset",
            "reset",
        ])
    ))]
    Appearance {
        project: PathBuf,
        /// The size of the control circles relative to the standard, 0.1 to 10
        #[arg(long, value_name = "FACTOR", conflicts_with = "reset")]
        circle_size: Option<f64>,
        /// The width of the course lines relative to the standard, 0.1 to 10
        #[arg(long, value_name = "FACTOR", conflicts_with = "reset")]
        line_width: Option<f64>,
        /// The diameter of the centre dot in millimetres, 0 to 20
        #[arg(long, value_name = "MM", conflicts_with = "reset")]
        center_dot: Option<f64>,
        /// The size of the control numbers relative to the standard, 0.1 to 10
        #[arg(long, value_name = "FACTOR", conflicts_with = "reset")]
        number_size: Option<f64>,
        /// Print the control numbers in bold
        #[arg(long, value_name = "BOOL", conflicts_with = "reset")]
        number_bold: Option<bool>,
        /// The font of the control numbers, Roboto or Arial
        #[arg(long, value_name = "FONT", conflicts_with = "reset")]
        number_font: Option<String>,
        /// The width of the outline of the control numbers in millimetres, 0 to 20
        #[arg(long, value_name = "MM", conflicts_with = "reset")]
        number_outline: Option<f64>,
        /// The size of the gaps Purple Pen cuts into legs by itself in millimetres, 0 to 20
        #[arg(long, value_name = "MM", conflicts_with = "reset")]
        leg_gap: Option<f64>,
        /// How the symbol sizes scale: none, relative_to_map or relative_to_15000
        #[arg(long, value_name = "KIND", conflicts_with = "reset")]
        scale_sizes: Option<String>,
        /// How the purple meets the map: off, blend or layer
        #[arg(long, value_name = "off|blend|layer", conflicts_with = "reset")]
        blend: Option<String>,
        /// The number of the map layer below which the purple lies, with --blend layer
        #[arg(long, value_name = "N", conflicts_with = "reset")]
        layer: Option<i32>,
        /// The purple as cyan, magenta, yellow and black, each 0 to 1
        #[arg(
            long,
            value_name = "C,M,Y,K",
            value_delimiter = ',',
            conflicts_with_all = ["default_purple", "reset"]
        )]
        purple: Option<Vec<f64>>,
        /// Remove the purple, so that Purple Pen's own stays
        #[arg(long, conflicts_with = "reset")]
        default_purple: bool,
        /// Print the description sheet in purple
        #[arg(long, value_name = "BOOL", conflicts_with = "reset")]
        descriptions_purple: Option<bool>,
        /// Use the OCAD overprint colours
        #[arg(long, value_name = "BOOL", conflicts_with = "reset")]
        ocad_overprint: Option<bool>,
        /// Take a value back to not set, by its name (repeatable)
        #[arg(long, value_name = "FIELD", conflicts_with = "reset")]
        unset: Vec<String>,
        /// Remove the appearance of the event
        #[arg(long)]
        reset: bool,
        #[arg(long)]
        json: bool,
    },
    /// Set or remove the custom description text of a symbol
    #[command(group(
        ArgGroup::new("what").required(true).multiple(true)
            .args(["text", "key", "no_key", "remove"])
    ))]
    SymbolText {
        project: PathBuf,
        /// The symbol number, such as 6.2
        symbol: String,
        /// The language code of the text; with --remove, only the text in this language goes
        #[arg(long, value_name = "CODE")]
        lang: Option<String>,
        /// The text, at most 200 characters
        #[arg(
            long,
            value_name = "TEXT",
            requires = "lang",
            conflicts_with = "remove"
        )]
        text: Option<String>,
        /// The text is the plural form
        #[arg(long, requires = "text")]
        plural: bool,
        #[arg(long, value_name = "WORD", requires = "text")]
        gender: Option<String>,
        #[arg(long = "case", value_name = "WORD", requires = "text")]
        grammatical_case: Option<String>,
        #[arg(long, value_name = "WORD", requires = "text")]
        modified_case: Option<String>,
        /// The key of the sheet lists the symbol
        #[arg(long, conflicts_with_all = ["no_key", "remove"])]
        key: bool,
        /// The key of the sheet does not list the symbol
        #[arg(long, conflicts_with_all = ["key", "remove"])]
        no_key: bool,
        /// Remove the text in --lang, or every text of the symbol without --lang
        #[arg(long)]
        remove: bool,
        #[arg(long)]
        json: bool,
    },
    /// Point the event at another map file of the same scale
    SetMap {
        project: PathBuf,
        map: PathBuf,
        #[arg(long)]
        json: bool,
    },
    /// Set or remove the date and the organizer
    #[command(group(
        ArgGroup::new("what").required(true).multiple(true)
            .args(["date", "organizer", "no_date", "no_organizer"])
    ))]
    Set {
        project: PathBuf,
        #[arg(long, value_name = "YYYY-MM-DD", conflicts_with = "no_date")]
        date: Option<String>,
        #[arg(long, value_name = "TEXT", conflicts_with = "no_organizer")]
        organizer: Option<String>,
        #[arg(long)]
        no_date: bool,
        #[arg(long)]
        no_organizer: bool,
        #[arg(long)]
        json: bool,
    },
}

fn v(value: impl Into<String>) -> FluentValue<'static> {
    FluentValue::from(value.into())
}

/// The rule set the event names.
pub fn rule_set(lang: &Lang, event: &Event) -> Result<RuleSet, Failure> {
    load_rule_set(&event.event.rule_profile, &event.event.rule_overlays)
        .map_err(|e| Failure::Error(e.localize(lang)))
}

/// `check <PROJECT> [--all]`.
pub fn check(lang: &Lang, project: PathBuf, all: bool, json: bool) -> Outcome {
    if json {
        return check_json(lang, &project, all);
    }
    let file = load(lang, &project)?;
    let rules = rule_set(lang, &file.event)?;
    let map = read_map(lang, &file)?;
    let report = check_event_as(
        &file.event,
        &map,
        map_kind_for_file(&map, &file.map_path()),
        &rules,
    );
    let mut lines = report_lines(lang, &file.event, &rules, &report, all);
    let notes = layout_notes(&file, map.georef.scale_denominator);
    if !notes.is_empty() {
        // Before the summary line, which stays last.
        let at = lines.len().saturating_sub(1);
        lines.splice(at..at, print_lines(lang, &notes));
    }
    for line in lines {
        println!("{line}");
    }
    exit_status(&report)
}

/// `check --json`: the answer of the MCP tool `check`. Exit code 1 when it counts an error, as without
/// `--json`.
fn check_json(lang: &Lang, project: &Path, all: bool) -> Outcome {
    let answer =
        crate::query_cmd::run_tool(lang, project, "check", serde_json::json!({ "all": all }))?;
    crate::query_cmd::print_json(&answer)?;
    if answer["summary"]["errors"].as_u64().unwrap_or(0) > 0 {
        Err(Failure::Findings)
    } else {
        Ok(())
    }
}

/// The words of one print layout note (`check-print-layout-scale`).
pub fn layout_note_text(lang: &Lang, note: &LayoutNote) -> String {
    text(
        lang,
        "check-print-layout-scale",
        &[
            ("course", v(note.course.clone())),
            ("scale", v(note.scale.to_string())),
        ],
    )
}

/// The group "print:" of the report, one indented line per note.
fn print_lines(lang: &Lang, notes: &[LayoutNote]) -> Vec<String> {
    let mut lines = vec![text(lang, "cli-check-group-print", &[])];
    lines.extend(notes.iter().map(|n| {
        format!(
            "  {} ({})",
            layout_note_text(lang, n),
            layout::LAYOUT_NOTE_SOURCE
        )
    }));
    lines
}

/// Exit code 1 (without a further message) when a finding that is not accepted is an error.
pub fn exit_status(report: &CheckReport) -> Outcome {
    if report.has_errors() {
        Err(Failure::Findings)
    } else {
        Ok(())
    }
}

fn severity_word(lang: &Lang, severity: Severity) -> String {
    let id = match severity {
        Severity::Error => "check-severity-error",
        Severity::Warning => "check-severity-warning",
        Severity::Hint => "check-severity-hint",
    };
    text(lang, id, &[])
}

/// `<severity> <location>: <text> (<rule id>, <doc> <section>)`; a value this program proposes
/// names its source as such (ruling R27).
fn finding_line(lang: &Lang, event: &Event, finding: &Finding) -> String {
    format!(
        "{} {}: {} ({}, {})",
        severity_word(lang, finding.severity),
        finding.location.text_in(lang, event),
        finding.text(lang),
        finding.rule,
        source_text(lang, &finding.source)
    )
}

/// The finding line and, with `all`, the note of its rule in `lang` below it, indented like the
/// note of an accepted finding.
fn finding_lines(
    lang: &Lang,
    event: &Event,
    rules: &RuleSet,
    finding: &Finding,
    all: bool,
) -> Vec<String> {
    let mut lines = vec![finding_line(lang, event, finding)];
    let note = rules
        .rule(&finding.rule)
        .and_then(|r| r.rule.note.as_ref())
        .map(|n| n.get(&lang.code()).to_owned());
    if let Some(note) = note.filter(|n| all && !n.is_empty()) {
        lines.push(format!(
            "  {}",
            text(lang, "cli-check-rule-note", &[("note", v(note))])
        ));
    }
    lines
}

/// `<rule id>, <location>: <reason>`; a course that is not checked at all has no rule id.
fn skipped_line(lang: &Lang, event: &Event, skipped: &Skipped) -> String {
    let place = skipped.location.text_in(lang, event);
    match &skipped.rule {
        Some(rule) => format!("{rule}, {place}: {}", skipped.text(lang)),
        None => format!("{place}: {}", skipped.text(lang)),
    }
}

/// Where a location sorts inside its group: the event before its controls; in a course the
/// course itself, then its legs by position.
fn order_in_group(location: &Location) -> u32 {
    match location {
        Location::Event | Location::Course(_) => 0,
        Location::Control { .. } | Location::Controls { .. } => 1,
        Location::Leg { leg, .. } => leg.after + 1,
        Location::Legs { legs, .. } => legs.first().map_or(0, |l| l.after) + 1,
    }
}

/// The groups of the output: the event first (findings at the event and at controls), then one
/// group per course in file order. Each group lists what `items` puts in it, the course before
/// its legs and the legs in running order; items at the same place keep rule order.
fn grouped<T>(
    lang: &Lang,
    event: &Event,
    items: &[T],
    location: impl Fn(&T) -> &Location,
    lines_of: impl Fn(&T) -> Vec<String>,
) -> Vec<String> {
    let mut out = Vec::new();
    let mut group = |heading: String, of: &dyn Fn(Option<&str>) -> bool| {
        let mut members: Vec<&T> = items.iter().filter(|i| of(location(i).course())).collect();
        members.sort_by_key(|i| order_in_group(location(i)));
        let lines: Vec<String> = members
            .into_iter()
            .flat_map(&lines_of)
            .map(|l| format!("  {l}"))
            .collect();
        if !lines.is_empty() {
            out.push(heading);
            out.extend(lines);
        }
    };
    group(text(lang, "cli-check-group-event", &[]), &|c| c.is_none());
    for course in &event.courses {
        let name = course.name.as_str();
        group(
            text(lang, "cli-check-group-course", &[("course", v(name))]),
            &|c| c == Some(name),
        );
    }
    out
}

/// Every line `check` prints: findings by course, courses that are not checked, the summary;
/// with `all` also the note of each finding's rule, the accepted findings with their notes, the
/// acceptances that match no finding (ruling R25) and the skipped rules.
pub fn report_lines(
    lang: &Lang,
    event: &Event,
    rules: &RuleSet,
    report: &CheckReport,
    all: bool,
) -> Vec<String> {
    let mut lines = grouped(
        lang,
        event,
        &report.findings,
        |f| &f.location,
        |f| finding_lines(lang, event, rules, f, all),
    );
    let unchecked: Vec<&Skipped> = report.skipped.iter().filter(|s| s.rule.is_none()).collect();
    for skipped in &unchecked {
        lines.push(skipped_line(lang, event, skipped));
    }
    let note_line =
        |note: &str| format!("    {}", text(lang, "cli-check-note", &[("note", v(note))]));
    if all {
        if !report.accepted.is_empty() {
            lines.push(text(lang, "cli-check-heading-accepted", &[]));
            for (finding, note) in &report.accepted {
                let mut shown = finding_lines(lang, event, rules, finding, all).into_iter();
                lines.extend(shown.next().map(|l| format!("  {l}")));
                lines.push(note_line(note));
                lines.extend(shown.map(|l| format!("  {l}")));
            }
        }
        if !report.unmatched.is_empty() {
            lines.push(text(lang, "cli-check-heading-unmatched", &[]));
            for accepted in &report.unmatched {
                let place = Location::of_accepted(event, accepted).text_in(lang, event);
                lines.push(format!("  {}, {place}", accepted.rule));
                lines.push(note_line(&accepted.note));
            }
            lines.push(format!("  {}", text(lang, "cli-check-unmatched-hint", &[])));
        }
        let by_rule: Vec<&Skipped> = report.skipped.iter().filter(|s| s.rule.is_some()).collect();
        if !by_rule.is_empty() {
            lines.push(text(lang, "cli-check-heading-skipped", &[]));
            for skipped in by_rule {
                lines.push(format!("  {}", skipped_line(lang, event, skipped)));
            }
        }
    }
    let count = |n: usize| FluentValue::from(n);
    lines.push(text(
        lang,
        "cli-check-summary",
        &[
            ("errors", count(report.count(Severity::Error))),
            ("warnings", count(report.count(Severity::Warning))),
            ("hints", count(report.count(Severity::Hint))),
            ("accepted", count(report.accepted.len())),
            ("unmatched", count(report.unmatched.len())),
            ("skipped", count(report.skipped.len())),
        ],
    ));
    let hidden = !report.accepted.is_empty()
        || !report.unmatched.is_empty()
        || unchecked.len() < report.skipped.len();
    if !all && hidden {
        lines.push(text(lang, "cli-check-show-all", &[]));
    }
    lines
}

/// `COURSE:N`, the leg that leaves position N of a course's stop list (0 is the start). Its ends
/// are left empty; `accept_finding` fills them from the course.
fn parse_leg(lang: &Lang, value: &str) -> Result<LegRef, Failure> {
    let bad = || Failure::Usage(text(lang, "cli-finding-bad-leg", &[("value", v(value))]));
    let (course, after) = value.rsplit_once(':').ok_or_else(bad)?;
    let course = course.trim();
    let after = after.trim().parse::<u32>().map_err(|_| bad())?;
    if course.is_empty() {
        return Err(bad());
    }
    Ok(LegRef::at(course, after))
}

/// The accepted finding the arguments name.
fn named(
    lang: &Lang,
    rule: String,
    controls: Vec<String>,
    leg: Vec<String>,
    course: Option<String>,
    note: String,
) -> Result<AcceptedFinding, Failure> {
    Ok(AcceptedFinding {
        rule,
        controls: codes(controls).into_iter().map(ControlCode).collect(),
        course: course.filter(|c| !c.is_empty()),
        legs: leg
            .iter()
            .map(|l| parse_leg(lang, l))
            .collect::<Result<_, _>>()?,
        note,
    })
}

/// Where an accepted finding sits, for the confirmation line, with the leg ends it stores.
fn place_text(lang: &Lang, event: &Event, finding: &AcceptedFinding) -> String {
    match Location::of_accepted(event, finding) {
        Location::Event => text(lang, "cli-finding-at-event", &[]),
        location => text(
            lang,
            "cli-finding-at",
            &[("location", v(location.text_in(lang, event)))],
        ),
    }
}

/// The arguments of `accept_finding` and `remove_accepted_finding` for the finding a command
/// names: the controls and legs only when given.
fn finding_args(finding: &AcceptedFinding) -> serde_json::Value {
    let mut args = serde_json::json!({ "rule": finding.rule });
    if !finding.controls.is_empty() {
        let controls: Vec<&str> = finding.controls.iter().map(|c| c.0.as_str()).collect();
        args["controls"] = serde_json::json!(controls);
    }
    if !finding.legs.is_empty() {
        args["legs"] = finding
            .legs
            .iter()
            .map(|l| serde_json::json!({ "course": l.course, "after": l.after }))
            .collect();
    }
    if let Some(course) = &finding.course {
        args["course"] = serde_json::json!(course);
    }
    args
}

/// The accepted finding of a tool answer (`rule`, `course`, `controls`, `legs`, `note`).
fn accepted_of(value: &serde_json::Value) -> AcceptedFinding {
    let text_of = |v: &serde_json::Value| v.as_str().unwrap_or_default().to_owned();
    AcceptedFinding {
        rule: text_of(&value["rule"]),
        controls: value["controls"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|c| ControlCode(text_of(c)))
            .collect(),
        course: value["course"].as_str().map(str::to_owned),
        legs: value["legs"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|l| LegRef {
                course: text_of(&l["course"]),
                after: l["after"].as_u64().unwrap_or_default() as u32,
                from: text_of(&l["from"]),
                to: text_of(&l["to"]),
            })
            .collect(),
        note: text_of(&value["note"]),
    }
}

pub fn finding(lang: &Lang, cmd: FindingCmd) -> Outcome {
    match cmd {
        FindingCmd::Accept {
            project,
            rule,
            controls,
            leg,
            course,
            note,
            json,
        } => {
            let finding = named(lang, rule, controls, leg, course, note.clone())?;
            let mut args = finding_args(&finding);
            args["note"] = serde_json::json!(note);
            let value = run_tool(lang, &project, "accept_finding", args)?;
            if json {
                return print_json(&value);
            }
            // The stored entry has the leg ends `accept_finding` filled in.
            let stored = accepted_of(&value);
            let id = if value["replaced"] == true {
                "cli-finding-note-replaced"
            } else {
                "cli-finding-accepted"
            };
            let file = load(lang, &project)?;
            say(
                lang,
                id,
                &[
                    ("rule", v(stored.rule.as_str())),
                    ("location", v(place_text(lang, &file.event, &stored))),
                ],
            );
        }
        FindingCmd::Remove {
            project,
            rule,
            controls,
            leg,
            course,
            json,
        } => {
            let finding = named(lang, rule, controls, leg, course, String::new())?;
            let value = run_tool(
                lang,
                &project,
                "remove_accepted_finding",
                finding_args(&finding),
            )?;
            if json {
                return print_json(&value);
            }
            let file = load(lang, &project)?;
            for gone in value["removed"].as_array().into_iter().flatten() {
                let gone = accepted_of(gone);
                say(
                    lang,
                    "cli-finding-removed",
                    &[
                        ("rule", v(gone.rule.as_str())),
                        ("location", v(place_text(lang, &file.event, &gone))),
                    ],
                );
            }
        }
    }
    Ok(())
}

pub fn event(lang: &Lang, cmd: EventCmd) -> Outcome {
    match cmd {
        EventCmd::Profile {
            project,
            base,
            overlay,
            json,
        } => {
            let mut args = serde_json::json!({ "base": base });
            let overlays = codes(overlay);
            if !overlays.is_empty() {
                args["overlays"] = serde_json::json!(overlays);
            }
            let value = run_tool(lang, &project, "set_rule_profile", args)?;
            if json {
                return print_json(&value);
            }
            let base = value["rule_profile"]
                .as_str()
                .unwrap_or_default()
                .to_owned();
            let overlays: Vec<&str> = value["rule_overlays"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|o| o.as_str())
                .collect();
            if overlays.is_empty() {
                say(lang, "cli-event-profile-set", &[("value", v(base))]);
            } else {
                say(
                    lang,
                    "cli-event-profile-set-overlays",
                    &[
                        ("value", v(base)),
                        ("list", v(overlays.join(", "))),
                        ("count", FluentValue::from(overlays.len())),
                    ],
                );
            }
        }
        EventCmd::StartWindow {
            project,
            minutes,
            none,
            json,
        } => {
            let minutes = match minutes {
                Some(minutes) if !none => Some(parse_count(lang, &minutes)?),
                None if none => None,
                _ => unreachable!("clap's argument group allows exactly one of them"),
            };
            let args = match minutes {
                Some(minutes) => serde_json::json!({ "minutes": minutes }),
                None => serde_json::json!({ "no_start_window": true }),
            };
            let value = run_tool(lang, &project, "set_start_window", args)?;
            if json {
                return print_json(&value);
            }
            match minutes {
                Some(minutes) => say(
                    lang,
                    "cli-event-start-window-set",
                    &[("minutes", FluentValue::from(minutes))],
                ),
                None => say(lang, "cli-event-start-window-removed", &[]),
            }
        }
        EventCmd::Transform {
            project,
            move_by,
            scale,
            rotate,
            pivot,
            dry_run,
            json,
        } => {
            let mut args = serde_json::json!({ "dry_run": dry_run });
            if let Some(by) = &move_by {
                let by = crate::edit_cmd::parse_point(lang, by)?;
                args["dx"] = by.x.into();
                args["dy"] = by.y.into();
            }
            if let Some(scale) = &scale {
                args["scale"] = crate::edit_cmd::parse_number(lang, scale)?.into();
            }
            if let Some(rotate) = &rotate {
                args["rotate_deg"] = crate::edit_cmd::parse_number(lang, rotate)?.into();
            }
            if let Some(pivot) = &pivot {
                let pivot = crate::edit_cmd::parse_point(lang, pivot)?;
                args["pivot"] = serde_json::json!({ "x": pivot.x, "y": pivot.y });
            }
            let value = run_tool(lang, &project, "transform_event", args)?;
            if json {
                return print_json(&value);
            }
            let point = |p: &serde_json::Value| format!("{},{}", p["x"], p["y"]);
            say(
                lang,
                if dry_run {
                    "cli-event-transform-dry-run"
                } else {
                    "cli-event-transform-done"
                },
                &[
                    (
                        "controls",
                        FluentValue::from(value["controls"].as_u64().unwrap_or(0)),
                    ),
                    (
                        "specials",
                        FluentValue::from(value["specials"].as_u64().unwrap_or(0)),
                    ),
                    ("min", v(point(&value["extent"]["min"]))),
                    ("max", v(point(&value["extent"]["max"]))),
                ],
            );
        }
        EventCmd::SetMap { project, map, json } => {
            let map = std::path::absolute(&map)
                .map_err(|e| Failure::Error(format!("{}: {e}", map.display())))?;
            let args = serde_json::json!({ "map": map.display().to_string() });
            let value = run_tool(lang, &project, "set_event_map", args)?;
            if json {
                return print_json(&value);
            }
            say(
                lang,
                "cli-event-set-map-done",
                &[(
                    "map",
                    v(value["map"].as_str().unwrap_or_default().to_owned()),
                )],
            );
        }
        EventCmd::Descriptions {
            project,
            standard,
            language,
            no_standard,
            no_language,
            json,
        } => {
            let mut args = serde_json::Map::new();
            if let Some(standard) = standard {
                args.insert("standard".to_owned(), standard.into());
            }
            if let Some(language) = language {
                args.insert("language".to_owned(), language.into());
            }
            if no_standard {
                args.insert("no_standard".to_owned(), true.into());
            }
            if no_language {
                args.insert("no_language".to_owned(), true.into());
            }
            let value = run_tool(lang, &project, "set_description_settings", args.into())?;
            if json {
                return print_json(&value);
            }
            let shown = |key: &str| {
                value[key]
                    .as_str()
                    .map_or_else(|| "-".to_owned(), str::to_owned)
            };
            say(
                lang,
                "cli-event-descriptions-set",
                &[
                    ("standard", v(shown("standard"))),
                    ("language", v(shown("language"))),
                ],
            );
        }
        EventCmd::PunchCard {
            project,
            rows,
            columns,
            left_to_right,
            top_to_bottom,
            none,
            json,
        } => {
            let mut args = serde_json::Map::new();
            if let Some(n) = rows {
                args.insert("rows".to_owned(), n.into());
            }
            if let Some(n) = columns {
                args.insert("columns".to_owned(), n.into());
            }
            if let Some(b) = left_to_right {
                args.insert("left_to_right".to_owned(), b.into());
            }
            if let Some(b) = top_to_bottom {
                args.insert("top_to_bottom".to_owned(), b.into());
            }
            if none {
                args.insert("none".to_owned(), true.into());
            }
            let value = run_tool(lang, &project, "set_punch_card", args.into())?;
            if json {
                return print_json(&value);
            }
            if none {
                say(lang, "cli-event-punch-card-none", &[]);
            } else {
                let shown = |key: &str| {
                    value[key]
                        .as_u64()
                        .map_or_else(|| "-".to_owned(), |n| n.to_string())
                };
                say(
                    lang,
                    "cli-event-punch-card-set",
                    &[("rows", v(shown("rows"))), ("columns", v(shown("columns")))],
                );
            }
        }
        EventCmd::Appearance {
            project,
            circle_size,
            line_width,
            center_dot,
            number_size,
            number_bold,
            number_font,
            number_outline,
            leg_gap,
            scale_sizes,
            blend,
            layer,
            purple,
            default_purple,
            descriptions_purple,
            ocad_overprint,
            unset,
            reset,
            json,
        } => {
            let mut args = serde_json::Map::new();
            let mut put = |name: &str, value: Option<serde_json::Value>| {
                if let Some(value) = value {
                    args.insert(name.to_owned(), value);
                }
            };
            put("circle_size_ratio", circle_size.map(Into::into));
            put("line_width_ratio", line_width.map(Into::into));
            put("center_dot_mm", center_dot.map(Into::into));
            put("number_size_ratio", number_size.map(Into::into));
            put("number_bold", number_bold.map(Into::into));
            put("number_font", number_font.map(Into::into));
            put("number_outline_mm", number_outline.map(Into::into));
            put("auto_leg_gap_mm", leg_gap.map(Into::into));
            put("scale_sizes", scale_sizes.map(Into::into));
            put("blend", blend.map(Into::into));
            put("layer", layer.map(Into::into));
            put("purple_cmyk", purple.map(Into::into));
            put("default_purple", default_purple.then(|| true.into()));
            put("descriptions_purple", descriptions_purple.map(Into::into));
            put("ocad_overprint", ocad_overprint.map(Into::into));
            put("unset", (!unset.is_empty()).then(|| unset.into()));
            put("reset", reset.then(|| true.into()));
            let given = args.len();
            let value = run_tool(lang, &project, "set_appearance", args.into())?;
            if json {
                return print_json(&value);
            }
            if reset {
                say(lang, "cli-event-appearance-reset", &[]);
            } else {
                say(
                    lang,
                    "cli-event-appearance-set",
                    &[("count", v(given.to_string()))],
                );
            }
        }
        EventCmd::SymbolText {
            project,
            symbol,
            lang: text_lang,
            text,
            plural,
            gender,
            grammatical_case,
            modified_case,
            key,
            no_key,
            remove,
            json,
        } => {
            let mut args = serde_json::json!({ "symbol": symbol });
            for (name, value) in [
                ("lang", text_lang),
                ("text", text),
                ("gender", gender),
                ("case", grammatical_case),
                ("modified_case", modified_case),
            ] {
                if let Some(value) = value {
                    args[name] = serde_json::json!(value);
                }
            }
            for (name, on) in [("plural", plural), ("remove", remove)] {
                if on {
                    args[name] = serde_json::json!(true);
                }
            }
            if key || no_key {
                args["show_key"] = serde_json::json!(key);
            }
            let value = run_tool(lang, &project, "set_symbol_text", args)?;
            if json {
                return print_json(&value);
            }
            let id = if remove {
                "cli-event-symbol-text-removed"
            } else {
                "cli-event-symbol-text-set"
            };
            say(lang, id, &[("symbol", v(symbol))]);
        }
        EventCmd::Set {
            project,
            date,
            organizer,
            no_date,
            no_organizer,
            json,
        } => {
            let mut args = serde_json::Map::new();
            if let Some(date) = &date {
                args.insert("date".to_owned(), date.clone().into());
            }
            if let Some(organizer) = &organizer {
                args.insert("organizer".to_owned(), organizer.clone().into());
            }
            if no_date {
                args.insert("no_date".to_owned(), true.into());
            }
            if no_organizer {
                args.insert("no_organizer".to_owned(), true.into());
            }
            let value = run_tool(lang, &project, "set_event_details", args.into())?;
            if json {
                return print_json(&value);
            }
            match (&date, no_date) {
                (Some(_), _) => {
                    let date = value["date"].as_str().unwrap_or_default().to_owned();
                    say(lang, "cli-event-date-set", &[("value", v(date))]);
                }
                (None, true) => say(lang, "cli-event-date-removed", &[]),
                (None, false) => {}
            }
            match (&organizer, no_organizer) {
                (Some(_), _) => {
                    let value = value["organizer"].as_str().unwrap_or_default().to_owned();
                    say(lang, "cli-event-organizer-set", &[("value", v(value))]);
                }
                (None, true) => say(lang, "cli-event-organizer-removed", &[]),
                (None, false) => {}
            }
        }
    }
    Ok(())
}

fn say(lang: &Lang, id: &str, args: &[(&str, FluentValue)]) {
    println!("{}", text(lang, id, args));
}

#[cfg(test)]
mod tests {
    use super::*;
    use freemapper_courseplan::check::{LegEnd, LegSpan};
    use freemapper_courseplan::rules::SourceRef;
    use freemapper_courseplan::text::available;

    fn finding(severity: Severity, location: Location) -> Finding {
        Finding {
            rule: "wkb2026.distance.min".to_owned(),
            profile: "wkb-2026".to_owned(),
            severity,
            location,
            message_id: "check-skip-climb-missing",
            args: vec![],
            source: SourceRef {
                doc: "WKB26".to_owned(),
                section: "B 7.2.1".to_owned(),
            },
        }
    }

    fn controls(list: &[&str]) -> Location {
        Location::Controls {
            codes: list.iter().map(|c| ControlCode((*c).to_owned())).collect(),
        }
    }

    #[test]
    fn exit_code_follows_the_errors_that_are_not_accepted() {
        let error = finding(Severity::Error, controls(&["31", "32"]));
        let warning = finding(Severity::Warning, Location::Event);
        let only_warnings = CheckReport {
            findings: vec![warning.clone()],
            ..CheckReport::default()
        };
        assert!(exit_status(&only_warnings).is_ok());
        let accepted_error = CheckReport {
            findings: vec![warning],
            accepted: vec![(error.clone(), "on purpose".to_owned())],
            ..CheckReport::default()
        };
        assert!(exit_status(&accepted_error).is_ok());
        let with_error = CheckReport {
            findings: vec![error],
            ..CheckReport::default()
        };
        assert!(matches!(exit_status(&with_error), Err(Failure::Findings)));
    }

    #[test]
    fn findings_are_grouped_by_course() {
        let lang = Lang::english();
        let mut event: Event =
            toml::from_str("format = 1\n[event]\ntitle = \"T\"\n[sources]\nmap = \"m.omap\"\n")
                .unwrap();
        for name in ["A", "B"] {
            event.courses.push(
                toml::from_str(&format!(
                    "name = \"{name}\"\nstart = \"S1\"\nfinish = \"F1\"\nkind = \"individual\"\ncontrols = []\n"
                ))
                .unwrap(),
            );
        }
        let leg = |course: &str, after, from: &str, to: LegEnd| Location::Leg {
            course: course.to_owned(),
            leg: LegSpan {
                after,
                from: LegEnd::Control(from.to_owned()),
                to,
            },
        };
        let report = CheckReport {
            findings: vec![
                finding(
                    Severity::Hint,
                    leg("B", 2, "32", LegEnd::Finish("F1".to_owned())),
                ),
                finding(
                    Severity::Hint,
                    leg("A", 3, "33", LegEnd::Control("34".to_owned())),
                ),
                finding(
                    Severity::Hint,
                    leg("A", 1, "31", LegEnd::Control("32".to_owned())),
                ),
                finding(Severity::Error, controls(&["31", "32"])),
                finding(Severity::Warning, Location::Course("A".to_owned())),
            ],
            ..CheckReport::default()
        };
        let rules = load_rule_set("wkb-2026", &[]).unwrap();
        let lines = report_lines(&lang, &event, &rules, &report, false);
        let tail = "the course has no climb (wkb2026.distance.min, WKB26 B 7.2.1)";
        assert_eq!(
            lines,
            [
                "event:".to_owned(),
                format!("  error controls 31, 32: {tail}"),
                "course A:".to_owned(),
                format!("  warning course A: {tail}"),
                format!("  hint course A, leg 31–32: {tail}"),
                format!("  hint course A, leg 33–34: {tail}"),
                "course B:".to_owned(),
                format!("  hint course B, leg 32–finish: {tail}"),
                "1 error, 1 warning, 3 hints; 0 accepted, 0 skipped".to_owned(),
            ]
        );
        let de = available().into_iter().find(|l| l.code() == "de").unwrap();
        let german = report_lines(&de, &event, &rules, &report, true);
        assert_eq!(german[0], "Veranstaltung:");
        assert!(
            german[1].starts_with("  Fehler Posten 31, 32: "),
            "{german:?}"
        );
        assert_eq!(
            german.last().unwrap(),
            "1 Fehler, 1 Warnung, 3 Hinweise; 0 akzeptiert, 0 übersprungen"
        );
    }

    #[test]
    fn all_shows_rule_notes_unmatched_acceptances_and_proposals() {
        let de = available().into_iter().find(|l| l.code() == "de").unwrap();
        let mut event: Event = toml::from_str(
            "format = 1\n[event]\ntitle = \"T\"\n[sources]\nmap = \"m.omap\"\n\
             [[specials]]\nkind = \"start\"\nid = \"S1\"\nmap_mm = [0.0, 0.0]\n",
        )
        .unwrap();
        event.courses.push(
            toml::from_str(
                "name = \"A\"\nstart = \"S1\"\nfinish = \"F1\"\nkind = \"individual\"\n\
                 controls = []\n",
            )
            .unwrap(),
        );
        let rules = load_rule_set("wkb-2026", &[]).unwrap();
        // A rule with a note whose value is a proposal of this program.
        let proposed = rules
            .rules
            .iter()
            .find(|r| r.rule.source.doc == "claude" && r.rule.note.is_some())
            .expect("a proposed rule with a note");
        let found = Finding {
            rule: proposed.rule.id.clone(),
            source: proposed.rule.source.clone(),
            ..finding(
                Severity::Hint,
                Location::Control {
                    code: ControlCode("S1".to_owned()),
                },
            )
        };
        let gone = AcceptedFinding {
            rule: "wkb2026.distance.min".to_owned(),
            controls: vec![ControlCode("31".to_owned()), ControlCode("39".to_owned())],
            course: None,
            legs: vec![],
            note: "Absicht".to_owned(),
        };
        let report = CheckReport {
            findings: vec![found],
            unmatched: vec![gone],
            ..CheckReport::default()
        };
        let lines = report_lines(&de, &event, &rules, &report, true);
        let note = proposed.rule.note.as_ref().unwrap().get("de").to_owned();
        assert_eq!(
            lines[1],
            format!(
                "  Hinweis Start S1: Für die Bahn ist kein Anstieg angegeben ({}, Vorschlag von \
                 freemapper-courseplan)",
                proposed.rule.id
            )
        );
        assert_eq!(lines[2], format!("    Zur Prüfregel: {note}"));
        assert_eq!(
            &lines[3..7],
            [
                "nicht zugeordnet:",
                "  wkb2026.distance.min, Posten 31, 39",
                "    Begründung: Absicht",
                "  Diese Ausnahmen passen zu keinem Befund; finding remove entfernt eine, die nicht \
                 mehr gebraucht wird",
            ]
        );
        assert_eq!(
            lines.last().unwrap(),
            "0 Fehler, 0 Warnungen, 1 Hinweis; 0 akzeptiert, 1 nicht zugeordnet, 0 übersprungen"
        );
        // Without --all the notes and the unmatched list stay hidden, with the hint to see them.
        let short = report_lines(&de, &event, &rules, &report, false);
        assert_eq!(short.len(), 4, "{short:?}");
        assert!(short[3].starts_with("check --all"), "{short:?}");
    }

    #[test]
    fn legs_are_written_course_colon_position() {
        let lang = Lang::english();
        let leg = parse_leg(&lang, "A:3").unwrap();
        assert_eq!((leg.course.as_str(), leg.after), ("A", 3));
        let colon_in_name = parse_leg(&lang, "Lang: Ost:0").unwrap();
        assert_eq!(
            (colon_in_name.course.as_str(), colon_in_name.after),
            ("Lang: Ost", 0)
        );
        for bad in ["A", "A:", ":3", "A:-1", "A:x"] {
            assert!(
                matches!(parse_leg(&lang, bad), Err(Failure::Usage(_))),
                "{bad}"
            );
        }
    }
}
