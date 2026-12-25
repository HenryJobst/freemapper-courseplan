# M4 step 2b: write and edit forks (library, CLI, MCP) Implementation Plan

> **For agentic workers:** use superpowers:subagent-driven-development or executing-plans; steps use checkboxes.

**Goal:** A forked course is written to `.ppen` (new file and linked file) and can be created and changed from CLI and MCP.

**Architecture:** The project keeps the graph (`CourseKind::Forked`, ADR 0138). Export builds a core `VariationCourse` (`from_graph` for a new file; `with_graph` on the linked file's own course so legs, gaps and stop data stay) and hands it to `write_ppen_variations` / `write_ppen_patch_variations` (core v0.55.0, ADR 0066 in core). Edit operations are pure functions in the model/library that change nodes and splits and are validated by core's `from_graph` before they are saved.

**Spec:** `docs/superpowers/specs/2026-12-24-m4-step2-edit-forks-design.md`

## Global Constraints

Rules of CLAUDE.md apply: TDD, glossary, ADR (next free 0139), Fluent texts in de and en, bilingual changelog and manual, parity tests (`parity_tests.rs`) and AGENTS.md tables kept in step, German terms per project memory. Never write a file unless core accepted the graph; a refused change leaves the project file as it was. Shapes core refuses as `Unverified` must be refused with its reason.

## Review Focus

- Export onto the linked file keeps legs, circle gaps and stop data of the fork course (round trip with `tests/fixtures/ppen/variations.ppen`: export without edits changes nothing).
- `sync` after an edit: the course is written from the project, Purple Pen-side edits to a forked course stay a conflict or are kept as in ADR 0138 (decide and record).
- Removing a control that a fork node uses; renaming a code; renumbering with a forked course present (`control renumber` refuses like for score courses unless handled).
- `print`/IOF export still leave forked courses out with a note.

### Task 1: Pin core v0.55.0 and write forked courses
- Modify `Cargo.toml` (all freemapper-core tags to v0.55.0), `cargo update -w`; fix compile (`AssignedIds.variation_courses`).
- `ppen_export.rs`: collect `CourseKind::Forked` courses and call `write_ppen_variations` (new file) / `write_ppen_patch_variations` (linked file; base course read with `read_ppen_with_variations`, matched by name, `with_graph`). Remove the "left out with a note" behaviour for these; keep it for the IOF and print paths.
- Tests (first): `tests/ppen_forks.rs`: import `variations.ppen`, export onto a copy of it unchanged -> course-control XML unchanged and re-import equal; export to a new file -> re-import has the same codes (`CourseKind::Forked` `variations` count equal).
- Update `sync` so a Forked course of the project is written (view.rs/sync.rs/apply.rs): decide conflict handling, record in ADR 0139.

### Task 2: Edit operations (library)
- New module `fork_edit.rs` in `freemapper-courseplan`: `fork_add(project, course, after: usize, branches: Vec<Vec<ControlCode>>) -> Result<..>`, `loop_add(project, course, after, body: Vec<ControlCode>)`, `branch_set(project, course, split: usize, branch: usize, controls)`, `split_remove(project, course, split)`, and conversion of an Individual course to Forked by the first fork_add and back to Individual when the last split is removed. `after` counts stops from 1 as in `course exchange`. Each builds nodes/splits, validates with core `VariationCourse::from_graph`, and maps `VariationError` to a `ModelError`/library error with Fluent text (de, en).
- Tests (first) cover: fork in an individual course gives 2^k variation count as expected, loop, set branch, remove split gives individual course back, refusal of Unverified shapes, unknown control, `after` out of range.

### Task 3: CLI and MCP
- CLI `course fork add NAME --after N --branch 31,32 --branch 33 [--json]`, `course fork set NAME --split S --branch B --controls ..`, `course fork remove NAME --split S`, `course loop add NAME --after N --body 31,32`; MCP `add_fork`, `add_loop`, `set_branch`, `remove_split` with the same answers (`--json` equals tool). Parity tests, AGENTS.md tables, manual de/en, README feature line, `list_courses` gets documented `variations`/`splits` fields.
- CLI tests in `crates/freemapper-courseplan-cli/tests/forks.rs`.

### Task 4: Docs and gates
- ADR 0139 (writing and editing forks), glossary rows if new terms, changelogs de/en, AGENTS.md "not built yet" paragraph updated, tests.json, sbom, badges, `scripts/check.sh`.
