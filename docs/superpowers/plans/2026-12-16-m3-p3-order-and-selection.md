# M3 P3: layer order of special objects and multi-select in the editor Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans. Steps use checkbox (`- [ ]`) syntax.

**Goal:** The person (and an assistant) can say which special object lies on top of which (`special order ID --front|--back|--to N`, MCP `order_special`), the order survives the Purple Pen round trip and `sync`, and the editor selects several special objects with shift-click, moves or deletes the selection as one undo step, and has "bring to front" and "send to back" buttons (roadmap item F).

**Architecture:** The order is the list order of `Event.specials`, back to front, as Purple Pen's file holds its `special-object` elements. No new field: `Special.order` of the design is not needed, because every writer, the overlay and `.ppen` import already keep list order. A new library function reorders the list; a field `special/order` in the sync field model carries a reorder through `sync`; two editor-only operations move and delete a selection in one write.

**Tech Stack:** Rust 2024, `freemapper-courseplan` (edit, sync), `freemapper-courseplan-cli` (CLI, MCP, editor server and `web/js`).

**Spec:** `docs/superpowers/specs/2026-12-16-m3-special-objects-design.md` (part P3).

## What the investigation found

- `Event.specials: Vec<SpecialObject>` is plain list order. Start and finish are entries of the same list (Purple Pen holds them as controls). The project file writes the list as it is; `FORMAT_VERSION` 1 needs no step for order.
- Import (`ppen_import.rs`): the specials are pushed in file order after the starts and finishes. Export (`ppen_export.rs` `to_raw_in`, `overlay::origins`) walks `event.specials` in list order, and the overlay for a linked file keeps that order and only swaps in the base file's values (`overlay.rs`, special loop). So the list order already reaches the `.ppen`; nothing tests it.
- The editor overlay (`editor/overlay.rs` `specials_of`, `all_specials`) lists the specials in list order and `overlay.js` `draw` draws `overlay.specials` in that order, so a later entry lies on top. Start and finish are drawn from their own lists.
- Sync (`sync/fields.rs`): a special object is a field `Special(id)` with its points and courses; no field holds position in the list, so a reorder in the project or in Purple Pen is invisible to `sync` and a merge keeps the project's order whatever Purple Pen did. A new special that Purple Pen added is appended (`apply.rs` `add_special`).
- The editor holds one selection (`state.selection`); drag, delete and the properties panel read it. Every operation goes through `POST api/op/{tool}` (`run_op`) and is recorded as one undo step when the file changed (ADR 0043); a tool called there may change many objects in one write.
- Not in the code and not checked: how Purple Pen 4.0 orders special objects it draws. The file order is the only order the file format can express, so the project carries that and says so as unverified.

## Decisions *(Claude's call, ADR 0130)*

- Order is the list order of `Event.specials`, no `Special.order` integer. Old files load and save unchanged.
- The layer of a special object is its 1-based position among the objects that have a layer, back to front: every special object except start and finish (they are no layer objects in Purple Pen). `--to N` takes that position; `--front` is the last, `--back` the first. Start and finish are refused by `order_special`.
- Answer of `order_special`: `{ "ok": true, "id", "position", "count" }`.
- `sync`: one field `special/order` over the special objects that exist on base, ours and theirs, as the list of their identities. Changed on one side: that side wins. Changed on both sides differently: one conflict. Added and removed objects are not part of it (they have their own outcomes), so adding an object never conflicts with a reorder.
- Editor selection: shift-click adds or removes a special object (start and finish included) from the selection; a plain click selects one as before. Controls are not multi-selected: a control move asks about shared courses and splits (`move_control`), which does not batch cleanly and was not asked for in the design. Move (drag of any selected member) and Delete act on the whole selection through two editor-only operations, `move_specials` and `remove_specials`, so one undo step each. They are no MCP tools and no CLI commands (as `score_apply_draft`, ADR 0069); the single-object tools stay the interface of assistants.
- A selection that is more than one object shows its own properties block (count, "bring to front", "send to back", delete); the single-object panels stay for one.

## Global Constraints

- Strict TDD: every test is written, run and seen to fail before its code.
- Fluent texts in `en` and `de` in the same commit (curly braces are syntax); glossary rows and ADR 0130 first; bilingual manual and both changelogs under Unreleased; both READMEs; parity tests green (`parity_tests.rs`; AGENTS.md tables in step; tool count 77).
- `FORMAT_VERSION` stays 1; a file saved before and after this change is byte-identical unless the order was changed.
- `--json` of `special order` equals the MCP answer of `order_special`.

## Review Focus

- `order_special` leaves start and finish where they stand in the list (they keep their slots) and moves only layered objects; `--to` outside 1..=count is refused and nothing changes.
- Old files and files from `import` keep their order; export then import returns the same order; a reorder in the project reaches the linked `.ppen` (the overlay path), and a reorder alone is a change `export` writes.
- `sync` of an untouched event reports no difference; a reorder on one side arrives; both sides different is one conflict `special/order`; a special added in Purple Pen next to a reorder in the project merges without a conflict.
- Moving or deleting a selection is all or nothing: one object off the map or in use (a start of a course) refuses the whole batch and the file stays as it was.
- The page: shift-click, drag of the selection, Delete, the two buttons, Esc clears; every action one undo step; a plain click still selects one object; the tree and the findings panel keep working with one selected.

## Task 1: library, order and batch edits

**Files:** `crates/freemapper-courseplan/src/edit.rs`, `src/text.rs`, `i18n/{en,de}/courseplan.ftl` (error texts), `crates/freemapper-courseplan/tests/edit.rs`.

**Interfaces:**
- Produces: `pub enum SpecialOrder { Front, Back, To(usize) }` and `pub struct OrderAnswer { pub position: usize, pub count: usize }`; `pub fn order_special(event: &mut Event, id: &str, order: SpecialOrder) -> Result<OrderAnswer, EditError>`. `To(n)` is the 1-based layer position; the layered objects are rewritten into the slots the layered objects held, so start, finish keep their list slots.
- Produces: `EditError::NoLayer(String)` (start or finish), `EditError::OrderOutOfRange { to: usize, count: usize }`.
- Produces: `pub fn move_specials(event: &mut Event, extent: Option<(MapPoint, MapPoint)>, ids: &[String], dx: f64, dy: f64) -> Result<(), EditError>` and `pub fn remove_specials(event: &mut Event, ids: &[String]) -> Result<(), EditError>`: all or nothing (work on a copy, assign on success); an empty list or a repeated id is `EditError::BadSelection`.

- [ ] **Step 1: tests (red).** `order_front_moves_to_the_end_of_the_layers` (specials `[S1 start, A, B, F1 finish, C]`, `order A front` gives `[S1, B, F1, C, A]`... the layered slots are 2, 3? no: slots hold A, B, C; after front A the layered order is B, C, A, so the list is `[S1, B, C, F1, A]`); `order_back_moves_to_the_start_of_the_layers`; `order_to_places_at_the_position` (`To(2)` of three layered objects); `order_to_zero_and_too_large_are_refused_and_change_nothing`; `order_of_a_start_or_finish_is_refused`; `order_unknown_id_is_not_found`; `order_answers_position_and_count`; `move_specials_moves_all_and_is_all_or_nothing` (one id moves off the map: the event is unchanged); `move_specials_with_start_and_a_boundary`; `remove_specials_removes_all_and_refuses_a_used_start` (nothing removed); `selection_with_repeated_id_or_empty_is_refused`.
- [ ] **Step 2: run, expect FAIL** (`cargo test -p freemapper-courseplan --test edit order_ move_specials remove_specials`, one filter per call).
- [ ] **Step 3: implement** the functions and error texts (`edit-error-no-layer`, `edit-error-order-out-of-range`, `edit-error-bad-selection`) in both languages.
- [ ] **Step 4: PASS**, plus `cargo test -p freemapper-courseplan text::tests::catalogs_have_no_problems`.
- [ ] **Step 5: commit** `feat(edit): layer order of special objects and batch edits of a selection`.

## Deviations found while building

- The core patch writer keeps the base file's element order, so a reorder did not reach a linked file. `ppen_export/order.rs` moves the `special-object` elements into the project's order after the patch (no core change).
- The tool count is 77, not 76 (the plan counted from the P2 text).

## Task 2: the order through the Purple Pen file

**Files:** `crates/freemapper-courseplan/tests/ppen_export.rs`, `tests/ppen_import.rs` (tests first); code only if a test finds a break: `ppen_export.rs`, `ppen_export/overlay.rs`.

- [ ] **Step 1: tests (red or green; each is run and its result noted).** `import_keeps_the_file_order_of_special_objects` (a fixture with three specials, ids in file order); `export_writes_specials_in_list_order` (fresh file, read back with core: element order equals list order); `reorder_reaches_the_linked_file` (import, `order_special`, `export` onto the linked file, read back: the order changed, objects equal otherwise); `export_import_round_trip_keeps_order`; `a_reorder_alone_counts_as_a_change_to_write` (export of a changed order is not "nothing to do"); an unchanged order leaves the patched file byte for byte as before.
- [ ] **Step 2: run.** A test that fails because of a real break (the patch writer sorts by id, the overlay pairs by position) is the red run for Step 3; a test that passes pins existing behaviour and is committed as it is.
- [ ] **Step 3: fix what failed**, smallest change. If the core writer fixes the order in a way courseplan cannot change, stop and report (the core must not change in this plan).
- [ ] **Step 4: PASS** (`cargo test -p freemapper-courseplan --test ppen_export`, `--test ppen_import`). **Step 5: commit** `test(ppen): the order of special objects survives import and export`, or `fix(ppen): ...` when code changed.

## Task 3: sync

**Files:** `crates/freemapper-courseplan/src/sync/fields.rs`, `decide.rs`, `apply.rs`, `crates/freemapper-courseplan/tests/ppen_sync.rs`, `text.rs` and both `.ftl` only when a conflict needs a word.

**Interfaces:**
- Produces: `FieldKey::SpecialOrder`, valued `FieldValue::Stops(Vec<usize>)`: the identities (`special_offset + index`, as stop identities are) of the special objects, start and finish excluded, that exist on base, ours and theirs, in the list order of the side; the field exists only with two or more such objects. Conflict key `special/order`.
- Changes: `classify` computes the common identities once from the matching and adds the field to the three maps; `apply` reorders the project's matching special objects into the slots they hold, in the order of the taken side.

- [ ] **Step 1: tests (red).** `fields`: `order_field_lists_common_specials_only`; `order_field_absent_for_one_special`. `ppen_sync.rs`: `a_reorder_in_purple_pen_arrives_in_the_project`; `a_reorder_in_the_project_survives_a_sync_that_changes_something_else`; `reorder_on_both_sides_differently_is_one_conflict_special_order`; `reorder_in_the_project_and_a_new_special_in_purple_pen_merge_without_a_conflict`; `sync_dry_run_after_import_reports_no_difference`.
- [ ] **Step 2: FAIL. Step 3: implement. Step 4: PASS** (`cargo test -p freemapper-courseplan --test ppen_sync`, `sync::`). **Step 5: commit** `feat(sync): merge the layer order of special objects`.

## Task 4: CLI and MCP

**Files:** `crates/freemapper-courseplan-cli/src/edit_cmd.rs` (`SpecialCmd::Order`), `mcp.rs`, `mcp/params.rs` (`OrderSpecial`), `parity_tests.rs`, `tests/json.rs`, `tests/mcp.rs`, `tests/mcp_ops.rs`, `tests/edit.rs`, both `.ftl` (`cli-help-special-order`, `cli-arg-special-order-*`, `cli-edit-special-ordered`, `mcp-tool-order-special`, `editor-op-order-special`), `AGENTS.md`.

**Interfaces:**
- Produces: `special order PROJECT ID (--front | --back | --to N) [--json]`, exactly one of the three (`ArgGroup`, usage error exit 2 otherwise).
- Produces: MCP `order_special { id, front?, back?, to? }`, one of the three; answer `{ ok, id, position, count }`, equal to the CLI `--json`.
- Changes: `EDITOR_TOOLS` gains `order_special`.

- [ ] **Step 1: tests (red).** `special_order_json_equals_the_mcp_tool` (all three forms); `special_order_without_a_choice_is_a_usage_error`; `special_order_to_out_of_range_exits_1_and_keeps_the_file`; `special_order_of_a_start_exits_1`; `mcp_order_special_rejects_two_choices`; the parity registry (`CLI_FOR_TOOL` row `order_special` to `special order`; the AGENTS.md tables fail until they name the command and the tool; tool count 76 to 77).
- [ ] **Step 2: FAIL. Step 3: implement. Step 4: PASS** (`cargo test -p freemapper-courseplan-cli --bin freemapper-courseplan`, `--test json`, `--test mcp`, `--test mcp_ops`). **Step 5: commit** `feat(cli): special order and the MCP tool order_special`.

## Task 5: editor server, overlay order and the two selection operations

**Files:** `crates/freemapper-courseplan-cli/src/mcp.rs` (`EDITOR_ONLY` gains `move_specials`, `remove_specials`; params `MoveSpecials`, `RemoveSpecials`; the dispatch), `mcp/params.rs`, `editor/tests.rs`, `parity_tests.rs` (the editor-only names), both `.ftl` (`editor-op-move-specials`, `editor-op-remove-specials`, `editor-op-order-special`).

- [ ] **Step 1: tests (red).** `overlay_lists_specials_in_list_order_and_follows_a_reorder` (the overlay JSON before and after `order_special` through the op route); `order_special_through_the_op_endpoint_is_one_undo_step` (undo restores the order); `move_specials_through_the_op_endpoint_is_one_undo_step` (two objects move, one undo puts both back); `move_specials_off_the_map_is_refused_and_writes_nothing`; `remove_specials_through_the_op_endpoint_is_one_undo_step`; `move_specials_is_no_mcp_tool` (not in `tool_names()`); the parity tests for editor-only names.
- [ ] **Step 2: FAIL. Step 3: implement.** `move_specials_op` and `remove_specials_op` call the library batch functions inside `self.edit`, answer `{ ids }`. **Step 4: PASS** (`cargo test -p freemapper-courseplan-cli --bin freemapper-courseplan editor`). **Step 5: commit** `feat(editor): operations that move and delete a selection in one step`.

## Task 6: editor page

**Files:** `crates/freemapper-courseplan-cli/web/js/main.js`, `overlay.js`, `props.js`, `selection.js` (new, pure helpers), `keys.js`, `web/index.html`, `web/app.css`, both `.ftl` (`editor-prop-selection-count`, `editor-prop-bring-front`, `editor-prop-send-back`, `editor-prop-delete-selection`, `editor-status-selection-*`, `editor-status-order-*`, the shortcut row), `crates/freemapper-courseplan-cli/src/editor/tests.rs` (static page tests), `tests/e2e/selection.test.mjs`.

**Interfaces (JS):**
- `selection.js`: `toggle(ids, id) -> ids` (add or remove), `isMulti(ids) -> bool`, `shiftBody(ids, dx, dy) -> { ids, dx, dy }`, `reorderBody(id, "front"|"back") -> { id, front: true }`.
- A selection of several objects is `state.selection = { kind: "special", id (the last picked), ids: [...] }`, so the tree and the single-object panels keep working with `id`.

- [ ] **Step 1: tests (red).** Static tests in `editor/tests.rs` as the existing page tests do: `page_has_shift_click_selection` (main.js passes `evt.shiftKey` to `selectDrawn`, which toggles), `page_runs_selection_ops` (`move_specials`, `remove_specials`, `order_special` appear as `runOp` names, which the parity test also reads), `overlay_marks_every_selected_special` (overlay.js `isSelected` takes the multi list), `index_and_css_have_the_buttons`, `every_new_text_key_exists_in_both_languages`. The e2e test `selection.test.mjs` (Node, not in CI, ADR 0105): shift-click two specials, drag one, both moved, one undo; Delete removes both, one undo; front and back buttons change the drawn order (`data-id` order of `.special` nodes).
- [ ] **Step 2: run, FAIL** (`cargo test -p freemapper-courseplan-cli --bin freemapper-courseplan editor::tests::page_`).
- [ ] **Step 3: implement.** `selectDrawn(target, at, shift)`: with shift and a special node, `toggle`; without shift `state.multi = []`. `specialPress` also accepts a press on any member of `state.multi`; `dropSpecial` sends `move_specials` when `state.multi.length > 1`, else `move_special` as before; `requestDelete` sends `remove_specials` for a multi selection; `Escape` clears the multi selection; buttons "Bring to front" and "Send to back" in the properties of one special object run `order_special` (one operation). With a multi selection they are disabled and the panel says why (`editor-prop-order-one`): ordering a group needs a rule for the relative order of its members, which the design does not ask for *(Claude's call)*.
- [ ] **Step 4: PASS**; run the e2e test by hand if `FREEMAPPER_PRINT` and Node are at hand, else list it as unverified. **Step 5: commit** `feat(editor): select several special objects and change their order`.

## Task 7: documents, ADR, gates

**Files:** `docs/adr/0130-layer-order-and-selection-of-special-objects.md`, ADR index, `docs/glossary.md` (rows `Ebene` / layer position, `Auswahl` / selection), manual `docs/manual/de.md` and `en.md`, `AGENTS.md` (limits, command table, tool table, editor paragraph), `CHANGELOG.md`, `CHANGELOG.en.md`, `README.md`, `README.en.md`, `docs/tests.json`, `docs/sbom.cdx.json`, badges.

- [ ] Glossary rows and ADR 0130 first (committed before Task 1 code), then the manual and changelog entries with Task 6.
- [ ] Run the `unslop` and `humanizer` rules over every user-facing text.
- [ ] `cargo test --workspace --no-fail-fast`; `cargo fmt --all`; `cargo clippy --workspace --all-targets -- -D warnings`; `git add -A`; `scripts/check.sh tests --fix`; `scripts/check.sh sbom --fix`; `bash scripts/badges.sh`; `scripts/check.sh`. Rerun the workspace tests after any later edit.
- [ ] Final review. No merge, push or release in this plan's run.
