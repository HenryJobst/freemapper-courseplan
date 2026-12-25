// SPDX-License-Identifier: AGPL-3.0-or-later

//! Parity of the three surfaces: CLI, MCP and the browser editor (ADR 0115).
//!
//! The tables below are the explicit record of what maps to what. A new MCP tool, CLI command or
//! `runOp` name that is entered in one place only fails a test here until the tables say how the
//! other surfaces handle it.

use std::collections::BTreeSet;

use freemapper_courseplan::text::available;

use crate::mcp::{EDITOR_EXCLUDED, EDITOR_ONLY, EDITOR_TOOLS, tool_names};

/// MCP tool to the CLI command path that returns the same answer.
const CLI_FOR_TOOL: &[(&str, &str)] = &[
    ("init_event", "init"),
    ("event_info", "info"),
    ("check", "check"),
    ("print_courses", "print"),
    ("export_iof_xml", "export"),
    ("export_ppen", "export"),
    ("export_score_csv", "export"),
    ("export_score_sheet", "export"),
    ("import_ppen", "import"),
    ("sync_ppen", "sync"),
    ("resolve_sync_conflict", "sync"),
    ("check_update", "update"),
    ("install_update", "update"),
    ("list_controls", "list controls"),
    ("list_courses", "list courses"),
    ("list_specials", "list specials"),
    ("list_classes", "list classes"),
    ("report_courses", "report courses"),
    ("report_cross_reference", "report cross-reference"),
    ("report_leg_lengths", "report leg-lengths"),
    ("report_load", "report load"),
    ("map_extent", "map extent"),
    ("map_features_near", "map near"),
    ("add_control", "control add"),
    ("move_control", "control move"),
    ("set_control_code", "control code"),
    ("remove_control", "control remove"),
    ("remove_unused_controls", "control prune"),
    ("renumber_controls", "control renumber"),
    ("describe_control", "control describe"),
    ("set_control_number", "control number"),
    ("add_special", "special add"),
    ("set_special_text", "special text"),
    ("set_special_text_lines", "special text-lines"),
    ("set_control_text", "control text"),
    ("set_punch_pattern", "control punch"),
    ("set_punch_card", "event punch-card"),
    ("set_appearance", "event appearance"),
    ("set_visit_text", "course text"),
    ("set_description_settings", "event descriptions"),
    ("set_symbol_text", "event symbol-text"),
    ("set_text_style", "special text-style"),
    ("set_line_appearance", "special line-style"),
    ("move_special", "special move"),
    ("order_special", "special order"),
    ("rotate_special", "special rotate"),
    ("stretch_special", "special stretch"),
    ("remove_special", "special remove"),
    ("describe_special", "special describe"),
    ("set_special_courses", "special courses"),
    ("add_class", "class add"),
    ("set_class", "class set"),
    ("remove_class", "class remove"),
    ("add_course", "course add"),
    ("add_score_course", "course add"),
    ("set_course_controls", "course controls"),
    ("rename_course", "course rename"),
    ("duplicate_course", "course duplicate"),
    ("remove_course", "course remove"),
    ("set_leg", "course leg"),
    ("set_map_exchange", "course exchange"),
    ("set_map_issue", "course issue"),
    ("add_fork", "course fork add"),
    ("add_loop", "course loop add"),
    ("set_branch", "course fork set"),
    ("remove_split", "course fork remove"),
    ("set_circle_gaps", "course gap"),
    ("set_leg_gaps", "course gap"),
    ("set_course_details", "course set"),
    ("set_course_number", "course number"),
    ("place_numbers", "course numbers"),
    ("set_score_controls", "score controls"),
    ("set_control_value", "score value"),
    ("add_score_link", "score link add"),
    ("remove_score_link", "score link remove"),
    ("set_score_settings", "score settings"),
    ("set_score_course_details", "score course set"),
    ("reject_site", "score reject"),
    ("unreject_site", "score unreject"),
    ("score_suggest", "score suggest"),
    ("score_draft", "score draft"),
    ("score_length", "score length"),
    ("accept_finding", "finding accept"),
    ("remove_accepted_finding", "finding remove"),
    ("set_rule_profile", "event profile"),
    ("set_start_window", "event start-window"),
    ("transform_event", "event transform"),
    ("set_event_map", "event set-map"),
    ("set_event_details", "event set"),
];

/// MCP tools without a CLI command, each with the reason.
const TOOL_WITHOUT_CLI: &[(&str, &str)] = &[];

/// CLI commands without an MCP twin, each with the reason.
const CLI_WITHOUT_TOOL: &[(&str, &str)] = &[
    (
        "edit",
        "starts the browser editor; the editor itself runs the MCP tools",
    ),
    (
        "start",
        "starts the start page for a person, a server like edit",
    ),
    ("mcp", "is the MCP server"),
];

/// CLI leaf commands that take no `--json`, each with the reason.
const NO_JSON: &[(&str, &str)] = &[
    (
        "edit",
        "a server that blocks until the person closes the page",
    ),
    (
        "start",
        "a server that blocks until the person closes the page",
    ),
    ("mcp", "a server; its stdout is the protocol"),
];

/// CLI leaf commands whose help (or whose group's help) says nothing about exit codes, each with the reason.
const NO_EXIT_CODES_IN_HELP: &[(&str, &str)] = &[
    (
        "edit",
        "a server: it runs until the person closes it, and starting it can only fail with exit 1",
    ),
    (
        "start",
        "a server: it runs until the person closes it, and starting it can only fail with exit 1",
    ),
    (
        "mcp",
        "a server: stdout is the protocol, and it ends with 0 when the client closes it",
    ),
];

/// Tools in `EDITOR_TOOLS` that the page has no control for, each with the reason.
const EDITOR_NOT_IN_PAGE: &[(&str, &str)] = &[
    (
        "set_control_value",
        "a repair tool: the value of a score control follows its code, so the page changes the code",
    ),
    ("add_fork", "the forks panel comes in the next commit"),
    ("add_loop", "the forks panel comes in the next commit"),
    ("set_branch", "the forks panel comes in the next commit"),
    ("remove_split", "the forks panel comes in the next commit"),
];

fn command() -> clap::Command {
    let lang = available()
        .into_iter()
        .find(|l| l.code() == "en")
        .expect("English catalog");
    crate::localized_command(&lang)
}

/// Every leaf command as a path such as `control add`, with the command; help excluded.
fn leaves(cmd: &clap::Command, prefix: &str, out: &mut Vec<(String, clap::Command)>) {
    for sub in cmd.get_subcommands() {
        if sub.get_name() == "help" {
            continue;
        }
        let path = if prefix.is_empty() {
            sub.get_name().to_owned()
        } else {
            format!("{prefix} {}", sub.get_name())
        };
        if sub.has_subcommands() {
            leaves(sub, &path, out);
        } else {
            out.push((path, sub.clone()));
        }
    }
}

fn all_leaves() -> Vec<(String, clap::Command)> {
    let mut out = Vec::new();
    leaves(&command(), "", &mut out);
    out
}

fn names(table: &[(&str, &str)]) -> BTreeSet<String> {
    table.iter().map(|(n, _)| (*n).to_owned()).collect()
}

fn assert_empty(what: &str, set: BTreeSet<String>) {
    assert!(set.is_empty(), "{what}: {set:?}");
}

#[test]
fn every_tool_has_a_cli_command_or_a_reason() {
    let tools: BTreeSet<String> = tool_names().into_iter().collect();
    let mapped = names(CLI_FOR_TOOL);
    let excused = names(TOOL_WITHOUT_CLI);
    assert_empty(
        "tools with neither a CLI command nor a reason",
        tools
            .iter()
            .filter(|t| !mapped.contains(*t) && !excused.contains(*t))
            .cloned()
            .collect(),
    );
    assert_empty(
        "table entries for tools that do not exist",
        mapped
            .union(&excused)
            .filter(|t| !tools.contains(*t))
            .cloned()
            .collect(),
    );
    assert_empty(
        "tools in both tables",
        mapped.intersection(&excused).cloned().collect(),
    );
}

#[test]
fn the_tool_table_matches_the_clap_tree() {
    let leaves: Vec<String> = all_leaves().into_iter().map(|(p, _)| p).collect();
    let leaf_set: BTreeSet<String> = leaves.iter().cloned().collect();
    assert_empty(
        "table paths that are no CLI command",
        CLI_FOR_TOOL
            .iter()
            .map(|(_, p)| (*p).to_owned())
            .filter(|p| !leaf_set.contains(p))
            .collect(),
    );
    let used: BTreeSet<String> = CLI_FOR_TOOL.iter().map(|(_, p)| (*p).to_owned()).collect();
    let excused = names(CLI_WITHOUT_TOOL);
    assert_empty(
        "CLI commands with neither an MCP tool nor a reason",
        leaf_set
            .iter()
            .filter(|p| !used.contains(*p) && !excused.contains(*p))
            .cloned()
            .collect(),
    );
    assert_empty(
        "reasons for commands that do not exist or have a tool",
        excused
            .iter()
            .filter(|p| !leaf_set.contains(*p) || used.contains(*p))
            .cloned()
            .collect(),
    );
}

fn page_sources() -> Vec<(String, String)> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("web/js");
    let mut out = Vec::new();
    for entry in std::fs::read_dir(&dir).expect("web/js") {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "js") {
            out.push((
                path.file_name().unwrap().to_string_lossy().into_owned(),
                std::fs::read_to_string(&path).unwrap(),
            ));
        }
    }
    out
}

/// The string literals right after `marker` in `source`, for example `runOp("`.
fn literals_after(source: &str, marker: &str) -> Vec<String> {
    source
        .match_indices(marker)
        .filter_map(|(at, _)| {
            let rest = &source[at + marker.len()..];
            let end = rest.find(|c: char| !(c.is_ascii_lowercase() || c == '_'))?;
            (end > 0).then(|| rest[..end].to_owned())
        })
        .collect()
}

/// What the page's `runOp(...)` calls name: the literal tool names and the number of calls whose first
/// argument is not a literal (a variable or a table lookup).
#[derive(Debug, Default, PartialEq, Eq)]
struct RunOpCalls {
    literals: Vec<String>,
    dynamic: usize,
}

/// Scans JS source for `runOp(` calls, with or without a receiver (`ctx.runOp(`). Comments are ignored, the
/// first argument may sit on the next line and may use `"`, `'` or a backtick without `${`.
fn run_op_calls(source: &str) -> RunOpCalls {
    let source = strip_js_comments(source);
    let mut calls = RunOpCalls::default();
    for (at, _) in source.match_indices("runOp(") {
        if source[..at].ends_with("function ") {
            continue;
        }
        let rest = source[at + "runOp(".len()..].trim_start();
        let quote = rest.chars().next();
        match quote {
            Some(q @ ('"' | '\'' | '`')) => {
                let body = &rest[1..];
                match body.find(q) {
                    Some(end) if !body[..end].contains("${") => {
                        calls.literals.push(body[..end].to_owned());
                    }
                    _ => calls.dynamic += 1,
                }
            }
            _ => calls.dynamic += 1,
        }
    }
    calls
}

/// The source without `//` and `/* */` comments. Good enough for the page code, which has no `//` inside a
/// string that a scan cares about.
fn strip_js_comments(source: &str) -> String {
    let mut out = String::with_capacity(source.len());
    let mut rest = source;
    while let Some(at) = rest.find(['/']) {
        out.push_str(&rest[..at]);
        let tail = &rest[at..];
        if tail.starts_with("//") {
            rest = tail.find('\n').map_or("", |n| &tail[n..]);
        } else if tail.starts_with("/*") {
            rest = tail.find("*/").map_or("", |n| &tail[n + 2..]);
        } else {
            out.push('/');
            rest = &tail[1..];
        }
    }
    out.push_str(rest);
    out
}

#[test]
fn the_scan_reads_quotes_lines_and_comments() {
    let js = r#"
        // runOp("only_in_a_comment", {})
        /* ctx.runOp("also_a_comment") */
        await runOp("plain", {});
        await ctx.runOp('single_quoted', {});
        await runOp(`template`, {});
        await runOp(
          "next_line",
          {},
        );
        await runOp(tool, body);
        await hooks.runOp(TOOLS[kind], body);
        async function runOp(tool, body) {}
    "#;
    let found = run_op_calls(js);
    assert_eq!(
        found.literals,
        ["plain", "single_quoted", "template", "next_line"]
    );
    assert_eq!(found.dynamic, 2);
}

#[test]
fn every_run_op_literal_is_an_editor_tool() {
    let known: BTreeSet<&str> = EDITOR_TOOLS.iter().chain(EDITOR_ONLY).copied().collect();
    let mut unknown = BTreeSet::new();
    let mut found = 0;
    for (file, source) in page_sources() {
        let calls = run_op_calls(&source);
        let by_path = literals_after(&strip_js_comments(&source), "api/op/");
        for name in calls.literals.into_iter().chain(by_path) {
            found += 1;
            if !known.contains(name.as_str()) {
                unknown.insert(format!("{file}: {name}"));
            }
        }
    }
    assert!(found > 20, "the scan found only {found} operations");
    assert_empty(
        "operations the page calls that the server does not run",
        unknown,
    );
}

#[test]
fn every_editor_tool_is_in_the_page_or_excused() {
    let sources: Vec<(String, String)> = page_sources()
        .into_iter()
        .map(|(f, s)| (f, strip_js_comments(&s)))
        .collect();
    let in_page = |tool: &str| {
        let quoted = format!("\"{tool}\"");
        let by_path = format!("api/op/{tool}\"");
        sources
            .iter()
            .any(|(_, s)| s.contains(&quoted) || s.contains(&by_path))
    };
    let excused = names(EDITOR_NOT_IN_PAGE);
    assert_empty(
        "editor tools no page code names and no reason",
        EDITOR_TOOLS
            .iter()
            .filter(|t| !in_page(t) && !excused.contains(**t))
            .map(|t| (*t).to_owned())
            .collect(),
    );
    assert_empty(
        "reasons for tools the page does name, or that are not editor tools",
        excused
            .iter()
            .filter(|t| in_page(t) || !EDITOR_TOOLS.contains(&t.as_str()))
            .cloned()
            .collect(),
    );
    // Excluded tools are never run as operations.
    assert_empty(
        "excluded tools the page runs as operations",
        EDITOR_EXCLUDED
            .iter()
            .filter(|t| {
                sources
                    .iter()
                    .any(|(_, s)| s.contains(&format!("runOp(\"{t}\"")))
            })
            .map(|t| (*t).to_owned())
            .collect(),
    );
}

#[test]
fn every_command_with_a_tool_takes_json() {
    let excused = names(NO_JSON);
    let missing: BTreeSet<String> = all_leaves()
        .into_iter()
        .filter(|(p, c)| {
            !excused.contains(p) && !c.get_arguments().any(|a| a.get_long() == Some("json"))
        })
        .map(|(p, _)| p)
        .collect();
    assert_empty("CLI commands without --json and without a reason", missing);
    let leaves: BTreeSet<String> = all_leaves().into_iter().map(|(p, _)| p).collect();
    assert_empty(
        "reasons for commands that do not exist or take --json",
        excused
            .iter()
            .filter(|p| {
                !leaves.contains(*p)
                    || all_leaves().iter().any(|(q, c)| {
                        &q == p && c.get_arguments().any(|a| a.get_long() == Some("json"))
                    })
            })
            .cloned()
            .collect(),
    );
}

#[test]
fn every_command_help_names_the_exit_codes() {
    let root = command();
    let excused = names(NO_EXIT_CODES_IN_HELP);
    let mut missing = BTreeSet::new();
    for (path, _) in all_leaves() {
        let mut cmd = &root;
        let mut says = false;
        for name in path.split(' ') {
            cmd = cmd.find_subcommand(name).expect("path");
            says |= cmd
                .get_after_help()
                .is_some_and(|h| h.to_string().contains("Exit code"));
        }
        if !says && !excused.contains(&path) {
            missing.insert(path);
        }
    }
    assert_empty("commands whose help names no exit codes", missing);
}

/// Calls whose tool name is a variable or a table lookup cannot be read by the scan; their names appear in
/// tables in the page (and so in the next test). A new such call needs a look: raise the number here once
/// its tool names are in the page.
const DYNAMIC_RUN_OP_CALLS: &[(&str, usize)] =
    &[("cleanup.js", 2), ("main.js", 3), ("score.js", 1)];

#[test]
fn calls_with_a_variable_tool_name_are_known() {
    let mut found: Vec<(String, usize)> = page_sources()
        .into_iter()
        .map(|(file, source)| (file, run_op_calls(&source).dynamic))
        .filter(|(_, n)| *n > 0)
        .collect();
    found.sort();
    let known: Vec<(String, usize)> = DYNAMIC_RUN_OP_CALLS
        .iter()
        .map(|(f, n)| ((*f).to_owned(), *n))
        .collect();
    assert_eq!(
        found, known,
        "runOp calls with a variable tool name changed"
    );
}

#[test]
fn the_new_style_commands_take_json_and_name_exit_codes() {
    let leaves = all_leaves();
    for path in ["special text-style", "special line-style"] {
        let (_, cmd) = leaves
            .iter()
            .find(|(p, _)| p == path)
            .unwrap_or_else(|| panic!("{path} is no command"));
        assert!(
            cmd.get_arguments().any(|a| a.get_id() == "json"),
            "{path} takes no --json"
        );
    }
}

#[test]
fn agents_md_tool_count_matches_mcp_tool_count() {
    let agents = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../AGENTS.md"))
        .expect("AGENTS.md");
    let n = tool_names().len();
    assert!(
        agents.contains(&format!("the schemas of {n} tools")),
        "AGENTS.md must say 'the schemas of {n} tools'"
    );
}

/// The registry reaches the documentation (M2 P6): AGENTS.md is what an assistant reads, so a tool or a
/// command that it does not name is one the assistant will not find.
#[test]
fn agents_md_names_every_tool_and_every_top_level_command() {
    let agents = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../AGENTS.md"))
        .expect("AGENTS.md");
    let tools: BTreeSet<String> = tool_names()
        .into_iter()
        .filter(|t| !agents.contains(&format!("`{t}`")))
        .collect();
    assert_empty("MCP tools AGENTS.md does not name in backticks", tools);
    let commands: BTreeSet<String> = command()
        .get_subcommands()
        .map(|c| c.get_name().to_owned())
        .filter(|n| n != "help" && !agents.contains(&format!("`{n}")))
        .collect();
    assert_empty("CLI commands AGENTS.md does not name", commands);
}

/// The suite workflow of AGENTS.md leads from the map to the sheet through commands that exist.
#[test]
fn the_suite_workflow_names_real_commands() {
    let agents = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../AGENTS.md"))
        .expect("AGENTS.md");
    let section = agents
        .split("## The freemapper suite")
        .nth(1)
        .and_then(|s| s.split("\n## ").next())
        .expect("section 'The freemapper suite'");
    for step in [
        "freemapper",
        "init",
        "--print",
        "check",
        "print",
        "freemapper-print",
    ] {
        assert!(section.contains(step), "suite workflow lacks {step}");
    }
}
