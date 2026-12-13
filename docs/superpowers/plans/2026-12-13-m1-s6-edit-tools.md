# M1 S6: Editing Tools Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The everyday editing tools of Purple Pen exist in library, CLI, MCP and editor: duplicate a course, number controls automatically, remove unused controls, move a shared control here or everywhere, and control code rules with swap on conflict.

**Architecture:** Each tool is one function in `crates/freemapper-courseplan/src/edit.rs` (or a new `edit/` submodule when `edit.rs` grows), wrapped by `apply` so a refused change leaves the event as it was. The MCP tool calls it; the CLI subcommand calls it; the editor reaches it through `runOp` with the MCP tool name (as `set_control_code` does today).

**Spec:** `docs/superpowers/specs/2026-11-30-m1-lossless-roundtrip-design.md` (S6); roadmap `docs/superpowers/plans/2026-11-30-purple-pen-parity-roadmap.md` (F, "Interactive", "Tools").

## Global Constraints

- Every operation exists in library, CLI (`--json`), MCP and editor with the same answer.
- Every program text exists in `de` and `en` (`i18n/<lang>/courseplan.ftl`) in the same commit; English is the reference.
- Longer texts (manual, changelog, ADR, MCP tool descriptions, CLI help) go through `unslop` and `humanizer`.
- A new term gets a row in `docs/glossary.md` before or with its code.
- Gates: `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo clippy --workspace --all-targets -- -D clippy::cognitive_complexity`, `cargo test --workspace`, `scripts/check.sh` (`tests --fix` after adding tests), `bash scripts/badges.sh`.
- Never `git stash`. Conventional Commits in English. No new dependency. Disk: run `df -h /System/Volumes/Data` before long builds.
- Existing projects must load and edit unchanged: new code rules apply to codes the user adds or changes, never to codes already in a file.
- TDD: write the failing test first for every function.

## Decisions *(Claude's call)*

- **Code rules** (`edit::check_code`): empty or white space inside (any Unicode white space or control character) is refused. A code longer than 3 characters, with a leading zero (other than "0"), or invertible (it reads as another number when turned: all digits from `{0,1,6,8,9}` and the upside-down reading differs, for example 6, 9, 68, 86, 89, 98, 106, 109, 169, 186, 189, 196, 198, 801, 806, 809, 861, 869, 891, 896, 906, 908, 916, 918, 961, 968, 981, 986, as Purple Pen warns; derive by rotating 0,1,8 to themselves, 6 to 9, 9 to 6 and comparing, palindromic-under-rotation codes such as 8, 11, 88, 69 excepted) is allowed and returned as a warning in the answer (`warnings: [{code, rule}]`, rules `too_long`, `leading_zero`, `invertible`). Rationale: score courses use longer codes, and refusing would break the working practice.
- **Swap**: `change_code` takes `swap: bool`. Without it a taken code stays `CodeTaken` (error text names `swap` as the way out). With it the two controls exchange codes everywhere (courses, score values follow the new code, accepted findings, decisions keys), through a temporary code that no control uses. Answer: `swapped_with: <code>`.
- **Move scope**: `move_control` takes `scope`: `everywhere` (default, today's behaviour) or `course` with a course name. `course` on a control that other courses also visit splits the control: a new control with the next free code (or the given `new_code`) copies kind, description and number placement of the original, stands at the new position, and replaces every visit of the original in that course only. On a control that only this course visits it is a plain move. Legs, bends, flags, gaps and accepted findings of the changed course follow the same remap rule as `remove_control` (ruling R12: a leg to or from the replaced stop loses bends and flag; check what `clear_changed_legs`/`remap_accepted_legs` do and reuse them). Answer: `code` (new or same), `split: bool`, `cleared_legs`. Individual courses only; any other course kind that visits the control refuses `scope: course` with `NotSupported`.
- **Remove unused controls**: `remove_unused_controls` removes every control (crossing points included) that no course of any kind uses, returns the removed codes. `dry_run` lists them and removes nothing. Leaves start and finish (special objects) alone.
- **Automatic numbering** (`renumber_controls`): codes `start` (default 31), `start` + 1 and so on in order of first visit when walking individual courses in event order and their controls in running order; controls visited by no individual course follow in their current order; crossing points keep their code. Codes that are invertible are skipped unless `keep_invertible` (default: skip). Refuses when a score, team or relay course uses a control (the code of a score control carries its value). Two-phase rename through temporary codes so no step collides. `dry_run` returns the mapping and writes nothing. Answer: `changes: [{from, to}]`.
- **Duplicate course** (`duplicate_course`): copies an individual or score course under a new name: controls, bends, flags, gaps, climb, print scale, course data, number placements; **not** classes (a class belongs to one course) and **not** accepted findings. The new course joins the `courses` list of every special object that lists the source (and `all` stays `all`). Name rules as `rename_course`. Other kinds: `NotSupported`.
- ADR 0114 records these rulings.

## Review Focus

- Swap of two controls that both sit in one course, in a score course (values follow codes), and where one code is a number placement or decision key.
- Split on a control visited twice by the moved course (butterfly): every visit of that course is replaced, the other courses keep the original.
- Renumber when the target code range overlaps existing codes of controls that come later in the order (no temporary collision, no lost control).
- Duplicate: the copy and the source share no mutable state; the name check is the same as rename; special objects `courses` lists stay consistent (the model validation passes).
- A project with a code longer than 3 characters loads and every other edit still works.

---

### Task 1: Code rules and swap on conflict

**Files:**
- Modify: `crates/freemapper-courseplan/src/edit.rs` (`add_control`, `change_code`, new `check_code`, `CodeWarning`), both `courseplan.ftl`, `docs/glossary.md`
- Modify: `crates/freemapper-courseplan-cli/src/mcp.rs` and `src/mcp/params.rs` (`add_control`, `set_control_code`: `swap?`, answers `warnings`, `swapped_with`), `src/edit_cmd.rs` and `src/main.rs` (`control add`, `control code --swap`), `web/js/main.js` (`changeCode`: on CodeTaken ask "Swap the codes?" with a confirm dialog; show warnings in the status line), editor i18n keys
- Tests: `crates/freemapper-courseplan/src/edit/tests.rs` (or the file the existing edit tests use), `crates/freemapper-courseplan-cli/src/editor/tests.rs`, `tests/e2e/`

- [ ] Write failing library tests: whitespace and empty refused for `add_control` and `change_code`; `"007"`, `"6"`, `"1234"` accepted with warnings; `change_code(.., swap = true)` onto a taken code swaps; without `swap` still `CodeTaken`; a score course's values follow both codes; a project loaded with code `"12 3"` still loads.
- [ ] Implement `check_code`, `CodeWarning`, `swap` in `change_code`.
- [ ] MCP, CLI and editor: pass `swap`, return `warnings`/`swapped_with`; editor asks before swapping (e2e step).
- [ ] Both languages, glossary rows (`code rule`, `swap`), gates, commit `feat(edit): code rules and swap on conflict`.

### Task 2: Move a shared control here or everywhere

**Files:**
- Modify: `crates/freemapper-courseplan/src/edit.rs` (`move_control` gets `scope: MoveScope`, new `MovedControl` result), `mcp.rs`/`params.rs` (`move_control`: `course?`, `new_code?`), `edit_cmd.rs`/`main.rs` (`control move --course NAME [--new-code CODE]`), `web/js/main.js` and the overlay drag handler (when the dragged control is visited by another course too: dialog "Move in all courses" / "Only in <course>" / cancel)
- Tests: as in Task 1

- [ ] Failing tests: split creates the control with the next free code and copies description and number; only the chosen course changes; a butterfly course replaces all its visits; sole use is a plain move; a score or team course visiting the control refuses `scope: course`; bends and flags of the replaced legs clear and `cleared_legs` names them; accepted findings of the course follow.
- [ ] Implement, reusing the remap helpers of `remove_control`.
- [ ] MCP, CLI, editor (e2e: drag a shared control, choose "only here").
- [ ] Texts, gates, commit `feat(edit): move a shared control here or everywhere`.

### Task 3: Remove unused controls and automatic numbering

**Files:**
- Modify: `crates/freemapper-courseplan/src/edit.rs` (`remove_unused_controls`, `renumber_controls`), `mcp.rs`/`params.rs` (`remove_unused_controls` with `dry_run?`; `renumber_controls` with `start?`, `keep_invertible?`, `dry_run?`), `edit_cmd.rs`/`main.rs` (`control prune [--dry-run]`, `control renumber [--start N] [--keep-invertible] [--dry-run]`, both `--json`), `web/js` (a "Tools" menu or buttons with a dry-run preview dialog and an apply step)
- Tests: as in Task 1

- [ ] Failing tests for each decision above, including the renumber collision case (codes 31..35 exist, order reverses them) and the refusal with a score course.
- [ ] Implement; the editor shows the dry-run list, then applies.
- [ ] Texts, gates, commit `feat(edit): remove unused controls and renumber controls`.

### Task 4: Duplicate course

**Files:**
- Modify: `crates/freemapper-courseplan/src/edit.rs` (`duplicate_course`), `mcp.rs`/`params.rs` (`duplicate_course`: `from`, `to`), `edit_cmd.rs`/`main.rs` (`course duplicate FROM TO`), `web/js` (button in the course panel, name prompt)
- Tests: as in Task 1

- [ ] Failing tests per the decision above (bends, flags, gaps, course data copied; classes and accepted findings not; specials follow; name taken; team/relay refused; model validation passes after the copy; editing the copy leaves the source alone).
- [ ] Implement and surface it; texts; gates; commit `feat(edit): duplicate a course`.

### Task 5: Docs, ADR, parity, close-out

**Files:**
- Create: `docs/adr/0114-editing-tools.md` (+ `docs/adr/README.md` row)
- Modify: `CHANGELOG.md`, `CHANGELOG.en.md`, `docs/manual/de.md`, `docs/manual/en.md`, `AGENTS.md` (tool count, command table, tool table), `README.md`, `README.en.md` (status, features), the operation-registry parts of `docs/superpowers/specs/...` if the spec lists S6 as open
- [ ] Update everything above, run `unslop` and `humanizer` on the prose, `scripts/check.sh` (+ `tests --fix`, `sbom --fix` if needed), `bash scripts/badges.sh`, `FREEMAPPER_PRINT=... scripts/e2e.sh`.
- [ ] Commit `docs: editing tools (ADR 0114)`.

## Final steps (controller, not a subagent)

Final review of the branch, merge with `--no-ff` into `main`, fmt/clippy/tests on `main`, README check, push `main` to `origin` and `github`, `cargo clean`, remove the worktree, release 0.23.0, update memory and GitHub issue #31 and the M1 milestone.
