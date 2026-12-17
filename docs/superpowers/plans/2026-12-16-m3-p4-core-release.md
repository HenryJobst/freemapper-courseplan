# M3 P4: core release Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans. Steps use checkbox (`- [ ]`) syntax.

## Open questions for the user

Answer before group B0. Q2 can also be answered later; it only holds back the release notes' claim "checked in Purple Pen".

**Q1. Where does a map issue point sit in a course?** In Purple Pen it is the first item of the course, *before* the start: `ChangeEvent.AddStartOrMapIssueToCourse` puts it first and the start second, and the leg between them is the marked route to the start. courseplan (ADR 0129) has it *after* the start, in the middle of a course. Reading the code (not run), a Purple Pen course `[map issue, start, …]` imports with the two swapped: the issue point becomes the start and the real start becomes a `MapIssue` control (`ppen_import.rs:334`, `inner_issue_points`).
- (a, proposed) Follow Purple Pen. The course gets a map issue point before its start; `course issue` places it there. Mid-course points in existing project files still load, and the `.ppen` export leaves them out with a note.
- (b) Keep both places as equal features. Fix only the import. Mid-course points are then also written to `.ppen`, although Purple Pen's own editor cannot create them.

**Answered 2026-12-16 *(user)*:** a map exchange inside a course needs no map issue point. The map issue point belongs to the start and may be before it (as in Purple Pen) or directly after it, as equal features. A new point further back is refused; an old one still loads and the export leaves it out with a note. Recorded in ADR 0131; group B0 below follows it.

**Q2. Can you save one file in Purple Pen 4.0?** No fixture from Purple Pen holds a rectangle, an ellipse, a text line before or after a description, a custom control text, a map issue point or changed appearance settings. The design asks for a real file or a hand-made one checked in Purple Pen. One event with one of each is enough. Without it the fixtures are written by hand from Purple Pen's `EventDB.cs` and stay marked "not opened in Purple Pen", as `course-data.ppen` is in core. (Proposed: yes, plus one look at the file our export writes.)

---

**Goal:** A Purple Pen event keeps its rectangles and ellipses, punch patterns and punch card, custom symbol texts and description settings, appearance, text lines and map issue point through courseplan, in both directions, and a new `.ppen` can hold all of them.

**Architecture:** Core 0.47.0 gains two `Special` variants and a side structure `PpenExtras` beside the existing event, the same pattern as `SpecialStyles` (core ADR 0054), so no existing struct or function signature changes. courseplan stores the values in its model, fills `PpenExtras` on export, and adds CLI, MCP and editor operations. freemapper-print gets the data in `event.ppen`; drawing most of it is work in freemapper-print.

**Tech Stack:** Rust 2024, `quick-xml` reader and patch writer of `freemapper-course`, `freemapper-render`, courseplan's existing `edit::apply`, sync field model and parity registry.

**Spec:** `docs/superpowers/specs/2026-12-16-m3-special-objects-design.md` (part P4); roadmap items A1 (text lines), A8, A9, A10, B2.

**Source of the XML:** Purple Pen `src/PurplePenCore/EventDB.cs`, `SpecialColor.cs`, `ChangeEvent.cs`, `DescriptionFormatter.cs`, `SymbolDB.cs` at commit `201417f97bb69302e3e0db123f428870e0914515` (the commit core audits against, BSD), the attribute audit `RULES` in core `crates/freemapper-course/tests/purple_pen_strict.rs`, and core fixture `sampleevent8.ppen`.

## Where things stand (core v0.46.0, courseplan 0.28.0, freemapper-print 0.20.0)

| Item | Core reads | Core writes | `.ppen` XML | Print uses | courseplan change |
|---|---|---|---|---|---|
| Rectangle, ellipse | no: `UnknownElement` (`ppen/mod.rs:116` `KNOWN_SPECIALS`) | patch keeps them verbatim; scratch cannot (`model.rs:500` has no variant) | `special-object kind="rectangle"\|"ellipse"`, `appearance line-kind color line-width gap-size dash-size` (+ `corner-radius` on rectangle), two `location`, `courses` | nothing | two `SpecialObject` variants |
| Punch pattern | no (listed as known child, `ppen/mod.rs:203`) | patch keeps (`write/patch.rs:691` rank) | `control/punch-pattern size="7"`, text: `size` rows of `0`/`1` | nothing | `Control.punch` |
| Punch card | no | patch keeps the whole `event`; scratch writes none (`write.rs:896`) | `event/punch-card rows columns left-to-right top-to-bottom` | nothing | `Event.punch_card` |
| Custom symbol text and key | no | patch keeps | `event/custom-symbol-text iof-2004-ref show-key` with `text lang [plural gender case modified-case]` | nothing (built-in texts only) | `Event.descriptions.symbols` |
| Description standard, language, colour | standard read per description (`ppen/mod.rs:871`); language and colour not | scratch: `ScratchOptions` (`write.rs:100`), courseplan hardcodes 2018 (`ppen_export.rs:332`); patch keeps | `event/standards description="2004"\|"2018"`, `event/descriptions lang color` | standard via the description; language from its own layout | `Event.descriptions` |
| Appearance | only `scale-sizes`, `scale-sizes-circle-gaps` (`ppen/mod.rs:876`) | scratch writes empty `<course-appearance />`; patch keeps | `event/course-appearance` (17 attributes, see `RULES`), `event/descriptions color`, `event/ocad overprint-colors` | item scaling only | `Event.appearance` |
| Text lines | no | patch keeps (`patch.rs:691`) | `control/description-text-line location="before"\|"after"`, the same under `course-control` | nothing | on controls, start, finish and visits |
| Own text of a control | no | patch keeps | `control/description-text` | nothing | with the text lines |
| Map issue from scratch | reads as `Start` + note `MapIssueAsStart` (`ppen/mod.rs:1614`) | scratch cannot: `map_issue` all false (`write.rs:273`), `control_element` writes `kind="start"` (`write.rs:968`); patch keeps a base one (`patch.rs:245`) | `control kind="map-issue" map-issue-location="beginning"\|"middle"\|"end"`, `description box="all"` | draws it as a start | see Q1 |

Two corrections to the design: Purple Pen has **no fill** on rectangles or ellipses, so none is built. "Key" is the `show-key` flag of a custom symbol text, not a separate setting.

courseplan needs no format version change: `FORMAT_VERSION` stays 1 (rule of ADR 0107, 0116, 0129); an older release refuses a file with new keys as unknown.

## Global Constraints

- Strict TDD for readers and writers. Every new `.ppen` output passes core's `purple_pen_strict.rs` check.
- Write no XML that the named source or a fixture does not support.
- No existing public signature, struct field or `ControlKind` variant in core changes. New `Special` variants only.
- `freemapper-course` and `freemapper-render` belong to the freemapper-print session: agree the change with it over SendMessage before core code (core CLAUDE.md).
- Core work starts from `github/main` of freemapper-core (its local `main` may be behind). Core `main` gets the tag `v0.47.0`; courseplan never merges with a `[patch]` to a local path.
- Core: `cargo fmt`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, `cargo test --workspace --all-features`, `scripts/check.sh`. courseplan: the same without `--all-features`, plus `scripts/check.sh`.
- courseplan: Fluent texts in `en` and `de` in the same commit; CLI command, MCP tool and editor operation for every function (parity tests); `--json` equals the MCP answer; glossary row first; ADR per feature; both changelogs; manual, AGENTS.md and README pair; `unslop` and `humanizer` on user text.
- Positions are map millimetres, y down. Appearance lengths are millimetres as Purple Pen stores them.
- Disk is tight: build one repository at a time with `CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0`, run `df -h` before each full run, `cargo clean` before switching repository and before removing a worktree.
- Commit messages end with the two attribution lines of the session that executes the plan.

## Review Focus

- A project linked to a `.ppen` before this release, exported or synced after it: the file's punch patterns, texts and appearance must be taken over, never deleted (the column F and gap losses of 0.19.0 and 0.20.0 were this mistake). Test in Task B2.3, repeated in B3 and B4.
- Changing the item scaling of a file with circle gaps: Purple Pen looks them up under a new scale key, so they must be rewritten there. Test in Task A4.
- Text lines and symbol texts with `<`, `&`, line breaks, or 10 000 characters: escaped and round-tripped, or refused with a clear message, never a broken file. Test in Task A5.
- `event transform --rotate` or `special rotate` on a rectangle or ellipse: Purple Pen's shapes are axis-parallel, so it is refused as for images, and nothing moves. Test in Task B1.2.
- A punch pattern whose text is shorter than `size * size`, or `size` 0 or 1000: the reader refuses it with an error, no panic and no large allocation. Test in Task A3.

---

# Part A: freemapper-core, release v0.47.0

One branch `feat/ppen-parity-p4` from `github/main` in a worktree. Paths in this part are relative to freemapper-core.

## Task A0: agree with the owner

- [ ] Send freemapper-print the API of Tasks A1, A2 and A3 (SendMessage) and the list "For the siblings" below; wait for its answer; note the agreement in the courseplan design with *(agreed with freemapper-print)*.

## Task A1: rectangle and ellipse

**Files:** `crates/freemapper-course/src/model.rs`, `src/ppen/mod.rs`, `src/ppen/write.rs`, `src/ppen/write/patch.rs`; tests `tests/special_kinds.rs`, `tests/purple_pen_strict.rs`.

**Interfaces:**
- Produces: `Special::Rectangle { id: Option<u32>, from: P, to: P, corner_radius_mm: f64, courses: CourseFilter }` and `Special::Ellipse { id: Option<u32>, from: P, to: P, courses: CourseFilter }`.
- The look is `SpecialStyles.lines[index]: LineAppearance`, unchanged type.

- [ ] **Step 1: tests (red).** `reads_a_rectangle_with_look_and_corner_radius` (kind `dashed`, colour `0,1,1,0`, width 0.6, gap 0.4, dash 1.5, radius 2 give exactly those values and no `UnknownElement` note); `reads_an_ellipse`; `a_rectangle_without_two_locations_is_noted` (`special:rectangle without a box`); `scratch_writes_rectangle_and_ellipse` (attribute order `line-kind color line-width [gap-size] [dash-size] [corner-radius]`; a shape without a style gets `single purple 0.35`); `patch_changes_only_the_moved_rectangle` (all other bytes identical); `patch_adds_and_deletes_an_ellipse`. Rewrite the two tests that expect the rectangle to stay unread (`special_kinds.rs:282`, `:766`) and drop `special:rectangle`/`special:ellipse` from `read_ppen.rs:468`.
- [ ] **Step 2:** `cargo test -p freemapper-course rectangle ellipse` fails.
- [ ] **Step 3:** implement; `points()` counts 2; extend `id`, `courses`, `courses_mut`, `map_points`; `LineAppearance` of a shape without `appearance` reads as for a line.
- [ ] **Step 4:** tests pass.
- [ ] **Step 5: commit** `feat(course): read and write rectangle and ellipse specials`.

## Task A2: the overprint draws them

**Files:** `crates/freemapper-render/src/overprint/mod.rs` (the special `match` ending at :773 and `special_points` :911).

- [ ] **Step 1: tests (red).** `a_rectangle_is_drawn_as_a_closed_line_in_the_upper_layer`, `an_ellipse_is_drawn_inside_its_box` (all points within the box, its four extremes on the edges), `a_rectangle_of_another_course_is_not_drawn`.
- [ ] **Step 2:** fail. **Step 3:** draw with the course line width, square corners; the look and the radius are ignored, as the look of lines is (core ADR 0054). Put both on the layer where `Special::Line` goes. **Step 4:** pass.
- [ ] **Step 5: commit** `feat(render): draw rectangle and ellipse specials`.

## Task A3: `PpenExtras` and reading it

**Files:** create `crates/freemapper-course/src/extras.rs`; modify `src/lib.rs`, `src/ppen/mod.rs`; fixture `tests/fixtures/courses/ppen/extras.ppen` (hand-made from `EventDB.cs`, or the user's file of Q2) with its row in the fixtures README; tests `tests/read_ppen.rs`.

**Interfaces (Produces):**

```rust
pub struct PpenExtras {
    pub event: EventExtras,
    pub controls: BTreeMap<usize, ControlExtras>,      // index into CourseEvent::controls
    pub stops: BTreeMap<(usize, usize), StopExtras>,   // (course index, stop index)
}
pub struct EventExtras {
    pub description_standard: Option<String>,
    pub description_lang: Option<String>,
    pub appearance: Option<Appearance>,
    pub punch_card: Option<PunchCard>,
    pub symbol_texts: Option<Vec<CustomSymbol>>,
}
pub struct CustomSymbol { pub iof_ref: String, pub show_key: bool, pub texts: Vec<SymbolText> }
pub struct SymbolText { pub lang: String, pub plural: bool, pub gender: String, pub case: String, pub modified_case: String, pub text: String }
pub struct PunchCard { pub rows: Option<u32>, pub columns: Option<u32>, pub left_to_right: Option<bool>, pub top_to_bottom: Option<bool> }
pub struct PunchPattern { pub size: u8, pub dots: Vec<bool> }   // row by row, size * size
pub struct ControlExtras { pub punch: Option<PunchPattern>, pub description_text: Option<String>, pub text_before: Option<String>, pub text_after: Option<String>, pub map_issue: Option<MapIssueAt> }
pub struct StopExtras { pub text_before: Option<String>, pub text_after: Option<String> }
pub enum MapIssueAt { Beginning, Middle, End }
pub struct Appearance {
    pub circle_size_ratio: Option<f64>, pub line_width_ratio: Option<f64>, pub center_dot_mm: Option<f64>,
    pub number_size_ratio: Option<f64>, pub number_bold: Option<bool>, pub number_font: Option<String>,
    pub number_outline_mm: Option<f64>, pub auto_leg_gap_mm: Option<f64>, pub scale_sizes: Option<ItemScaling>,
    pub blend: Option<PurpleBlend>, pub purple_cmyk: Option<[f64; 4]>,
    pub descriptions_purple: Option<bool>, pub ocad_overprint: Option<bool>,
}
pub enum PurpleBlend { Off, Blend, Layer { map_layer: i32 } }
pub fn read_ppen_full(bytes: &[u8]) -> Result<(RawEvent, SpecialStyles, PpenExtras), CourseError>;
```

All types derive `Debug, Clone, PartialEq`; the structs also `Default` except `CustomSymbol`, `SymbolText`, `PunchPattern`. Attribute names map one to one to `RULES`; `purple_cmyk` is set only when all four `purple-*` attributes are present; `blend-purple`/`blend-style`/`lower-purple-layer` give `blend`; an absent attribute is `None`.

- [ ] **Step 1: tests (red).** On `sampleevent8.ppen`: `reads_the_punch_pattern_of_control_38` (size 7, first row `0100010`); `reads_punch_card` (3, 8, true, false); `reads_custom_symbol_text` (`6.2`, `show_key` false, `en` "garden flamingo", `en` plural "special items"); `reads_standard_language_and_appearance` ("2018", "en", `scale_sizes` None-variant, `auto_leg_gap_mm` 3.5, `blend` Off, `descriptions_purple` false, `ocad_overprint` false). On `extras.ppen`: `reads_text_lines_of_control_and_stop`, `reads_description_text`, `reads_map_issue_and_its_location`. Guards: `a_short_punch_pattern_is_an_error`, `punch_pattern_size_over_32_is_refused`, `old_style_symbol_text_reads_as_english` (text directly inside `custom-symbol-text`, as `EventDB.cs` reads it), `extras_text_counts_against_the_text_budget`.
- [ ] **Step 2:** fail. **Step 3:** implement; `read_ppen` and `read_ppen_styled` return exactly what they did (assert with one equality test). **Step 4:** pass.
- [ ] **Step 5: commit** `feat(course): read punch data, description settings, texts and appearance`.

## Task A4: write and patch the event settings

**Files:** `src/ppen/write.rs`, `src/ppen/write/patch.rs`, `src/ppen/write/base.rs` if the `event` object needs child spans; tests `tests/write_ppen.rs`, `tests/patch_ppen.rs`, `tests/purple_pen_strict.rs`.

**Interfaces (Produces):**

```rust
pub fn write_ppen_full(event: &RawEvent, styles: &SpecialStyles, extras: &PpenExtras, options: &ScratchOptions) -> Result<Written, PpenWriteError>;
pub fn write_ppen_patch_full(base: &[u8], event: &RawEvent, styles: &SpecialStyles, extras: &PpenExtras, options: &PatchOptions) -> Result<Written, PpenWriteError>;
```

Meaning, to be stated in the doc comments: a `None` field of `EventExtras` keeps what the file has (scratch: today's output); `Some` makes the file say exactly that (`symbol_texts: Some(vec![])` removes all). In a scratch file `description_standard` and `description_lang` override `ScratchOptions`.

Child order of `event` (Purple Pen's writer): `title notes map standards all-controls print-area numbering punch-card course-appearance descriptions ocad custom-symbol-text livelox`. Write `modified-case`, the name Purple Pen reads.

- [ ] **Step 1: tests (red).** `scratch_writes_the_event_settings_and_reads_them_back`; `empty_extras_write_the_same_bytes_as_today` (scratch and patch); `patch_keeps_unknown_appearance_attributes`; `patch_replaces_only_the_changed_symbol_text`; `patch_with_new_item_scaling_rewrites_circle_gaps` (base with gaps at 1:4000, `scale_sizes: RelativeToMap`: re-reading gives the same gaps, `scale-sizes-circle-gaps="true"`); the strict check on every output.
- [ ] **Step 2:** fail. **Step 3:** implement; the gap keys and `course_obj_ratio` of the written file use the scaling being written. **Step 4:** pass.
- [ ] **Step 5: commit** `feat(course): write and patch the event settings of a .ppen`.

## Task A5: write and patch control and stop extras

**Files:** as A4.

Meaning: an entry in `controls` or `stops` is the whole truth for that object (a `None` field removes the element); an object without an entry keeps what the file has.

- [ ] **Step 1: tests (red).** `scratch_writes_punch_texts_and_lines` (element order `code location description punch-pattern gaps circle-gaps description-text description-text-line`, punch rows on their own lines as Purple Pen writes them); `patch_removes_a_text_line_named_by_an_entry`; `patch_without_entry_keeps_the_lines`; `markup_characters_and_line_breaks_round_trip`; `an_over_long_text_is_refused` (`PpenWriteError::Limit`); `a_punch_pattern_with_wrong_length_is_refused`.
- [ ] **Step 2:** fail. **Step 3:** implement. **Step 4:** pass.
- [ ] **Step 5: commit** `feat(course): write punch patterns and description texts`.

## Task A6: map issue point from scratch

**Files:** `src/ppen/write.rs`, `src/ppen/write/patch.rs`.

`ControlExtras.map_issue = Some(_)` on a control of kind `Start` makes it a map issue point: `kind="map-issue"`, `map-issue-location`, one description box (`13.6` when the control has none), no special treatment in `ControlKind`. It sets the writer's `map_issue` flag, so the leg from it counts as flagged.

- [ ] **Step 1: tests (red).** `scratch_writes_a_map_issue_before_the_start` (course `[issue, start, control, finish]`, strict check passes, reading back gives the note `MapIssueAsStart` and `map_issue: Some(Beginning)`); `patch_adds_a_map_issue_to_a_course`; `the_leg_from_a_map_issue_is_noted_as_flagged`; `map_issue_on_a_normal_control_is_refused`.
- [ ] **Step 2:** fail. **Step 3:** implement. **Step 4:** pass.
- [ ] **Step 5: commit** `feat(course): write a map issue point from scratch`.

## Task A7: documents and release

- [ ] ADR 0059 (rectangle and ellipse, and their drawing), ADR 0060 (`PpenExtras`), ADR index, glossary rows, `CHANGELOG.md` and `CHANGELOG.en.md` with a "Changed" entry that says: exhaustive matches on `Special` need two more arms; `unslop`, `humanizer`.
- [ ] All gates, `scripts/check.sh tests --fix`, final review, merge `--no-ff`, version 0.47.0, `cargo update -w`, tag `v0.47.0`, push `main` and tag to `origin` and `github`, CI green, `cargo clean`, remove the worktree, tell freemapper-print and freemapper.

## For the siblings

- **freemapper-print** (owner of `freemapper-course` and `-render`): two new `Special` variants (its matches in `sheet/course_sheet.rs` and `courses.rs` have `_` arms, so it should compile unchanged; verify on the branch with a `[patch]` build when disk allows). After raising the pin, rectangles and ellipses are drawn by core's overprint. To draw the rest it needs `read_ppen_full`: text lines and own control texts and the symbol key in the descriptions, punch patterns and punch card, appearance. A map issue point before the start reads as a second `Start` stop; check that the sheet shows one start triangle.
- **freemapper**: does not use `freemapper-course`. Nothing to do; it moves to v0.47.0 when it likes.

---

# Part B: freemapper-courseplan

One branch per group, merged and released on its own. Order B0, B1, B2, B3, B4, B5. B0 needs no core release. Every task ends with `cargo test --workspace` green and a commit; the last task of each group does documents (ADR, glossary, manual, AGENTS.md, changelogs, `scripts/check.sh tests --fix`, `sbom --fix`), gates, review, merge and push.

Shared rules for B1 to B5:
- New fields go through model, validation, `edit.rs`, `ppen_import.rs`, `ppen_export.rs` (and `ppen_export/overlay.rs` for index mapping), `sync/{fields,view,matching,apply,decide}.rs`, CLI, `mcp.rs`, `parity_tests.rs`, editor, AGENTS.md.
- `PpenExtras` keys are indices of the *raw* event. The import turns them into control codes and `(course name, stop)` right after `read_ppen_full`, before `fit`.
- Take-over marker: `Sources.ppen_extras: u32` (default 0, skipped when 0). Level 1 = texts and description settings (B2), 2 = punch (B3), 3 = appearance (B4). For a linked project below a level, export and sync take that level's values from the file first, with a note, then set the level. The export passes no entry for values of a level not held.

## Group B0: map issue point before the start (release 0.28.1)

### Task B0.1: import and export keep start and issue point apart

**Files:** `crates/freemapper-courseplan-model/src/{types,validate}.rs`, `crates/freemapper-courseplan/src/{ppen_import,ppen_export,report}.rs`, `ppen_export/overlay.rs`; tests `crates/freemapper-courseplan/tests/{ppen_import,ppen_export,ppen_sync}.rs`.

**Interfaces (Produces):** `Course.map_issue: Option<IssueLead>` with `pub struct IssueLead { pub code: ControlCode, pub bends: Vec<MapPoint>, pub leg_gaps: Vec<LegGap> }`. The code names a control of kind `MapIssue`; the leg from it to the start is a marked route.

- [x] **Step 1: tests (red).** Fixture helper `with_leading_map_issue()` (lincoln-park, issue point as first course-control, start second). `a_leading_map_issue_keeps_the_real_start` (course start is the file's start, `map_issue` names the issue control); `linked_export_of_a_leading_issue_is_byte_identical`; `new_file_export_notes_map_issue_not_written_and_keeps_the_start`; `sync_takes_a_moved_issue_point`; `length_report_excludes_the_leg_to_the_start` (same length as without the point).
- [x] **Step 2:** fail (the first test showed the swap). **Step 3:** implement; a course is `[issue?, start, …, finish]`; the sync compares the lead as the field `course/<name>/map_issue`. **Step 4:** pass.
- [x] **Step 5: commit** `fix(ppen): keep the real start of a course with a map issue point before it`.

### Task B0.2: operation and editor

**Interfaces:** `edit::add_issue_lead`, `edit::remove_issue_lead`; `course issue NAME (--before-start | --after-start) (--at X,Y | --remove)` and `set_map_issue {before_start | after_start}`; `--after N --remove` removes an old point further back. A second point and a point further back are refused.

- [x] Tests (red): edit, CLI and MCP JSON equality, editor overlay and print preview, browser test `tests/e2e/map-issue.test.mjs`. Implement, ADR 0131, documents. The release is made after the merge.

## Group B1: pin core 0.47.0, rectangle and ellipse

### Task B1.1: raise the pin

- [ ] Set every `freemapper-*` tag in `Cargo.toml` to `v0.47.0`, `cargo update -w`, add the arms the new variants need (`ppen_import.rs`: skip with a note until B1.2), all gates, commit `chore(deps): freemapper-core v0.47.0`.

### Task B1.2: the two special objects

**Interfaces (Produces):** `SpecialObject::Rectangle { id, ppen_id, from, to, corner_radius_mm: f64, appearance: Option<LineAppearance>, courses }` and `SpecialObject::Ellipse { id, ppen_id, from, to, appearance, courses }`, ids `RECT<n>`, `ELLIPSE<n>`; `add_special` kinds `rectangle`, `ellipse` with `from`, `to`, `corner_radius_mm?` (0 to 50, rectangle only); `set_line_appearance` accepts both; CLI `special add --kind rectangle|ellipse --from X,Y --to X,Y [--corner-radius MM]`.

- [ ] Tests (red): import of `extras.ppen` shapes with look; export scratch and linked round trip; `sync_merges_a_moved_rectangle_with_a_recoloured_one`; `rotate_refuses_rectangle_and_ellipse_and_changes_nothing` (both `special rotate` and `event transform --rotate`); `stretch_scales_corners_not_line_width`; `line_style_applies_to_an_ellipse`; JSON equality.
- [ ] Implement. Editor: draw both (overlay and `editor/print_layer.rs`), two entries in the add menu, the existing "Look" block.
- [ ] `print/mod.rs` (ADR 0124): warn that freemapper-print draws these only from the first release built on core 0.47; name that version once freemapper-print states it. Test `print_warns_for_a_rectangle_with_an_old_print`.
- [ ] ADR 0132, documents, roadmap B2 done, gates, release 0.29.0.

## Group B2: description sheet texts and settings

### Task B2.1: text lines and own control text

**Interfaces (Produces):** `pub struct SheetText { pub text: Option<String>, pub before: Option<String>, pub after: Option<String> }` (at most 200 characters each, `|` or newline kept as given), as `sheet: SheetText` on `Control`, `SpecialObject::Start`, `SpecialObject::Finish`; `CourseControl.sheet_before`, `.sheet_after: Option<String>`. CLI `control text CODE [--text T] [--before T] [--after T] [--clear]`, `special text-lines ID …`, `course text NAME --after N [--before T] [--after-line T] [--clear]`; MCP `set_control_text`, `set_special_text_lines`, `set_visit_text`.

- [ ] Tests (red): set, clear, too long refused; import and both exports round trip; sync field keys `control/<code>/sheet/{text,before,after}` and `course/<name>/sheet/<code>/{before,after}` merge independently; `duplicate_course` copies visit lines.
- [ ] Implement, editor fields in the control and visit panels, commit.

### Task B2.2: description standard, language, custom symbol texts

**Interfaces (Produces):** `Event.descriptions: Option<DescriptionSettings { standard: Option<DescriptionStandard /* "2004" | "2018" */>, language: Option<String>, symbols: Vec<CustomSymbolText { symbol: String, show_key: bool, texts: Vec<SymbolTextEntry> }> }>`; `SymbolTextEntry` mirrors core `SymbolText`. CLI `event descriptions [--standard 2004|2018] [--language xx]`, `event symbol-text SYMBOL --lang xx --text T [--plural] [--key|--no-key] | --remove`; MCP `set_description_settings`, `set_symbol_text`.

- [ ] Tests (red): `scratch_export_uses_the_standard_and_language` (absent: 2018 and the program language, as today); `import_of_sampleevent8_reads_the_flamingo_text`; `symbol_text_round_trips_both_exports`; standard 2004 maps the columns through `ppen_columns` and notes what 2004 cannot hold; unknown symbol id refused; sync key `event/symbol-text/<symbol>`.
- [ ] Implement, editor "Descriptions" dialog, commit.

### Task B2.3: take-over of linked projects (level 1)

- [ ] Tests (red): `a_project_linked_before_keeps_the_files_texts_on_export` and `…_on_sync` (marker 0, file has lines and symbol texts: they are in the project and unchanged in the file; a note says so; marker 1); `after_take_over_a_cleared_line_is_removed_from_the_file`.
- [ ] Implement in `ppen_course_data.rs`, then documents, ADR 0133, roadmap A1 and A9 done, gates, release.

## Group B3: punch patterns and punch card

**Interfaces (Produces):** `Control.punch: Option<Punch>` stored as rows of `0`/`1` (`punch = ["0100010", …]`, square, 1 to 32); `Event.punch_card: Option<PunchCard { rows: Option<u32>, columns: Option<u32>, left_to_right: Option<bool>, top_to_bottom: Option<bool> }>` (rows and columns 1 to 16; an absent value stays absent, so Purple Pen keeps its default). CLI `control punch CODE --rows 0100010,… | --clear`, `event punch-card --rows N --columns N [--left-to-right B] [--top-to-bottom B] | --none`; MCP `set_punch_pattern`, `set_punch_card`.

### Task B3.1: model, operations, round trip
- [ ] Tests (red): ragged or non-square rows refused; import of `sampleevent8` control 38; both exports; sync key `control/<code>/punch`, `event/punch-card`; `renumber_controls` keeps the pattern with the control; take-over level 2 (same two tests as B2.3).
- [ ] Implement, commit.

### Task B3.2: editor and check
- [ ] Editor: a dot grid in the control panel, a punch card form. `check`: the Purple Pen audit "missing punch patterns" (ADR 0112) as a `wkb2026.audit.*` hint, only when at least one control has a pattern; test both cases.
- [ ] Documents, ADR 0134, roadmap A8 done, gates, release.

## Group B4: appearance

**Interfaces (Produces):** `Event.appearance: Option<Appearance>`, the fields of core `Appearance` under the same names, `scale_sizes` as `"none" | "relative_to_map" | "relative_to_15000"`. Ranges: ratios 0.1 to 10, lengths 0 to 20 mm, CMYK 0 to 1, number font `Roboto` or `Arial`. CLI `event appearance [--circle-size F] [--line-width F] [--center-dot MM] [--number-size F] [--number-bold B] [--number-font F] [--number-outline MM] [--leg-gap MM] [--scale-sizes K] [--blend off|blend|layer [--layer N]] [--purple C,M,Y,K | --default-purple] [--descriptions-purple B] [--ocad-overprint B] [--reset]`; MCP `set_appearance` with the same fields.

### Task B4.1: model, operations, round trip
- [ ] Tests (red): out of range refused and nothing changed; both exports; `export_uses_the_project_scaling_for_gaps_and_numbers` (change `scale_sizes` on a linked file, re-import: same gaps and number places); sync key `event/appearance/<field>`; take-over level 3.
- [ ] Implement; `to_raw_in` takes the scaling from `event.appearance` before the base file's. Commit.

### Task B4.2: editor and documents
- [ ] "Appearance" dialog. The manual says that courseplan stores these settings and Purple Pen applies them, and that neither the editor preview nor freemapper-print draws them yet. ADR 0135, roadmap A10 done, gates, release.

## Group B5: map issue point written from scratch

### Task B5.1
**Interfaces:** `Control.issue_at: Option<IssueAt>` (`beginning` default and skipped, `middle`, `end`) on `MapIssue` controls; the export adds `ControlExtras.map_issue` for every issue lead and drops `MapIssueNotWritten` for leads. A mid-course point (old project files) keeps the note.

- [ ] Tests (red): `a_new_issue_point_is_in_the_new_ppen` (re-import gives the same lead and start); `middle_location_survives`; `a_mid_course_point_is_still_noted`; `print` writes an `event.ppen` with the point.
- [ ] Implement, ADR 0129 amended by ADR 0136, AGENTS.md (remove the "only into a file that already has it" limit), roadmap note, mark M3 done, gates, release.

---

## Coverage of the design's P4

| Design | Tasks |
|---|---|
| rectangle and ellipse | A1, A2, B1 |
| punch pattern and punch card (A8) | A3 to A5, B3 |
| custom symbol text, key, standard (A9) | A3, A4, B2 |
| appearance (A10) | A3, A4, B4 |
| text lines (A1 rest) | A3, A5, B2 |
| map issue writer (found in P2) | A6, B0, B5 |

Not covered, on purpose: the description kind (symbols, text or both) per course, which the patch keeps and a new file writes as symbols; automatic leg gaps; any new print layout.
