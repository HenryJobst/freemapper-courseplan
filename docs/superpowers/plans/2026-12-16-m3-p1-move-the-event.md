# M3 P1: move the whole event Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans. Steps use checkbox (`- [ ]`) syntax.

**Goal:** `event transform` moves, scales and rotates every position of an event at once (E3); `event set-map` points the event at another map file (E2). CLI, MCP and editor reach the first, CLI and MCP the second.

**Architecture:** A pure function in the library (`transform_event`) maps every point of controls, specials, course bends, print areas and rejected sites with one similarity (move, uniform scale, rotation about a pivot), adjusts the angle- and length-valued fields that depend on it, checks every result against the map, and changes nothing on any refusal. CLI, MCP and the editor call it.

**Tech Stack:** Rust 2024, existing `transform.rs` helpers (`rotate_point`, `scale_point`, `round_mm`), `edit::apply` for atomic change.

**Spec:** `docs/superpowers/specs/2026-12-16-m3-special-objects-design.md` (part P1).

## Global Constraints

- Strict TDD; Fluent texts in `en` and `de`; ADR 0127 (transform) and 0128 (set-map); bilingual changelog and manual; parity tests green (`parity_tests.rs`: CLI `event transform` ↔ MCP `transform_event`; `set_event_map` ↔ `event set-map`, editor entry lists `set_event_map` as "not in the editor" with a reason).
- Positions are map millimetres, y down; a rotation is clockwise on the paper.
- Map extent limit and `MAX_COORD_MM` apply to every new point (`check_inside`).

## Review Focus

- Rotation by 90 degrees of an event with a number placement: the direction (counter-clockwise from east) must end up turned by the same amount on the paper.
- Scale 2 on a course with leg gaps: leg gaps (mm along the leg) double; circle gaps (degrees) and number gaps (print mm) stay.
- A transform that pushes one control off the map changes nothing (no half-moved event).
- `transform` with only `--rotate` and no pivot uses the centre of all points, not the origin.
- An event without any control or special: refused with a clear error, not a panic.
- `set-map` onto a map of another scale is refused; onto a map where a point falls outside the extent is refused.

## Task 1: `transform_event` in the library

**Files:** Create `crates/freemapper-courseplan/src/event_transform.rs`; modify `src/lib.rs` (add `pub mod event_transform;`); test in the same file (`#[cfg(test)]`).

**Interfaces:**
- Produces: `pub struct EventTransform { pub dx: f64, pub dy: f64, pub scale: f64, pub rotate_deg: f64, pub pivot: Option<MapPoint> }` with `Default` (0, 0, 1, 0, None).
- Produces: `pub struct TransformSummary { pub controls: usize, pub specials: usize, pub extent: Option<(MapPoint, MapPoint)> }`.
- Produces: `pub fn transform_event(event: &mut Event, extent: Option<(MapPoint, MapPoint)>, t: &EventTransform) -> Result<TransformSummary, EditError>`.
- Consumes: `transform::{rotate_point, scale_point, round_mm, ANGLE_RANGE, FACTOR_RANGE}`, `edit::{apply, check_inside}` (make `check_inside` `pub(crate)`), `EditError`.

Order of operation on a point: scale about the pivot, rotate about the pivot, then add (dx, dy). Pivot default: centre of the bounding box of all controls and special points (`bbox_centre`).

- [ ] **Step 1: tests (red).** In `event_transform.rs`: `moves_every_point` (control, start special, bend, print area corner, rejected site all shifted by (10, 5)); `rotates_90_about_pivot_turns_number_direction` (direction 0 with rotate 90 gives -90 rem_euclid 360 = 270, circle gap `{start: 0, end: 30}` becomes `{90, 120}`); `scale_two_doubles_leg_gaps_only` (leg gap `{from: 2, to: 5}` becomes `{4, 10}`, circle gap and `gap_mm` unchanged, text `size_mm` doubled, refused when out of 1 to 50); `refuses_when_a_point_leaves_the_map_and_changes_nothing` (event equals its clone afterwards); `default_pivot_is_the_bounding_box_centre`; `empty_event_is_refused` (`EditError::NothingToTransform`); `no_change_is_refused` (all defaults gives `BadTransform(NoChange)`); `scale_out_of_range_refused` (0.001 and 1000).
- [ ] **Step 2: run, expect FAIL** (`cargo test -p freemapper-courseplan event_transform`).
- [ ] **Step 3: implement.** Points: `Control.map_mm`; `SpecialObject::points_mut()` (reuse; text size, box size and optional-crossing orientation/stretch via `apply_extra` made `pub(crate)`, with `Extra::Rotate(deg)` and `Extra::Stretch(s, s)`); for rotation, images and descriptions boxes are refused as in `refuse_rotation_of_boxes` (error names the id), registration marks need no stretch; per `CourseControl` of Individual, Score has none, Team `mandatory`: `bends`, `circle_gaps` (add rotation, `rem_euclid(360)`), `leg_gaps` (multiply by scale), `number.direction` (subtract rotation, `rem_euclid(360)`); `Course.start_bends`, `start_leg_gaps`, `finish_circle_gaps`, `print_area` (transform both corners, take min and max); `rejected_sites`. Round with `round_mm`; check each new point with `check_inside` before assigning; use `apply` so a refusal restores the event. Add `EditError::NothingToTransform`.
- [ ] **Step 4: run, expect PASS.**
- [ ] **Step 5: commit** `feat(edit): transform every position of an event`.

## Task 2: CLI `event transform` and MCP `transform_event`

**Files:** `crates/freemapper-courseplan-cli/src/check_cmd.rs` (the `EventCmd` enum, next to `StartWindow`), `src/mcp.rs` (params struct `TransformEvent`, `transform_event_op`, tool list, dispatch like `set_start_window`), `src/parity_tests.rs` (pair `("transform_event", "event transform")`), `crates/freemapper-courseplan/i18n/{en,de}/courseplan.ftl`, tests in `crates/freemapper-courseplan-cli/tests/edit_cli.rs` (or the existing event test file).

**Interfaces:**
- Consumes: Task 1 API. Map extent as other ops obtain it.
- Produces: `event transform PROJECT [--move DX,DY] [--scale F] [--rotate DEG] [--pivot X,Y] [--dry-run] [--json]`; MCP `transform_event { dx?, dy?, scale?, rotate_deg?, pivot?, dry_run? }`, answer `{ ok, dry_run, controls, specials, extent: {min, max} }`.

- [ ] **Step 1: tests (red):** CLI `event_transform_moves_a_control_and_json_equals_mcp`; `event_transform_dry_run_writes_nothing` (file bytes equal before and after); `event_transform_refused_off_map_exits_1_and_keeps_file`; parity tests (registry and AGENTS.md coverage) fail until the tool and the AGENTS.md rows exist.
- [ ] **Step 2: run, FAIL.**
- [ ] **Step 3: implement** the command, tool, Fluent keys (`cli-help-event-transform`, `cli-arg-event-transform-*`, `mcp-tool-transform-event`, `mcp-param-transform-event-*`, `error-nothing-to-transform`, `error-transform-*` as needed), AGENTS.md table rows (CLI group `event transform`, MCP tool), tool count 72 to 73 where AGENTS.md names it.
- [ ] **Step 4: PASS** (`cargo test -p freemapper-courseplan-cli --bin freemapper-courseplan`, `--test` for the CLI tests); catalog test `text::tests::catalogs_have_no_problems` green.
- [ ] **Step 5: commit** `feat(cli): event transform and the transform_event tool`.

## Task 3: editor dialog

**Files:** `crates/freemapper-courseplan-cli/src/editor/api.rs` and `mod.rs` (route `POST /api/event/transform`, one undo step through the history like other edits), `crates/freemapper-courseplan-cli/web/js/` (a "Move event" dialog with move, scale, rotate, pivot fields, a preview of the new extent via `dry_run`), tests in `editor/tests.rs`, parity registry entry.

**Interfaces:** Consumes Task 1; produces the route with the same JSON body as the MCP tool.

- [ ] **Step 1: tests (red):** `transform_route_equals_mcp_tool`; `transform_route_is_one_undo_step` (undo restores the event).
- [ ] **Step 2: FAIL. Step 3: implement route and dialog. Step 4: PASS.**
- [ ] **Step 5: commit** `feat(editor): move the whole event`.

## Task 4: `set_event_map` (E2)

**Files:** Create `crates/freemapper-courseplan/src/event_map.rs`; CLI `event set-map PROJECT MAP`, MCP `set_event_map { map }`; parity entry; tests.

**Interfaces:**
- Produces: `pub fn set_event_map(event: &mut Event, old: &MapInfo, new: &MapInfo, new_path: PathBuf) -> Result<(), EditError>` where `MapInfo` is what the map reader gives (scale denominator, extent); implement with the existing map loading used by `init`.
- Rules: refused when the scale denominator differs (`EditError::MapScaleDiffers { old, new }`); refused when any control or special point lies outside the new extent (names the first id); on success `sources.map` becomes the new path (stored relative to the project like `init` does); the `.ppen` link is untouched.

- [ ] **Step 1: tests (red):** `set_map_changes_the_path`, `set_map_refuses_other_scale`, `set_map_refuses_when_a_control_falls_outside`, `set_map_keeps_ppen_link`, CLI and MCP JSON equality, editor parity registry entry "not in the editor: the person rarely changes the map".
- [ ] **Step 2: FAIL. Step 3: implement. Step 4: PASS.**
- [ ] **Step 5: commit** `feat(event): change the map file of an event`.

## Task 5: documents, ADRs, gates, merge

**Files:** `docs/adr/0127-transform-the-whole-event.md`, `docs/adr/0128-change-the-map-file.md`, ADR index, glossary rows "Ereignis verschieben" / "Kartentausch" (German terms as the glossary uses them), manual de/en, AGENTS.md, `CHANGELOG.md` and `CHANGELOG.en.md`, roadmap rows E2 and E3 marked done.

- [ ] Run the `unslop` and `humanizer` skills on the user-facing text; `git add -A`; `scripts/check.sh tests --fix`, `sbom --fix`, `scripts/badges.sh`, `scripts/check.sh`; `cargo fmt`, clippy with `-D warnings`, `cargo test --workspace`.
- [ ] Final review, merge `--no-ff`, push to `origin` and `github`, `cargo clean`, remove the worktree.
