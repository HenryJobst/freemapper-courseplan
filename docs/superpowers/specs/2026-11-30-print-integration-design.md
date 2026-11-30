# Printing from courseplan through freemapper-print

Date: 2026-11-30
Status: Draft, waiting for approval by the user (builder check pending)

Marks: *(user)* is a decision the user made, *(Claude's call)* is a choice I made and the user can change.

## Intent

freemapper-print 0.15.0 prints courses from a Purple Pen file or IOF XML, one PDF per course. courseplan sets the courses and
exports those files, but a person has to run four commands in two programs to get a PDF. The user wants the suite to work as
one: printing from courseplan as a command and in the editor, optional, with the layout settings staying in print *(user,
2026-11-30: "optional volle Integration von print (Kommando und auch im Editor), wir bauen eine Suite")*. Shared code moves
to freemapper-core where it turns out to be needed in both programs *(user: "ggf. Teile in core verschieben")*.

## Goals

- `freemapper-courseplan print <PROJECT>` writes one PDF per course, with one command.
- The editor has a button that does the same and a button that opens print's layout editor for the event.
- Paper size, print scale, passe-partout, description box and its placement stay in print's project file
  (`freemapper-print.toml`) and in print's editor *(user)*. courseplan never writes layout settings of its own.
- courseplan works without freemapper-print. Every print entry point says what is missing and how to get it *(user: "optional")*.
- The AI assistant can print through an MCP tool.

## Non-goals

- A layout editor, paper or scale settings in courseplan *(user)*.
- Our own PDF writer, or linking the crate `freemapper-print` into courseplan *(Claude's call, see Approaches)*.
- Bundling freemapper-print into the release archives *(Claude's call)*; the person installs it like any other program.
- Printing team and relay courses, and courses with forks or loops (print skips them; courseplan builds none).

## Anti-goals

- A print run that overwrites a file the person owns: their exported `.ppen` or IOF XML, their `freemapper-print.toml`, or
  a PDF outside `<name>.print/out/`. A run replaces the PDFs of the same course names in `out/`; that is what a rerun is for
  *(Claude's call)*.
- A courseplan release that stops working when print changes its text output.

## Constraints

- Print reads IOF XML 3.0 and `.ppen`, not the `.courseplan.toml` (print ADR 0010, 0050). Descriptions print from the `.ppen`
  only, so the integration always hands print a `.ppen` *(Claude's call)*.
- `export --ppen` links the project to the file it writes, and `sync` then merges with that file. The print copy must not
  change the link, so the integration uses the exporter without linking *(Claude's call)*.
- print has no `--json` output yet. `export` writes `Wrote <path> for course "<name>" ...` lines and notes on stdout, and ends
  with 0, 1 or 2 (print help). Parsing those lines would tie us to their wording and to the language.
- Dependencies must be two weeks old (ADR 0006). freemapper-print 0.15.0 is from 2026-11-28, so a CI smoke test against a real
  print waits until 2026-12-12; until then a stub stands in.
- Texts in Fluent files, German and English in the same commit (ADR 0022). Source and ADRs in English.

## Approaches

1. **Call the program** *(chosen, first step)*. courseplan finds the `freemapper-print` binary, writes the `.ppen`, runs `init`,
   `check` and `export`, and starts `print edit` for the layout. Small, keeps print the only owner of layout. Cost: it depends
   on print's command line and on its output.
2. **Link print as a library.** One program, results as values. Cost: courseplan releases carry print and must move in step,
   and print's editor lives in the CLI crate, so reusing it would first mean moving it to core.
3. **Call first, move shared parts to core later** *(chosen as the path)*. Build 1. When a piece turns out to be needed in both
   programs (the sheet preview, the layout form), move exactly that piece to freemapper-core, per the suite rule.

## Design

### Finding print *(Claude's call)*

In this order: `--print-bin PATH` on the command; the environment variable `FREEMAPPER_PRINT`; `print_path` in the program's
`settings.toml` (the file `update --mode` already uses); `freemapper-print` next to the courseplan executable; `freemapper-print`
on the `PATH`. Never from the map folder or the project folder, so a project cannot make us run a program. The file must be a
regular executable. `freemapper-print --version` must answer `freemapper-print X.Y.Z` with X.Y.Z at least 0.15.0; otherwise the
command refuses and names the version found and the one needed. Arguments go to `std::process::Command` as separate arguments,
never through a shell.

### Where the files go *(Claude's call)*

Next to the project file: `<name>.print/`, holding `event.ppen` (written by courseplan on every run, never edited by hand),
`freemapper-print.toml` (created once by `init`, then owned by print and the person) and `out/` (the PDFs). A second run keeps
the toml, so layout changes survive. The map is the one the project names.

### The run

1. `check`-style load of the project, courseplan's own `check` is not required.
2. Write `<name>.print/event.ppen` with the non-linking exporter, atomically (tmp file, rename).
3. If `freemapper-print.toml` is missing: `freemapper-print init <name>.print --map <map> --courses event.ppen`.
4. `freemapper-print export <name>.print` (with `--course NAME` for the editor button on one course).
5. Report the PDFs and print's notes; exit 0 when print exits 0, 1 when print exits 1 or 2. An event with no course that
   the Purple Pen export can write (only score courses, or none) stops before step 2 with an error that says so; the Purple
   Pen export skips score courses and says so, and the command passes that note on *(Claude's call)*.

### What print answered (2026-11-30, from its code and manual, not binding)

- `export` reads the course file anew on each run. A course without an assignment prints on the first layout, and `check` says
  so as an info. Layouts per print scale come only from `init`, and `init` refuses a folder that has a project file, so a
  changed print scale or a new scale never produces a layout. The map path sits in `[sources] map` and changes by hand only.
  A renamed or deleted course stays in the toml as a leftover with a message. print can offer `init --update`, without promise.
- No `--json`. The line `Wrote <path> for course ...` is translated text and no contract. The structured interface is print's
  MCP server (`check_project`, `export_project`). A `--json` comes only if the user asks for it.
- PDFs are `<stem>.pdf` in `out/` (accents composed, `/ \ : * ? " < > |` and control characters become `-`, same stems get
  ` (2)`). They are written one after the other, so an exit 1 can leave the earlier ones in place. Courses with forks, loops or
  alternative controls are skipped with a note and exit 0.
- `edit --no-browser` prints one translated line that holds `http://127.0.0.1:<port>/<token>/`; the token changes on each start,
  the port is chosen by the system, a busy `--port` fails with `cannot listen on 127.0.0.1:<port>`, and there is no lock against a
  second instance on the same project.

### Consequences *(Claude's call)*

- The command passes print's text through unchanged, takes the PDFs from `out/` (every `.pdf` whose modification time is after
  the run began), and decides success by the exit code only. After an exit 1 it still lists the PDFs it finds.
- The editor reads the address with a pattern for `http://127.0.0.1:<port>/<token>/` in print's first stdout line, starts print with
  the port 0 and `--lang` of courseplan, and keeps one child per event. A second print editor the person started by hand is not
  detected; print's editor notices outside changes of its file.
- A new course prints on the first layout (print's info). A changed print scale does not reach the layout. The command compares the
  print scales of the courses with those of the layouts in `freemapper-print.toml` (read only) and warns, naming `print
  --reset-layout`. That flag moves the toml to `freemapper-print.toml.old` and runs `init` again; it needs `--yes` and says that
  layout settings must be redone. Without that flag nothing of the person's toml is touched.
- Two requests to print, for the user to decide: `init --update` (adds layouts for new scales and assignments for new courses,
  keeps the rest) would make the warning and the reset flag unnecessary; `--json` on `check` and `export` would replace the
  directory listing. Both are optional. The first version works without them.

### Command and MCP

- CLI: `print <PROJECT> [--course NAME] [--print-bin PATH] [--open]`. `--open` opens the PDF folder. Texts in both languages.
- MCP: `print_courses` with `project`, `course?`; returns the PDF paths and print's notes. It replaces only PDFs of the same
  name in `<name>.print/out/` and says so; it never touches other files.
- MCP `layout_editor_url` is not planned; the person opens print's editor from the courseplan editor.

### Editor

- A "Print" button next to "Print preview" runs the same code on the server and shows progress and print's notes in a dialog,
  then a link to the folder. It is off, with the reason as tooltip, when print is missing or too old.
- "Edit layout" starts `freemapper-print edit <name>.print --no-browser` as a child of the courseplan server, reads its address
  line, and opens it in a new tab. One child per event; it ends with the editor or on "Close editor".
- The print preview stays courseplan's own drawing (ADR 0057). It does not know print's layout (paper, passe-partout, the
  planned free description placement), and the button tooltip says so *(Claude's call)*.
- Both buttons are inert while the preview is on, like the other write paths (ADR 0057).

### Shared code and core *(user, scope Claude's call)*

First step moves nothing. Candidates after the first step: the running of a sibling program with a located binary and
version check (also useful to freemapper for a later print call) and the sheet preview with print's layout. Each move is its own
core release and pin bump, decided when the duplication exists.

### Safety

- The print binary runs with the person's rights and no elevated ones; courseplan never uses `sudo`.
- No part of the project, map or courses becomes a command line argument except as one argument (path, course name).
- Print's stdout and stderr are shown as text, never interpreted as markup in the editor.
- The editor's local server keeps its token check; the two new endpoints need it too.

## Testing

- Unit: print discovery order, version parse and refusal, the `.print` path, non-linking export leaves the link alone.
- A stub `freemapper-print` (shell script on Unix, `.cmd` on Windows, chosen by `FREEMAPPER_PRINT`, the way the update tests use a stub
  server) for the command, MCP and editor endpoints: success, exit 1, exit 2, missing file, wrong version, notes only.
- A test that a second run keeps an edited `freemapper-print.toml` and the person's own exports.
- Smoke test against a real print (download of a release at least two weeks old) from 2026-12-12; until then run by hand, as done
  on 2026-11-30 for the manual.

## Documentation

Manual section "Printing with freemapper-print" changes from the by-hand steps to the command and the buttons, AGENTS.md gets the
command and the MCP tool, README status and both changelogs follow, and an ADR records the decision (call the program, print owns the
layout, `.print` folder, discovery order).

## Release *(Claude's call)*

The feature may be released before the smoke test against a real print (2026-12-12): the stub tests cover the code, a run by hand
against the current print covers the contract, and the manual says which print version was tried.

## Left to the builder

The wording of dialogs and messages, the `settings.toml` key details, how the editor server holds the child process, and the
test stub's shape.
