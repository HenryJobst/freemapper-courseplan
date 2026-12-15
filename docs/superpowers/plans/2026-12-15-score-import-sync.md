# Score courses back from the `.ppen` (import and sync) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans. Steps use checkbox syntax.

**Goal:** `import` and `sync` read score courses from a `.ppen`, so `sync` no longer overwrites a Purple Pen edit of a score course without a word (gap `gap-import-skipped-courses`, ADR 0118).

**Architecture:** The sync builds its three views with `import_ppen_as`, so a score course the importer returns flows into matching and fields. Only what a `.ppen` holds is merged: the chain of stops (start, controls in order, finish) and the course-level fields every course has. Time limit, penalty and links stay in the project (ADR 0118). Points are not merged: the code carries the value (ADR 0060).

**Tech Stack:** Rust, `freemapper_course::Course` (`CourseKind::Score`, `Stop::points`), crates `freemapper-courseplan` (`ppen_import.rs`, `sync/fields.rs`, `sync/apply.rs`).

**Spec:** `docs/superpowers/specs/2026-12-15-m2-seamless-suite-design.md`, ADR 0118.

## Global Constraints

- Strict TDD: a red commit before the green one. Glossary and ADR (0120) in the same branch. Texts in both Fluent files. Bilingual changelog.
- The value of a control is the one its code carries; an imported `points` that differs is not taken and gets a note.
- A score course never takes a length override or a first control number (existing rule); the import leaves both at default.

## Review Focus

- A score course deleted in Purple Pen against an unchanged project: the course goes, without touching other courses.
- A score course whose control is deleted in Purple Pen while the project keeps it in a link: the link goes with the control.
- `points` edited in Purple Pen: no change in the project, a note says so.
- A score course in the file with a name that an individual course holds: renamed like any import clash.
- Sync twice in a row without edits: no conflict, no change (the score course round-trips).

## Task 1: Import reads a score course

**Files:** Modify `crates/freemapper-courseplan/src/ppen_import.rs`, `i18n/{en,de}/courseplan.ftl`, `src/text.rs`; test in `ppen_import/tests.rs`.

**Interfaces:** Produces `ImportNote::ScoreDetailsAssumed { course: String }` (time limit set to 45 min, no penalty, no links) and `ImportNote::ScorePointsIgnored { course: String, control: String }`.

- [ ] Red test `a_score_course_is_imported_with_its_controls`: a `.ppen` from the export of a project with a score course imports to `CourseKind::Score` with the same controls and values, and the note `ScoreDetailsAssumed`.
- [ ] Red test `points_that_differ_from_the_code_are_ignored`: control `32` with `points` 7 imports with value 2 and the note `ScorePointsIgnored`.
- [ ] Implement: replace `skip(.., "score course")` in `course()` by a branch building `CourseKind::Score` from the stops (controls only, in order; start and finish validated like an individual course), with the course-level data of `course_data`. Run the tests, commit red, then green.

## Task 2: Sync sees score courses

**Files:** Modify `sync/fields.rs` (`course_fields`), `sync/apply.rs` (`set_stops`, `add_course`); tests in `sync/tests.rs`.

**Interfaces:** Consumes Task 1. `course_fields` emits `CourseField::Stops` for a score course too; no leg or number fields.

- [ ] Red test `a_score_course_edit_in_purple_pen_reaches_the_project`: a control removed from the score course in the file leaves the project's score course without it and without its link; time limit and penalty stay.
- [ ] Red test `a_score_course_added_in_purple_pen_is_taken_over` and `..._deleted_in_purple_pen_is_removed`.
- [ ] Red test `sync_twice_leaves_a_score_course_alone`.
- [ ] Implement: remove the `return` for non-individual kinds in `course_fields` for `Score` (emit the stops chain only); in `apply` handle `CourseKind::Score` when setting stops (keep the value by code, drop links whose control left) and when adding a course.

## Task 3: Documentation and release notes

- [ ] ADR 0120 (decision: what is merged, what stays; assumed time limit 45 min), glossary row if a term is new, `KNOWN_GAPS` loses `gap-import-skipped-courses` score part (keep team and relay), ADR 0117/0118 text, manual, `AGENTS.md`, both READMEs, both changelogs. Run `unslop` and `humanizer` on the text.
- [ ] Gates: fmt, clippy, `cargo test --workspace`, `scripts/check.sh` (+ `tests --fix`, `sbom --fix`), `bash scripts/badges.sh`. Final review by a fresh reviewer, merge `--no-ff`, push both remotes.
