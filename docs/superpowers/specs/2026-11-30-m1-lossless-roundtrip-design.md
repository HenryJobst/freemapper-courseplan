# M1: lossless Purple Pen round trip and the everyday gaps (design)

Milestone 1 of [the parity roadmap](../plans/2026-11-30-purple-pen-parity-roadmap.md). Statements are marked
*(user)* or *(Claude's call)*.

## Intent and why

The author still opens Purple Pen for ordinary courses because the `.ppen` holds things the project model drops:
descriptions on start and finish, the text in column F, circle and leg gaps, partial flagging, several special
object kinds, and some course data. Print also loses them. M1 closes this, so that an ordinary sprint or forest
course needs no Purple Pen and a `.ppen` makes a round trip without loss *(user: full replacement of Purple Pen,
2026-11-30)*.

## Goals

- Everything in the list below is held by the model, edited in the editor, the CLI and the MCP server with the
  same operation and `--json` answer (principle 3 of the roadmap *(user)*), read from and written to `.ppen`, kept
  by `sync`, checked by `check` where a rule exists, and carried to freemapper-print through the `.ppen` and the
  IOF XML as far as those formats allow.
- A `.ppen` from Purple Pen 4 passes import, edit, export and sync with no loss for every item below, shown by
  round-trip tests on real fixtures.

## Non-goals

Forks and relays (M4), team orienteering (M5), image/rectangle/ellipse special objects (M3; text and line came with S3a, ADR 0109), appearance
settings and description key/custom texts (M3), shared model with freemapper-print (M2), OCAD maps (M7).

## Scope by slice

Each slice is one branch-sized unit with its own plan; they run in this order. A slice is done when library, CLI,
MCP, editor, `--json`, texts in both languages, tests, ADR and changelog pair are in.

| Slice | Content | Core change |
|---|---|---|
| S1 | Text in column F; descriptions on start and finish | none (core reads `column_f_text`; start/finish descriptions to verify in v0.29.1) |
| S2 | Circle gaps and leg gaps, manual; automatic leg gaps stay a drawing matter | none (core has `circle_gaps`, `Leg.gaps`) |
| S3a | Special kinds boundary, line, white-out, text; move, rotate, stretch of every special object. **Done** (ADR 0109) | none; core v0.34.0 has the four kinds. Found: its writer cannot write a `Text`, its renderer ignores `WhiteOut` |
| S3b | Registration mark, optional crossing point, temporary construction, image, descriptions special; write a text; text box width and font; line appearance; white-out mask | core: these kinds are unknown elements in v0.34.0, the writer refuses a text, the renderer has no white-out mask. **Done** (ADR 0116, core v0.42.0) |
| S4 | Course data: secondary title, length override, load, hide from reports, first control number; leg flagging none/all/begin/end/middle. **Done** (ADR 0111) | core v0.37.0 (its ADR 0050) added partial flagging, load, hide and first number; the pin is v0.41.1. Open in core and print: drawing a partial flag, and the first number in the description box |
| S5 | Event-audit equivalents in `check` and four reports (course summary, cross-reference, leg lengths, control and leg load) | none |
| S6 | Editing tools: duplicate course, automatic numbering, remove unused controls, prompt-free equivalent for moving a shared control (move here or everywhere), code rules with swap on conflict. **Done** (ADR 0114) | none |
| S7 | Parity audit of editor against CLI and MCP; `--json` and exit codes for every command; the operation-registry test. **Done** (ADR 0115) | none |

Core changes are batched: S4 (and S3 if needed) wait for one core release, which is pinned afterwards (ADR 0006
two-week age rule applies to dependencies, core is the user's own library and exempt as in ADR 0091 *(to confirm
in that ADR)*). The pin was at v0.29.1 until S3a, v0.34.0 for S3a and is v0.42.0 now. Core v0.37.0 covers S4;
S3b is done with core v0.42.0 (ADR 0116).

## Approach

Three ways were considered:

1. **Slice by feature, each end to end** (chosen *(Claude's call)*). Each feature goes through model, `.ppen`,
   sync, library operations, CLI, MCP, editor, check and docs in one pass, so no half feature is released and the
   automation rule is met at every step. Cost: the same files are touched in several slices.
2. **Layer by layer** (model for all, then I/O for all, then surfaces). Fewer merge conflicts, but long stretches
   where nothing is usable, and the automation parity is proven only at the end.
3. **Core first** (one big core release, then courseplan). Avoids waiting on the core, but ships nothing and
   guesses at needs before the model is clear.

## Design decisions *(Claude's call unless marked)*

- **Descriptions.** `ControlDescription` gets `f_text: Option<String>`. Start and finish carry an optional
  `ControlDescription` inside their special object (`Start { description }`, `Finish { description }`); the
  `.ppen` holds one per start or finish control. The import note "column F text is not kept" and "description of
  start/finish is not kept" disappear; the Fluent entries are removed in both languages.
- **Gaps.** Manual gaps are stored per course: circle gaps on the `CourseControl` as angle ranges in degrees
  (the model's frame: y down, measured from +x, as the core documents), leg gaps as distance ranges along the leg
  on the `CourseControl` that starts the leg (and `start_gaps` on the course for the start leg). Automatic gaps
  where legs touch circles are not stored: the print side draws them, as Purple Pen does at 3.5 mm and scaled by
  map scale. The editor edits manual gaps by dragging the ends on the circle or leg; the CLI has
  `course gap` (circle and leg), the MCP tools `set_circle_gaps` and `set_leg_gaps`. A gap is refused when its
  range is empty or outside the circle or leg.
- **Flagging.** `taped: bool` stays and means the whole leg. A second optional field `flag_part` (`start_flag_part`
  for the leg from the start) holds a part: `beginning`, `end` or `middle` at one of the leg's bends. Both at once
  are refused, and the operations take one value `Flagging { None, All, Part }`. Old files stay as they are and the
  format number does not move (ADR 0111).
- **Special objects.** New variants follow the core names. `move`, `rotate`, `stretch` act on the points; the
  editor drags, the CLI has `special move|rotate|stretch`, MCP the tools of the same names. This removes the
  "no move" rule of ADR 0049.
- **Course data.** `secondary_title`, `length_override_m`, `load`, `hide_from_reports`, `first_control_number`
  are optional fields of `Course`. `info` and the reports use them; the length override replaces the computed
  length in reports and exports only when set.
- **Audit equivalents.** New rules in `check`, each with source "Purple Pen Event Audit" where no regulation
  applies: repeated control, leg run in both directions, unused control, empty description box, missing climb. The
  100 m closeness of Purple Pen's audit is *not* adopted as a finding because WKB has its own distance rule; it
  is a hint only, severity `hint`.
- **Reports.** The four reports are library functions with a table result; the CLI `report <kind>` prints text or
  `--json`; MCP tools `report_*` return the same JSON; the editor shows them in a panel. Courses with
  `hide_from_reports` are left out.
- **Round trip.** A per-slice fixture `.ppen` from Purple Pen 4 carries the new feature; the test imports,
  exports onto the same file and compares with the base file byte for byte where the writer is deterministic,
  and by model equality elsewhere. Sync gets one test per new object kind (base, theirs, ours).
- **Texts.** Every new message exists in `de` and `en` in the same commit (ADR 0022); longer program texts go
  through the `unslop` and `humanizer` skills.

## What is left to the builder

Names of CLI switches and MCP parameters within the pattern of the existing commands; the editor interaction
details for gap dragging; the exact order of the audit rules; fixture creation (the author supplies the Purple
Pen 4 files, or the existing Lübeck fixtures are extended by hand and marked in `tests/fixtures/README.md`).

## Risks

- A core release is on the critical path for S3 and S4; mitigation: read v0.30 to v0.34 first.
- The project file format changes (flagging, gaps); mitigation: new keys only in files that use them (ADR 0107, 0111).
- Real Purple Pen 4 files for each new feature are needed; without them the round trip is tested only against
  files written by the same writer.
