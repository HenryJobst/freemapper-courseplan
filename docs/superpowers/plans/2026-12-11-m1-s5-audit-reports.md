# M1 S5: Event Audit Checks and Four Reports Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** `check` finds what Purple Pen's Event Audit finds, and courseplan has Purple Pen's four reports (course summary, control cross-reference, leg lengths, control and leg load) in library, CLI, MCP and editor.

**Architecture:** The audit checks are ordinary rule keys of the existing check engine, switched on in `rules/wkb-2026.toml` with a Purple Pen source. The reports are pure library functions in a new `report` module; MCP tools turn them into JSON, the CLI prints the same JSON as tables (as `list` does), and the editor shows them in a dialog.

**Tech Stack:** Rust 2024 workspace, Fluent (`i18n/{de,en}`), plain JS editor in `crates/freemapper-courseplan-cli/web/js`.

**Spec:** `docs/superpowers/specs/2026-11-30-m1-lossless-roundtrip-design.md` (S5, "Audit equivalents", "Reports"); `docs/superpowers/plans/2026-11-30-purple-pen-parity-roadmap.md` (D1, D2, "Event audit checks").

## Global Constraints

- Every operation exists in library, CLI, MCP and editor with the same `--json` answer.
- Every new program text exists in `de` and `en` in the same commit; English is the reference. German says "Bundesland", never "Land" for a state.
- Longer program texts, manual, changelog and ADR text go through the `unslop` and `humanizer` skills (read both SKILL.md files and apply them).
- Courses with `hide_from_reports` are left out of reports (not out of `check`).
- A new term gets a row in `docs/glossary.md` before or with its code.
- Gates: `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo clippy --workspace --all-targets -- -D clippy::cognitive_complexity`, `cargo test --workspace`, `scripts/check.sh` (`tests --fix` after adding tests), `bash scripts/badges.sh`.
- Never `git stash`. Conventional Commits in English.
- No new dependency.

## Review Focus

- A butterfly course visits the central control several times, never twice in a row: no repeated-control finding.
- A project with no descriptions at all: one empty-box hint per used control, none for crossing points, start, finish or unused controls; `check` still exits 0.
- A course that cannot be built (names a missing control): reports leave its lengths empty and still list the other courses; no panic.
- A score course in the reports: listed in summary, cross-reference and control load, never given a length or legs.
- An empty project (no courses, no controls): every report returns empty rows and exit 0; the editor shows an empty table.

---

### Task 1: Audit checks

**Files:**
- Create: `crates/freemapper-courseplan/src/check/audit.rs`, `crates/freemapper-courseplan/src/check/audit/tests.rs`
- Modify: `crates/freemapper-courseplan/src/check/mod.rs` (`CHECKS`), `crates/freemapper-courseplan/src/rules.rs` (`SCHEMA`), `rules/wkb-2026.toml`, `rules/README.md`, `rules/README.en.md`, both `courseplan.ftl`
- Create: `docs/adr/0112-event-audit-checks.md` (and its `docs/adr/README.md` row)
- Modify: `CHANGELOG.md`, `CHANGELOG.en.md` ("Unveröffentlicht"/"Unreleased"), `docs/manual/de.md`, `docs/manual/en.md` (checks section)

**Interfaces:**
- Consumes: `CheckContext`, `RuleRun::finding`, `Location`, `Check::at`.
- Produces: seven rule keys. Nothing else is used by later tasks.

Rules (source `{ doc = "PPA", section = "Event Audit" }`, `[sources.PPA]` title "Purple Pen, Event Audit", url `https://purple-pen.org`; no discipline, map kind or print scale filter):

| rule id | key | severity | fires when | location |
|---|---|---|---|---|
| `wkb2026.audit.repeated_control` | `repeated_control` | warning | an individual course visits the same code twice in a row | `Leg` |
| `wkb2026.audit.score_repeated_control` | `score_repeated_control` | warning | a score course lists a code more than once (one finding per course, naming the codes) | `Course` |
| `wkb2026.audit.reversed_leg` | `reversed_leg` | hint | one course runs control a→b and another course b→a (once per pair, naming both courses; controls only, not start or finish) | `Controls` [a, b] sorted |
| `wkb2026.audit.unused_control` | `unused_control` | hint | a control or crossing point is on no course of any kind | `Control` |
| `wkb2026.audit.empty_box` | `empty_description` | hint | a control (not a crossing point) on at least one course has column D empty, or column E empty while D is 10.1 or 10.2 or G is 11.15 (message names the column) | `Control` |
| `wkb2026.audit.missing_climb` | `missing_climb` | hint | an individual course has no `climb_m` | `Course` |
| `wkb2026.audit.closeness` | `audit_closeness` | hint | two controls (not crossing points) with the same non-empty column D are at most 100.5 m apart on the ground (`values = { metres = 100.5 }`, map mm × map scale / 1000) | `Controls` |

Check the exact form of the symbol ids against the description symbol table in the code before using `10.1`, `10.2`, `11.15`. `score_repeated_control` has the `score_` prefix, so the engine gives it no individual courses: read `ctx.score_courses`. `unused_control` reads every `CourseKind` of `ctx.event.courses`, so a control used only by a relay or team course is not unused.

ADR 0112 *(Claude's call)* records: closeness only for the same column D (all pairs within 100 m would flood a sprint, and WKB's distance rules stay); severities as above; Purple Pen's "load unset while others are set" and "missing punch pattern" are not taken (no punch patterns in the model yet; load is optional course data).

- [ ] **Step 1: Write the failing tests** in `check/audit/tests.rs`, using the builders of `check/testing.rs`: `repeated_control_fires_for_consecutive_visits_only` (31,31 fires with `Place::Leg`; 31,32,31 is silent), `score_course_repeating_a_code_is_reported`, `reversed_leg_across_two_courses_is_one_finding` (A: 31→32, B: 32→31, C: 32→31 gives exactly one, codes [31, 32]), `reversed_leg_within_one_course_is_left_to_opposing_legs`, `unused_control_is_reported_and_relay_use_counts`, `empty_box_names_column_d_or_e` (empty D; D=10.2 with empty E; G=11.15 with empty E; crossing point silent), `missing_climb_is_a_hint`, `closeness_needs_same_column_d` (100 m same D fires, 100 m different D silent, 101 m silent), `accepted_audit_finding_stays_accepted` (accept `reversed_leg` with controls [32, 31]).
- [ ] **Step 2:** `cargo test -p freemapper-courseplan audit` fails.
- [ ] **Step 3:** Implement, add the schema entries, profile rules and texts.
- [ ] **Step 4:** `cargo test --workspace`. Existing tests and expected outputs that now see audit findings are updated only where the new finding is correct for that fixture; run `check` on `examples/*` and name the new findings in the report.
- [ ] **Step 5:** ADR, manual, changelogs; all gates; commit `feat(check): Purple Pen event audit checks (ADR 0112)`.

### Task 2: Report library

**Files:**
- Create: `crates/freemapper-courseplan/src/report.rs`, `crates/freemapper-courseplan/src/report/tests.rs`
- Modify: `crates/freemapper-courseplan/src/lib.rs` (`pub mod report;`), `docs/glossary.md` (course summary, control cross-reference, leg length report, control and leg load)

**Interfaces:**
- Consumes: `course::course_legs`, `course::control_numbers`, `course::course_length_m`, `course::course_reported_length_m`.
- Produces:

```rust
pub struct CourseRow { pub name: String, pub score: bool, pub controls: usize, pub length_m: Option<f64>, pub climb_m: Option<f64>, pub load: Option<u32>, pub classes: Vec<String> }
pub struct CrossReference { pub courses: Vec<String>, pub rows: Vec<CrossRow> }
pub struct CrossRow { pub code: String, pub visits: Vec<Vec<u32>> /* per course: printed numbers; score course: [0] when listed; empty when not visited */ }
pub struct CourseLegRows { pub course: String, pub legs: Vec<LegRow>, pub min_m: Option<f64>, pub max_m: Option<f64>, pub mean_m: Option<f64> }
pub struct LegRow { pub from: String, pub to: String, pub length_m: f64 }
pub struct LoadReport { pub controls: Vec<ControlLoad>, pub legs: Vec<LegLoad> }
pub struct ControlLoad { pub code: String, pub courses: Vec<String>, pub load: u32, pub courses_without_load: usize }
pub struct LegLoad { pub from: String, pub to: String, pub courses: Vec<String>, pub load: u32, pub courses_without_load: usize }

pub fn course_summary(event: &Event, map_scale: u32) -> Vec<CourseRow>;
pub fn cross_reference(event: &Event) -> CrossReference;
pub fn leg_lengths(event: &Event, map_scale: u32) -> Vec<CourseLegRows>;
pub fn load_report(event: &Event) -> LoadReport;
```

Rules: hidden courses left out everywhere; team and relay courses left out (not built yet). `controls` counts control visits without crossing points. `length_m` is the reported length (override wins) and `None` for score courses and courses that cannot be built; `leg_lengths` uses measured lengths and skips score and unbuildable courses. Controls are sorted by code (numeric codes by number, then others by text), crossing points left out of cross-reference and control load. A control or leg counts a course once, however often that course visits it; a leg is directed. `load` sums the known loads of its courses. `LoadReport` lists only controls and legs with at least one course; legs include start and finish legs, sorted by `from`, then `to`.

- [ ] **Step 1: Write the failing tests**: `summary_uses_length_override_and_skips_hidden`, `summary_lists_score_course_without_length`, `cross_reference_gives_both_numbers_of_a_butterfly_control` (visits `[1, 3]`), `leg_lengths_give_min_max_mean` (map mm legs of 100 m, 200 m, 300 m give 100/300/200), `load_counts_a_course_once_and_marks_missing_load`, `unbuildable_course_does_not_hide_the_others`, `empty_event_gives_empty_reports`.
- [ ] **Step 2:** `cargo test -p freemapper-courseplan report` fails.
- [ ] **Step 3:** Implement.
- [ ] **Step 4:** Tests pass; gates; commit `feat(report): course summary, cross-reference, leg lengths and load`.

### Task 3: CLI and MCP

**Files:**
- Modify: `crates/freemapper-courseplan-cli/src/{main.rs,query_cmd.rs,mcp.rs}`, both `courseplan.ftl`, `AGENTS.md` (command table, tool table, tool count), both changelogs, both manuals, both READMEs (features)
- Test: the existing CLI and MCP test files of `list`

**Interfaces:**
- Consumes: Task 2's four functions.
- Produces: MCP tools `report_courses`, `report_cross_reference`, `report_leg_lengths`, `report_load` (parameter `project` only) and CLI `report courses|cross-reference|leg-lengths|load <PROJECT> [--json]`. Answers carry `"ok": true` plus: `{courses: [CourseRow]}`, `{courses: [..], rows: [CrossRow]}`, `{courses: [CourseLegRows]}`, `{controls: [..], legs: [..]}`, with the Rust field names; lengths in metres rounded to whole metres.

Text output follows `list` (same table printer): lengths as `list courses` shows them; cross-reference has one column per course, cells `1, 3`, `x` for a score course, empty otherwise.

- [ ] **Step 1: Write the failing tests**: for each kind, the CLI `--json` output equals the MCP tool answer; the text table has the expected header and one known row; an empty project exits 0; a missing project file gives the usual error and exit 1.
- [ ] **Step 2:** They fail.
- [ ] **Step 3:** Implement.
- [ ] **Step 4:** Tests pass; docs; gates; commit `feat(cli): report command and MCP report tools`.

### Task 4: Editor

**Files:**
- Create: `crates/freemapper-courseplan-cli/web/js/reports.js`
- Modify: `web/js/{main.js,api.js,texts.js}` and the page's HTML/CSS as the other panels do, the editor's server routes, both `courseplan.ftl`, `docs/manual/{de,en}.md`, both changelogs
- Test: the editor server tests; `tests/e2e/` one new case

**Interfaces:**
- Consumes: the JSON answers of Task 3, served by an editor route that calls the same code as the MCP tools.
- Produces: a "Reports"/"Berichte" button opening a dialog with four tabs, one table each; the data is loaded when a tab opens, so it reflects the saved state; Escape and a close button close it.

- [ ] **Step 1: Write the failing server test**: the route returns the same JSON as the MCP tool for each of the four kinds; an unknown kind is refused.
- [ ] **Step 2:** It fails.
- [ ] **Step 3:** Implement route and dialog. Texts come from the catalog like the other panels; cells are set with `textContent`.
- [ ] **Step 4:** Server tests pass; `FREEMAPPER_PRINT=<binary> scripts/e2e.sh` passes with a case that opens the dialog and reads the course summary row.
- [ ] **Step 5:** Docs; gates; commit `feat(editor): reports dialog`.
