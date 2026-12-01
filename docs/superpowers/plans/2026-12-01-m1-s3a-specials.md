# M1 slice S3a: more special object kinds, move, rotate and stretch — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The project holds the special object kinds boundary, line, white-out and text; the `.ppen` import, export and sync keep them; every special object (start and finish included) can be moved, rotated and stretched from the library, the CLI, the MCP server and the editor; the pin of freemapper-core moves from v0.29.1 to v0.34.0.

**Architecture:** First the pin alone (group A). Then four new variants of `SpecialObject` with one validation module, import and export through the core `Special` variants that already exist, the byte-preserving overlay extended, and sync fields (group B). The existing `add_special` operation, the CLI `special add`, the MCP `add_special` and the editor's drawing tools learn the new kinds (groups C and D). Three transform operations work on the points of any special object and are exposed by CLI, MCP and the editor (groups E and F). Registration mark, optional crossing point, temporary construction, image and the descriptions special stay out (S3b).

**Tech Stack:** Rust 2024 (toolchain 1.99.1, pinned), `freemapper-course` and `freemapper-render` from core v0.34.0, Fluent catalogs, the editor's plain JS in `crates/freemapper-courseplan-cli/web/js`, playwright-core e2e in `tests/e2e/`.

**Spec:** `docs/superpowers/specs/2026-11-30-m1-lossless-roundtrip-design.md` (slice S3, "Design decisions → Special objects").
**Roadmap:** `docs/superpowers/plans/2026-11-30-purple-pen-parity-roadmap.md` (principle 3, special object items).
**Model plans:** `2026-11-30-m1-s2-gaps.md`, `2026-11-30-m1-s1-descriptions.md`; ADR 0107, 0108.

## What the investigation found (facts the tasks rely on)

- **Core v0.34.0 versus v0.29.1.** `git log v0.29.1..v0.34.0` in the core repo: views of a finished map (`freemapper-omap::view`, ADR 0039, additive), UTM zone 34 and PL-1992 (`freemapper-georef`, additive), paper frames in `freemapper-contract` (reserved words, additive), `PageFonts` and `FontObjects` public in `freemapper-render` (additive), paper sizes A6, A5, A2 (`freemapper-render`), `freemapper-fs` additions, `freemapper-course` only gets tests (`model.rs`, `fit_courses`, `patch_ppen`, `read_ppen`). No removed or renamed public item was found in `freemapper-course`, `-omap`, `-render`. The bump is therefore expected to compile unchanged; Task 1 finds out and fixes what the compiler lists. Core's workspace toolchain is also 1.99.1, as here.
- **`Special<P>` already has all four kinds in v0.29.1.** `Boundary { id, path, courses }`, `Line { id, path, courses }`, `WhiteOut { id, rings, courses }`, `Text { id, pt, text, size_mm, courses }`. `ppen_import.rs` (`special`, around lines 655 to 800) reads them and pushes `ImportNote::SpecialSkipped { kind }`, then drops them.
- **Core reader.** Kinds not in `KNOWN_SPECIALS` (registration mark, optional crossing point, temporary construction, image) and the `descriptions` special give `CourseNote::UnknownElement`, which `ppen_import.rs` already turns into `ImportNote::UnknownElement`. A `text` special with fewer than two locations (no box) is also an unknown element. Text keeps its top-left corner `pt` and `size_mm` (font height, or the box height when the file leaves the font to the box: an approximation); **it keeps no box width and no font**.
- **Core writer, found missing.** `ppen/write.rs` refuses a `Special::Text` with `PpenWriteError::Unsupported("a text special object; the model keeps no text box width")`. A `Special::Line` is written with a default `appearance` (`single`, `purple`, width 0.35); the model keeps no line style. Boundary and white-out write as plain location lists; white-out and the areas take exactly one ring and at least 2 points (the writer says `Invalid` below that). So **a text the project creates or edits cannot be written by core v0.34.0**; it needs a core change (S3b). This plan keeps an unchanged text through the overlay and reports a changed or new one (Task 4).
- **Core renderer.** `freemapper-render::overprint` draws `Boundary` (lower purple, `s.boundary`), `Line` (`s.line`), `Text` (`symbols::text_lines`, size times the page factor) and ignores `WhiteOut` ("becomes a mask in M4", `_ => {}`). The print layer can hand all four over; a white-out does not whiten in the print preview or in freemapper-print until core M4.
- **Overlay.** `ppen_export/overlay.rs` (around lines 585 to 640) pairs project special objects with the import's and the base file's by Purple Pen id, else by id, and keeps the base object when `same_special` holds and the base has one ring. `same_special` and `import_special` use `std::mem::discriminant`, so a new variant needs a new arm and nothing else.
- **Sync.** `sync/fields.rs` has `special_points(&SpecialObject) -> Vec<(i64, i64)>` (thousandths of a millimetre) behind `FieldKey::Special(identity)`; `sync/apply.rs` has `set_points`, `set_id`, `courses_mut`. These are exhaustive matches the compiler will list.
- **Edit and surfaces.** `edit.rs` has `special_points` and `special_courses_mut` (exhaustive), `add_special(event, extent, special)`, `remove_special`, `set_special_courses`. `edit_cmd.rs` has `SpecialKind` (clap `ValueEnum`) and the `special add` arm; `mcp/params.rs` has `SpecialKindArg` and `AddSpecial { project, kind, id, at, points, courses }`; `mcp.rs` has `special_json`, `add_special_op`, and a test asserting the tool count (`assert_eq!(tools.len(), 59)` near line 3288) plus a `TOOLS` list in `tests/mcp.rs`.
- **Editor.** `web/js/specials.js` holds `KINDS`, `CUES`, `nextId`, `addBody`; ADR 0049 says "no move operation"; this slice reverses it. `editor/overlay.rs` has `special_shape` and `OverlaySpecial { id, kind, points }`. `editor/print_layer.rs` has `special()` (to the core `Special<MapCoord>`) and an equivalence test against the renderer's overprint.
- **Fixtures.** No fixture in `tests/fixtures/ppen/` or in core's `courses/ppen/` holds a boundary, line, text or white-out. Core's `sampleevent8.ppen` holds a water and a descriptions special only. The round-trip fixture of this slice is therefore made by hand and marked in `tests/fixtures/README.md` *(Claude's call; the author is asked for a real Purple Pen 4 file, which does not block the slice)*.

## Design decisions *(Claude's call, except where marked)*

- **Model.** Four new variants of `SpecialObject`, serde `kind` values `boundary`, `line`, `white_out`, `text`, each with `id`, `ppen_id`, `courses` as the existing kinds: `Boundary { points }`, `Line { points }` (open paths, at least 2 points), `WhiteOut { polygon }` (at least 3 points), `Text { map_mm, text, size_mm }`. The spec names `Boundary` and `WhiteOut`; `Line` and `Text` follow Purple Pen and core. All four take an optional course list like the other non-start kinds.
- **Text rules.** `map_mm` is the top-left corner of the box in the map frame (y down), as core gives it after the fit. `text` is 1 to 200 characters (`TEXT_MAX_CHARS`), no control characters except `\n`, not blank. `size_mm` is the font height on the printed page in millimetres, 1.0 to 50.0 (`TEXT_SIZE_RANGE`), rounded to 0.01; it scales with the print scale as core's renderer does. No width and no font are modelled (core has none).
- **Import.** The four kinds become project objects with ids `BOUNDARY1`, `LINE1`, `WHITEOUT1`, `TEXT1` (first free number, as `OOB1`). A white-out of several rings is one object per ring, like out-of-bounds areas. A point outside the map gives the existing `SpecialOffMap` note, text included (its corner). `ImportNote::SpecialSkipped` and its Fluent entries are removed, because nothing is skipped any more; registration mark and the other S3b kinds keep arriving as `ImportNote::UnknownElement`.
- **Export and overlay.** Boundary, line and white-out are written through core's `Special` variants (one ring for white-out). A line the project creates gets core's default appearance; an unchanged line keeps its base bytes, appearance included, through the overlay. A **changed** line (points or courses): Task 4 finds out whether core's patch keeps the base appearance and the ADR records the answer. Text: the overlay keeps the base file's text when the project's text equals what the import made of it. A text that is new or changed cannot be written (core, see above): the output keeps the base text if there is one, and an `ExportNote::SpecialSkipped { id, why: "text changed or new; core cannot write it yet" }` tells the user. A text the project removed is removed from the file. Without a base file a text is skipped with the same note.
- **Sync.** A shape field per special already exists (`FieldKey::Special`); the new kinds go through `special_points` unchanged. The text content is a new field `FieldKey::SpecialText(identity)` with `FieldValue::TextBox { text: String, size_cm: i64 }` (size in hundredths of a millimetre). Conflict key `special/<id>/text`, shape key as today. Because of the writer limit, a text changed only here is not visible in the ours view of the export; three-way merge then leaves the project's text alone *(tested)*.
- **Check.** No new rule and no change to existing ones *(Claude's call)*. The rule sources in `docs/research/2026-11-08-bahnlegung-kriterien.md` do not regulate boundary lines, free lines, text or white-out; a white-out covering a control is a drawing decision, not a rule. `check` code that matches on `SpecialObject` (forbidden areas, score) already uses wildcard arms or filters for out-of-bounds; Task 2 adds a test that a project with all four kinds produces the same findings as without them. Score candidates and dead-end tests treat only out-of-bounds, dangerous and forbidden specials as blocking; the new kinds do not block.
- **Move, rotate, stretch.** Operations on the points of any special object *(user: "move, rotate, stretch of every special object", spec)*. Start and finish are special objects here and are included; controls are not (`move_control` exists; scaling and rotating all controls is S6 "move all controls" territory *(Claude's call)*). Text: the box corner moves, rotates and scales like a point; the text itself is not rotated (Purple Pen text is horizontal) and `size_mm` is multiplied by `sqrt(fx * fy)` on a stretch, refused if the result leaves the size range.
  - **Frame and units.** Move by `(dx, dy)` map millimetres, y down. Rotate by `degrees` **clockwise on the paper** (y down, positive towards +y, as circle gaps in ADR 0108), full range -360 to 360. Stretch by `fx`, `fy` in 0.01 to 100, exclusive of 1 for both being equal to 1 (a no-op is refused).
  - **Pivot.** Default: the centre of the bounding box of the object's points. A single point (start, finish, first aid, water, a single-cross forbidden route) has no extent: rotate and stretch without an explicit pivot are refused (`EditError::NoExtent`), with a pivot they move the point. The pivot must lie on the map.
  - **Result.** Every new point is rounded to 0.001 mm (the import's precision, so moving and moving back restores the imported value and the base bytes) and must lie inside the map extent, else the whole operation is refused and the event stays as it was (`apply` wrapper).
  - **Sync and export keys.** No new key: a moved object changes its shape field; matching uses the id and the Purple Pen id, which a move keeps. Course legs that run from or to a moved start or finish keep bends and flags; the lengths change by themselves. Number placements of the courses are left as they are (as after `move_control`).
- **Surfaces.** Library `move_special`, `rotate_special`, `stretch_special`, `set_special_text`; CLI `special move|rotate|stretch|text`; MCP tools `move_special`, `rotate_special`, `stretch_special`, `set_special_text` (tool count 59 plus 4, read the current number from the count test, S1 and S2 may have changed it); `add_special` gets kinds `boundary`, `line`, `white_out`, `text` and parameters `text`, `size_mm`.
- **Editor interaction** *(Claude's call)*. Move: dragging a selected special object moves it (one `move_special`, one undo step, Esc cancels, 3 px threshold as for a drag of a bend). Rotate and stretch: **numeric fields with buttons in the properties panel** ("Rotate by [deg]", "Stretch [x] [y]" with a lock for equal factors, pivot is the centre), not drag handles. Why: handles at the bounding box are fiddly on a map at 1:1000 to 1:15000 with thin symbols, a number is exact, the same operation as CLI and MCP, and the e2e test can drive it without pixel arithmetic. Drag handles for rotation are a possible later addition and need no new operation. Moving a single vertex is not part of this slice (delete and draw again).
- **Drawing the new kinds.** Boundary and line are polyline gestures (min 2 points), white-out an area gesture (min 3), text a one-click point with the text from a field in the panel (default `Text`, size 3.0 mm), edited afterwards through `set_special_text`. Cues: `B`, `L`, `WO`, `T`. The overlay draws a boundary and a line as solid purple lines (boundary 0.35 mm, line 0.35 mm, in map millimetres times the overlay factor), a white-out as a white fill at 85 percent opacity with a thin outline (it hides the map below, as in Purple Pen), a text as SVG text of `size_mm` times the overlay factor from the box corner.
- **Format.** New variants only appear in files that use them; `FORMAT_VERSION` stays (rule of ADR 0107). An older program that reads such a file refuses the unknown `kind`; this is the existing behaviour for unknown fields and is noted in the ADR.
- **Texts.** Every message in `i18n/de` and `i18n/en` in the same commit (ADR 0022); longer program texts through `unslop` and `humanizer`.

## Global Constraints

- Source, identifiers, comments English; German and English program texts in the same commit (ADR 0022); `Display` of error types stays English.
- A new domain term gets its row in `docs/glossary.md` first or with its code: Grenzlinie / boundary, Linie / line, Weißfläche (Abdeckung) / white-out, Text / text box, Verschieben / move, Drehen / rotate, Strecken / stretch. Terms of freemapper-print's glossary keep their names.
- `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` pass after every task; `scripts/check.sh` gates pass at the end (`scripts/check.sh tests --fix` for `docs/tests.json`, `bash scripts/badges.sh` when the README badges change).
- Dependencies stay as they are except the core pin (core is the author's own library; the two-week rule of ADR 0006 does not apply to it, see ADR 0091). All `freemapper-*` git dependencies in `Cargo.toml` move to `tag = "v0.34.0"` together, `Cargo.lock` is updated with `cargo update -w` and only core crates change in it, `docs/sbom.cdx.json` follows with `scripts/check.sh sbom --fix`.
- Texts longer than a short phrase (changelog, manual, ADR, CLI help, MCP descriptions, warnings) go through the `unslop` and `humanizer` skills; a subagent that writes them reads both SKILL.md files.
- ADR number 0109; it also states that it reverses the "no move operation" decision of ADR 0049 and adds a line to ADR 0049's status. Changelog entries in `CHANGELOG.md` and `CHANGELOG.en.md` under Unreleased.
- Conventional Commits in English; work in `.worktrees/ppen-gaps-specials` on branch `feat/ppen-gaps-specials`; no force-push; commits end with the two attribution lines given for the session.
- Registration mark, optional crossing point, temporary construction, image, descriptions special, appearance (colour, width, dash) of lines, font and box width of text are **not** in this slice.
- Every special object edit is validated against the map extent like `add_special`, and a refused edit leaves the event unchanged.

## Non-goals (S3b, with core changes)

Registration mark, optional crossing point, temporary construction, image, descriptions special: core v0.34.0 does not model them and notes them as unknown elements. This slice keeps reporting them as `ImportNote::UnknownElement` and keeps their bytes in a round trip (they are not in the model, so the patch never touches them; Task 4 pins that with a test). Also S3b: text box width and font, line appearance, a core writer for `Special::Text`, a core renderer mask for `WhiteOut` (core M4), rotating and scaling controls.

## Review Focus

- A `.ppen` with a boundary, a line, a white-out ring and a text imports, exports onto itself byte for byte, and re-imports equal; the S3b kinds in the same file (registration mark, temporary construction) are still reported and their bytes are still in the output.
- A project that adds a text and exports gets the note, not an error, and the `.ppen` stays valid; a project that edits an imported text keeps the base text in the file and is told so.
- A white-out of two rings imports as two objects and exports as one object per ring without error; a boundary of one point and a white-out of two points are refused with one clear sentence.
- Move, rotate, stretch refuse a result outside the map extent, a non-finite number, a zero or negative factor and a rotate or stretch of a single point without pivot; the event is unchanged after each refusal; moving by `(dx, dy)` and by `(-dx, -dy)` gives back the original coordinates exactly.
- A moved start or finish: the courses that use it still validate, `check` runs, and the `.ppen` export writes the new control position.
- Rotating a text moves its corner, not its text; a stretch that would push `size_mm` out of range is refused.
- Sync: a shape moved only here, only in Purple Pen, and on both sides (conflict) end as the three-way rule says; a text changed only in Purple Pen arrives; a text changed only here survives a sync.
- An old project file opens unchanged and saves without the new keys; a file with a new kind and a bad value (empty text, size 0) is refused with the object named.
- The editor's drag does not fire a move for a click without movement, Esc restores, and a drag of a start does not start a new special object.
- `check` output is the same with and without the four new kinds.

---

## Group A: the pin

### Task 1: Bump freemapper-core to v0.34.0

**Files:**
- Modify: `Cargo.toml` (every `freemapper-*` git dependency, lines 15 to 41: `freemapper-text`, `-rules`, `-omap`, `-course`, `-render`, `-update`, `-printrules`, `-contract`, `-web`), `Cargo.lock`, `docs/sbom.cdx.json`, `docs/adr/` (a status line in the ADR that names the pin if one does; check `grep -rn "v0.29.1" docs AGENTS.md README*.md CLAUDE.md scripts .github`), whatever the compiler lists.

**Interfaces:**
- Consumes: nothing. Produces: the same public API of courseplan, built on core v0.34.0. No behaviour change.

- [ ] **Step 1: Read the core diff.** In `~/Documents/gitrepos/freemapper-core`: `git log --oneline v0.29.1..v0.34.0` and `git diff v0.29.1 v0.34.0 -- crates/freemapper-course crates/freemapper-render crates/freemapper-omap crates/freemapper-web crates/freemapper-update crates/freemapper-printrules crates/freemapper-rules crates/freemapper-text crates/freemapper-contract | grep '^[-+]pub'`; list removed or changed `pub` items. Expected: only additions (see "What the investigation found"). Write any break you find into the commit message.
- [ ] **Step 2: Change the tag** to `v0.34.0` in every line of `Cargo.toml` that names core, including the `freemapper-contract` and `freemapper-web` lines; run `cargo update -w` and check with `git diff Cargo.lock` that only core crates (and their new transitive dependencies, if any) changed. A new transitive dependency younger than two weeks is listed for the user (ADR 0006), not silently accepted.
- [ ] **Step 3: Build and fix.** `cargo build --workspace --all-targets`; fix every compile error with the smallest change. A changed render or fit behaviour that moves an expected value in a snapshot test is first explained from the core diff, then the snapshot is updated (`tests/snapshots/`) in this commit, with the reason in the message.
- [ ] **Step 4: Gates.** `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `scripts/check.sh sbom --fix` then `scripts/check.sh`; expect exit 0 each. Run `grep -rn "v0.29.1"` again and fix the stale mentions (AGENTS.md section "Working on the code", docs).
- [ ] **Step 5: Commit** `chore(deps): bump freemapper-core to v0.34.0`.

---

## Group B: model, import, export, sync

### Task 2: Model variants, validation, glossary

**Files:**
- Modify: `crates/freemapper-courseplan-model/src/types.rs` (`SpecialObject`: four variants; `id`, `ppen_id`, `courses`, `description`, `description_mut` and every other exhaustive match in the impl), `src/validate.rs` (shape and text rules, `ModelError::BadSpecial`), `src/project_file.rs` (known keys `text`, `size_mm` for specials; skip-when-empty keys as for other kinds), `src/lib.rs`, `docs/glossary.md`, every exhaustive match the compiler lists in `crates/freemapper-courseplan` (`edit.rs`, `ppen_import.rs`, `ppen_export.rs`, `ppen_export/overlay.rs`, `sync/*`, `check/*`, `score/*`, `iof_xml.rs`, `numbers.rs`) and `crates/freemapper-courseplan-cli` (`mcp.rs`, `edit_cmd.rs`, `editor/overlay.rs`, `editor/print_layer.rs`): in this task only the smallest arm that compiles (`unreachable`-free: return `None`, an empty list or skip), the real behaviour comes in later tasks. Tests: `crates/freemapper-courseplan-model/tests/validate.rs`, `tests/project_file.rs`, and a `check` test in `crates/freemapper-courseplan/src/check/testing.rs` style.

**Interfaces:**
- Produces:
  `SpecialObject::Boundary { id: String, ppen_id: Option<u32>, points: Vec<MapPoint>, courses: Vec<String> }`,
  `SpecialObject::Line { …same fields… }`,
  `SpecialObject::WhiteOut { id: String, ppen_id: Option<u32>, polygon: Vec<MapPoint>, courses: Vec<String> }`,
  `SpecialObject::Text { id: String, ppen_id: Option<u32>, map_mm: MapPoint, text: String, size_mm: f64, courses: Vec<String> }`;
  `pub const TEXT_MAX_CHARS: usize = 200;` `pub const TEXT_SIZE_MM: std::ops::RangeInclusive<f64> = 1.0..=50.0;`
  `pub fn check_special_text(text: &str, size_mm: f64) -> Result<(), SpecialTextError>` with
  `pub enum SpecialTextError { Blank, TooLong { max: usize }, ControlCharacter, SizeOutOfRange }` (`thiserror`, English);
  `ModelError::BadSpecial { id: String, reason: String }` (English `Display`);
  `SpecialObject::min_points(&self) -> usize` (boundary 2, line 2, white-out 3, text and the point kinds 1, marked route 2, forbidden route 1, areas 3);
  `SpecialObject::points(&self) -> Vec<&MapPoint>` (all points of any kind, the text corner included) and `SpecialObject::points_mut(&mut self) -> Vec<&mut MapPoint>` (used by Tasks 6 and 8; replaces the private `special_points` of `edit.rs`).

- [ ] **Step 1: Glossary rows** (de/en, the table's style) for the seven terms in Global Constraints with their code identifiers (`Boundary`, `Line`, `WhiteOut`, `Text`, `move_special`, `rotate_special`, `stretch_special`).
- [ ] **Step 2: Write failing tests.** `validate.rs`: `boundary_with_one_point_is_refused`, `line_with_two_points_is_valid`, `white_out_with_two_points_is_refused`, `text_with_empty_text_is_refused`, `text_with_tab_is_refused`, `text_with_newline_is_valid`, `text_over_200_characters_is_refused`, `text_size_zero_and_sixty_are_refused`, `refused_special_names_its_id`. `project_file.rs`: `all_four_kinds_round_trip_through_toml` (assert the TOML contains `kind = "white_out"` and `size_mm = 3.0`), `old_file_without_new_kinds_is_unchanged_on_save`, `text_without_text_key_is_refused`, `unknown_key_next_to_text_is_still_refused`. A `check` test: `new_special_kinds_do_not_change_findings` (an event with the four kinds beside a sprint course gives the same findings as without). `SpecialObject::points` and `min_points` get a unit test per kind. Expect FAIL (compile error).
- [ ] **Step 3: Implement** the variants (serde as the existing ones, `skip_serializing_if = "Vec::is_empty"` for `courses`, `ppen_id` optional), the helpers, the validation, the known keys, and the minimal arms the compiler lists. Replace `edit.rs::special_points` by `SpecialObject::points`.
- [ ] **Step 4: Run** `cargo test --workspace`; expect PASS.
- [ ] **Step 5: Commit** `feat(model): boundary, line, white-out and text special objects`.

### Task 3: Import takes the four kinds over

**Files:**
- Modify: `crates/freemapper-courseplan/src/ppen_import.rs` (`special`: the early `SpecialSkipped` return and the empty final arm; the off-map test gets the new kinds; delete `ImportNote::SpecialSkipped`), `src/text.rs` (note arm and the catalog sample test at around line 2215 and 2258), `i18n/{de,en}/courseplan.ftl` (remove `import-ppen-note-special-skipped`; check `word-import-special` has `boundary`, `line`, `white-out`, `text`, which stay used by `SpecialOffMap` and `SpecialWithoutCourse`), `src/ppen_import/tests.rs`, `tests/ppen_import.rs`, `tests/fixtures/ppen/specials.ppen` (new), `tests/fixtures/README.md`

**Interfaces:**
- Consumes: Task 2 variants. Produces: import ids `BOUNDARY<n>`, `LINE<n>`, `WHITEOUT<n>`, `TEXT<n>` via `new_id`; no new public function.

- [ ] **Step 1: Make the fixture** `tests/fixtures/ppen/specials.ppen` by hand: take `tests/fixtures/ppen/overlapper.ppen` (or the Lincoln Park file) as the base and add, with ids not in use, one boundary, one line (with its `appearance` element as Purple Pen writes it, `line-width 0.35`), one white-out of one ring, one text (two `location` elements for the box, `text` element, `font`), one `registration-mark` and one `temporary-construction` special object. Take the element shapes from the core reader tests (`crates/freemapper-course/tests/read_ppen.rs`, search `boundary`, `white-out`, `text`) and the writer's output (`write_ppen.rs`). Record in `tests/fixtures/README.md`: source (derived from the named file, edited by hand on 2026-12-01), licence of the base, and that Purple Pen 4 has not read it.
- [ ] **Step 2: Write failing tests** in `ppen_import/tests.rs`: `boundary_is_imported_with_its_points`, `line_is_imported`, `white_out_ring_is_imported_as_polygon`, `white_out_with_two_rings_becomes_two_objects`, `text_is_imported_with_corner_text_and_size`, `special_ids_are_unique_per_kind`, `text_outside_the_map_is_left_out_with_the_off_map_note`, `kinds_for_missing_courses_give_the_without_course_note`, and in `tests/ppen_import.rs`: `specials_fixture_imports_four_kinds_and_reports_the_other_two` (asserts two `ImportNote::UnknownElement` containing `registration-mark` and `temporary-construction`, and no `SpecialSkipped`). Expect FAIL.
- [ ] **Step 3: Implement.** Reuse the structure of `special`: the `pp_kind` names stay, the early return goes, `Text` uses its `pt`, the final `match` builds the four objects through `points(..)` and `point(..)`. The `ImportNote` variant is deleted together with its Fluent entry in both languages and its `text.rs` arm and samples.
- [ ] **Step 4: Run** `cargo test -p freemapper-courseplan`; expect PASS.
- [ ] **Step 5: Commit** `feat(import): keep boundary, line, white-out and text special objects`.

### Task 4: Export writes the new kinds; the overlay keeps text and unknown kinds

**Files:**
- Modify: `crates/freemapper-courseplan/src/ppen_export.rs` (`raw_special`; module doc lines 26 to 28; a new `fn drop_unwritable_text`), `src/ppen_export/overlay.rs` (`same_special` arms for the four kinds; the special-object loop near lines 585 to 640 for text; module doc bullet "Special objects"), `src/ppen_export/tests.rs`, `tests/ppen_export.rs`, `tests/ppen_from_purple_pen.rs`, `i18n/{de,en}/courseplan.ftl` (the `ExportNote::SpecialSkipped` reasons used by the new text note; see `text.rs` line 574 for how `why` is localised)

**Interfaces:**
- Consumes: Tasks 2 and 3. Produces: `raw_special` writes `Special::Boundary`, `Special::Line`, `Special::WhiteOut { rings: vec![ring] }`, `Special::Text { pt, text, size_mm, courses }` (`pt` through `raw_point`, as the area kinds do); `fn drop_unwritable_text(event: &mut RawEvent, base: Option<&RawEvent>, project: &Event, notes: &mut Vec<ExportNote>)` run after the overlay and before the core writer: for each `Special::Text` left in `event.specials` it keeps the one equal to the base file's text of the same Purple Pen id, and for any other (new, or changed so that it differs from the base) removes it and puts the base's text of that id back when there is one; each removed or reverted text adds `ExportNote::SpecialSkipped { id, why: "text changed or new; core cannot write it yet" }` with a Fluent id for that reason in both languages.

- [ ] **Step 1: Write failing tests**: unit tests in `ppen_export/tests.rs`: `boundary_is_written`, `line_is_written`, `white_out_is_written_as_one_ring`, `text_without_a_base_file_is_skipped_with_a_note`. Integration in `tests/ppen_export.rs`: `specials_fixture_exports_byte_for_byte` (import, export onto the same file, compare bytes; includes the registration mark and temporary construction elements), `new_boundary_line_white_out_are_written_and_reimport_equal`, `moved_boundary_replaces_the_base_geometry`, `removed_text_is_removed_from_the_file`, `unchanged_text_keeps_its_bytes`, `changed_text_keeps_the_base_text_and_notes_it`, `new_text_is_not_written_and_notes_it`, `changed_line_points_keep_or_reset_the_appearance` (write the observed behaviour of core's patch into the assertion, then record it in the ADR), `unknown_special_kinds_survive_an_edit_of_another_special` (change a boundary, the registration mark and temporary construction elements are still in the output byte for byte), `export_after_text_edit_still_parses_with_read_ppen`. Expect FAIL.
- [ ] **Step 2: Implement** `raw_special` for the four kinds (white-out refuses nothing here: validation guarantees at least 3 points; the writer's own refusals still map to the existing export error), the `same_special` arms (`Boundary`/`Line` points, `WhiteOut` polygon, `Text` corner, text and size), the text handling after the overlay, and the module docs. A text change that the user made and that cannot be written is a note, never an error.
- [ ] **Step 3: Run** `cargo test -p freemapper-courseplan`; expect PASS, including every existing round-trip test.
- [ ] **Step 4: Commit** `feat(export): write boundary, line and white-out; keep text bytes`.

### Task 5: Sync merges the new kinds

**Files:**
- Modify: `crates/freemapper-courseplan/src/sync/fields.rs` (`special_points` arms; `FieldKey::SpecialText(usize)`; `FieldValue::TextBox { text: String, size_cm: i64 }`; fields for each special in `course_fields` or wherever `FieldKey::Special` is filled, lines 193 to 215 and 343 to 350), `src/sync/apply.rs` (`set_id`, `courses_mut`, `set_points`, a `set_text`, arms for `FieldKey::SpecialText`), `src/sync/decide.rs`, `src/sync/view.rs` (exhaustive matches, conflict texts), `src/sync/matching.rs` (kind discriminants need nothing, verify), `i18n/{de,en}/courseplan.ftl`, `tests/ppen_sync.rs`

**Interfaces:**
- Consumes: Tasks 2 to 4. Produces: conflict keys `special/<id>/shape` (existing spelling, read `view.rs`) and `special/<id>/text`; `FieldValue::TextBox` compares text and size as hundredths.

- [ ] **Step 1: Write failing tests**, modelled on the existing special tests in `tests/ppen_sync.rs`: `sync_takes_a_boundary_moved_in_purple_pen`, `sync_keeps_a_boundary_moved_here`, `sync_reports_a_conflict_when_both_moved_a_line`, `sync_adds_a_white_out_drawn_in_purple_pen`, `sync_removes_a_line_deleted_in_purple_pen`, `sync_takes_text_changed_in_purple_pen`, `sync_keeps_text_changed_here_and_leaves_the_file_text` (the note from Task 4 shows up in the result's export notes), `sync_text_conflict_when_changed_on_both_sides_does_not_occur_here` (documents the limit: ours cannot differ from base for text), `sync_moved_start_is_a_shape_change` (a special start moved here only is kept; moved in Purple Pen only is taken). Expect FAIL.
- [ ] **Step 2: Implement** the arms and the new field; `set_points` handles every kind with its point count (a Purple Pen side result with a different count replaces the list; `validate` after apply as today); the conflict texts go in both languages.
- [ ] **Step 3: Run** `cargo test -p freemapper-courseplan --test ppen_sync` and `--lib sync`; expect PASS.
- [ ] **Step 4: Commit** `feat(sync): merge boundary, line, white-out and text`.

---

## Group C: library, CLI, MCP for the new kinds

### Task 6: Edit operations for the new kinds

**Files:**
- Modify: `crates/freemapper-courseplan/src/edit.rs` (`add_special` validates `min_points`, text rules, extent; `special_courses_mut` arms; new `set_special_text`), `src/text.rs` and `i18n/{de,en}/courseplan.ftl` (error texts), `tests/edit.rs`

**Interfaces:**
- Consumes: Task 2. Produces:
  `pub fn set_special_text(event: &mut Event, id: &str, text: Option<String>, size_mm: Option<f64>) -> Result<(), EditError>` (at least one given, only for `SpecialObject::Text`);
  `EditError::NotAText { id: String }`, `EditError::BadSpecialText(SpecialTextError)`, `EditError::TooFewPoints { id: String, needed: usize }`, `EditError::NothingToChange` if not existing yet (reuse an existing variant when one fits; read the enum first); Fluent ids `error-not-a-text`, `error-special-text`, `error-too-few-points`.

- [ ] **Step 1: Write failing tests** in `tests/edit.rs`: `add_boundary_and_line_and_white_out_and_text`, `add_special_refuses_too_few_points_for_each_new_kind`, `add_text_refuses_blank_text_and_bad_size`, `add_text_outside_the_map_is_refused`, `new_kinds_take_a_course_list_and_set_special_courses_works`, `set_special_text_changes_text_and_size`, `set_special_text_on_a_boundary_is_refused`, `set_special_text_with_nothing_is_refused`, `refused_special_edit_leaves_the_event_unchanged`, `remove_special_removes_a_new_kind`. Expect FAIL.
- [ ] **Step 2: Implement** inside the existing `apply` wrapper; extent check on every point (`check_inside`), rounding of the text corner like other points, `size_mm` rounded to 0.01.
- [ ] **Step 3: Run** `cargo test -p freemapper-courseplan --test edit`; expect PASS.
- [ ] **Step 4: Commit** `feat(edit): add boundary, line, white-out and text; set text`.

### Task 7: CLI and MCP for the new kinds

**Files:**
- Modify: `crates/freemapper-courseplan-cli/src/edit_cmd.rs` (`SpecialKind` gains `Boundary`, `Line`, `WhiteOut`, `Text` with `word_id`; `SpecialCmd::Add` gets `--text TEXT` and `--size-mm MM`; new `SpecialCmd::Text`), `src/mcp.rs` (`special_json`, `add_special_op`, tool `set_special_text`, tool list near the count test), `src/mcp/params.rs` (`SpecialKindArg`, `AddSpecial.text`, `AddSpecial.size_mm`, `SetSpecialText`), `src/query_cmd.rs` (list specials shows `text` and `size_mm`), `i18n/{de,en}/courseplan.ftl` (`word-special-boundary`, `word-special-line`, `word-special-white-out`, `word-special-text`, confirmation lines, help texts), `tests/cli.rs`, `tests/mcp.rs`, `tests/mcp_ops.rs`

**Interfaces:**
- Consumes: Task 6. Produces: CLI `special add <PROJECT> --kind boundary|line|white_out|text --id ID (--at X,Y | --points "X,Y;X,Y;…") [--text TEXT] [--size-mm MM] [--courses …]` (a text takes `--at` and a required `--text`, size default 3.0; the other kinds take `--points`, as the existing path kinds do, so read how `--points` is spelled today and keep it); CLI `special text <PROJECT> <ID> [--text TEXT] [--size-mm MM]`; MCP `add_special` with `kind` in `boundary`, `line`, `white_out`, `text` plus `text?: string`, `size_mm?: number`; MCP `set_special_text { project, id, text?, size_mm? }`; `special_json` answers `kind`, and `text` and `size_mm` for a text, `points` for the others; `list specials --json` equals `list_specials`.

- [ ] **Step 1: Write failing tests**: `cli_special_add_boundary`, `cli_special_add_line_needs_two_points`, `cli_special_add_white_out`, `cli_special_add_text_needs_text`, `cli_special_text_changes_text_and_size`, `cli_special_text_on_a_boundary_is_one_error_line`, `cli_list_specials_json_shows_text_and_size`, `mcp_add_special_new_kinds`, `mcp_add_text_without_text_is_an_error_sentence`, `mcp_set_special_text`, `mcp_list_specials_shows_new_kinds`, `mcp_tool_list_and_count_include_set_special_text`, `mcp_errors_for_new_kinds_are_localised`. Expect FAIL.
- [ ] **Step 2: Implement** with the shape of the existing `Add` arm and `add_special_op`; exactly one of `at` and `points` per kind, refusals as one-line errors. Help and tool descriptions go through `unslop` and `humanizer`.
- [ ] **Step 3: Run** `cargo test -p freemapper-courseplan-cli`; expect PASS.
- [ ] **Step 4: Commit** `feat(cli,mcp): new special object kinds and set_special_text`.

---

## Group D: editor and print layer for the new kinds

### Task 8: Overlay data and print layer

**Files:**
- Modify: `crates/freemapper-courseplan-cli/src/editor/overlay.rs` (`special_shape` arms; `OverlaySpecial` gains `text: Option<String>` and `size_mm: Option<f64>`, skipped when `None`; `size_mm` is already multiplied by the factor that `sizes_at` uses), `src/editor/print_layer.rs` (`special()`: the four kinds to core `Special<MapCoord>`; the equivalence test), `src/editor/tests.rs`

**Interfaces:**
- Consumes: Task 2. Produces: overlay JSON kinds `boundary`, `line`, `white_out`, `text`; for a text `{ id, kind: "text", points: [corner], text, size_mm }`. `print_layer::special` maps `Boundary` and `Line` to `Special::Boundary` and `Special::Line` (`id: None`, `path`, `courses`), `WhiteOut` to `Special::WhiteOut { rings: vec![ring] }`, `Text` to `Special::Text { pt, text, size_mm, courses }` with page millimetres.

- [ ] **Step 1: Write failing tests**: `overlay_lists_the_new_kinds_with_their_points`, `overlay_text_carries_text_and_scaled_size`, `overlay_without_new_kinds_is_unchanged`, and in `print_layer.rs` extend `overlay_matches_renderer_overprint_with_bends_crossing_points_and_specials` with a boundary, a line and a text (the renderer's line points equal the overlay's within the existing tolerance; for the text the first glyph position equals the corner) and add `white_out_is_handed_over_and_ignored_by_the_renderer` (the renderer's output equals the output without it, which pins core's M4 note; when core starts to draw it, this test fails and says why). Expect FAIL.
- [ ] **Step 2: Implement** the arms and the hand-over.
- [ ] **Step 3: Run** `cargo test -p freemapper-courseplan-cli`; expect PASS.
- [ ] **Step 4: Commit** `feat(editor): overlay and print layer know the new special kinds`.

### Task 9: Editor draws, lists and selects the new kinds

**Files:**
- Modify: `crates/freemapper-courseplan-cli/web/js/specials.js` (`KINDS`: `boundary` line min 2, `line` line min 2, `white_out` area min 3, `text` point min 1; `CUES`; `addBody(kind, id, points, extra)` adds `text` and `size_mm` for a text), `web/js/main.js` (tool buttons, the text field), `web/js/overlay.js` (drawing: solid lines, white fill with outline, SVG text), `web/js/props.js` (a text panel: text, size, "Apply" calling `set_special_text`), `web/js/tree.js` (list rows), `web/index.html`, `web/app.css`, `i18n/{de,en}/courseplan.ftl` (`editor-tool-boundary`, `editor-tool-line`, `editor-tool-white-out`, `editor-tool-text`, `editor-prop-text`, `editor-prop-text-size`, `editor-status-special-text-changed`), `src/editor/tests.rs`, `tests/e2e/specials.test.mjs` (new)

**Interfaces:**
- Consumes: Tasks 7 and 8. Produces: `addBody` bodies equal to the MCP `add_special` input (`{ kind, id, points }` or `{ kind: "text", id, at, text, size_mm }`); proposed ids `boundary-1`, `line-1`, `white-out-1`, `text-1` through `nextId`.

- [ ] **Step 1: Write failing tests**: Rust in `editor/tests.rs`: `add_special_text_through_the_op_endpoint_is_one_undo_step`, `set_special_text_through_the_op_endpoint`, `refused_text_answers_400_with_localised_text`. Browser in `tests/e2e/specials.test.mjs` (style of `gaps.test.mjs`, copy the Rummelsburger Bucht example, needs `FREEMAPPER_COURSEPLAN_BIN` and `CHROME`): draw a boundary with three clicks and Enter, a white-out with three clicks and a double click, a line, a text with the text field set to `Wasser` and one click; reload; all four are listed and drawn; select the text, change it to `Quelle` in the panel, reload, the new text is there; undo removes the last change; Escape during a drawing cancels. Expect FAIL.
- [ ] **Step 2: Implement** `specials.js` first (pure helpers), then the tools, the panel and the drawing. A white-out is drawn with `fill-opacity` 0.85 and no pointer capture inside the fill other than its outline, so it does not hide other objects from clicks (click targets: outline and cue). Colour is never the only cue (cue letters, ADR 0049).
- [ ] **Step 3: Run** `cargo test -p freemapper-courseplan-cli` and `FREEMAPPER_PRINT=… scripts/e2e.sh`; expect PASS.
- [ ] **Step 4: Commit** `feat(editor): draw and edit boundary, line, white-out and text`.

---

## Group E: move, rotate, stretch in library, CLI, MCP

### Task 10: Library operations

**Files:**
- Create: `crates/freemapper-courseplan/src/transform.rs` (pure geometry: `rotate_point`, `scale_point`, `bbox_centre`; declared in `lib.rs`)
- Modify: `crates/freemapper-courseplan/src/edit.rs` (three operations), `src/text.rs` and `i18n/{de,en}/courseplan.ftl` (error texts), `tests/edit.rs`, `tests/transform.rs` (new)

**Interfaces:**
- Consumes: Task 2 (`SpecialObject::points_mut`, `points`). Produces:
  `pub fn move_special(event: &mut Event, extent: Option<(MapPoint, MapPoint)>, id: &str, dx: f64, dy: f64) -> Result<(), EditError>`;
  `pub fn rotate_special(event: &mut Event, extent: Option<(MapPoint, MapPoint)>, id: &str, degrees: f64, pivot: Option<MapPoint>) -> Result<(), EditError>`;
  `pub fn stretch_special(event: &mut Event, extent: Option<(MapPoint, MapPoint)>, id: &str, fx: f64, fy: f64, pivot: Option<MapPoint>) -> Result<(), EditError>`;
  in `transform.rs`: `pub fn rotate_point(p: MapPoint, pivot: MapPoint, degrees: f64) -> MapPoint` (clockwise on the paper, y down: `x' = px + dx*cos(a) - dy*sin(a)`, `y' = py + dx*sin(a) + dy*cos(a)`, with `a` in radians), `pub fn scale_point(p: MapPoint, pivot: MapPoint, fx: f64, fy: f64) -> MapPoint`, `pub fn bbox_centre(points: &[&MapPoint]) -> Option<MapPoint>`, `pub fn round_mm(v: f64) -> f64` (0.001);
  `EditError::NoExtent { id: String }`, `EditError::BadTransform(TransformError)` with `TransformError { NotFinite, FactorOutOfRange, NoChange, AngleOutOfRange, TextSizeOutOfRange }`, Fluent ids `error-no-extent`, `error-transform` and one text per `TransformError`.

- [ ] **Step 1: Write failing tests** in `tests/transform.rs`: `rotate_90_degrees_clockwise_maps_east_to_south` (about the origin, `(1,0)` gives `(0,1)`), `rotate_360_gives_back_the_point_within_a_micrometre`, `scale_about_a_pivot_keeps_the_pivot`, `bbox_centre_of_a_triangle`, `round_mm_rounds_to_thousandths`. In `tests/edit.rs`: `move_special_moves_every_point_of_each_kind` (one case per kind of the eleven, start and finish and text included), `move_and_move_back_restores_the_coordinates_exactly`, `move_outside_the_map_is_refused_and_leaves_the_event_unchanged`, `move_special_with_nan_is_refused`, `move_special_unknown_id_is_not_found`, `rotate_polygon_about_its_centre_keeps_the_centre`, `rotate_with_pivot_moves_a_single_point`, `rotate_single_point_without_pivot_is_refused_no_extent`, `rotate_text_moves_the_corner_and_keeps_text_and_size`, `rotate_out_of_map_is_refused`, `rotate_by_more_than_360_is_refused`, `stretch_line_about_its_centre_doubles_its_length`, `stretch_x_only_changes_x`, `stretch_by_one_is_refused_no_change`, `stretch_by_zero_or_negative_is_refused`, `stretch_text_scales_the_size_by_the_geometric_mean`, `stretch_text_beyond_the_size_range_is_refused`, `moved_start_keeps_courses_valid_and_keeps_bends`, `special_course_lists_survive_a_transform`. Expect FAIL.
- [ ] **Step 2: Implement** `transform.rs`, then the three operations inside `apply`: find the object, compute all new points from the old ones (never in place until all pass), round with `round_mm`, check every point with `check_inside`, assign. The pivot, when given, is checked against the extent too. Text size: `size_mm * sqrt(fx*fy)` rounded to 0.01, checked against `TEXT_SIZE_MM`.
- [ ] **Step 3: Run** `cargo test -p freemapper-courseplan`; expect PASS.
- [ ] **Step 4: Commit** `feat(edit): move, rotate and stretch special objects`.

### Task 11: Export and sync after a transform; CLI and MCP

**Files:**
- Modify: `crates/freemapper-courseplan-cli/src/edit_cmd.rs` (`SpecialCmd::Move`, `Rotate`, `Stretch`), `src/main.rs` (usage text if the command list is there), `src/mcp.rs` (three tools, tool list), `src/mcp/params.rs` (`MoveSpecial`, `RotateSpecial`, `StretchSpecial`), `i18n/{de,en}/courseplan.ftl`, `tests/cli.rs`, `tests/mcp.rs`, `tests/mcp_ops.rs`, `crates/freemapper-courseplan/tests/ppen_export.rs`, `tests/ppen_sync.rs`

**Interfaces:**
- Consumes: Task 10. Produces: CLI `special move <PROJECT> <ID> --by DX,DY`; `special rotate <PROJECT> <ID> --degrees D [--pivot X,Y]`; `special stretch <PROJECT> <ID> (--factor F | [--factor-x FX] [--factor-y FY]) [--pivot X,Y]` (`--factor` excludes the other two, a missing axis factor is 1; negative numbers need `allow_hyphen_values`; every command takes `--json` with the answer of the MCP tool). MCP `move_special { project, id, dx, dy }`, `rotate_special { project, id, degrees, pivot?: Point }`, `stretch_special { project, id, factor?, factor_x?, factor_y?, pivot?: Point }` (`factor` excludes `factor_x`/`factor_y`); each answers `{ id, points: [{x,y}] }` (and `text`, `size_mm` for a text) so an assistant sees the result. Tool count: current plus 3 (Task 7 already added one).

- [ ] **Step 1: Write failing tests**: CLI `cli_special_move_by`, `cli_special_move_negative_numbers_parse`, `cli_special_rotate_with_and_without_pivot`, `cli_special_rotate_single_point_without_pivot_is_one_error_line`, `cli_special_stretch_factor_and_axes`, `cli_special_stretch_factor_with_axis_is_a_usage_error`, `cli_special_move_outside_the_map_is_refused_and_the_file_is_unchanged`, `cli_special_transform_json_equals_the_mcp_answer`; MCP `mcp_move_rotate_stretch_special`, `mcp_transform_errors_are_localised`, `mcp_tool_list_and_count_include_the_three_transforms`. Library-level round trip in `tests/ppen_export.rs`: `moved_special_is_written_to_the_file_and_moved_back_gives_the_base_bytes`, `rotated_white_out_is_written`, `moved_start_writes_the_new_control_position`. Sync in `tests/ppen_sync.rs`: `sync_takes_a_special_moved_in_purple_pen_after_a_local_rotation_elsewhere` (a rotated object here and a different object moved in Purple Pen both survive). Expect FAIL.
- [ ] **Step 2: Implement** with the shape of `special add` and `add_special_op`; extent comes from `MapIndex::extent` as the other operations get it. Help and tool descriptions through `unslop` and `humanizer`.
- [ ] **Step 3: Run** `cargo test --workspace`; expect PASS.
- [ ] **Step 4: Commit** `feat(cli,mcp): special move, rotate and stretch`.

---

## Group F: editor for move, rotate, stretch

### Task 12: Drag to move; numeric rotate and stretch

**Files:**
- Create: `crates/freemapper-courseplan-cli/web/js/transform.js` (pure helpers, like `bends.js` and `gaps.js`), `tests/e2e/specials-transform.test.mjs`
- Modify: `web/js/main.js` (a `specialDrag` gesture state beside `legDrag` and `numberDrag`, counted in `gestureActive`; panel actions), `web/js/overlay.js` (drag preview: the selected object is drawn translated during the drag), `web/js/props.js` (a "Move, rotate, stretch" section for a selected special object: rotate field and button, stretch fields with lock and button), `web/js/specials.js` (header comment: "No operation moves a special object" is replaced), `web/app.css`, `i18n/{de,en}/courseplan.ftl` (`editor-prop-transform`, `editor-prop-rotate`, `editor-prop-stretch`, `editor-prop-stretch-lock`, `editor-status-special-moved`, `-rotated`, `-stretched`), `src/editor/tests.rs`

**Interfaces:**
- Consumes: Tasks 9 and 11. Produces (`transform.js`, all pure): `moveBody(id, dx, dy)`, `rotateBody(id, degrees, pivot?)`, `stretchBody(id, fx, fy, pivot?)` (the bodies of the three MCP operations, millimetres rounded to 0.001), `dragDelta(startPx, nowPx, scale)` (map millimetres from pixels), `exceedsThreshold(startPx, nowPx)` (3 px), `canRotateWithoutPivot(points)` (false for one point or all points equal; the panel then asks for a pivot or disables the buttons with the reason in the title), `objectCentre(points)` (bounding box centre, the same as `bbox_centre`).

- [ ] **Step 1: Write failing tests**: Rust in `editor/tests.rs`: `move_special_through_the_op_endpoint_is_one_undo_step`, `rotate_special_through_the_op_endpoint`, `stretch_special_through_the_op_endpoint`, `a_refused_transform_answers_400_with_the_localised_text`. Browser in `tests/e2e/specials-transform.test.mjs` (same preconditions as `gaps.test.mjs`): select an out-of-bounds area and drag it by 40 px, release, reload, it moved by the expected map distance (computed from the scale the page reports); a click without movement changes nothing and writes no undo step; Esc during a drag restores; drag a start and see the course leg follow; select a boundary, enter 90 in "Rotate by", press the button, reload, the points rotated; select a single-point object, the rotate button is disabled with the reason; enter a stretch of 2 with the lock on, reload, the object is twice as large; a drag that ends outside the map is refused and the status line shows the localised text; undo reverts each step. Expect FAIL.
- [ ] **Step 2: Implement** `transform.js` first, then the gesture: pointer down on the selected special starts a candidate, the threshold turns it into a drag (pointer capture, preview by translating the SVG group, nothing sent), pointer up sends one `runOp` of `move_special`, Esc and pointer cancel drop the preview. A start or finish is dragged through the same code (they are specials of the overlay's `starts` and `finishes` lists: read how `main.js` selects them in course mode and make the drag work there too). The panel section calls `runOp` with `rotate_special` and `stretch_special` and no pivot. The default for the stretch fields is 1; the lock copies x to y. The header comment of `specials.js` and the text of ADR 0049 are updated in Task 13.
- [ ] **Step 3: Run** `cargo test -p freemapper-courseplan-cli` and `FREEMAPPER_PRINT=… scripts/e2e.sh`; expect PASS.
- [ ] **Step 4: Commit** `feat(editor): move, rotate and stretch special objects`.

---

## Group G: docs, ADR, changelog, counts, gates

### Task 13: Documentation, ADR 0109, changelog, counts, review, merge

**Files:**
- Create: `docs/adr/0109-more-special-objects-and-moving-them.md`
- Modify: `docs/adr/README.md` (index row), `docs/adr/0049-special-objects-in-the-editor.md` (status line: "the no-move decision is replaced by ADR 0109"), `docs/glossary.md` (rows from Task 2, refine), `CHANGELOG.md`, `CHANGELOG.en.md`, `docs/manual/de.md`, `docs/manual/en.md` (special objects: the four kinds in the editor and `special add`; move, rotate, stretch in the editor and `special move|rotate|stretch`; Purple Pen sections: what arrives and what stays, text edits that are not written, white-out not whitening the preview, the S3b kinds still reported), `AGENTS.md` (limits list: text edits not written to `.ppen`, white-out not drawn in print; CLI table rows `special`, MCP table rows for `add_special` and the four new tools, tool count), `README.md` and `README.en.md` (only if the status paragraph or feature list names special objects), `docs/superpowers/plans/2026-11-30-purple-pen-parity-roadmap.md` (special object items: done parts and S3b remainder), `docs/superpowers/specs/2026-11-30-m1-lossless-roundtrip-design.md` (slice table: S3 split into S3a done and S3b open, with the core needs found here), `tests/fixtures/README.md`, `docs/tests.json`, README badges via `bash scripts/badges.sh` when the count changes them

- [ ] **Step 1: Write the ADR.** Context: Purple Pen has more special kinds than the model; the import dropped four; ADR 0049 ruled out a move. Decision: the four variants and their rules (text corner, 200 characters, size range, minimum points), import ids and notes, export and overlay including the text limit and the line appearance finding of Task 4, sync field, no check rule and why, transform operations (frame, units, pivot, rounding, extent check, text handling, controls excluded), the surfaces, the editor interaction with the reason for numeric rotate and stretch, the pin bump and what it changed (nothing, or what Task 1 found). Consequences: round trip keeps the four kinds; a text change is not written until core can; white-out does not whiten in preview and print until core M4; an older program refuses a file with a new kind; moving a start leaves number placements as they are. Mark each statement *(user)* or *(Claude's call)*: the scope sentence "move, rotate, stretch of every special object" is *(user, spec)*, the rest *(Claude's call)*. Source: this plan. Run `unslop` and `humanizer` over ADR, changelog and manual text.
- [ ] **Step 2: Update** manual (German and English equal), AGENTS.md, both changelogs, roadmap, spec table, glossary.
- [ ] **Step 3: Counts and badges.** `scripts/check.sh tests --fix` (updates `docs/tests.json`), `bash scripts/badges.sh`.
- [ ] **Step 4: Run the gates**: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `scripts/check.sh`, `scripts/check.sh doc coverage msrv complexity hack architecture`, `scripts/check.sh sbom`, `scripts/check.sh tests budget`; expect exit 0 each. Run `FREEMAPPER_PRINT=… scripts/e2e.sh`.
- [ ] **Step 5: Commit** `docs: ADR 0109 and manual for special objects, move, rotate and stretch`.
- [ ] **Step 6: Final review** of the branch by a fresh reviewer (`superpowers:requesting-code-review`) with the Review Focus list; fix findings; merge `main` into the branch first if it moved and rerun the gates; then merge `--no-ff` to `main`, `cargo clean` in the worktree and the main checkout, remove the worktree, check both READMEs for currency, push `main` to `origin` and `github` (project rules).

## Self-review

- **Spec coverage.** S3 asks for boundary and white-out (Tasks 2 to 9), registration mark, optional crossing point and construction (S3b by decision *(Claude's call)*, kept as notes and bytes: Tasks 3 and 4), move, rotate, stretch of every special object with the removal of the "no move" rule (Tasks 10 to 13), automation parity of library, CLI, MCP and editor with the same operation and `--json` (Tasks 7, 11, 12), import, export, sync, `check` (decided: no rule, tested), both languages, ADR, changelog pair, manual (Tasks 7, 13). The first step of S3 "read what v0.30 to v0.34 carry" is Task 1.
- **Deviations from the spec text.** `Line` and `Text` are in S3a although the spec's non-goals list text under M3 ("text/image/rectangle/ellipse special objects (M3)"): the user's instruction for S3a names them, so this plan follows that and the spec's non-goal line is corrected in Task 13 (spec table edit). Rectangle and ellipse stay out (M3). Controls are not rotated or stretched here.
- **Type consistency.** `SpecialObject::points` and `points_mut` (Task 2) are the inputs of Tasks 10 and 12's `objectCentre` counterpart; `TEXT_SIZE_MM` and `check_special_text` (Task 2) are used in Tasks 6 and 10; `set_special_text` (Task 6) is the operation of Tasks 7 and 9; the transform signatures of Task 10 match the MCP parameter lists of Task 11 and the JS bodies of Task 12.
- **Open points for the builder.** Whether core's patch keeps a base line appearance for a changed line (Task 4 finds out); the exact spelling of conflict keys (follow `view.rs`); the real tool count (read the count test); whether the hand-made fixture reads in Purple Pen 4 (unchecked; the author is asked for a real file, no blocker).
