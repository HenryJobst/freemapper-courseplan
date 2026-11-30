# M1 slice S1: column F text and descriptions on start and finish — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The model holds the free text of description column F and the description of start and finish; `.ppen`
import, export and sync keep both; library, CLI, MCP and editor read and change them with the same operation.

**Architecture:** Two optional data items on existing types. `ControlDescription` gets `f_text`; the special objects
`Start` and `Finish` get `description: ControlDescription`. Import fills them (the two "not kept" notes go away),
export writes them (`Description.column_f_text`; a `PControl.description` for start and finish), sync merges
`f_text` as its own field. The edit operation, CLI switch, MCP parameter and editor input call one library function.

**Tech Stack:** Rust 2024, `freemapper-course` (core v0.29.1) `Description { columns, standard, column_f_text }`,
Fluent catalogs, the editor's plain JS in `crates/freemapper-courseplan-cli/web/js`.

**Spec:** `docs/superpowers/specs/2026-11-30-m1-lossless-roundtrip-design.md` (slice S1).

## Global Constraints

- Source, identifiers and comments English; program texts in `i18n/de` and `i18n/en` in the same commit (ADR 0022).
- A new domain term gets its row in `docs/glossary.md` first or with its code.
- `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` pass; `scripts/check.sh`
  gates pass (test count `docs/tests.json` via `scripts/check.sh tests --fix`).
- Texts longer than a short phrase (changelog, manual, ADR) go through the `unslop` and `humanizer` skills.
- ADR number for this slice: 0106. Changelog entries in `CHANGELOG.md` and `CHANGELOG.en.md` under Unreleased.
- Conventional Commits in English; work in `.worktrees/ppen-gaps-text` on branch `feat/ppen-gaps-text`; no force-push.
- The `.ppen` is the interface to Purple Pen 4: a symbol stays in its column; a text is written as the writer of
  core does it, no extra normalisation.

## Review Focus

- Column F text with `|` and non-ASCII (`5x5|3`, `2×3 m`, `Gebäude – Ecke`) survives import, project file, export.
- A control with F text and no F symbol, and a control with a F symbol and F text, both survive.
- An empty string is not stored: `--f-text ""` clears the text.
- Text longer than 200 characters or with control characters (newline, tab) is refused with a one-sentence error.
- A crossing point takes no F text (it has one symbol); export drops it with a note, edit refuses it.
- A `.ppen` start or finish description with all columns empty imports as no description (no empty table in TOML).
- Sync: F text changed only in Purple Pen, only here, and on both sides (conflict) each end as the three-way rule says.
- An old project file without the new keys opens unchanged and saves without them.

---

### Task 1: Bring the branch up to date and finish the half-done column F text

**Files:**
- Modify: `crates/freemapper-courseplan-model/src/types.rs` (`ControlDescription`), `crates/freemapper-courseplan/src/ppen_import.rs`, `ppen_import/tests.rs`, `src/ppen_export.rs`, `src/text.rs`, `i18n/{de,en}/courseplan.ftl`, `tests/ppen_import.rs`, `tests/ppen_export.rs`

**Interfaces:**
- Produces: `ControlDescription.f_text: Option<String>` (serde `default`, skipped when `None`).

- [ ] **Step 1: Merge main**: in the worktree run `git merge main` (brings the print integration, ADRs 0104 and 0105); resolve nothing by hand unless it conflicts, then `cargo build --workspace`.
- [ ] **Step 2: Fix the two literals** in `ppen_import/tests.rs` (`ControlDescription { c, … h }` at the two assertions) by adding `f_text: None`; run `cargo test -p freemapper-courseplan ppen_import` and expect PASS.
- [ ] **Step 3: Add the tests of the Review Focus rows 1, 2 and 5** in `ppen_import/tests.rs` and `tests/ppen_export.rs`:
  `column_f_text_with_pipe_and_umlaut_is_kept` (import `<description box="F">Gebäude|3</description>` gives `f_text == Some("Gebäude|3")`), `column_f_text_alone_survives_export` (control with only `f_text` exports a `<description box="F">…` and re-imports equal), `crossing_point_f_text_is_left_out_with_a_note` (new `ExportNote::CrossingPointText { control }` with Fluent id `export-ppen-note-crossing-point-text` in both languages and a sample argument in the catalog check test in `text.rs`).
- [ ] **Step 4: Run** `cargo test -p freemapper-courseplan` : the first two PASS with the existing code, the third FAILS until the note exists; implement `ExportNote::CrossingPointText` in `ppen_export.rs::description` (push when `c.kind == CrossingPoint && f_text.is_some()`), rerun, expect PASS.
- [ ] **Step 5: Check the format policy**: `grep -rn FORMAT_VERSION crates/freemapper-courseplan-model/src` and the ADR that introduced it; if earlier optional fields did not bump it, do not bump it. Add a model test `old_file_without_f_text_round_trips` (parse a TOML without the key, save, no `f_text` in the output).
- [ ] **Step 6: Commit** `feat(model): keep the text of description column F` (include the removed `ColumnFText` note, catalogs de/en).

### Task 2: Edit operation, CLI and MCP for the F text

**Files:**
- Modify: `crates/freemapper-courseplan/src/edit.rs` (`describe_control`, `check_symbols`, new `EditError::BadColumnText`), `crates/freemapper-courseplan-cli/src/edit_cmd.rs`, `src/mcp.rs`, `src/mcp/params.rs` (`DescribeControl`), `i18n/{de,en}/courseplan.ftl`, `tests/edit.rs`, `crates/freemapper-courseplan-cli/tests/{cli,mcp,mcp_ops}.rs`

**Interfaces:**
- Consumes: Task 1 `ControlDescription.f_text`.
- Produces: `pub fn describe_control(event: &mut Event, code: &ControlCode, description: ControlDescription) -> Result<(), EditError>` now validates `f_text`; CLI `control describe <PROJECT> <CODE> [--f-text TEXT | --clear-f-text]`; MCP `describe_control` parameter `f_text: Option<String>` (empty string clears); JSON answers of `list controls --json` and `list_controls` carry `"f_text"` when set.

- [ ] **Step 1: Write failing tests** in `tests/edit.rs`: `f_text_is_stored_and_trimmed`, `f_text_longer_than_200_is_refused`, `f_text_with_newline_is_refused`, `f_text_on_a_crossing_point_is_refused`, `empty_f_text_clears` (assertions: `Ok`/`Err(EditError::BadColumnText { .. })`, stored value `Some("5x5|3")` after input `" 5x5|3 "`, `None` after `""`).
- [ ] **Step 2: Run** `cargo test -p freemapper-courseplan --test edit f_text` ; expect FAIL (variant missing).
- [ ] **Step 3: Implement** the validation in `describe_control` (trim; empty becomes `None`; at most 200 chars; no `char::is_control`; refuse for `ControlKind::CrossingPoint`); `Display` stays English; Fluent id `error-column-text` in both catalogs for the CLI and MCP message.
- [ ] **Step 4: Write failing CLI and MCP tests**: `cli_control_describe_f_text` (run `control describe p.toml 31 --f-text "5x5|3"`, then `list controls --json` shows it), `mcp_describe_control_f_text` and one for `--clear-f-text`/empty string; expect FAIL.
- [ ] **Step 5: Implement** the switches (`--f-text`, `--clear-f-text`, conflicting with each other) in `edit_cmd.rs` beside the column switches, the `f_text` field in `DescribeControl`, and add the text to the "described" confirmation line (`cli-edit-control-described`) as `F-Text …` in de and `F text …` in en. Run `cargo test -p freemapper-courseplan-cli`; expect PASS.
- [ ] **Step 6: Commit** `feat(cli,mcp): set the text of column F`.

### Task 3: Sync merges the F text as its own field

**Files:**
- Modify: `crates/freemapper-courseplan/src/sync/fields.rs` (`ControlField::ColumnText`, `control_fields`), `src/sync/apply.rs` (the `(ControlField::…, FieldValue::Column)` arm near line 840), `tests/ppen_sync.rs`

**Interfaces:**
- Consumes: Task 1 field. Produces: `ControlField::ColumnText` (new variant, merged like a column, value `FieldValue::Column(Option<String>)`).

- [ ] **Step 1: Write failing tests** in `tests/ppen_sync.rs`, modelled on the test at line 443 (`description.f` of control 32): `sync_takes_f_text_changed_in_purple_pen`, `sync_keeps_f_text_changed_here`, `sync_reports_a_conflict_when_both_changed_f_text`, `sync_f_text_does_not_touch_f_symbol`. Expect FAIL (field not compared: the change is lost or no conflict shown).
- [ ] **Step 2: Implement** the variant, insert `key(ControlField::ColumnText) -> FieldValue::Column(d.f_text.clone())` in `control_fields`, and the apply arm `(ControlField::ColumnText, Some(FieldValue::Column(text))) => c.description.f_text.clone_from(text)`; check `decide.rs` and `view.rs` for exhaustive matches on `ControlField` (compiler lists them) and give the conflict text a Fluent id `sync-field-column-text` in both catalogs.
- [ ] **Step 3: Run** `cargo test -p freemapper-courseplan --test ppen_sync`; expect PASS.
- [ ] **Step 4: Commit** `feat(sync): merge the text of column F`.

### Task 4: Editor input for the F text

**Files:**
- Modify: `crates/freemapper-courseplan-cli/web/js/describe.js` (`panel`, `section`), `web/js/main.js` (actions), `src/editor/api.rs` (describe endpoint takes `f_text`), `src/editor/tests.rs`, `i18n/{de,en}/courseplan.ftl`, `tests/e2e/` (one browser test, ADR 0105)

**Interfaces:**
- Consumes: Task 2 `describe_control`. Produces: endpoint body field `f_text` (string or null), a text input labelled by Fluent id `editor-description-f-text` under the column F section.

- [ ] **Step 1: Write failing Rust test** in `editor/tests.rs`: posting the describe endpoint with `f_text: "5x5|3"` stores it and the next state answer lists it; posting a text over 200 characters answers HTTP 400 with the Fluent message.
- [ ] **Step 2: Implement** the endpoint field (passes through the same `describe_control`) and the input in `describe.js`: shown for normal controls only, saves on blur and on Enter, one undo step, Escape restores.
- [ ] **Step 3: Add the e2e test** `tests/e2e/description-f-text.spec` in the existing style: select a control, type `5x5|3`, reload the page, the value is there; run `FREEMAPPER_PRINT=… scripts/e2e.sh` locally.
- [ ] **Step 4: Run** `cargo test -p freemapper-courseplan-cli`; expect PASS. **Commit** `feat(editor): input for the text of column F`.

### Task 5: Descriptions on start and finish in the model, import and export

**Files:**
- Modify: `crates/freemapper-courseplan-model/src/types.rs` (`SpecialObject::Start`, `Finish`), `crates/freemapper-courseplan/src/ppen_import.rs` (around lines 334 to 345), `src/ppen_export.rs` (the `Start`/`Finish` arm near line 569), `src/text.rs`, catalogs, `src/edit.rs` (every `SpecialObject::Start { … }` pattern), `tests/ppen_import.rs`, `tests/ppen_export.rs`

**Interfaces:**
- Produces: `SpecialObject::Start { id, ppen_id, map_mm, description: ControlDescription }` and the same for `Finish` (serde `default`, skipped when equal to `Default`); `SpecialObject::description(&self) -> Option<&ControlDescription>` (`Some` for start and finish, `None` otherwise).

- [ ] **Step 1: Write failing tests**: import test `start_description_is_kept` (a `.ppen` start with `<description box="D" iof-2004-ref="…"/>` gives `description.d == Some(..)`), `empty_start_description_is_no_description`, export test `start_and_finish_descriptions_round_trip` (export then import equals), `ppen_note_for_start_description_is_gone` (no `StartFinishDescription` note remains). Expect FAIL (compile error: field missing).
- [ ] **Step 2: Implement**: add the field; in the import map the start and finish `Description` through the existing `Builder::description` into `description`; delete `ImportNote::StartFinishDescription` with its Fluent entries and catalog sample; in the export give `PControl.description` from `description(...)` generalised to take `&ControlDescription` and `ControlKind::Control` (so the column rules of a normal control apply, **checked against Purple Pen 4**: if Purple Pen shows only some columns for a start, restrict to those and note the rest like crossing points do).
- [ ] **Step 3: Fix all constructors and patterns** the compiler lists (`edit.rs`, tests, `init.rs`, the sync view); run `cargo test --workspace`; expect PASS.
- [ ] **Step 4: Commit** `feat(model): descriptions on start and finish`.

### Task 6: Start and finish descriptions: sync, edit, CLI, MCP, editor

**Files:**
- Modify: `crates/freemapper-courseplan/src/sync/fields.rs` (a field per column of a special start or finish: `SpecialField::Column(char)` and `SpecialField::ColumnText`, as for controls), `src/sync/apply.rs`, `src/edit.rs` (`describe_special(event, id, description)`), `edit_cmd.rs` (`special describe <PROJECT> <ID> [--c … --h, --f-text, --clear]`), `mcp.rs` (tool `describe_special`), `web/js/describe.js` (the panel for a selected start or finish), tests for each surface

**Interfaces:**
- Consumes: Task 2 validation (shared `validate_description`), Task 3 pattern.
- Produces: `pub fn describe_special(event: &mut Event, id: &str, description: ControlDescription) -> Result<(), EditError>` refusing ids that are not a start or finish (`EditError::NoDescription { id }`); CLI `special describe`; MCP `describe_special`.

- [ ] **Step 1: Write failing tests** for each surface (one library test `describe_special_refuses_a_marked_route`, one CLI, one MCP, one sync `sync_keeps_start_description_changed_here`, one editor endpoint test). Expect FAIL.
- [ ] **Step 2: Implement** library function first (extract the symbol check of `describe_control` into `fn check_description(old: &ControlDescription, new: &ControlDescription, kind: ControlKind) -> Result<(), EditError>`), then CLI, MCP, sync fields, editor panel; each with Fluent texts in de and en.
- [ ] **Step 3: Run** `cargo test --workspace`; expect PASS. **Commit** `feat: describe start and finish in every surface`.

### Task 7: Docs, ADR, changelog and the gates

**Files:**
- Modify: `docs/glossary.md` (rows "column F text", "start description"), `docs/adr/0106-text-of-column-f-and-descriptions-of-start-and-finish.md` (new) and `docs/adr/README.md`, `CHANGELOG.md`, `CHANGELOG.en.md`, `docs/manual/{de,en}.md` (sections "Control descriptions" and "Exchanging with Purple Pen": remove "column F text" and "descriptions on start and finish" from the lists of what does not arrive), `AGENTS.md` (CLI table, MCP table, "What does not arrive" lines), `README.md`/`README.en.md` (only if the status paragraph lists these as missing), `docs/superpowers/plans/2026-11-30-purple-pen-parity-roadmap.md` (A1, A2 done; H7 done, print branch merged), `docs/tests.json`

- [ ] **Step 1: Write the ADR** (context: Purple Pen holds both, model dropped them; decision: `f_text` and per-special descriptions, validation rules, sync field; consequence: the notes disappear) and the glossary rows; run `unslop` and `humanizer` over the ADR, changelog and manual text.
- [ ] **Step 2: Update** manual, AGENTS.md, changelogs (both languages equal), roadmap statuses.
- [ ] **Step 3: Run the gates**: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `scripts/check.sh`, `scripts/check.sh tests --fix`; expect all exit 0.
- [ ] **Step 4: Commit** `docs: ADR 0106 and manual for column F text and start/finish descriptions`.
- [ ] **Step 5: Final review** of the branch by a fresh reviewer (`superpowers:requesting-code-review`); then merge `--no-ff` to `main`, `cargo clean` in worktree and main checkout, remove the worktree, push `main` to `origin` and `github` after the README check (project rules).

## Self-review

- Spec coverage: S1 of the design (column F text, descriptions on start and finish) is Tasks 1 to 6; the design's
  "round trip with no loss" is shown by the export and import tests of Tasks 1 and 5 and the sync tests of 3 and 6;
  automation parity by Tasks 2 and 6 (CLI, MCP) and 4 and 6 (editor).
- Open point: start and finish columns in Purple Pen 4 (Task 5, step 2) must be checked against a real file; the
  builder asks the author for a `.ppen` with a described start if the fixtures hold none.
