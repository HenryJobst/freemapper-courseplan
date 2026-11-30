# 0104: Printing calls freemapper-print

Status: Accepted, 2026-11-30 *(agreed with freemapper-print for its command line and exit codes)*.

## Context

courseplan sets courses and exports them as IOF XML and Purple Pen events. Since version 0.15.0 freemapper-print reads
both and writes one PDF per course, so a person could already print by hand: export, `init`, `check`, `export`. The
user wants the two programs to be one suite *(user)*: printing from a command and from the editor, without courseplan
growing a second layout engine *(user)*. The design is
`docs/superpowers/specs/2026-11-30-print-integration-design.md`; the plan was
`docs/superpowers/plans/2026-11-30-print-integration.md`. Issue #16 tracks the work.

## Decision

- courseplan calls the installed freemapper-print as a program. freemapper-print stays optional; without it the
  rest of courseplan works unchanged *(Claude's call)*.
- freemapper-print owns the layout. courseplan never writes `freemapper-print.toml` and never parses it, except for one
  read-only look at the print scales of its layouts, which only produces a warning *(Claude's call)*.
- Files live in `<name>.print/` next to the project file: `event.ppen` (courseplan writes it before every run,
  atomically, with the exporter that does not link the project to a Purple Pen file), `freemapper-print.toml` (made
  once by `init`, then print's and the person's) and `out/` (the PDFs) *(Claude's call)*.
- Lookup order for the program: `--print-bin`, `FREEMAPPER_PRINT`, `print_path` in `settings.toml`, next to the
  courseplan executable, `PATH`. Never the map folder or the project folder, because a program found there would run
  because of a file somebody handed over *(Claude's call)*. A path named by the person must be absolute and exist.
  Version 0.15.0 or newer.
- Success is print's exit code: 0 is success even with notes, 1 and 2 give exit 1 of courseplan. Print's text is passed
  through unchanged and never parsed, except the one address that `edit --no-browser` prints. The PDFs of a run are
  the `.pdf` files in `out/` whose modification time is not before the run began (whole seconds), so a stale file of an
  earlier run is not listed *(Claude's call)*.
- `print --reset-layout --yes` moves `freemapper-print.toml` to `freemapper-print.toml.old` and runs `init` again. A
  print scale that no layout has gives a warning that names this flag *(Claude's call)*.
- One function (`print::run`) serves the command `print`, the MCP tool `print_courses` and the editor. The editor
  starts at most one run at a time (409 otherwise) and holds `freemapper-print edit` as a child process, which ends with
  the editor. Project and map errors stay raw until the caller words them, so the MCP tool keeps file text out of its
  answer like the other tools.

## Consequences

- courseplan depends on print's command line (`init`, `export`, `edit --no-browser`, `--version`) and on its exit
  codes. A print that changes them breaks printing, not the rest.
- No JSON from print and no `init --update` yet: courseplan warns instead of updating the layout. Both are promised by
  freemapper-print without a date; issue #17 adopts them.
- The editor preview is courseplan's own drawing and does not know the print layout; the PDFs do.
- Score, team and relay courses are not printed; the run names them as left out.
