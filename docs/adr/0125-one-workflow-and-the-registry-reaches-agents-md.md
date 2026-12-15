# 0125: One workflow in AGENTS.md, and the registry reaches it

Status: Accepted, 2026-12-15 *(Claude's call)*. Follows the M2 design (P6), ADR 0115 and the roadmap M2.

## Context and decision

`parity_tests.rs` already holds the operation registry: every MCP tool has a CLI command or a reason, every `runOp` literal of the editor is a tool, and AGENTS.md states the tool count (ADR 0115). Two things were missing. AGENTS.md did not have to name each tool and command, so a new one could ship undocumented, and the path from a map to sheets was spread over three programs.

- Two tests: `agents_md_names_every_tool_and_every_top_level_command` fails when a tool name is not in backticks in AGENTS.md or a top-level command is not named; `the_suite_workflow_names_real_commands` fails when the section "The freemapper suite" loses a step (`init`, `--print`, `check`, `print`).
- The section "The freemapper suite" gets one workflow in six steps, map to exchange, with the CLI and MCP names of each. The sibling programs keep their own AGENTS.md; this one links both.
- Not decided here: wording in the sibling repositories. Their sessions decide; the link to this workflow is offered to them.

## Consequences

A new surface entry fails a test until the tables and AGENTS.md say how the other surfaces handle it.
