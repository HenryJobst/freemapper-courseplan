# Roadmap to a full Purple Pen replacement: gaps and milestones

Status: draft for the user's review; nothing is built from it *(user, 2026-11-30: "first a plan of what is still
missing compared with Purple Pen", then "also a milestone plan, sorted by the greatest added value")*.

Sources of the Purple Pen side: the Purple Pen source (github.com/petergolde/PurplePen, BSD licence, read
2026-11-30: `EventDB.cs`, `Reports.cs`, `QueryEvent.cs`, `ExportXml.cs`, `MainFrame`), purple-pen.org and its
change summary, and the Orienteering Queensland checklist. Functions are read, no code is copied; a later port
of an algorithm needs the BSD notice kept. Where the source gave no answer the item says so.

## Goal and principles *(user, 2026-11-30)*

1. A full and better replacement of Purple Pen: the author no longer needs it.
2. All orienteering forms: individual, score, team orienteering (Mannschafts-OL), relay with forking, and the
   mixed forms Purple Pen cannot do.
3. **Everything is automatable.** Every function exists in the library, the CLI and the MCP server with the same
   result (`--json` equals the MCP answer). The editor is a third surface, never the only one. The earlier break, that
   no surface could move a special object (ADR 0049), is closed by ADR 0109.
4. **Seamless with freemapper and freemapper-print.** One event, three programs: no export and import by file
   name, no scale or title kept equal by hand, no data lost on the way.
5. Not goals: a copy of Purple Pen's user interface; editing the map (stays in OOM); print layout (stays in
   freemapper-print, but the route to it must be seamless).

## What Purple Pen is, by its source

- **Course kinds:** only `Normal` and `Score`. Relay and forks are variations *inside* a normal course
  (fork or loop, nested, fixed branches, team assignment). There is no mass start, chase or team course.
  So team orienteering is **new ground**, not a gap against Purple Pen.
- **Control kinds:** start, finish, normal, crossing point (mandatory, with orientation and stretch), map exchange
  (with map flip), map issue point. No radio control and no "timed start" in this source version.
- **16 special kinds:** first aid, water, optional crossing point, forbidden route, registration mark,
  boundary, out-of-bounds, dangerous area, white-out, temporary construction, text, descriptions sheet, image,
  line, rectangle, ellipse. Text, line, rectangle, ellipse have colour, font or line kind, width, dash and gap.
- **Legs:** bends, gaps (manual and automatic, 3.5 mm), flagging none/all/begin/end/issue-point-middle.
- **Descriptions:** columns C to H with free text in F, text lines before and after, custom symbol text per
  language, key, symbols, text or both, punch pattern per control.
- **Courses:** secondary title, print scale, climb, length override, competitor load (entered by hand), first
  control number, score column, hide from reports, parts from map exchanges with a print area per part.
- **Appearance:** circle size, line width, number height and font, purple (blend, layer, overprint), item scaling
  relative to the map or to 1:15000, description colour.
- **Reports:** course summary, event audit, leg lengths, control cross-reference, control and leg load,
  relay variation report.
- **Event audit checks:** normal course without start, finish or climb; score course without start; load unset
  while others are set; same control twice in a row (any repeat in a score course); controls within 100.5 m, with
  a flag for the same column-D symbol; a leg run in both directions by different courses; unused controls;
  empty description boxes (D empty, E empty at junction 10.1/10.2 or "between" 11.15); missing punch patterns;
  score control with 0 points. Interactive: code rules (1 to 3 characters, no blanks, warning for leading zero and
  invertible codes), code in use with swap, move of a shared control (all courses or only this one), delete
  confirmations, too many variations (cap 3000).
- **Tools:** automatic numbering, remove unused controls, duplicate course, change map file, move all controls
  (move, scale, rotate), IOF standards switch, customise appearance and description text, layers (up to 10 other
  courses, all controls, all variations), undo and redo.
- **Maps read:** OCAD (6 to 12, 2018), OOM (`.omap`, `.xmap`), PDF, bitmaps.
- **Output:** OCAD 6 to 2018 and OOM 0.7 to 0.9 course files; PDFs (single, per course, per part; RGB or CMYK;
  without base map; descriptions and punch cards separately); images with world file; IOF XML v2.0.3 and v3;
  GPX; KML; RouteGadget (XML plus GIF); relay variation CSV and XML; Livelox publish.

## What freemapper-courseplan already equals or beats

Individual courses with bends and marked legs, number placement behind the circle with rule check, description
symbols C to H (IOF 2024), six of the 16 special kinds plus crossing point, **score courses with suggest and
draft**, `check` against WKB 2026 with sources and reasoned exceptions, `.ppen` import, export and sync with
three-way merge, IOF XML 3.0, CLI, MCP, forest maps (ISOM 2017-2), an editor on the real map, print preview.

## Gaps against Purple Pen, by area

Size: S (days), M, L, XL. "Core" means freemapper-core must change first (a core release, then a pin here).

### A. Data the `.ppen` holds that the model drops or only keeps raw

| # | Gap | Size |
|---|---|---|
| A1 | Column F text, text lines before/after a description | S (core reads `column_f_text` since v0.29.1). Column F text done (ADR 0107); text lines before and after, own text of a control and the lines of a visit done (ADR 0134, courseplan 0.31.0) |
| A2 | Descriptions on start and finish | S. Done (ADR 0107) |
| A3 | Circle gaps | M (core reads them). Done (ADR 0108) |
| A4 | Leg gaps, manual and automatic | M (core reads them). Manual part done (ADR 0108); automatic gaps open, Purple Pen computes them |
| A5 | Leg flagging begin/end/issue-point-middle, flagging to finish per course | S. Leg flagging done (ADR 0111); a per-course setting for the flagging to the finish is open |
| A6 | Course secondary title, length override, load, hide from reports, first control number | S. Done (ADR 0111) |
| A7 | Control orientation and stretch of crossing points | S, core |
| A8 | Punch pattern per control, punch card | M, core. Done (ADR 0135, core 0.47.1); `print` does not draw them |
| A9 | Custom description text per language, key, description standard per event | M, core. Done (ADR 0134, courseplan 0.31.0, core 0.47.1) |
| A10 | Appearance settings (circle size, purple, scaling) | M, core. Done (ADR 0136, core 0.47.1); `print` does not draw them, Purple Pen applies them |

Core reads only part of the `.ppen` attribute set: it does not read, for example, `relay`, `relay-branch`,
`part-options`, `variation-end`, `appearance`, `orientation`, `stretch`, `punch-pattern` attributes, `load`,
`hide-from-reports`. Every item marked core needs the reader and writer extended and a test fixture.

### B. Special objects

Missing here: boundary, registration mark, optional crossing point, temporary construction, white-out, text,
description sheet, image, line, rectangle, ellipse (11 of 16). Plus: move/rotate/stretch of every special object
(none today, editor, CLI or MCP), crossing point stretch, text variables, layer order, per-part assignment.

| # | Gap | Size |
|---|---|---|
| B1 | Four more point/area kinds: boundary, registration mark, optional crossing point, temporary construction | S. **Done**: boundary (ADR 0109); registration mark, optional crossing point, temporary construction, image and descriptions box (S3b, ADR 0116) |
| B2 | Text, line, rectangle, ellipse with colour, font, line kind | M. Text (corner, size) and line (points; appearance kept from the base file) done (ADR 0109); colour, font, box width and line kind done (ADR 0116); rectangle and ellipse done (ADR 0133, courseplan 0.30.0, core 0.47.1) |
| B3 | White-out | S. Done as object and round trip (ADR 0109); the renderer of core ignores it, so print and preview do not whiten until core M4 |
| B4 | Image | M |
| B5 | Description sheet object (placement on the map) | M, ties to H |
| B6 | Move, rotate, stretch every special object, in editor, CLI, MCP | S. Done (ADR 0109); the editor rotates and stretches by number about the centre, with no handles |
| B7 | Map issue point and map exchange as course items with flip (today a bend) | M. Done (ADR 0129, 0131, 0137) |

### C. Course forms

| # | Gap | Size |
|---|---|---|
| C1 | Score courses | **done**, better than Purple Pen |
| C2 | Forks and loops, nested, fixed branches, hidden variation codes (3000 cap) | XL, core |
| C3 | Relay: team assignment, balanced variations, branch warnings, bib start, variation report and export | XL, core |
| C4 | Course parts from map exchange, per-part print area, "show finish" per part | L |
| C5 | Team orienteering (mandatory controls A, B, C and free controls, evaluation window) | XL, new ground |
| C6 | Combinatorics and fairness checks for relay and team | L, new ground |
| C7 | Mass start, chase start, mixed forms | L, new ground, not in Purple Pen |

C2, C3, C5 share one change: the course becomes a graph, not a list. They get one design.

### D. Checks and reports

| # | Gap | Size |
|---|---|---|
| D1 | Event-audit equivalents missing in `check`: repeated control, leg run in both directions, unused controls, empty description boxes, missing punch patterns, 100 m closeness as an audit hint (WKB distance rules stay) | S |
| D2 | Reports: control cross-reference, leg lengths, control and leg load, course summary | S |
| D3 | Competitor load computed from classes and expected starters (Purple Pen needs it typed) | M, better than PP |
| D4 | Relay variation report | M, with C3 |
| D5 | Route analysis (fastest route, alternatives, climb, time) | XL, "Later 1" in the design, better than PP |
| D6 | Control-placer tours | L, better than PP |
| D7 | AI checker and proposals | L, better than PP |

### E. Map handling

| # | Gap | Size |
|---|---|---|
| E1 | OCAD, PDF and bitmap maps (here `.omap` and `.xmap` only) | XL, *decided: yes* |
| E2 | Change the map file of an event | S, done (ADR 0128) |
| E3 | Move all controls (move, scale, rotate) | S, done (ADR 0127) |
| E4 | Georeference, UTM, grid scale factor handling for GPX and KML | M |
| E5 | ISOM 2000 and sprint standards beyond ISSprOM 2019 | M, ADR 0092 refuses ISOM 2000 |
| E6 | Several maps per event or per part | L |

### F. Editing

Duplicate course (S), automatic numbering and remove unused controls (S), move-shared-control prompt (S), layers
for other courses and all controls (M), control ordering by drag (M), multi-select and copy (M), code rules with
swap on conflict (S), course properties dialog parity (S), customise appearance and description text (M, with H).

### G. Exchange

| # | Gap | Size |
|---|---|---|
| G1 | IOF XML v2.0.3 export | S |
| G2 | IOF XML with relay variations and team assignment | M, after C3 |
| G3 | GPX and KML of control positions | S |
| G4 | RouteGadget files | M, via freemapper-print |
| G5 | Livelox publish | M, *decided: yes*, needs account and API terms |
| G6 | OCAD and OOM course files (courses as map objects) | L, optional, decide at the start of M7 |
| G7 | Variation lists as CSV | S, with C3 |

### H. Seamless suite *(user, 2026-11-30)*

Today: freemapper writes `.omap` and `freemapper.toml`; courseplan reads both; freemapper-print reads a `.ppen` or
IOF XML that courseplan exports and loses what the `.ppen` cannot hold. Branch `feat/print-integration` (ADR 0104,
18 commits, finished, not merged) adds print buttons, a layout editor and the MCP tool `print_courses`.

| # | Gap | Size |
|---|---|---|
| H1 | **One project for three programs**: shared model crate for freemapper-print and courseplan (design "Later 7"; *decided yes, user 2026-11-30*), so print reads courses without the `.ppen` detour | XL |
| H2 | Start from freemapper in one step: map to event to print project, one command or tool call | M |
| H3 | Print without loss: gaps, column F text, special objects, parts, forks, score, team reach the sheets | L, with H1 |
| H4 | Changes flow both ways: a moved control updates preview and sheets; a map change in freemapper reports controls that fall off | M |
| H5 | One check over map, courses and print layout | M |
| H6 | One release and update path, matching core versions enforced | S |
| H7 | Merge `feat/print-integration` | S. Done (merged) |
| H8 | The three AGENTS.md and MCP servers describe one workflow; one agent session runs map, courses and print | S |

### I. Automation parity *(user, 2026-11-30)*

A feature is done when library, CLI, MCP and `--json` exist and the editor calls the same operation.

| # | Item | Size |
|---|---|---|
| I1 | Audit table of every editor action against CLI and MCP; close the gaps (special-object move first) | S |
| I2 | A test that fails when a library operation has no CLI command or MCP tool (an operation registry) | M |
| I3 | `--json` and exit codes for every command, documented | S |
| I4 | Batch mode: a command file applied as one undo step (one call instead of dozens of tool turns) | M |
| I5 | MCP prompts and resources for the course-setting workflow | S |

## Decisions *(user, 2026-11-30)*

1. **Map formats (E1):** OCAD maps (and PDF and bitmaps) are read **in addition** to `.omap` and `.xmap`. This
   puts a map reader and renderer for OCAD into M7 and revises ADR 0010 and the "no OCAD" statements in the
   README, AGENTS.md and the design. Whether courses are also *written* as OCAD or OOM course files (G6) is
   not decided; G6 stays optional inside M7 *(Claude's call: decide at the start of M7)*.
2. **Shared model (H1):** yes. courseplan and freemapper-print share one model crate, decided as an ADR with
   freemapper-print at the start of M2, before code.
3. **Team orienteering rules (C5):** configurable rule profiles, as for individual courses (a base profile plus
   overlays). The first profile and its source are chosen by the research before M5.
4. **Livelox (G5):** yes, in M6, as long as the API terms allow it.
5. **Order:** as planned below; team orienteering stays after relay and forks (it builds on the course graph of M4).
6. **Worktree `.worktrees/ppen-gaps-text`:** kept; its column F text work is the first slice of M1.

## Milestone plan, sorted by added value

Value means, in this order: (1) removes a reason to open Purple Pen at all, (2) used by most events, (3) unblocks
later milestones, (4) cost. Each milestone is a release (0.x minor step) and ends with: library, CLI, MCP, editor
and `--json` in step (principle 3), both languages for every text, ADR, changelog pair, README pair, manual.
Each gets its own design and plan when it starts (brainstorming, then writing-plans); this file fixes scope and
order only.

### M1: Lossless round trip and the everyday gaps (largest value, lowest risk) — about 2 to 3 weeks

Why first: every individual course the author sets today passes through Purple Pen at some point because the
`.ppen` holds things the model drops (descriptions on start and finish, column F text, gaps). Without this the
author cannot stop using Purple Pen for ordinary courses, and print loses data.
- Scope: A1 to A6, B1, B3, B6, F (duplicate course, automatic numbering, remove unused controls, shared-control
  prompt), D1 and D2 (audit equivalents and the four reports), I1 and I3 (parity audit, `--json`).
- Half started: column F text is partly done in worktree `.worktrees/ppen-gaps-text` (uncommitted, tests not yet
  green). It is the first slice of M1.
- Exit: a `.ppen` from Purple Pen 4 makes a round trip through import, edit, export and sync with no loss for
  everything in A1 to A6; an ordinary sprint or forest course needs no Purple Pen; every M1 function has CLI and MCP.

### M2: Seamless suite with freemapper-print and freemapper — about 2 to 4 weeks (a design decision first)

Why second: the user's stated goal and the biggest daily friction, since print is the next step after course
setting. It also decides H1, which shapes M3 to M6.
- Scope: H7 (merge the print branch), the H1 decision as an ADR with freemapper-print, H2, H3 for what the
  model holds after M1, H4, H5, H6, H8, I2 (operation registry test).
- Exit: from a freemapper project to printed PDFs in one session with no manual file hand-over, no loss, and one
  combined check.

### M3: Special objects, appearance and descriptions complete — about 2 weeks

*Done (2026-12-22): the last item, the map issue point written into a new file, is ADR 0137.*

Value: closes the visible differences on the map sheet (text, lines, white-outs) and the description sheet.
- Scope: B2, B4, B5, B7, A7 to A10 (with core release), F (layers, ordering, multi-select), E2, E3.
- Exit: a Purple Pen event with all 16 special kinds imports, shows, edits and exports without loss.

### M4: Forks, loops and relay — about 4 to 6 weeks

Value: the largest missing course form that Purple Pen has; many clubs set relays. Needs the course-as-graph
design and a core release.
- Scope: C2, C3, C4, D4, G2, G7, plus relay combinatorics checks (C6, relay part), `.ppen` variations round trip
  and print through H3.
- Exit: a relay with forks and loops from Purple Pen round-trips, balanced team assignment, variation report and
  IOF XML v3 with teams.

### M5: Team orienteering and mixed forms — about 3 to 5 weeks

Value: the form Purple Pen lacks; the clearest "better than Purple Pen" feature and the user's own request.
Builds on the course graph of M4.
- Scope: C5, C6, C7, I4 (batch mode, team courses need many calls), score and team in print via H3.
- Needs a research on the rule sources first; the profiles are configurable (decision 3).
- Exit: a team course with mandatory and free controls is created, checked, exported and printed.

### M6: Exchange breadth — about 2 to 3 weeks

Value: reaches other result and live-tracking tools. Small items, order by demand.
- Scope: G1, G3, G4, E4, G5 (Livelox, wanted, depends on its API terms).

### M7: Map breadth — large, an OCAD reader is its own project

- Scope: E1 (OCAD, PDF and bitmap maps, *decided*), E5, E6, G6 (optional).
- First step: a design on how to read OCAD (own reader or a core crate shared with freemapper and
  freemapper-print, since all three need to draw the map), and the ADR that revises ADR 0010.

### M8: Analysis and tours — about 6 to 10 weeks

Value: "better than Purple Pen", not a replacement need. Route analysis feeds climb, load and routing checks.
- Scope: D5, D3, D6, D7.

## Order at a glance

| Rank | Milestone | Main reason |
|---|---|---|
| 1 | M1 lossless round trip and everyday gaps | stops the daily reasons to open Purple Pen |
| 2 | M2 seamless suite | the user's integration goal; settles H1 |
| 3 | M3 special objects, appearance, descriptions | visible parity on the sheet |
| 4 | M4 forks and relay | largest missing form |
| 5 | M5 team orienteering | the differentiator |
| 6 | M6 exchange breadth | small, demand-driven |
| 7 | M7 map breadth (OCAD, PDF, bitmaps) | decided; large, needs its own map-reader design |
| 8 | M8 analysis and tours | long-term advantage |

I4 may move into M1 if assistants carry much of the work.

## Open checks

Not found in the Purple Pen source: a "timed start" kind in the model (changelog 3.2 names one), a radio-control
symbol, the exact behaviour of nested relay forks (`RelayVariations`, not traced). Check these in Purple Pen 4
before M4.
