# M3 P2: map issue and map exchange as course items Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans. Steps use checkbox (`- [ ]`) syntax.

**Goal:** A map exchange and a map issue point are stops of a course, as in Purple Pen, and no longer a bend of one leg (exchange) or a start (issue). The `.ppen` import reads them, the export writes them, `sync` merges them, and the CLI, MCP and the editor set them (roadmap item B7).

**Architecture:** Two new control kinds, `MapExchange` and `MapIssue`, that a course lists in its sequence like a crossing point (own position, no number, no circle, ends no leg in reports). A visit of a normal control can be a map exchange too (`CourseControl.exchange`), and an exchange can flip the map (`CourseControl.flip`). Both fields default to false and stay out of the file, so format 1 and every old project file are unchanged (the rule of ADR 0107, 0116). Core v0.46.0 reads and writes both exchange forms already; it writes a map issue point only into an existing file (see "Known limit").

**Tech Stack:** Rust 2024, `freemapper-courseplan-model` (types, validate), `freemapper-courseplan` (edit, import, export, sync, check), CLI, MCP, editor (`web/js`).

**Spec:** `docs/superpowers/specs/2026-12-16-m3-special-objects-design.md` (part P2).

## What the investigation found

- Core `ppen::read` maps a Purple Pen `map-exchange` control to `ControlKind::MapExchange` and keeps `Stop::kind = Some(MapExchange)` plus `Stop::map_flip` for an exchange at a normal control. A `map-issue` control reads as `ControlKind::Start` with the note `MapIssueAsStart`. A map issue point is therefore a mid-course `Start` stop when a course has one after its start.
- Core `write_ppen` (from scratch) writes `MapExchange` controls and the stop fields as Purple Pen wants them (`map-exchange="true"`, `map-flip`), and flags the leg into an exchange as taped on its own (`WriteNote::FlaggingImplied`). `write_ppen_patch` finds a map issue point only through the base file (`is_map_issue(ec, base control)`). From scratch there is no way to write `kind="map-issue"`.
- Today `ppen_import.rs` turns an exchange control into a bend of the leg through it and notes `MapExchange`, `MapExchangeAtControl` and `LegGapsAcrossMapExchange`; a map issue point becomes a start special (`MapIssueAsStart`). `ppen_export/overlay.rs` takes exchange controls from the base file so that a patch keeps them. `docs/adr/0117` lists the loss as `gap-map-exchange`; `suite_loss_audit.rs` checks it.
- freemapper-print reads the exchange from the `event.ppen` that `print` writes (ADR 0104) and splits the course there; courseplan passes the exchange on and does nothing else for print.
- Purple Pen counts the length of a course through an exchange point like through a bend, and it lists no leg that ends at one. The reports therefore treat an exchange and an issue point as a crossing point does: the leg goes on (`merge_at_crossing_points`).

## Known limit *(Claude's call)*

Core writes `kind="map-issue"` only when the base file already holds the control. The `.ppen` export therefore writes a map issue stop of the linked file (the control has a Purple Pen id and `export` patches that file) and leaves every other map issue stop out with the new note `MapIssueNotWritten { course, control }`; the leg through it stays one leg, so the length does not change. Making core write it from scratch needs a `ControlKind::MapIssue` in core and is a separate core change; none is made here.

## Global Constraints

- Strict TDD; Fluent texts in `en` and `de` in the same commit (curly braces in Fluent text are syntax); ADR 0129 (the model), glossary rows before code; bilingual manual and both changelogs under Unreleased; parity tests green (`parity_tests.rs`; AGENTS.md tables in step).
- `FORMAT_VERSION` stays 1; a file without the new keys saves byte for byte as before.
- Positions are map millimetres, y down. An exchange or issue point must lie on the map like any control (`check_inside`).
- `check` and the length of a course must give the same numbers for an event as before when the exchange sat as a bend on the leg (same polyline).

## Review Focus

- Old project files load and save unchanged; a file with `kind = "map_exchange"` loads only in this version.
- A stop sequence with an exchange control: numbers skip it (`control_numbers`), the finish-circle and number placement code never touch it, `renumber_controls` leaves its code, `remove_unused_controls` removes it when no course uses it.
- Import of `sampleevent8.ppen` (exchange controls `81`, exchange at controls `41` and `75` with a flip): the course keeps the exchange stop, no bend appears in its place, and the two notes about a lost exchange are gone. Leg gaps on both sides of the exchange survive (the note `LegGapsAcrossMapExchange` goes).
- Export then import returns the same stops, flags and flip; export to a fresh file gives the exchange the core writer needs (`map-exchange="true"` at the course-control).
- `sync`: a stop that Purple Pen added or removed is merged like a crossing point; a changed flip is one field `course/<name>/flip/<code>` and conflicts only against a changed flip.
- A mid-course map issue point read from a file becomes a stop, not a start special; a map issue as first stop is still the start (note `MapIssueAsStart`).
- An exchange in a score, team or relay course is refused with a clear error; the editor never offers it there.
- `--json` answers equal the MCP answers; the tool count in AGENTS.md matches (73 to 75).

## Task 1: model

**Files:** `crates/freemapper-courseplan-model/src/types.rs`, `validate.rs`, `project_file.rs` (known keys), tests in `crates/freemapper-courseplan-model/tests/project_file.rs` and `tests/validate.rs`.

**Interfaces:**
- Produces: `ControlKind::{MapExchange, MapIssue}` (file `map_exchange`, `map_issue`) and `pub fn ControlKind::is_control(self) -> bool` (was private), `pub fn ControlKind::is_numbered(self) -> bool` (only `Control`), `pub fn ControlKind::ends_no_leg(self) -> bool` (`CrossingPoint`, `MapExchange`, `MapIssue`).
- Produces: `CourseControl.exchange: bool` and `CourseControl.flip: bool` (serde default, skipped when false), `CourseControl::new` sets both false.
- Produces: `ValidationError::ExchangeAtPassage { course, code }` (an `exchange` flag on a control that is no normal control) and `ValidationError::FlipWithoutExchange { course, code }` (flip where the visit is no exchange).

- [ ] **Step 1: tests (red).** `old_file_without_the_new_keys_round_trips_unchanged` (the existing sample project text saves identical); `map_exchange_control_and_flip_round_trip` (a control `XCHG1` of kind `map_exchange`, a stop with `exchange = true, flip = true`); `exchange_flag_on_a_crossing_point_is_refused`; `flip_without_exchange_is_refused`; `flip_at_a_map_exchange_control_is_accepted`; `unknown_control_kind_still_names_the_key`.
- [ ] **Step 2: run, expect FAIL** (`cargo test -p freemapper-courseplan-model`).
- [ ] **Step 3: implement** the variants, helpers and fields; `validate` rule: `exchange` only where the control kind is `Control`; `flip` only where `exchange` is set or the control kind is `MapExchange`; individual courses only (the fields do not exist on score stops).
- [ ] **Step 4: PASS.** Fix every non-exhaustive `match` on `ControlKind` the compiler names (iof_xml, audit, mcp, editor overlay, print_layer, sync decide) with the right behaviour of Task 2 to 5; if a task is still open, use a temporary arm that is replaced in that task.
- [ ] **Step 5: commit** `feat(model): map exchange and map issue stops`.

## Task 2: library edits, lengths, numbers, checks

**Files:** `crates/freemapper-courseplan/src/edit.rs`, `course.rs`, `report.rs`, `iof_xml.rs`, `check/stops.rs`, `check/audit.rs`, `rules.rs` if it matches on kind, `text.rs` and `i18n/{en,de}/courseplan.ftl` (error texts), `crates/freemapper-courseplan/tests/edit.rs`.

**Interfaces:**
- Produces: `pub fn set_map_exchange(event: &mut Event, extent: Option<(MapPoint, MapPoint)>, course: &str, change: ExchangeChange) -> Result<ExchangeAnswer, EditError>` with
  `pub enum ExchangeChange { Add { after: usize, at: MapPoint, flip: bool }, Mark { after: usize, flip: bool }, Unmark { after: usize }, Remove { after: usize } }` and `pub struct ExchangeAnswer { pub code: Option<ControlCode> }`.
  `after` counts the stops of the course from 1 (the first control, passage points included), as `course leg --after` does; `Add` puts a new control of kind `MapExchange` (code `XCHG<n>`, the lowest free) after stop `after` (0 is after the start) and keeps the bends of the leg on the side they were; `Mark` sets `exchange = true` and `flip` on the visit of a normal control, or sets `flip` on an exchange control; `Unmark` clears both; `Remove` removes the stop of an exchange control and the control when no course uses it, merging the legs (bends of both, the taped flag of the first leg, gaps dropped with `EditError::LegGapsDropped` only when there are any).
- Produces: `pub fn set_map_issue(event, extent, course, change: IssueChange) -> Result<IssueAnswer, EditError>` with `IssueChange { Add { after, at }, Remove { after } }` (code `ISSUE<n>`).
- Produces: `EditError::{NotAnIndividualCourse (exists), BadStopKind { code }, ExchangeNeedsControl { code }}` as needed; texts in both languages.
- Changes: `merge_at_crossing_points` ends no leg at a `MapExchange` or `MapIssue` control (`ControlKind::ends_no_leg`); `control_numbers`, `report::numbered_codes`, `renumber_plan`, `edit::NoCircleGaps` and the number code use `!is_numbered()` where they used `== CrossingPoint`; `check/stops.rs` gets `StopKind::{MapExchange, MapIssue}` with the words `exchange` and `issue` (the rules that look at `StopKind::Control` ignore them as they ignore crossing points; `map.inside` and `map.margin` still test their position); the audit's unused-control word covers both; IOF XML leaves both out of the stops and the control list (IOF has no such stop) and keeps the leg through them, with the export note `ExportNote::IofStopSkipped { course, code }`.

- [ ] **Step 1: tests (red).** `add_exchange_after_a_control_inserts_a_stop_and_keeps_the_polyline` (length before and after equal when the new point lies on the old leg, courses `Short`); `add_exchange_after_start`; `add_exchange_off_the_map_is_refused_and_changes_nothing`; `mark_exchange_at_a_normal_control_sets_flags_and_flip`; `mark_on_a_crossing_point_is_refused`; `unmark_clears_flip`; `remove_exchange_merges_bends_and_removes_unused_control`; `exchange_in_a_score_course_is_refused`; `numbers_skip_an_exchange` (`control_numbers` gives `None` there and counts on); `report_leg_lengths_goes_through_an_exchange` (one leg, as through a crossing point); `renumber_controls_leaves_exchange_codes`; `check_ignores_exchange_for_control_rules` (no `control.*` finding names it); `iof_xml_leaves_the_exchange_out_and_notes_it`; `add_issue_after_the_start`; `remove_issue`.
- [ ] **Step 2: run, FAIL** (`cargo test -p freemapper-courseplan --test edit`, then the lib filters).
- [ ] **Step 3: implement.** Use `apply` for atomic change and `check_inside` for the point.
- [ ] **Step 4: PASS**, plus `cargo test -p freemapper-courseplan check::` and `report::`.
- [ ] **Step 5: commit** `feat(edit): set map exchanges and map issue points in a course`.

## Task 3: `.ppen` import

**Files:** `crates/freemapper-courseplan/src/ppen_import.rs`, `ppen_import/tests.rs`, `tests/ppen_import.rs`, `tests/snapshots/ppen_import_notes.txt`, `tests/suite_loss_audit.rs` (the `gap-map-exchange` entry moves from `courseplan` to closed), `text.rs`, both `.ftl`.

- [ ] **Step 1: tests (red).** `map_exchange_control_becomes_a_stop` (replaces `map_exchange_control_becomes_a_bend`: the stops are `3, XCHG1, 4`, kind `MapExchange`, no bend); `leg_gaps_across_a_map_exchange_are_kept_on_both_legs` (replaces the dropped-with-a-note test); `exchange_at_a_normal_control_sets_the_flag_and_flip` (from `sampleevent8.ppen`: controls 41 and 75 keep the control, `exchange` true, `flip` true on 75); `a_flag_part_on_the_leg_out_of_an_exchange_is_kept`; `mid_course_map_issue_becomes_a_stop` (a hand-made event: start, map issue `ISSUE1`, control, finish); `first_stop_map_issue_stays_the_start_with_a_note`; the audit test `suite_loss_audit` for `gap-map-exchange` now expects the stops to survive; the snapshot loses the three notes.
- [ ] **Step 2: FAIL. Step 3: implement.** The import keeps `PKind::MapExchange` controls as `Control { kind: MapExchange, map_mm, code }` (their code from the reader); in the course loop an exchange is an ordinary stop (no merge, no bend); partial flagging of a leg stays per leg, so `LegFlag::join` and the three notes (`MapExchange`, `MapExchangeAtControl`, `LegGapsAcrossMapExchange`) are removed together with their Fluent keys and `ImportNote` variants. A stop of kind `Start` strictly between first and last stop makes a `MapIssue` control (and the start special that `control()` made for it is dropped when no course uses it as start or finish).
- [ ] **Step 4: PASS** (`cargo test -p freemapper-courseplan ppen_import`, `--test ppen_import`, `--test suite_loss_audit`). **Step 5: commit** `feat(ppen): import map exchanges and map issue points as course stops`.

## Task 4: `.ppen` export

**Files:** `crates/freemapper-courseplan/src/ppen_export.rs` (`raw_course`, `to_raw_in`), `ppen_export/overlay.rs`, `ppen_export/tests.rs`, `tests/ppen_export.rs`, `text.rs`, both `.ftl` (`ExportNote::MapIssueNotWritten`).

- [ ] **Step 1: tests (red).** `exchange_control_is_written_as_map_exchange_stop` (read back with core: control kind `MapExchange`, `map-exchange="true"` on the course-control, the leg into it taped by `FlaggingImplied`); `exchange_at_a_normal_control_writes_the_stop_kind_and_flip`; `export_import_round_trip_keeps_exchange_stops_flip_and_leg_gaps` (`sampleevent8.ppen` through the linked patch); `map_issue_of_the_linked_file_is_patched_not_rewritten`; `map_issue_without_a_base_is_left_out_with_a_note` (the leg stays one leg, `ExportNote::MapIssueNotWritten`); `overlay_no_longer_takes_exchange_controls_from_the_base` (a project that dropped an exchange stop does not get it back).
- [ ] **Step 2: FAIL. Step 3: implement.** `raw_course`: a stop of an exchange control has `kind: None`, a normal-control visit with `exchange` has `kind: Some(PKind::MapExchange)` and `map_flip: flip`; `to_raw_in` writes `MapExchange` controls as `PKind::MapExchange` (no description) and `MapIssue` controls as `PKind::Start` only when `linked` and the control has a `ppen_id`, else it drops the stop and the control and notes it. `overlay.rs`: a base exchange control is paired with the project's control by id, then code, like any control; the special "map exchange controls the import turned into bends" path and `Origin::Base` for them go away; `sides.base_kind(..) != Some(MapExchange)` filter in the leg pairing goes with it. Stop fields `kind` and `map_flip` come from the project; the line in the overlay that copies `bs.map_flip` from the base stays only for stops the project has no field for (none after this task, so it is removed).
- [ ] **Step 4: PASS** (`cargo test -p freemapper-courseplan ppen_export`, `--test ppen_export`). **Step 5: commit** `feat(ppen): write map exchanges and the map issue points of the linked file`.

## Task 5: sync

**Files:** `crates/freemapper-courseplan/src/sync/matching.rs`, `fields.rs`, `apply.rs`, `decide.rs`, `tests/ppen_sync.rs`, `text.rs`, both `.ftl`.

**Interfaces:**
- Produces: `CourseField::Exchange { control, visit }` and `CourseField::Flip { control, visit }`, both `FieldValue::Flag(bool)`; keys `course/<name>/exchange/<code>[/<n>]` and `course/<name>/flip/<code>[/<n>]` in `decide.rs`.
- Changes: `matching::control_item` classes by kind (0 control, 1 crossing point, 2 exchange, 3 issue), the three non-controls pair by shape and order as a crossing point does; `KindWord::{MapExchange, MapIssue}` (`map exchange`, `map issue`).

- [ ] **Step 1: tests (red).** `a_map_exchange_added_in_purple_pen_arrives_as_a_stop`; `a_changed_flip_merges_as_one_field`; `flip_changed_on_both_sides_is_a_conflict`; `exchange_flag_added_in_the_project_survives_a_sync_that_changes_something_else`; `sync_after_import_of_sampleevent8_reports_no_difference` (fresh import, then sync dry run: no change, no note).
- [ ] **Step 2: FAIL. Step 3: implement. Step 4: PASS** (`--test ppen_sync`, `sync::`). **Step 5: commit** `feat(sync): merge map exchange stops and the flip`.

## Task 6: CLI and MCP

**Files:** `crates/freemapper-courseplan-cli/src/edit_cmd.rs` (`CourseCmd::Exchange`, `CourseCmd::Issue`), `mcp.rs`, `mcp/params.rs`, `parity_tests.rs`, `tests/json.rs`, `tests/mcp.rs`, both `.ftl`, `AGENTS.md`.

**Interfaces:**
- Produces: `course exchange PROJECT NAME --after N [--at X,Y] [--flip] [--unmark | --remove] [--json]` and `course issue PROJECT NAME --after N [--at X,Y] [--remove] [--json]`. With `--at` the stop is added as a new point; without it `exchange` marks the Nth stop (a normal control becomes an exchange, an exchange control takes `--flip`).
- Produces: MCP `set_map_exchange { name, after, at?, flip?, unmark?, remove? }` and `set_map_issue { name, after, at?, remove? }`; answers `{ ok: true, code, ... }` equal to the CLI `--json`.
- Changes: `list_controls` and `info` show the kinds `map_exchange` and `map_issue`; `list_courses` shows `exchange` and `flip` per stop where set.

- [ ] **Step 1: tests (red).** `course_exchange_json_equals_the_mcp_tool` (both forms); `course_exchange_unmark_and_remove`; `course_issue_adds_after_the_start`; `exchange_off_the_map_exits_1_and_keeps_the_file`; parity (CLI path `course exchange`, `course issue`; both tools editor-reachable via `EDITOR_TOOLS`); AGENTS.md rows (the registry test fails until both tables name the new commands and tools; tool count 73 to 75).
- [ ] **Step 2: FAIL. Step 3: implement.** **Step 4: PASS** (`cargo test -p freemapper-courseplan-cli --bin freemapper-courseplan`, `--test json`, `--test mcp`; `text::tests::catalogs_have_no_problems`). **Step 5: commit** `feat(cli): course exchange, course issue and the matching MCP tools`.

## Task 7: editor

**Files:** `crates/freemapper-courseplan-cli/src/editor/overlay.rs` (kinds and stop flags in the overlay JSON), `web/js/overlay.js`, `web/js/course.js` or a new `web/js/exchange.js`, `web/index.html`, `editor/tests.rs`.

- [ ] **Step 1: tests (red).** `exchange_through_the_op_endpoint_is_one_undo_step`; `overlay_json_marks_exchange_and_issue_stops` (`kind`, `exchange`, `flip` fields); the stop of an exchange control has no number.
- [ ] **Step 2: FAIL. Step 3: implement.** The overlay names the kinds `map_exchange` and `map_issue`. The page draws an exchange as a small double arrow pair (two opposite triangles) and a flipped one with a circle around them, an issue point as a filled diamond; no number. A context action on a leg (the existing leg selection in `course.js`): "Map exchange here", "Map issue here" at the click position, and on an exchange stop "Flip", "Remove exchange"; all go through `runOp("set_map_exchange" | "set_map_issue", ...)`, so each is one undo step. No new route.
- [ ] **Step 4: PASS** (`cargo test -p freemapper-courseplan-cli editor`). **Step 5: commit** `feat(editor): map exchange and map issue on a leg`.

## Task 8: documents, ADR, gates

**Files:** `docs/adr/0129-map-exchange-and-map-issue-as-course-stops.md`, ADR index, `docs/adr/0117-...md` (row `gap-map-exchange` marked closed), glossary rows `Kartenwechsel` (map exchange), `Kartenausgabe` (map issue point), `Kartenwende` (map flip), manual `docs/manual/de.md` and `en.md`, `AGENTS.md` (the limits paragraph, the command tables, the tool table), `CHANGELOG.md` and `CHANGELOG.en.md`, `README.md` and `README.en.md` where they list commands, roadmap row B7 done.

- [ ] Write the glossary rows first (before Task 1 code), the ADR with the decisions of this plan (stops as controls of two new kinds instead of a leg field; `exchange` and `flip` on the visit; format stays 1; map issue written only into the linked file because core cannot write it from scratch), then the manual sections.
- [ ] Run the `unslop` and `humanizer` rules over the user-facing text (README, manual, changelog, ADR, long program messages).
- [ ] `git add -A`; `scripts/check.sh tests --fix`; `scripts/check.sh sbom --fix`; `bash scripts/badges.sh`; `scripts/check.sh`; `cargo fmt --all`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace`.
- [ ] Final review. No merge, push or release in this plan's run.
