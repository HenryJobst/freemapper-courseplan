# M4 step 1: forks and loops, read and round trip: implementation plan

> **For agentic workers:** use superpowers:subagent-driven-development or superpowers:executing-plans. Steps use checkboxes.

**Goal:** a `.ppen` with forks and loops is imported, stored, exported and synced without loss, and listed with its variations.

**Architecture:** core (own repo) makes the variation graph public and writes it; the model gets `CourseKind::Forked`; the library maps it in import, export, sync.

**Tech Stack:** Rust 2024, freemapper-core (`freemapper-course`), serde/TOML.

**Spec:** `docs/superpowers/specs/2026-12-24-m4-forks-loops-design.md`

## Global Constraints

- Core change is additive, own branch and worktree in `../freemapper-core`, own release; courseplan pins the new tag.
- Glossary rows before code; ADR 0138 for the graph model; bilingual changelogs; Fluent texts in de and en.
- Strict TDD; fixtures with source, date, licence in `tests/fixtures/README.md`.

## Review Focus

- A `.ppen` whose course core refuses (`VariationError::Unverified`) stays skipped with the reason, nothing lost on export.
- Export onto an existing `.ppen` leaves the fork and loop elements of courses the project does not hold untouched.
- A fork course edited in Purple Pen (member added) arrives through `sync` without a conflict on unchanged members.
- Variation count above `MAX_VARIATIONS_LISTED` lists a prefix and says so.
- Old project files without `Forked` courses load unchanged.

---

### Task 1: Core, patch keeps variations (spike)

**Files:** Test: `../freemapper-core/crates/freemapper-course/tests/patch_ppen.rs`

- [ ] Write test `patch_keeps_fork_and_loop_courses_untouched`: patch a fixture with a fork course and a loop course while changing another course; assert the bytes of the fork course's `<course-control>` elements are unchanged. Run; if it passes, no core fix is needed here.
- [ ] If it fails, fix `ppen/write/patch.rs` minimally; run the core test suite.

### Task 2: Core, public graph and writer

**Files:** Modify `crates/freemapper-course/src/variation/mod.rs`, `ppen/write.rs`; Test `tests/variation_graph.rs`.

**Interfaces:**
- Produces: `pub struct VariationNode { cc: i64, control_id: i64, stop: Stop, next: Option<usize>, split: Option<usize> }`, `pub struct VariationSplit { kind: SplitKind, end: usize, members: Vec<usize> }`, `pub enum SplitKind { Fork, Loop }`, `VariationCourse::nodes(&self) -> &[VariationNode]`, `::splits(&self) -> &[VariationSplit]`, `VariationCourse::from_graph(meta, nodes, splits) -> Result<VariationCourse, VariationError>` (runs the walk checks), `write_ppen` writes a `VariationCourse` as `<course-control variation=...>` elements.

- [ ] Test: read each Purple Pen sample, rebuild with `from_graph(nodes(), splits())`, assert equal and `codes()` equal.
- [ ] Test: write then read back, assert equal graph.
- [ ] Implement the accessors, constructor and writer; run core gates; changelog pair; release core v0.54.0 on the own judgment of the rules of that repo.

### Task 3: Model, `CourseKind::Forked`

**Files:** Modify `crates/freemapper-courseplan-model/src/types.rs`, `validate.rs`, `project_file.rs`; docs `glossary.md`, `docs/adr/0138-*.md`.

- [ ] Glossary rows: fork, loop, variation, variation code, join.
- [ ] Test (`tests/forked.rs`): a Forked course round-trips through the project TOML; a graph with a missing join fails `validate` with a message naming the course-control.
- [ ] Implement `CourseKind::Forked { nodes: Vec<ForkNode>, splits: Vec<ForkSplit> }`, TOML shape, validation through core's `from_graph`. Old files load unchanged (test).

### Task 4: Library, import and export

**Files:** Modify `ppen_import.rs` (line ~324, stop skipping), `ppen_export.rs`; Tests `tests/ppen_forks.rs`, fixtures from core samples.

- [ ] Test: importing a fork fixture yields a Forked course with the right variation count; a refused shape is skipped with the `VariationError` text (Fluent de, en).
- [ ] Test: export then read gives an equal graph; export onto the original file is byte-stable for untouched courses.
- [ ] Implement; bump the core pin.

### Task 5: Library, sync

**Files:** Modify `sync/view.rs`, `sync/fields.rs`, `sync/decide.rs`, `sync/apply.rs`; Test `tests/ppen_sync.rs`.

- [ ] Test: no change gives "agree"; a member added in the file arrives as one change; a member changed on both sides is one conflict with a field key per course-control.
- [ ] Implement field keys `course/<name>/node/<cc>/…`.

### Task 6: Surface, list, info, editor, print

**Files:** Modify CLI `list`/`info`, MCP `list_courses`, editor course list, `print.rs`; Tests in `parity_tests.rs` and the CLI tests.

- [ ] Test: `list courses --json` shows `kind: forked`, `variations` count and `first_codes`; MCP gives the same.
- [ ] Test: `print` hands a Forked course to freemapper-print as the exported `.ppen`; with print older than 0.18.0 it warns (ADR 0124 mechanism).
- [ ] Implement; editor shows the course read-only with the variation count.

### Task 7: Docs and release

- [ ] Manual de/en, AGENTS.md limits text, both changelogs, README status; `unslop`/`humanizer`; gates; merge, release v0.35.0.
