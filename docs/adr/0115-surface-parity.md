# 0115. Surface parity

Date: 2026-12-14
Status: Accepted

## Context

The editor, the CLI and the MCP server should do the same things and give the same answers. The audit of
2026-12-14 found that the editor already calls MCP tools only (`POST api/op/{tool}`), but about 30 CLI commands
called the library directly with their own glue. They had no `--json`, and their text and refusals could drift from
the tool. Slice S7 of the lossless round trip closes this *(user, spec)*. The rulings below are *(Claude's call)*.

## Decision

- **One path.** Editor parity equals MCP parity. Every CLI command with an MCP twin runs through `run_tool` and
  takes `--json`, which prints the answer of the tool, `"ok": true` included. The text output keeps its lines and is
  derived from the answer. Exit codes do not change: `check --json` still exits 1 on an error finding.
- **Exceptions.** `edit`, `start` and `mcp` are servers and take no `--json`. `update --mode`, `--rollback` and
  `--version` stay CLI only, because the MCP server must never install or change the update mode on its own;
  `update --check --json` prints `{ok, message, update_available}`, with the text of `check_update` as `message`; `export --json` takes one target per call. `set_control_value` is an MCP tool the editor does not
  call: it repairs a drifted file, and the page changes the code instead.
- **Exit codes in help.** Every command lists its exit codes in `--help` (0, 1, and 2 for a wrong call; 10 for
  `update --check` when a newer version exists). `sync` and `score draft` say when 1 is not a refusal: open
  conflicts, a draft that misses a band.
- **Parity tests** (`parity_tests.rs`). `CLI_FOR_TOOL` maps each tool to its command path and is compared with
  clap's command tree, so a tool or command added in one place fails until the table says how to handle it.
  Excused entries carry a reason (`CLI_WITHOUT_TOOL`, `NO_JSON`, `NO_EXIT_CODES_IN_HELP`, `EDITOR_NOT_IN_PAGE`).
  Every `runOp` and `api/op/` name in `web/js` must be a tool the editor may run, and every editor tool must be in
  the page or excused. Every command takes `--json` and names its exit codes unless excused.
- **Editor.** The Score panel gets a row to add a mandatory link between two controls of the course, and a list of
  rejected sites with "Take back" (`add_score_link`, `unreject_site`).
- **Behaviour changes.** (1) The MCP tool `check` takes `all?`. Without `all: true` it leaves out `accepted`,
  `unmatched` and the skipped rules, as the CLI does without `--all`; the summary counts stay. Callers that read those
  lists pass `all: true`. (2) The edit commands refuse a changed project file with the MCP wording, "changed on disk
  after it was read, so nothing was written. Read the project again and repeat the change". (3) `course gap
  --no-same-scale` reads the map, as the tool does, so an unreadable map refuses it.

## Consequences

A new tool or command cannot ship on one surface only without a table entry and a reason. A script that parsed the
old CLI text keeps working; `--json` is the stable form. MCP clients that relied on the full `check` answer must pass
`all: true`. The CLI refusal text of the edit commands changed, so a script that matched the old sentence breaks.

Source: spec S7, plan 2026-12-14-m1-s7-parity, the commits of the branch feat/parity
