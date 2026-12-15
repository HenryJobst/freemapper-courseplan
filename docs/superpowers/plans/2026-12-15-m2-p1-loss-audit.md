# M2 P1: H1 decision and loss audit: implementation plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Record H1 as an ADR and prove with a test which fields of core's `CourseEvent` survive the way from the project to the `.ppen`, and name an owner for each gap.

**Architecture:** A test helper compares two core `RawEvent`s field by field and returns the names of the fields that differ. Fixture events go through `import_ppen` and `export_ppen`, and the re-read event is compared with the original. A project with a score course goes the same way. The gaps found are asserted exactly, so a new loss or a closed gap fails a test. The ADR holds the table with owners.

**Tech Stack:** Rust 2024, `freemapper_course::{RawEvent, read_ppen}` (core v0.42.0), the existing fixtures under `tests/fixtures/ppen/`.

**Spec:** `docs/superpowers/specs/2026-12-15-m2-seamless-suite-design.md` (part P1).

## Global Constraints

- Strict TDD: a red commit with failing tests only, then the green commit *(project rule)*.
- Source and ADRs in English; `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `scripts/check.sh` (+ `tests --fix`) pass before each merge.
- A new ADR gets its row in `docs/adr/README.md`; new tests move `docs/tests.json` (`scripts/check.sh tests --fix`).
- Print's command line and exit codes stay as they are *(agreed with freemapper-print)*.
- Work in `.worktrees/m2-p1` on branch `feat/m2-p1`; `--no-ff` merge; `cargo clean` after.

## Review Focus

- A fixture with a number position that moves by about 2 µm on export must not count as a loss (compare with a tolerance of 0.001 mm).
- An event with no courses or no specials must compare equal and give an empty list, not a panic.
- Courses compared by name, not by position, because export may reorder.
- The audit must name a field once per course, not once per leg.

---

### Task 1: Event diff helper and the audit over the fixtures

**Files:**
- Create: `crates/freemapper-courseplan/tests/common/event_diff.rs` (add `mod event_diff;` where `tests/common` is declared)
- Create: `crates/freemapper-courseplan/tests/suite_loss_audit.rs`

**Interfaces:**
- Produces: `fn diff_events(a: &RawEvent, b: &RawEvent) -> Vec<String>`; each entry is `"<scope>.<field>"` such as `"course Short.first_control_number"` or `"special S1.kind"`; empty means equal within 0.001 mm.

- [ ] **Step 1: Write the failing tests** in `suite_loss_audit.rs`:
  - `an_event_equals_itself`: `diff_events(&e, &e)` is empty for `read_ppen` of `sampleevent8.ppen`.
  - `a_changed_field_is_named`: change `first_control_number` of one course; the list is exactly `["course <name>.first_control_number"]`.
  - `a_moved_control_beyond_tolerance_is_named`: move a control by 0.01 mm; named. By 0.0001 mm; not named.
  - `fixtures_survive_import_and_export`: for each of `sampleevent8`, `specials`, `course-data`, `s3b-all`, `s3b-kinds`, `lincoln-park`, `overlapper`: `read_ppen(bytes)` against `read_ppen(export(import(bytes)))`, and `diff_events` is empty. Use the same map and import/export calls as `tests/ppen_export.rs` does for its byte-for-byte tests.
- [ ] **Step 2: Run** `cargo test -p freemapper-courseplan --test suite_loss_audit`. Expected: compile error, `diff_events` missing.
- [ ] **Step 3: Commit the red state** (`test(audit): …`).
- [ ] **Step 4: Implement `diff_events`** in `event_diff.rs`: match controls by id, courses by name, specials by id; compare every field of `Control`, `Course`, `Leg`, `Stop`, `Special` with a tolerance of 0.001 mm on coordinates; one entry per differing course field, a missing or extra object as `"course X"`/`"control N"`/`"special ID"` (`missing`/`extra` suffix). Run the tests; if a fixture differs, decide per entry: a true loss becomes a courseplan fix in this task only when it is under 20 lines, else it goes into the expected-gap list of Task 2.
- [ ] **Step 5: Gates, commit** (`test(audit): …`).

### Task 2: Gaps that the audit knows, asserted exactly

**Files:**
- Modify: `crates/freemapper-courseplan/tests/suite_loss_audit.rs`

**Interfaces:**
- Consumes: `diff_events` from Task 1.

- [ ] **Step 1: Write the failing tests:**
  - `a_score_course_is_skipped_by_the_ppen_export_and_named`: a project with an individual and a score course (build it as `tests/ppen_export.rs` does for its skipped-course test); after export and `read_ppen`, `diff_events(original_event_of_project, reread)` equals exactly `["course <score name> missing"]`, and the export result names that course in its skipped list.
  - `team_and_relay_courses_are_skipped_the_same_way`: same with a team course and a relay course, if the model can hold one (`freemapper-courseplan-model` `CourseKind`); one entry each.
  - `the_known_gap_list_is_the_adr_table`: reads `docs/adr/0117-*.md` and asserts that every `| gap-<id> |` row of its gap table has an expected entry in a constant `KNOWN_GAPS: [&str; N]` of the test file, and the other way round, so the ADR and the test cannot drift.
- [ ] **Step 2: Run, expect failures** (ADR missing, helper for a project event missing); **commit red**.
- [ ] **Step 3: Implement** the project-to-event helper in the test file (courseplan's own exporter, then `read_ppen`); create the ADR in Task 3 before the third test can pass.
- [ ] **Step 4: Gates, commit green** after Task 3.

### Task 3: ADR 0117 with the owner table

**Files:**
- Create: `docs/adr/0117-h1-core-course-event-is-the-contract.md`
- Modify: `docs/adr/README.md`, `CHANGELOG.md`, `CHANGELOG.en.md` (Unreleased, "Dokumentiert"/"Documented": one line), `docs/glossary.md` only if a new term appears.

**Interfaces:**
- Produces: the gap table with rows `| gap-<id> | field or form | owner | state |` where `owner` is `courseplan`, `core` or `print` and `<id>` matches an entry of `KNOWN_GAPS`.

- [ ] **Step 1: Write the ADR** *(agreed with freemapper-print)*: context (the two models and the `.ppen` carrier), decision (core's `CourseEvent` is the shared model; no new crate; print reads no courseplan file; contracts stay `.ppen`, IOF XML, `freemapper.toml`), consequences, and two tables: (1) the courseplan-side gaps from the audit, each with owner; (2) what print does with each field, from print's AGENTS.md: first control number in the description box (not counted from it), `flag_part` (not drawn), score (not printed), forks (chosen variants only). Mark the order of print wishes as open (user).
- [ ] **Step 2: Run `humanizer` and `unslop` on the ADR text and the changelog lines**, then `bash scripts/check.sh` and `scripts/check.sh tests --fix`.
- [ ] **Step 3: Run the full gates** (`cargo fmt`, clippy with `-D warnings` and `-D clippy::cognitive_complexity`, `cargo test --workspace`) and commit green for Task 2 and Task 3 together.
- [ ] **Step 4: Final review subagent** over the branch; merge `--no-ff` into `main`; push to `origin` and `github` after checking both READMEs (no change expected: no user-visible function); `cargo clean`; remove the worktree.

## Self-review

Spec part P1 is covered: ADR (Task 3), the audit over every `CourseEvent` field (Tasks 1 and 2), owner table (Task 3). P2 to P6 are separate plans, written when P1 is merged and the audit has shown what is lost. The user's order of print wishes stays open and is recorded as such.
