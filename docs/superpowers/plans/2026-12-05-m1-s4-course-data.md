# M1 slice S4: course data and leg flagging — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A course holds a secondary title, a length override, a load, a hide-from-reports flag and a first control number, and a leg can be flagged in part (beginning, end, issue point in the middle) as well as whole; the `.ppen` import, export and sync keep all of it without loss; the library, CLI, MCP server and editor edit it; the pin of freemapper-core moves from v0.34.0 to v0.37.0.

**Architecture:** First the pin alone (group A). Then the model: five optional course fields and a partial-flag field per leg next to the existing `taped` (group B). Import, export with the byte-preserving overlay, and sync follow the S2 and S3a pattern (group C). The existing `set_course_details` and `set_leg` operations grow the new values, the printed control numbers count from the first control number, and a new `course_reported_length_m` serves every place that shows a length except `check` (group D). CLI and MCP extend existing commands and tools, no new tool (group E). The editor gets a course-data section, a flagging control for a selected leg, and draws partial flagging (group F). Docs and gates last (group G).

**Tech Stack:** Rust 2024 (toolchain pinned), `freemapper-course` and `freemapper-render` from core v0.37.0, Fluent catalogs, the editor's plain JS in `crates/freemapper-courseplan-cli/web/js`, playwright-core e2e in `tests/e2e/`.

**Spec:** `docs/superpowers/specs/2026-11-30-m1-lossless-roundtrip-design.md` (slice S4, "Design decisions → Flagging" and "Course data").
**Roadmap:** `docs/superpowers/plans/2026-11-30-purple-pen-parity-roadmap.md` (principle 3).
**Model plans:** `2026-12-01-m1-s3a-specials.md`, `2026-11-30-m1-s2-gaps.md`; ADR 0107, 0108, 0109. **Core:** `~/Documents/gitrepos/freemapper-core`, CHANGELOG 0.37.0, ADR 0050.

## What the investigation found (facts the tasks rely on)

- **Core v0.37.0.** `Course` has `load: Option<u32>` (none when the file has none or a negative one), `hide_from_reports: bool`, `first_control_number: u32` (default 1, the reader refuses a value below 1, the writer refuses 0 and writes `control-number` only when not 1) and the old `secondary_title: Option<String>` (`|` separates lines) and `length_m: Option<f64>` (`options/@course-length`). `Leg<P>` has `marked_route: bool` and `flag_part: Option<LegFlagPart<P>>` with `LegFlagKind { Beginning, End, IssuePointMiddle }` and a point `at: P`. `marked_route` wins when both are set and the reader sets `flag_part` only on a leg that is no marked route. The writer drops a `flag_part` whose point is no bend of the leg and says `WriteNote::PartialFlaggingDropped`. `write_ppen_patch` changes only attributes that differ from what the reader makes of the base, so an unchanged base stays byte for byte; **a model without a flag part for a leg whose base has one now removes it** (before, it left it).
- **How the flagging maps.** Core can express whole-leg flagging (`marked_route`) and, separately, a part (`beginning-part`, `end-part`, `map-issue-middle`) that **needs a point and that point must be a bend of the leg**. It cannot express "begin" or "end" on a leg without bends. The spec's `flagging: none/all/begin/end` therefore becomes: `taped: bool` stays and means `all` (core's `marked_route`); a new optional `flag_part: FlagPart { kind, bend }` means `beginning`, `end` or `middle`, where `bend` is the 0-based index into the leg's own bend list (core's `at` is `bends[bend]`). Both at once cannot exist (validation refuses it). The library operations take one value `Flagging { None, All, Part(FlagPart) }`, so the three states are exclusive by type. `middle` is added to the spec's list because core has it and a lossless round trip needs it *(Claude's call)*.
- **Why `taped` stays *(Claude's call)*.** The spec says `taped: bool` becomes an enum with a serde alias. `taped`/`start_taped` sit in about 60 places (sync fields, overlay, export, edit, tests, the editor). A second optional field next to it is lossless, needs no migration and no format number, and keeps old files byte-identical on save (ADR 0107 rule: new keys only appear in files that use them). The enum `Flagging` exists as the operation type and as a read accessor (`CourseControl::flagging()`, `Course::start_flagging()`).
- **Why an index and not a point *(Claude's call)*.** Core wants a bend point; the project holds bends as `MapPoint`s that the editor drags. A stored point goes stale on the first drag and the writer would drop it. An index follows the dragged bend. The price: inserting or removing a bend shifts it, so `set_leg` takes bends and flagging together (as it takes bends and `taped` today) and the editor remaps the index when it inserts or removes a bend.
- **Core drawing.** `freemapper-render` `overprint` numbers the controls of a normal course from `first_control_number` and ignores `flag_part` (it draws `marked_route` only). So freemapper-print and the print layer show the numbers right and do not draw a partial flag. **Missing in core:** drawing of `flag_part` in the overprint; reported to the user, not blocking. The editor draws it itself (Task 9).
- **Sites that name every field of `Course` or `Leg`.** `ppen_export.rs` (`PCourse` near line 937, `Leg` near 915 and 933), `ppen_export/overlay.rs` (`PCourse` near 910, legs near 672 and 863), `editor/print_layer.rs`; compiler lists the rest. `ppen_import.rs` line 598 pushes `ImportNote::SecondaryTitle`; the note, its Fluent entries (`import-ppen-note-secondary-title`, de and en), its `text.rs` arm (569) and sample (2314) and the test at `ppen_import/tests.rs:405` go away because nothing is dropped any more.
- **Length today.** `course::course_length_m(event, course, map_scale)` (measured, sum of leg polylines) is used by `check/tables.rs` (two rules), `iof_xml.rs` (`Length`), `main.rs` `info`, `mcp.rs` (`event_info`, list), `editor/api.rs`. The import drops `length_m`; the export writes `None` or the base's.
- **Numbers today.** `course::control_numbers(event, course) -> Vec<Option<u32>>` counts up from 1, crossing points `None`. Users: `numbers.rs` (box width by digit count), `check/context.rs`, `iof_xml.rs` (placement), `editor/overlay.rs`, `editor/api.rs`, `main.rs` and `mcp.rs` (only `.flatten().count()`: unaffected). All index parameters (`--after N`, `--control N`, `set_course_number.after`) are running positions counted from 1 as on the map, **not** printed numbers; that stays.
- **Fixture.** Core has `crates/freemapper-course/tests/fixtures/courses/ppen/course-data.ppen` (2805 bytes; course Long with secondary title `Damen|Lang`, `control-number="5"`, `load="120"`, `course-length="3200"`, `hide-from-reports="true"`; legs with `beginning-part`, `end-part`, `all`, `map-issue-middle`). It is hand-built from Purple Pen's `EventDB.cs` (core ADR 0050), not written by Purple Pen 4. The slice copies it to `tests/fixtures/ppen/course-data.ppen` and records the source in `tests/fixtures/README.md`; the author is asked for a real Purple Pen 4 file, not a blocker. Check that its controls lie on a map the fitting accepts; if not, rebuild it on `lincoln-park.ppen` bytes (as `specials.ppen` was) keeping the course-data attributes.
- **Tool count** is 63 (`mcp.rs` near line 3448 asserts it, `tests/mcp.rs` has a `TOOLS` list). This slice adds **no tool**: `set_course_details` and `set_leg` take the new parameters. Count stays 63 *(Claude's call: one operation per object, as for `set_special_text`'s counterpart `set_course_details`; the editor and CLI reuse them)*.

## Design decisions *(Claude's call, except where marked)*

- **Model fields on `Course`.** `secondary_title: Option<String>`; `length_override_m: Option<f64>`; `load: Option<u32>`; `hide_from_reports: bool`; `first_control_number: u32` (serde default 1). On `CourseControl` and on `Course` (for the start leg): `flag_part: Option<FlagPart>` and `start_flag_part: Option<FlagPart>`. Project-file keys are the same names; defaults are not written (`skip_serializing_if`), so an old file saves unchanged; `FORMAT_VERSION` stays (ADR 0107). The length override is called `length_override_m` here (the glossary term is "length override"); core's name is `length_m`.
- **Limits (validated in the model and again in every edit; import drops an out-of-range value with a note instead of failing).** `secondary_title`: 1 to 200 characters after trimming, no control characters (no `\n`; `|` separates the lines Purple Pen shows), at most 4 `|` parts; an empty or blank title is `None`. `length_override_m`: finite, 1.0 to 200000.0 m, edits round to 0.1 m (import keeps what the file has). `load`: 0 to 100000. `first_control_number`: 1 to 9999 (a course of 200 controls still fits `u32` and the box width in `numbers.rs`). `flag_part.bend`: below the leg's bend count; not together with `taped`; at most `MAX_BENDS` bends so `u16` is enough.
- **Which courses.** Individual courses take all five values except that `first_control_number` and `length_override_m` are refused on a score course (a score course shows codes and is measured by `score length`; ADR 0083). Flag parts exist on individual courses only. Team and relay courses are not editable at all.
- **Length override *(Claude's call)*.** `course_length_m` stays the measured length and is what `check` and `score` use, because the rules test the course as set, not the number announced. A new `course_reported_length_m` returns the override when set, else the measured length, and is used by `info`, `list courses`, `event_info`, the editor's course list and the IOF XML `Length`. `info` prints both when an override is set (`4.1 km (measured 3.8 km)`); `--json` and the MCP answers carry `length_m` (reported), `measured_length_m` and `length_override_m` (`null` when unset). The per-leg lengths in the IOF XML stay measured. `check` gets no new rule; a large gap between override and measured is visible in `info` only.
- **First control number.** `control_numbers` returns `first_control_number + i` for the i-th numbered control (crossing points still `None` and do not use a number). This is what the print sheet shows (core does the same) and what the editor, the number placement (digit width), `info` lists and the IOF XML number placement see. The IOF XML has no place for the value, so nothing else is written (core ADR 0050); `Sequence` stays the running order.
- **Hide from reports.** The flag changes nothing in `check`, the export (IOF XML and `.ppen`), print or the editor drawing. It is shown in `info` and in lists, and the S5 reports skip such a course. A hidden course **is** exported to IOF XML, as Purple Pen's own export does *(Claude's call)*.
- **Load.** A number shown in `info`/lists and exported; it feeds no check in this slice (the start-window check uses `expected_starters` of classes; S5 may use load).
- **Secondary title.** Written to `secondary-title`; shown in `info`/lists; the editor's print preview does not draw it (core's description box does, in freemapper-print).
- **Flagging effects.** `taped` keeps all its current effects (drawing, `check`, `course_legs`, IOF XML). A part flag has none outside the `.ppen`, sync, lists and the editor drawing: it is not a marked route for `check`, not exported to IOF XML, not drawn in the print layer (core limit).
- **Import.** Values map one to one. A value out of range: dropped with `ImportNote::CourseValueDropped { course, field: &'static str }` (fields `secondary title`, `length`, `load`, `first control number`). A flag part whose point is no bend of its leg, or that sits on a leg merged across a map exchange: dropped with `ImportNote::FlagPartDropped { course, control: Option<String> }` (the merge changes what "beginning" means; same reasoning as the gap note of ADR 0108). `ImportNote::SecondaryTitle` is deleted. `taped` merging across an exchange stays as it is.
- **Export and overlay.** A project value differing from what the import made of the base is written; an equal one keeps the base bytes (pattern of `climb_m` in the overlay). The leg's `flag_part.at` is `bends[bend]` through `raw_point`. For a project `flag_part` the export sets `marked_route = false`.
- **Sync.** Course-level fields per value (`FieldKey::Course(i, CourseField::…)`, conflict keys `course/<name>/secondary_title`, `length_override`, `load`, `hide_from_reports`, `first_control_number`); the leg field `FieldValue::Leg` gains the flag part so a flagging change is part of the existing `leg` field and key.
- **Surfaces.** CLI `course set` gets `--secondary-title TEXT`, `--no-secondary-title`, `--length M`, `--no-length`, `--load N`, `--no-load`, `--hide-from-reports`, `--show-in-reports`, `--first-number N`; `course leg` gets `--flag beginning|end|middle` and `--flag-bend N` (counted from 1 as on the map; `--taped` stays and excludes `--flag`); `course add` is not extended (set afterwards). MCP: `set_course_details` gains `secondary_title`, `no_secondary_title`, `length_override_m`, `no_length_override`, `load`, `no_load`, `hide_from_reports`, `first_control_number`; `set_leg` gains `flag` (`beginning|end|middle`) and `flag_bend` (from 1); a call with `taped` and `flag` is refused. `list courses --json`/`list_courses`/`event_info` show all values always (`null`, `false`, `1` as defaults) and per leg `flag` and `flag_bend`.
- **Editor.** A "Course data" section in the course panel (five fields, one `set_course_details` per field change, one undo step each); a flagging select (none, all, beginning, end, middle) with a bend picker in the leg panel, enabled for beginning/end/middle only when the leg has a bend; the overlay draws a partial flag as the dashed marked-route style over the flagged part (beginning: circle to the bend; end: bend to the next circle; middle: a small marker at the bend) in a lighter dash so it is not mistaken for `all`, with the letters B, E, M in the leg label (colour is never the only cue). Inserting and removing a bend remaps the index; removing the flagged bend sets the flag to none with a status message.
- **Check.** No new rule *(Claude's call)*; the rule sources in `docs/research/2026-11-08-bahnlegung-kriterien.md` do not regulate these values. Task 7 pins that a project with all values set gives the same findings as without, except none.
- **Texts.** Every message in `i18n/de` and `i18n/en` in the same commit (ADR 0022); longer program texts through `unslop` and `humanizer`.

## Global Constraints

- Source, identifiers, comments English; German and English program texts in the same commit (ADR 0022); `Display` of error types stays English.
- A new domain term gets its row in `docs/glossary.md` first or with its code: Zweittitel / secondary title, Längenangabe (überschriebene Länge) / length override, Teilnehmerzahl (Last) / load, Auswertung ausblenden / hide from reports, erste Postennummer / first control number, Teilabflaggung / partial flagging (begin, end, middle), Abflaggung / flagging. `taped`/`start_taped` row stays; identifiers `secondary_title`, `length_override_m`, `load`, `hide_from_reports`, `first_control_number`, `FlagPart`, `FlagKind`, `Flagging`. Terms of freemapper-print's glossary keep their names.
- `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` pass after every task; `scripts/check.sh` gates pass at the end (`scripts/check.sh tests --fix` for `docs/tests.json`, `bash scripts/badges.sh` when badges change).
- Dependencies stay as they are except the core pin: every `freemapper-*` git dependency in `Cargo.toml` moves to `tag = "v0.37.0"` together (core is the author's own library; the two-week rule of ADR 0006 does not apply, ADR 0091); `Cargo.lock` by `cargo update -w`, only core crates change; `docs/sbom.cdx.json` by `scripts/check.sh sbom --fix`.
- Texts longer than a short phrase (changelog, manual, ADR, CLI help, MCP descriptions, warnings) go through `unslop` and `humanizer`; a subagent that writes them reads both SKILL.md files.
- ADR number 0110; changelog entries in `CHANGELOG.md` and `CHANGELOG.en.md` under Unveröffentlicht/Unreleased.
- Conventional Commits in English; work in `.worktrees/ppen-gaps-coursedata` on branch `feat/ppen-gaps-coursedata`; no force-push; commits end with the two attribution lines given for the session.
- New project-file keys appear only in files that use them; an old file opens and saves without them.
- Out of scope: `labels`, `score-column`, `description-kind`, `print-area`, `part-options`, relay data (core ADR 0050 "Not covered"; the patch keeps them in the base file); drawing partial flags in print (core); variations and forks (M4).

## Review Focus

- First control number 0, negative, 10000 or `u32::MAX` is refused by every surface with one sentence naming the course; a file with `control-number="0"` is refused by core, one with 10000 imports with `CourseValueDropped` and the course keeps 1; a score course refuses the value.
- Numbers after a first number of 5: a course with a crossing point numbers 5, (none), 6; two visits of one control get two numbers (5 and 7); `course numbers` places boxes for two-digit numbers (a first number of 9 makes 9, 10, 11 wider); the editor and the print layer show the same numbers as `info`.
- Load negative or fractional in a file (core reads negative as none); load 0 imports and exports; a load above 100000 is dropped with a note; CLI `--load -1` and `--load 1.5` are usage errors.
- Length override 0, negative, NaN, infinity, 1e12 or `5` for a 4 km course: refused or accepted exactly as the limits say; `info` shows reported and measured; `check` still uses measured; the override survives import, export and a sync both ways; removing it removes `course-length` from the output and nothing else.
- Flagging on a leg across a map exchange: the import drops the part and says so, `all` still merges as before; a flag part on a leg without bends is refused by `set_leg`; a flagged bend that the editor drags stays flagged (index), one that is removed clears the flag; changing a course's controls clears a leg's flag part with its bends (ruling R12 of `edit.rs`), reported in the same list as cleared bends.
- Two visits of one control: legs, flag parts and the course-wide first number are per visit/course; `set_leg` after visit 2 flags only that leg; sync keeps the two visits apart (existing `FieldKey::Leg` identity rules).
- `taped` and a part flag in one hand-edited project file are refused with the course named; a `.ppen` leg `all` never produces a part; a changed part (End to Beginning) is written, an unchanged one keeps the base bytes.
- Hidden course: still in `check`, IOF XML and `.ppen`; `info` marks it; unchecking restores `hide-from-reports` absence in the file.
- Secondary title with `|`, a trailing space, 201 characters, a tab or only blanks: split lines kept, trimmed, refused, refused, treated as none.
- An old project file and an old `.ppen` without any of this round-trip byte for byte and save without the new keys.

---

## Group A: the pin

### Task 1: Bump freemapper-core to v0.37.0

**Files:**
- Modify: `Cargo.toml` (every `freemapper-*` git dependency naming core, currently `v0.34.0`), `Cargo.lock`, `docs/sbom.cdx.json`, stale mentions (`grep -rn "v0.34.0" docs AGENTS.md README*.md CLAUDE.md scripts .github`), `crates/freemapper-courseplan/src/ppen_export.rs`, `src/ppen_export/overlay.rs`, `crates/freemapper-courseplan-cli/src/editor/print_layer.rs` and whatever else the compiler lists (struct literals of core's `Course` and `Leg`).

**Interfaces:**
- Consumes: nothing. Produces: the same public API of courseplan on core v0.37.0. No behaviour change; core's `Course` literals name `load: None, hide_from_reports: false, first_control_number: 1`, core's `Leg` literals name `flag_part: None`.

- [ ] **Step 1: Read the core diff.** In `~/Documents/gitrepos/freemapper-core`: `git log --oneline v0.34.0..v0.37.0` and `git diff v0.34.0 v0.37.0 -- crates | grep '^[-+]pub'`; list removed or changed `pub` items beyond the four new `Course`/`Leg` fields (CHANGELOG 0.35.0 to 0.37.0 names variations, team assignments, a new `UnknownElement` rule). Write any break into the commit message.
- [ ] **Step 2: Change the tag** to `v0.37.0` on every core line (including `freemapper-contract` with `default-features = false` and `freemapper-web`); `cargo update -w`; `git diff Cargo.lock` shows only core crates (a new transitive dependency younger than two weeks is listed for the user, ADR 0006).
- [ ] **Step 3: Build and fix.** `cargo build --workspace --all-targets`; at each core struct literal add the four fields with their defaults, nothing else. Notes that core stopped giving (`course:control-number`, `leg flagging <kind>`) may move a golden note list in `ppen_import` tests: explain from the core diff, then update.
- [ ] **Step 4: Gates.** `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `scripts/check.sh sbom --fix`, `scripts/check.sh`; exit 0 each.
- [ ] **Step 5: Commit** `chore(deps): bump freemapper-core to v0.37.0`.

---

## Group B: model

### Task 2: Course data fields, limits, project file, glossary

**Files:**
- Modify: `crates/freemapper-courseplan-model/src/types.rs` (`Course` near line 555: five fields; new constants and `check_*` functions), `src/validate.rs` (`ModelError::BadCourseData`), `src/project_file.rs` (known course keys near lines 443 to 470), `src/lib.rs`, `docs/glossary.md`, every `Course { … }` literal the compiler lists across the workspace (tests included; add the five fields with `None`/`false`/`1`).
- Test: `crates/freemapper-courseplan-model/tests/project_file.rs`, `src/validate.rs` tests.

**Interfaces:**
- Produces:
  `Course { …, pub secondary_title: Option<String>, pub length_override_m: Option<f64>, pub load: Option<u32>, pub hide_from_reports: bool, pub first_control_number: u32 }` (serde: `default`, `skip_serializing_if` for the defaults `None`/`false`/`1`; `first_control_number` default fn returns 1);
  `pub const SECONDARY_TITLE_MAX_CHARS: usize = 200; pub const SECONDARY_TITLE_MAX_LINES: usize = 4; pub const LENGTH_OVERRIDE_M: RangeInclusive<f64> = 1.0..=200_000.0; pub const LOAD_MAX: u32 = 100_000; pub const FIRST_CONTROL_NUMBER: RangeInclusive<u32> = 1..=9_999;`
  `pub fn normalise_secondary_title(text: &str) -> Result<Option<String>, CourseDataError>` (trims; blank gives `Ok(None)`);
  `pub fn check_length_override(m: f64) -> Result<f64, CourseDataError>` (returns it rounded to 0.1);
  `pub fn check_load(n: u32) -> Result<u32, CourseDataError>`; `pub fn check_first_control_number(n: u32) -> Result<u32, CourseDataError>`;
  `pub enum CourseDataError { TitleTooLong { max: usize }, TitleControlCharacter, TitleTooManyLines { max: usize }, LengthOutOfRange, LoadTooLarge { max: usize }, FirstNumberOutOfRange }` (`thiserror`, English);
  `ModelError::BadCourseData { course: String, reason: String }`.

- [ ] **Step 1: Glossary rows** (de/en) for the six terms and identifiers in Global Constraints (the flagging terms may be written with Task 3; write all here).
- [ ] **Step 2: Write failing tests.** `validate.rs`: `first_number_zero_is_refused`, `first_number_9999_is_valid_and_10000_is_refused`, `load_zero_is_valid_and_over_limit_is_refused`, `length_override_zero_nan_infinite_and_over_limit_are_refused`, `length_override_rounds_to_a_tenth`, `secondary_title_trims_and_blank_is_none`, `secondary_title_over_200_characters_is_refused`, `secondary_title_with_tab_is_refused`, `secondary_title_with_five_lines_is_refused`, `refused_course_data_names_the_course`. `project_file.rs`: `course_data_round_trips_through_toml` (asserts `first_control_number = 5` and `hide_from_reports = true` appear), `course_without_course_data_saves_without_the_keys`, `unknown_course_key_is_still_refused`, `first_control_number_zero_in_a_file_is_refused`.
- [ ] **Step 3: Implement** the fields, constants, helpers, validation in the course validation path (all four course kinds hold the fields; the kind rules of "Which courses" are enforced by the edit operations, not by the file) and the known keys.
- [ ] **Step 4: Run** `cargo test --workspace`; expect PASS.
- [ ] **Step 5: Commit** `feat(model): course data fields with limits`.

### Task 3: Leg flagging in the model

**Files:**
- Modify: `crates/freemapper-courseplan-model/src/types.rs` (`CourseControl` near 462, `Course` for the start leg, `CourseControl::new`), `src/validate.rs`, `src/project_file.rs` (known keys `flag_part`, `start_flag_part` inside course lists), `src/lib.rs`, literals the compiler lists.
- Test: `src/validate.rs`, `tests/project_file.rs`.

**Interfaces:**
- Produces:
  `pub enum FlagKind { Beginning, End, Middle }` (serde `snake_case`);
  `pub struct FlagPart { pub kind: FlagKind, pub bend: u16 }` (`Copy`, `Eq`, serde, `deny_unknown_fields`);
  `pub enum Flagging { None, All, Part(FlagPart) }`;
  `CourseControl { …, pub flag_part: Option<FlagPart> }`, `Course { …, pub start_flag_part: Option<FlagPart> }` (both skipped when `None`);
  `impl CourseControl { pub fn flagging(&self) -> Flagging }`, `impl Course { pub fn start_flagging(&self) -> Flagging }` (`All` if `taped`, `Part` if set, else `None`);
  `ModelError::BadFlagPart { course: String, after: usize, reason: String }`.

- [ ] **Step 1: Write failing tests**: `flag_part_bend_out_of_range_is_refused`, `flag_part_with_taped_is_refused_naming_course_and_leg`, `flag_part_on_start_leg_is_checked_against_start_bends`, `flagging_accessor_reads_all_part_and_none`, `flag_part_round_trips_through_toml` (asserts `flag_part = { kind = "beginning", bend = 1 }` or the inline-table form serde writes; read the actual), `old_file_with_taped_only_is_unchanged_on_save`, `unknown_flag_kind_is_refused`.
- [ ] **Step 2: Implement.** Validation covers individual courses' controls and `start_*`.
- [ ] **Step 3: Run** `cargo test --workspace`; expect PASS.
- [ ] **Step 4: Commit** `feat(model): partial flagging of a leg`.

---

## Group C: `.ppen` import, export, sync

### Task 4: Import takes the course data and flag parts over

**Files:**
- Modify: `crates/freemapper-courseplan/src/ppen_import.rs` (course construction near 598 to 620; leg handling near 497 to 560: carry `flag_part` of the leg through `close_leg`; delete `ImportNote::SecondaryTitle`; add `CourseValueDropped`, `FlagPartDropped`), `src/text.rs` (arms; the catalog sample list near 2314), `i18n/{de,en}/courseplan.ftl` (remove `import-ppen-note-secondary-title`; add `import-ppen-note-course-value-dropped`, `import-ppen-note-flag-part-dropped`), `src/ppen_import/tests.rs` (replace the test at line 405), `tests/ppen_import.rs`, `tests/fixtures/ppen/course-data.ppen` (copy), `tests/fixtures/README.md`.

**Interfaces:**
- Consumes: Tasks 2, 3. Produces: `ImportNote::CourseValueDropped { course: String, field: &'static str }`, `ImportNote::FlagPartDropped { course: String, control: Option<String> }`; no new public function.

- [ ] **Step 1: Fixture.** Copy core's `course-data.ppen`; verify it imports (controls on the map); otherwise rebuild as the Context says. README row with source, date 2026-12-05, licence of core's fixture.
- [ ] **Step 2: Write failing tests** in `ppen_import/tests.rs`: `secondary_title_is_imported_without_a_note`, `length_override_is_imported`, `load_hide_and_first_number_are_imported`, `first_number_over_limit_is_dropped_with_a_note`, `length_over_limit_is_dropped_with_a_note`, `beginning_end_and_middle_parts_are_imported_as_bend_indexes`, `flag_part_whose_point_is_no_bend_is_dropped_with_a_note`, `flag_part_on_a_leg_merged_across_a_map_exchange_is_dropped_with_a_note`, `all_across_a_map_exchange_still_merges_as_taped`, `course_without_course_data_gets_the_defaults`. In `tests/ppen_import.rs`: `course_data_fixture_imports_every_value` (Long: title `Damen|Lang`, 3200.0, load 120, hidden, first number 5; legs: part Beginning bend index of the bend at (25,12) after fit, part End, taped, part Middle) and `course_data_fixture_notes_are_empty_apart_from_unrelated_ones`.
- [ ] **Step 3: Implement.** The flag point is matched to a bend of the same leg by equality of the fitted points (same rounding as the bends); unmatched gives the note. Delete the note variant with its Fluent entries and arms in both languages.
- [ ] **Step 4: Run** `cargo test -p freemapper-courseplan`; expect PASS.
- [ ] **Step 5: Commit** `feat(import): keep course data and partial flagging from a .ppen`.

### Task 5: Export writes the values; the overlay keeps unchanged ones

**Files:**
- Modify: `crates/freemapper-courseplan/src/ppen_export.rs` (`PCourse` near 937: `secondary_title`, `length_m`, `load`, `hide_from_reports`, `first_control_number`; legs near 915 and 933: `marked_route`, `flag_part` from `bend` index; module doc lines 14 to 28), `src/ppen_export/overlay.rs` (`PCourse` near 910 to 925: for each of the five values choose base or project by "project equals what the import made of the base"; legs near 672 and 863: the flag part joins `bends`/`taped` in the leg comparison and in `retaped`), `src/ppen_export/tests.rs`, `tests/ppen_export.rs`.

**Interfaces:**
- Consumes: Tasks 3, 4. Produces: nothing new public. The leg comparison tuple gains the flag part: `(bends, taped, flag_part, gaps)`.

- [ ] **Step 1: Write failing tests**: unit `course_values_are_written_to_the_file_course`, `flag_part_is_written_with_the_bend_point`, `taped_leg_writes_no_part`, `default_values_write_no_attributes` (no `control-number`, no `hide-from-reports`, no `load`). Integration: `course_data_fixture_exports_byte_for_byte` (import, export onto the same file, compare bytes), `changed_first_number_changes_only_that_attribute`, `changed_flag_kind_changes_only_the_flagging_element`, `removed_flag_part_removes_the_flagging_element`, `removed_length_override_removes_course_length_only`, `new_course_in_project_writes_its_course_data_without_a_base`, `export_then_import_gives_equal_course_data`.
- [ ] **Step 2: Implement** as in "Export and overlay". `raw_point` for the flag point; a `bend` beyond the list is impossible after validation (debug assertion).
- [ ] **Step 3: Run** `cargo test -p freemapper-courseplan`; expect PASS including every existing round-trip test.
- [ ] **Step 4: Commit** `feat(export): write course data and partial flagging`.

### Task 6: Sync merges course data and flagging

**Files:**
- Modify: `crates/freemapper-courseplan/src/sync/fields.rs` (`CourseField` gains `SecondaryTitle`, `LengthOverride`, `Load`, `HideFromReports`, `FirstNumber`; `FieldValue` gains `OptText(Option<String>)`, `Hundredths(Option<i64>)` (length in hundredths of a metre), `Flag(bool)`; `Scale` doc becomes "a whole number, or none" and carries load and first number; `FieldValue::Leg(Vec<(i64, i64)>, bool, Option<(u8, usize)>)` with kind code 0 beginning, 1 end, 2 middle and the bend index; fields near lines 281 to 340), `src/sync/apply.rs` (arms near 1011 and 1085; `set_leg` near 780 takes the part), `src/sync/decide.rs` (keys near 212; the leg text near 327 adds `, flagged beginning at bend 2`), `i18n/{de,en}/courseplan.ftl`, `tests/ppen_sync.rs`.

**Interfaces:**
- Consumes: Tasks 3 to 5. Produces: conflict keys `course/<name>/secondary_title`, `course/<name>/length_override`, `course/<name>/load`, `course/<name>/hide_from_reports`, `course/<name>/first_control_number`; the leg key is unchanged.

- [ ] **Step 1: Write failing tests**, modelled on the S2 gap tests: `sync_takes_first_number_changed_in_purple_pen`, `sync_keeps_load_changed_here`, `sync_reports_a_conflict_when_both_changed_the_length_override`, `sync_takes_hide_flag_set_in_purple_pen`, `sync_takes_secondary_title_removed_in_purple_pen`, `sync_takes_flag_part_added_in_purple_pen`, `sync_keeps_flag_part_changed_here`, `sync_reports_a_conflict_when_both_changed_the_flagging_of_a_leg`, `sync_of_unchanged_course_data_is_a_no_op`.
- [ ] **Step 2: Implement** the fields (`course_fields` and the leg builder), apply and decide arms; conflict texts both languages. `validate` after apply as today (a theirs value over the limit cannot arrive: import already dropped it).
- [ ] **Step 3: Run** `cargo test -p freemapper-courseplan --test ppen_sync` and `--lib sync`; expect PASS.
- [ ] **Step 4: Commit** `feat(sync): merge course data and leg flagging`.

---

## Group D: library behaviour

### Task 7: Edit operations, reported length, numbering

**Files:**
- Modify: `crates/freemapper-courseplan/src/edit.rs` (`set_leg` near 1102 takes `Flagging`; `set_course_details` near 1358 takes `CourseDetails`; `clear_changed_legs` near 312 and the visit remapping near 1048 carry or clear the flag part like bends and `taped`; `ClearedLeg` docs), `src/course.rs` (`course_reported_length_m`, `control_numbers` counts from the first number, `LegGeometry` gains `flag_part: Option<FlagPart>`), `src/text.rs`, `i18n/{de,en}/courseplan.ftl`, callers the compiler lists (`ppen_import.rs`, CLI, MCP, editor, tests).
- Test: `tests/edit.rs`, `src/course.rs` tests, `src/check/tests.rs`.

**Interfaces:**
- Consumes: Tasks 2, 3. Produces:
  `pub fn set_leg(event: &mut Event, extent: Option<(MapPoint, MapPoint)>, name: &str, leg: LegStart, bends: Vec<MapPoint>, flagging: Flagging) -> Result<(), EditError>`;
  `#[derive(Default)] pub struct CourseDetails { pub classes: Option<Vec<String>>, pub climb_m: Option<Option<u32>>, pub planned_print_scale: Option<Option<u32>>, pub secondary_title: Option<Option<String>>, pub length_override_m: Option<Option<f64>>, pub load: Option<Option<u32>>, pub hide_from_reports: Option<bool>, pub first_control_number: Option<u32> }`;
  `pub fn set_course_details(event: &mut Event, name: &str, change: CourseDetails) -> Result<(), EditError>` (an all-`None` change is `EditError::NothingToChange` if it exists, else add it, Fluent id `error-nothing-to-change`);
  `EditError::BadCourseData(CourseDataError)`, `EditError::FlagBendOutOfRange { course: String, bend: usize, bends: usize }`, `EditError::NotForScoreCourse { course: String, what: &'static str }` (Fluent ids `error-course-data`, `error-flag-bend-out-of-range`, `error-not-for-score-course`);
  in `course.rs`: `pub fn course_reported_length_m(event: &Event, course: &Course, map_scale: u32) -> Result<f64, CourseError>` (override else measured; metres) and `pub fn control_numbers(event: &Event, course: &Course) -> Vec<Option<u32>>` (same signature, counting from `course.first_control_number`).

- [ ] **Step 1: Write failing tests** in `tests/edit.rs`: `set_course_details_sets_each_new_value_and_leaves_others`, `set_course_details_clears_title_length_and_load_with_some_none`, `set_course_details_refuses_bad_values_and_leaves_the_event_unchanged` (first number 0 and 10000, load 100001, length 0, NaN, 1e12, title of 201 characters), `length_override_and_first_number_are_refused_on_a_score_course`, `title_load_and_hide_work_on_a_score_course`, `set_leg_with_a_part_stores_kind_and_bend_and_clears_taped`, `set_leg_all_clears_the_part`, `set_leg_part_on_a_leg_without_bends_is_refused`, `set_leg_part_bend_out_of_range_is_refused`, `changing_the_controls_clears_a_flag_part_with_the_bends` (listed in `StopsEdit.cleared`), `reordering_keeps_the_flag_part_of_an_unchanged_leg`. In `src/course.rs`: `numbers_count_from_the_first_control_number` (first 5 with a crossing point: `[Some(5), None, Some(6)]`), `two_visits_of_one_control_get_two_numbers_from_the_first`, `reported_length_is_the_override_when_set_else_measured`, `measured_length_ignores_the_override`. In `src/check/tests.rs`: `check_findings_are_the_same_with_all_course_data_set`.
- [ ] **Step 2: Implement** inside the existing `apply` wrapper; override rounded to 0.1 m by `check_length_override`; title through `normalise_secondary_title`. `import`/tests adapt to the new signatures.
- [ ] **Step 3: Run** `cargo test --workspace`; expect PASS.
- [ ] **Step 4: Commit** `feat(edit): course data, partial flagging, first control number and reported length`.

---

## Group E: CLI and MCP

### Task 8: `course set`, `course leg`, MCP parameters, readable values, `info`

**Files:**
- Modify: `crates/freemapper-courseplan-cli/src/edit_cmd.rs` (`CourseCmd::Set` near 361 with an `ArgGroup` that includes the new switches; `CourseCmd::Leg` near 318 and its arm near 1421), `src/main.rs` (`info` near 870 to 905: reported length, both lengths when overridden, `hidden` marker, load, title), `src/query_cmd.rs` (`list courses` table and `--json`), `src/mcp.rs` (`set_course_details_op` near 2160, `set_leg_op`, `event_info`/`list_courses` JSON near 298; descriptions of the two tools), `src/mcp/params.rs` (`SetCourseDetails` near 498, `SetLeg` near 450), `i18n/{de,en}/courseplan.ftl` in the cli crate or library (follow where `cli-info-course` lives), `tests/cli.rs`, `tests/mcp.rs`, `tests/mcp_ops.rs`, `tests/query.rs`.

**Interfaces:**
- Consumes: Task 7. Produces:
  CLI `course set <PROJECT> <NAME> [--secondary-title TEXT | --no-secondary-title] [--length M | --no-length] [--load N | --no-load] [--hide-from-reports | --show-in-reports] [--first-number N]` plus the existing switches; negative numbers need `allow_hyphen_values` so that `--first-number -1` is the library's refusal sentence, not a usage error *(Claude's call: one error line is clearer)*; `course leg <PROJECT> <NAME> (--from-start | --after N) [--bend X,Y]… [--taped | --flag beginning|end|middle --flag-bend N]` (`--flag-bend` from 1, required with `--flag`, `--taped` excludes `--flag`);
  MCP `SetCourseDetails { …, secondary_title: Option<String>, no_secondary_title: Option<bool>, length_override_m: Option<f64>, no_length_override: Option<bool>, load: Option<u32>, no_load: Option<bool>, hide_from_reports: Option<bool>, first_control_number: Option<u32> }`; `SetLeg { …, taped: Option<bool>, flag: Option<FlagKindArg>, flag_bend: Option<u32> }` with `FlagKindArg { Beginning, End, Middle }`; JSON of `list_courses`/`event_info`: per course `secondary_title`, `length_override_m`, `measured_length_m`, `length_m` (reported), `load`, `hide_from_reports`, `first_control_number`; per leg `flag` and `flag_bend` (`null` when none); `set_course_details` and `set_leg` answers echo the stored values;
  Fluent: `cli-info-course-override` (`{ $name }: … { $km } km (measured { $measured } km) …`), `cli-info-course-hidden`, `cli-edit-leg-flagged`.

- [ ] **Step 1: Write failing tests**: CLI `cli_course_set_secondary_title_and_length`, `cli_course_set_first_number_zero_is_one_error_line`, `cli_course_set_first_number_negative_is_one_error_line`, `cli_course_set_load_float_is_a_usage_error`, `cli_course_set_no_length_clears`, `cli_course_set_hide_and_show`, `cli_course_set_on_a_score_course_refuses_length`, `cli_course_leg_flag_beginning_needs_a_bend`, `cli_course_leg_flag_and_taped_together_is_a_usage_error`, `cli_info_shows_override_and_measured_length`, `cli_info_marks_a_hidden_course`, `cli_list_courses_json_shows_every_new_value`. MCP: `mcp_set_course_details_new_values`, `mcp_set_course_details_title_and_no_title_together_is_an_error_sentence`, `mcp_set_leg_flag_and_taped_together_is_refused`, `mcp_set_leg_flag_bend_from_one`, `mcp_event_info_reports_both_lengths`, and the tool count assertion stays 63 (`tests/mcp.rs` `TOOLS` list unchanged). Parity: `course_set_json_equals_the_mcp_answer`.
- [ ] **Step 2: Implement** following the existing `Set` and `Leg` arms and `set_*_op`; for `set_leg` with neither `taped` nor `flag`, mirror what `set_leg_op` does today with an absent `taped` and pin it with a test named `mcp_set_leg_without_flag_keeps_or_clears_as_taped_does` (read the code first). Help texts and tool descriptions through `unslop` and `humanizer`.
- [ ] **Step 3: Run** `cargo test -p freemapper-courseplan-cli`; expect PASS.
- [ ] **Step 4: Commit** `feat(cli,mcp): course data and leg flagging`.

---

## Group F: editor

### Task 9: Editor API, overlay and print layer

**Files:**
- Modify: `crates/freemapper-courseplan-cli/src/editor/api.rs` (course JSON near 199: the new values and both lengths; `numbers` already comes from `control_numbers`), `src/editor/overlay.rs` (legs carry `flag: Option<{kind, bend}>`; stops near 520 use `control_numbers`, so numbers follow), `src/editor/print_layer.rs` (`Leg.flag_part` is handed to core as `LegFlagPart { kind, at: bends[bend] }`; core ignores it for drawing; the equivalence test with the overprint extends to a course with `first_control_number` 5 and compares the numbers), `src/editor/tests.rs`.

**Interfaces:**
- Consumes: Tasks 7, 8. Produces: overlay leg JSON `{ after, points, taped, flag, flag_bend, … }` (`flag` is `"beginning"|"end"|"middle"|null`, `flag_bend` 0-based, as the other overlay indexes); course JSON as the MCP answer; the editor's op endpoint already runs `set_course_details` and `set_leg` (the same ops as MCP).

- [ ] **Step 1: Write failing tests**: `overlay_leg_carries_the_flag_part`, `overlay_numbers_count_from_the_first_control_number`, `api_course_reports_override_and_measured_length`, `print_layer_numbers_match_the_renderer_overprint_with_a_first_number_of_5`, `set_course_details_through_the_op_endpoint_is_one_undo_step`, `set_leg_part_through_the_op_endpoint_is_one_undo_step`, `refused_first_number_answers_400_with_localised_text`.
- [ ] **Step 2: Implement** the data and the hand-over.
- [ ] **Step 3: Run** `cargo test -p freemapper-courseplan-cli`; expect PASS.
- [ ] **Step 4: Commit** `feat(editor): overlay and print layer know course data and partial flags`.

### Task 10: Editor panel, drawing, e2e

**Files:**
- Create: `crates/freemapper-courseplan-cli/web/js/coursedata.js` (pure helpers, like `gaps.js`), `tests/e2e/course-data.test.mjs`.
- Modify: `web/js/course.js` and `web/js/props.js` (a "Course data" section in the course panel; a flagging select and bend picker in the leg panel near line 288), `web/js/main.js` (`setLeg` near 612 passes the flag; `setTaped` near 620; bend removal near 630 and the bend drop near 1316 remap the index), `web/js/bends.js` (`legBody` near 7 takes the flag; `flagAfterBendRemoved`, `flagAfterBendInserted`), `web/js/overlay.js` (drawing near 318), CSS if the editor has a sheet, the editor's Fluent texts (follow how ADR 0045 localises: `editor-*` ids in both languages).

**Interfaces:**
- Consumes: Tasks 8 and 9. Produces (pure, `coursedata.js`): `detailsBody(course, field, value)` (the `set_course_details` body for one field: `secondary_title` or `no_secondary_title` for blank, `length_override_m` or `no_length_override`, `load` or `no_load`, `hide_from_reports`, `first_control_number`), `parseWhole(text) -> number | null` (rejects `1.5`, `-1`, empty), `flagBody(course, after, bends, flag, flagBend)`; in `bends.js`: `legBody(course, after, bends, taped, flag = null, flagBend = null)`, `flagAfterBendRemoved(flag, flagBend, removedIndex) -> { flag, flagBend, dropped }`, `flagAfterBendInserted(flag, flagBend, insertedIndex) -> { flag, flagBend }`.

- [ ] **Step 1: Write failing tests**: JS unit tests in the style of the existing pure helpers if the repo has them, else Rust-driven e2e only. Browser, `tests/e2e/course-data.test.mjs` (style of `gaps.test.mjs`; copy the Rummelsburger Bucht example; needs `FREEMAPPER_COURSEPLAN_BIN` and `CHROME`): set the first control number to 5 in the panel and read the overlay numbers 5, 6, …; type `0` and see the localised refusal and the old value kept; set a length override and see reported and measured length in the list; set load and the hide box and reload the project through the API to see them; select a leg with a bend, choose `beginning` and see the overlay class, then drag the bend and see the flag stay, then remove the bend and see the flag gone with the status text; choose `end` on a leg without a bend and see the select option disabled; undo restores each step (one undo per change).
- [ ] **Step 2: Implement** `coursedata.js` and the index remap first, then the panel and the drawing. The partial flag is drawn over the plain leg with the marked-route dash in a lighter weight on the flagged part only; `middle` draws a small marker at the bend; the leg label carries B, E or M. Fields send on change (Enter or blur), never on every keystroke; an input refused by the server shows the server text and restores the old value.
- [ ] **Step 3: Run** `cargo test -p freemapper-courseplan-cli` and `FREEMAPPER_PRINT=… scripts/e2e.sh`; expect PASS.
- [ ] **Step 4: Commit** `feat(editor): course data panel and partial flagging`.

---

## Group G: documentation, ADR, gates, merge

### Task 11: Docs, ADR 0110, changelog, counts, review, merge

**Files:**
- Create: `docs/adr/0110-course-data-and-partial-flagging.md`.
- Modify: `docs/adr/README.md` (index row), `docs/glossary.md` (refine), `CHANGELOG.md`, `CHANGELOG.en.md`, `docs/manual/de.md`, `docs/manual/en.md` (course data in the editor and `course set`; flagging in the editor and `course leg --flag`; first control number and what it changes; override versus measured length; hide from reports; the Purple Pen sections: what arrives and what stays), `AGENTS.md` (CLI table rows `course set` and `course leg`; MCP rows `set_course_details`, `set_leg`; the limits list: partial flags not drawn on the print sheet, not in IOF XML; the core pin v0.37.0), `README.md` and `README.en.md` (only if the status paragraph or features name course data or flagging; keep both equal), `docs/superpowers/plans/2026-11-30-purple-pen-parity-roadmap.md` and `docs/superpowers/specs/2026-11-30-m1-lossless-roundtrip-design.md` (slice S4 done; the Flagging paragraph updated to the real mapping; the core need resolved by v0.37.0; the core pin sentence updated), `tests/fixtures/README.md`, `docs/tests.json`, README badges (`bash scripts/badges.sh`).

- [ ] **Step 1: Write the ADR.** Context: the `.ppen` holds five course values and partial flagging that the model dropped; core v0.37.0 (its ADR 0050) models them. Decision: the five fields and their limits; why `taped` stays and a `FlagPart` with a bend index is added, with the exact mapping to core's `marked_route` and `flag_part` and the statement that begin and end need a bend; `middle` included; length override versus measured length and which function each place uses (and why `check` keeps measured); first control number effect on numbers; hide from reports effects (none outside lists, S5); import notes and out-of-range handling; overlay and sync keys; surfaces without a new tool (count 63); no new check rule; format unchanged. Consequences: print sheets show the first number through core but not partial flags until core draws them; the IOF XML carries none of it except the reported length; an older program refuses a file with new keys. Mark each statement *(user)* or *(Claude's call)*: the scope "secondary title, length override, load, hide from reports, first control number, begin/end flagging" is *(user, spec)*, the rest *(Claude's call)*. Source: this plan. Run `unslop` and `humanizer` over ADR, changelog and manual.
- [ ] **Step 2: Update** the other files; both languages equal; roadmap and spec status.
- [ ] **Step 3: Counts and badges.** `scripts/check.sh tests --fix`, `bash scripts/badges.sh`.
- [ ] **Step 4: Run the gates**: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `scripts/check.sh`, `scripts/check.sh doc coverage msrv complexity hack architecture`, `scripts/check.sh sbom`, `scripts/check.sh tests budget`; exit 0 each. `FREEMAPPER_PRINT=… scripts/e2e.sh`.
- [ ] **Step 5: Commit** `docs: ADR 0110 and manual for course data and partial flagging`.
- [ ] **Step 6: Final review** of the branch by a fresh reviewer (`superpowers:requesting-code-review`) with the Review Focus list; fix findings; merge `main` into the branch if it moved and rerun the gates; merge `--no-ff` to `main`; `cargo clean` in the worktree and the main checkout; remove the worktree; check both READMEs for currency; push `main` to `origin` and `github` (project rules). A release (0.20.0, new user-visible functionality) follows the project rule once CI on `main` is green, unless 0.19.0 is still waiting for the user's click-through (memory note: print and start page); then S4 goes into the same release.

## Self-review

- **Spec coverage.** Secondary title, length override, load, hide from reports, first control number (Tasks 2, 4 to 10), leg flagging none/all/begin/end (Tasks 3 to 10, with `middle` added and the bend requirement stated), `info` and reports use them (Tasks 7, 8; reports are S5 and skip hidden courses), import notes removed (Task 4), round trip on a fixture (Tasks 4, 5), sync (Task 6), editor, CLI, MCP with parity (Tasks 8 to 10), ADR, glossary, manual, AGENTS.md, changelog pair, `tests.json`, badges, e2e (Tasks 10, 11), pin (Task 1).
- **Deviations from the spec text.** `taped` is not turned into an enum; a second field plus the `Flagging` operation type does the same without a format change (reasons in the design section). The spec's "length override replaces the computed length in reports and exports only when set" is read as: reported length everywhere except `check` and `score`.
- **Type consistency.** `FlagPart { kind, bend: u16 }` (Task 3) is what Tasks 4 to 7 and 9 use; `Flagging` is only the argument of `set_leg` and the accessors; `CourseDetails` (Task 7) is what Tasks 8 and the editor's op endpoint fill; `course_reported_length_m` (Task 7) is the one function Tasks 8 and 9 call for display; the kind code `(u8, usize)` of sync (Task 6) matches 0 beginning, 1 end, 2 middle in that task only.
- **Open points for the builder.** Whether core's fixture `course-data.ppen` imports as is (Task 4 Step 1); the exact TOML shape serde gives `flag_part` (Task 3); what `set_leg_op` does today with an absent `taped` (Task 8); where the CLI `cli-info-course` Fluent entries live; the real tool count (63 at writing).
