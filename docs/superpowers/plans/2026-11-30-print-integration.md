# Print integration Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** `freemapper-courseplan print`, an MCP tool `print_courses` and two editor buttons print the courses of an event through the installed freemapper-print, which stays optional.

**Architecture:** A module `print` in the CLI crate (the driver crate, which may spawn programs) finds the freemapper-print binary, writes `<name>.print/event.ppen` with the existing non-linking exporter, runs `init` once and `export` every time, and reports the PDFs. The command, the MCP tool and the editor endpoints are thin callers of one function `print::run`. The layout stays in print's `freemapper-print.toml`.

**Tech Stack:** Rust 2024, clap derive, rmcp macros, axum (editor), Fluent files, plain JS in `crates/freemapper-courseplan-cli/web/`.

**Spec:** `docs/superpowers/specs/2026-11-30-print-integration-design.md` (approved 2026-11-30). Read it first; the design wins over this plan.

## Global Constraints

- Print binary lookup order: `--print-bin PATH`, env `FREEMAPPER_PRINT`, `print_path` in `settings.toml`, `freemapper-print` next to the courseplan executable, `freemapper-print` on `PATH`. Never from the map or project folder.
- Needed print version: at least 0.15.0; `freemapper-print --version` answers `freemapper-print X.Y.Z`.
- Arguments go to `std::process::Command` one by one, never through a shell. No `sudo`.
- Files: `<name>.print/event.ppen` (courseplan writes it on every run, atomically), `<name>.print/freemapper-print.toml` (created once by `init`, then print's and the person's), `<name>.print/out/` (PDFs). `<name>` is the project file name without `.courseplan.toml`.
- The `.ppen` comes from the non-linking exporter `ppen_download_text` (`export_cmd.rs`); the project's link to a Purple Pen file stays unchanged.
- Success is decided by print's exit code only. print's text is passed through unchanged and never parsed, except the address of `edit --no-browser` (pattern `http://127.0.0.1:<port>/<token>/`). PDFs are the `.pdf` files in `out/` whose modification time is after the run began.
- Exit of the command: 0 when print exits 0; 1 when print exits 1 or 2 or cannot be used; usage errors 2 (as the other commands).
- `print --reset-layout` needs `--yes`, moves `freemapper-print.toml` to `freemapper-print.toml.old`, runs `init` again.
- Program texts in `crates/freemapper-courseplan/i18n/{de,en}/courseplan.ftl`, both languages in the same commit (ADR 0022). Every `.rs` file starts with `// SPDX-License-Identifier: AGPL-3.0-or-later`.
- Source, ADRs and the plan in English; German text says "Bundesland" for a state. User-facing text goes through the `unslop` and `humanizer` skills before commit.
- Entries in `CHANGELOG.md` and `CHANGELOG.en.md` under "Unveröffentlicht"/"Unreleased". After adding tests run `git add` then `scripts/check.sh tests --fix`. After the ADR count changes run `scripts/badges.sh`.
- Dependencies at least two weeks old (ADR 0006); this plan adds none.

## File Structure

- Create `crates/freemapper-courseplan-cli/src/print/mod.rs`: `run`, `PrintOptions`, `RunReport`, `PrintError`.
- Create `crates/freemapper-courseplan-cli/src/print/locate.rs`: finding and version-checking the binary.
- Create `crates/freemapper-courseplan-cli/src/print/layout.rs`: the `.print` paths, the read-only look at `freemapper-print.toml`, the scale warning, the reset.
- Create `crates/freemapper-courseplan-cli/src/print/editor_child.rs`: starting and holding `print edit`.
- Create `crates/freemapper-courseplan-cli/src/print_cmd.rs`: the `print` command handler.
- Create `crates/freemapper-courseplan-cli/tests/support/print_stub.rs` and `tests/print.rs`: stub program and integration tests.
- Modify `main.rs` (command, help block, dispatch), `mcp.rs` and `mcp/params.rs`, `editor/mod.rs`, `web/index.html`, `web/js/{main,keys,api}.js`, both `.ftl` files, `tests/mcp.rs` (tool list), docs listed in Task 7.

---

### Task 1: Find freemapper-print

**Files:**
- Create: `crates/freemapper-courseplan-cli/src/print/mod.rs` (skeleton with `pub mod locate;` and `PrintError`), `src/print/locate.rs`
- Modify: `src/main.rs` (`mod print;`)
- Test: unit tests in `locate.rs`

**Interfaces:**
- Consumes: `update::settings_dir() -> Option<PathBuf>` (`src/update/mod.rs:199`); the settings file is `settings.toml` there (other tables must stay intact).
- Produces:
  - `pub struct PrintProgram { pub path: PathBuf, pub version: Version }` and `pub struct Version { pub major: u32, pub minor: u32, pub patch: u32 }`
  - `pub const MIN_VERSION: Version` (0.15.0)
  - `pub struct LocateInput { pub option: Option<PathBuf>, pub env: Option<OsString>, pub settings_dir: Option<PathBuf>, pub exe_dir: Option<PathBuf>, pub path_var: Option<OsString> }`
  - `pub fn locate(input: &LocateInput, probe: &dyn Fn(&Path) -> io::Result<String>) -> Result<PrintProgram, PrintError>`; `probe` runs `--version` and returns stdout (production: `Command` with a 10 s limit).
  - `pub fn parse_version(stdout: &str) -> Option<Version>`
  - `pub enum PrintError { NotFound, NotExecutable(PathBuf), VersionUnreadable(PathBuf), TooOld { found: Version, needed: Version }, … }` (more variants in later tasks), each with a Fluent id.

- [ ] **Step 1: Write failing tests** in `locate.rs`: `parse_version("freemapper-print 0.15.0\n") == Some(0.15.0)`, rejects `"freemapper-courseplan 0.18.1"` and `""`; `locate_prefers_option_over_env_over_settings_over_exe_dir_over_path` (five fake files, probe returns a valid version, the first one in order wins, then remove one by one); `relative_env_value_is_refused`; `non_executable_file_is_skipped_with_not_executable_error_when_it_is_the_only_one`; `too_old_names_both_versions` (probe answers 0.14.0); `unreadable_version` (probe answers `hello`); `map_or_project_folder_is_never_searched` (input has no field for it; assert with `path_var` containing a relative entry `.` that the entry is ignored).
- [ ] **Step 2: Run** `cargo test -p freemapper-courseplan-cli print::locate` → FAIL (module missing).
- [ ] **Step 3: Implement `locate`** per the signature: each candidate must be an absolute path to a regular file with an execute bit (Windows: extension `.exe`, `.cmd` or `.bat` exists); first candidate that exists is probed; a candidate that exists but fails the executable check yields `NotExecutable` only when no later candidate works. Read `print_path` from `settings.toml` as a `toml::Table` (`[print] path = "..."`), without touching other tables; write helper `save_print_path` is not needed in this plan.
- [ ] **Step 4: Production probe** `pub fn probe_version(path: &Path) -> io::Result<String>`: `Command::new(path).arg("--version")`, stdout piped, 10 s limit (kill on timeout; reuse `freemapper_update::ProcessRunner` if its signature fits, else a thread plus `wait_timeout`-free polling loop of `try_wait`).
- [ ] **Step 5: Run** the tests again → PASS; `cargo clippy -p freemapper-courseplan-cli --all-targets -- -D warnings`.
- [ ] **Step 6: Commit** `feat(print): find freemapper-print and check its version`.

### Task 2: Stub print and the run

**Files:**
- Create: `src/print/layout.rs`, `tests/support/print_stub.rs`; fill `src/print/mod.rs`
- Test: `tests/print.rs` (integration, uses the compiled binary through the command of Task 3) and unit tests in `layout.rs`; library-level tests of `run` in `src/print/mod.rs`

**Interfaces:**
- Consumes: `locate`/`PrintProgram` (Task 1); `ppen_download_text(project: &Path, lang: &Lang, name: &str) -> Result<(String, PpenReport), ExportError>` and `PpenReport::skipped() -> Vec<(&str, &str)>` (`export_cmd.rs`); `write_atomic`; the project's map path and map kind from the loaded project file.
- Produces:
  - `pub struct PrintOptions { pub project: PathBuf, pub course: Option<String>, pub program: PrintProgram, pub lang: Lang, pub reset_layout: bool, pub yes: bool }`
  - `pub struct RunReport { pub print_dir: PathBuf, pub pdfs: Vec<PathBuf>, pub exit: i32, pub stdout: String, pub stderr: String, pub skipped: Vec<(String, String)>, pub warnings: Vec<String> }`
  - `pub fn run(opts: &PrintOptions) -> Result<RunReport, PrintError>` (blocking; callers use `blocking`/`spawn_blocking`)
  - `layout::print_dir(project: &Path) -> PathBuf`, `layout::scale_mismatch(project_scales: &[u32], toml_text: &str) -> Option<Vec<u32>>`, `layout::reset(print_dir: &Path) -> io::Result<()>`
  - Test stub: `print_stub::write(dir: &Path, script: StubScript) -> PathBuf` makes an executable shell script (Unix) or `.cmd` (Windows) that records its arguments one per line into `<dir>/args.log`, answers `--version` with `freemapper-print 0.15.0` (overridable), and on `export` writes `<out dir>/<course>.pdf` files per a scripted list, with a scripted exit code and scripted stdout.

- [ ] **Step 1: Write failing tests** with the stub, one per line: `run_writes_event_ppen_and_runs_init_then_export` (args log is `init <dir> --map <abs map> --kind sprint --courses <abs ppen> --lang en` then `export <dir> --lang en`, exact order, absolute paths); `second_run_skips_init_and_keeps_edited_toml` (toml exists with an extra line; after the run the text is identical and no `init` in the log); `course_name_with_slash_and_accent_is_one_argument` (`--course` followed by the exact name, once); `pdfs_are_those_newer_than_the_run_start` (an old `stale.pdf` in `out/` is not listed); `exit_1_still_lists_pdfs_written_before` (stub writes one, exits 1: `report.exit == 1`, one PDF listed); `exit_0_with_notes_is_success`; `only_score_courses_stops_before_writing` (error `NothingToPrint`, no `event.ppen` written, stub never called); `score_course_skip_is_reported` (`skipped` has the course and kind `score`); `link_to_purple_pen_file_is_unchanged` (project file bytes identical before and after, which also shows no id store); `own_ppen_export_next_to_project_is_untouched`; `scale_mismatch_warns` (courses with scale 5000, toml with layouts for 4000 only → warning names 5000 and the flag `--reset-layout`); `reset_layout_without_yes_is_refused` and `reset_layout_with_yes_moves_toml_and_runs_init_again`; `lang_is_passed_to_print`.
- [ ] **Step 2: Run** them → FAIL.
- [ ] **Step 3: Implement `print_dir`** (`<project dir>/<stem>.print`, stem = file name minus `.courseplan.toml`) and `reset`.
- [ ] **Step 4: Implement `scale_mismatch`** as a read-only, tolerant look: parse the toml text with `toml::Table`, collect `print_scale` of every `[[layouts]]` (read print's manual in `../freemapper-print/docs/manual/en.md` for the exact key; a layout without `print_scale` counts as the map scale); any shape it does not understand returns `None` (no warning). Returns the scales of the courses that no layout has.
- [ ] **Step 5: Implement `run`** in the order of the design: refuse when no course can be written (`NothingToPrint`); write `event.ppen` atomically; `init` when the toml is missing (or after a confirmed reset) with absolute `--map`, `--kind <map kind of the project>` and absolute `--courses`; `export <dir>` with `--course` when given; pass `--lang` of courseplan to both; collect stdout and stderr (lossy UTF-8); list PDFs by modification time; compute warnings. `init` failing ends the run with its output in `PrintError::Init { exit, stdout, stderr }`.
- [ ] **Step 6: Run** the tests → PASS; clippy.
- [ ] **Step 7: Commit** `feat(print): write the event file and run freemapper-print`.

### Task 3: The `print` command

**Files:**
- Create: `src/print_cmd.rs`
- Modify: `src/main.rs` (variant `Print` in `enum Command` near `Export`, block in `localized_command`, arm in the dispatch), both `.ftl` files
- Test: `tests/print.rs`

**Interfaces:**
- Consumes: `print::run`, `locate`, `Failure` (`edit_cmd.rs:26`), `text(lang, id, args)`.
- Produces: `pub(crate) fn print(lang: &Lang, project: &Path, course: Option<&str>, print_bin: Option<&Path>, open: bool, reset_layout: bool, yes: bool) -> Result<(), Failure>`; Fluent ids `cli-help-print`, `cli-arg-print-project`, `cli-arg-print-course`, `cli-arg-print-print-bin`, `cli-arg-print-open`, `cli-arg-print-reset-layout`, `cli-arg-print-yes`, `print-not-found`, `print-not-executable`, `print-version-unreadable`, `print-too-old`, `print-nothing-to-print`, `print-done`, `print-pdf-line`, `print-warning-scale`, `print-reset-needs-yes`, `print-failed`.

- [ ] **Step 1: Write failing tests** in `tests/print.rs` (binary `freemapper-courseplan`, `FREEMAPPER_PRINT` pointing at the stub): `print_command_lists_pdfs_and_exits_0`; `print_exit_1_of_the_stub_gives_exit_1_and_lists_pdfs`; `missing_print_names_how_to_get_it` (exit 1, stderr has the `error:` line and the release URL `https://github.com/HenryJobst/freemapper-print/releases/latest`, no stdout); `too_old_names_both_versions`; `print_bin_option_beats_env`; `german_texts_with_lang_de`; `help_lists_print` (`--help` output has `print`); `reset_layout_needs_yes_exits_2`.
- [ ] **Step 2: Run** → FAIL.
- [ ] **Step 3: Add `Print { project, course, print_bin, open, reset_layout, yes }`** to `enum Command`, its help block and dispatch arm following `Export`; the handler builds `LocateInput` from the option, `FREEMAPPER_PRINT`, `update::settings_dir()`, the executable's folder and `PATH`.
- [ ] **Step 4: Handler output**: pass print's stdout and stderr through unchanged, then one `print-pdf-line` per PDF, then warnings and skipped courses as `print-…` lines; `--open` opens the `out/` folder with the system opener (`open`, `xdg-open`, `explorer`) through `Command` with one argument, only when a PDF exists.
- [ ] **Step 5: Add all Fluent ids in German and English**; texts longer than a phrase go through `unslop` and `humanizer`.
- [ ] **Step 6: Run** tests → PASS; run the whole CLI crate tests, clippy, `cargo fmt --all --check`.
- [ ] **Step 7: Commit** `feat(print): print command`.

### Task 4: MCP tool `print_courses`

**Files:**
- Modify: `src/mcp.rs` (tool in `#[tool_router] impl`, op function), `src/mcp/params.rs`, both `.ftl` files, `tests/mcp.rs` (`TOOLS` array and its length 55 → 56, description length test)
- Test: `tests/mcp.rs`, `tests/print.rs`

**Interfaces:**
- Consumes: `print::run`, `locate`; `resolve_project(&self.lang, &req.project)`; `blocking(lang, || …)` (`mcp.rs:79`); `reply(Answer)`.
- Produces: params `PrintCourses { project: String, course: Option<String> }` (`#[serde(deny_unknown_fields)]`); tool `print_courses`; answer JSON `{ "ok": true, "pdfs": [paths], "exit": n, "notes": "<print stdout>", "skipped": [{ "course": …, "kind": … }], "warnings": [...] }`; Fluent ids `mcp-tool-print-courses`, `mcp-param-print-courses-course`.

- [ ] **Step 1: Write failing tests**: `print_courses_returns_pdfs_and_notes` (stub, answer fields), `print_courses_error_when_print_missing` (one-sentence error naming the way to install), `print_courses_exit_1_is_an_error_result_with_pdfs_listed`, `print_courses_replaces_only_pdfs_of_the_run` (a stale PDF stays and is not listed), and the existing tool-list test with the new name.
- [ ] **Step 2: Run** → FAIL.
- [ ] **Step 3: Implement the tool** like `check`: `print_courses_op(req) -> Answer`; locate with option `None`; description text says it replaces PDFs of the same names in `<name>.print/out/` and nothing else, and that it needs freemapper-print 0.15.0 or newer. Add the row to the `AGENTS.md` tool table in Task 7.
- [ ] **Step 4: Run** `cargo test -p freemapper-courseplan-cli --test mcp --test print` → PASS; clippy.
- [ ] **Step 5: Commit** `feat(print): MCP tool print_courses`.

### Task 5: Editor endpoints and child process

**Files:**
- Create: `src/print/editor_child.rs`
- Modify: `src/editor/mod.rs` (routes, state, shutdown), `src/print/mod.rs`
- Test: `tests/editor_server.rs` (style of the existing editor server tests), unit tests in `editor_child.rs`

**Interfaces:**
- Consumes: `router(prefix, state, stop)` (`editor/mod.rs:98`), `EditorState`, `blocking_response`, `print::run`, `locate`.
- Produces:
  - `POST {prefix}/api/print` body `{ "course": null | "<name>" }` → `200 { "pdfs": [...], "notes": "...", "exit": n, "warnings": [...], "skipped": [...] }`; `409` while a run is going (one run at a time); `424` with `{ "error": "<sentence>" }` when print is missing, too old or not executable.
  - `GET {prefix}/api/print/status` → `{ "available": bool, "reason": null | "<sentence>" }` for the buttons.
  - `POST {prefix}/api/print/layout-editor` → `200 { "url": "http://127.0.0.1:<port>/<token>/" }`; starts `<print> edit <name>.print --no-browser --port 0 --lang <lang>` when no child runs, otherwise returns the same URL; runs `init` first when the toml is missing.
  - `pub struct EditorChild { … }` with `start(program, dir, lang) -> Result<EditorChild, PrintError>`, `url(&self) -> &str`, `kill(&mut self)`; `pub fn parse_address(line: &str) -> Option<String>` (finds `http://127.0.0.1:<digits>/<token>/` in a line).
  - Shutdown: `run()` kills the child after the `select!` that ends on `quit` or Ctrl+C.

- [ ] **Step 1: Write failing tests**: `parse_address` finds the URL in the English and in a German-style line and returns `None` for a line without it; `status_reports_missing_print_with_reason`; `print_endpoint_runs_stub_and_returns_pdfs`; `second_print_request_during_a_run_gets_409` (stub sleeps); `print_endpoint_needs_the_token` (wrong prefix → the existing 404/403 behavior); `layout_editor_starts_child_once_and_returns_same_url` (stub `edit` prints a line with a URL and sleeps; two requests, one start in args log); `layout_editor_child_is_killed_on_quit` (after `api/quit` the stub process is gone).
- [ ] **Step 2: Run** → FAIL.
- [ ] **Step 3: Implement `EditorChild::start`**: spawn with piped stdout, read lines on a thread until `parse_address` matches (10 s limit, then kill and error `PrintError::EditorNoAddress`), keep the child handle; `kill` on drop as well.
- [ ] **Step 4: Add the routes** next to `api/export/ppen`; keep the child and a `running` flag in a new `Arc<PrintState>` passed into `router` like `stop`; the run itself goes through `blocking_response`; print's stdout and stderr are returned as strings only.
- [ ] **Step 5: Kill the child on every end of `run`** in `editor/mod.rs` (quit, Ctrl+C, error).
- [ ] **Step 6: Run** the editor tests → PASS; clippy.
- [ ] **Step 7: Commit** `feat(print): editor endpoints for printing and the layout editor`.

### Task 6: Editor page buttons

**Files:**
- Modify: `web/index.html`, `web/js/main.js`, `web/js/keys.js`, `web/js/api.js` (only if the POST helper needs it), both `.ftl` files
- Test: the page test of the editor (find the existing test that checks toolbar buttons, `tests/editor_page.rs` or the page-rules test; follow it)

**Interfaces:**
- Consumes: the three endpoints of Task 5; `dialogOpen` (`exchange.js:18`); `SHORTCUTS` in `keys.js`; texts arrive through `api/texts` for ids starting with `editor-`.
- Produces: buttons `#print-btn` ("Print") and `#layout-btn` ("Edit layout") next to `#preview-btn`, a dialog `#print-dialog`; Fluent ids `editor-tool-print`, `editor-tool-print-hint`, `editor-tool-layout`, `editor-tool-layout-hint`, `editor-print-title`, `editor-print-running`, `editor-print-done`, `editor-print-failed`, `editor-print-unavailable`, `editor-print-preview-note`, `editor-key-print`.

- [ ] **Step 1: Write failing page tests**: both buttons exist with `data-text` and `data-title`; both are disabled with the reason as title when `api/print/status` says unavailable; both are `inert` while the print preview is on (same list as the other write paths, ADR 0057); the dialog shows print's notes as text, not markup (a note containing `<b>x</b>` renders literally); the Print button's tooltip says that the preview does not know the print layout; key `Shift+P` is in `SHORTCUTS` and opens the dialog.
- [ ] **Step 2: Run** → FAIL.
- [ ] **Step 3: Implement** the buttons, dialog and the calls: Print posts `api/print` with the selected course or `null`, shows progress, then the PDF list and print's notes in a `<pre>` through `textContent`; "Edit layout" posts `api/print/layout-editor` and opens the URL with `window.open(url, "_blank", "noopener")`. The status call runs once at start and again after each failed print.
- [ ] **Step 4: Add the Fluent ids in German and English**; take the wording through `unslop` and `humanizer`.
- [ ] **Step 5: Run** the page tests and the whole CLI crate tests → PASS; if the repository has a script that screenshots or lints the page (`page-rules` feature), run it as the existing page tests do.
- [ ] **Step 6: Commit** `feat(print): print and layout buttons in the editor`.

### Task 7: Documentation, ADR and gates

**Files:**
- Create: `docs/adr/0104-printing-calls-freemapper-print.md`
- Modify: `docs/adr/README.md` (row 0104), `docs/glossary.md` (row "print folder"), `docs/manual/de.md` and `docs/manual/en.md` (the section "Drucken mit freemapper-print"/"Printing with freemapper-print" now describes the command, the buttons, `--reset-layout`, the lookup order and the PDF folder; shortcut table; editor chapter), `AGENTS.md` (command table row `print`, tool table row `print_courses`, the print bullet near line 67), `README.md`, `README.en.md` (status paragraph and features), `CHANGELOG.md`, `CHANGELOG.en.md`, `docs/tests.json`, badges
- Test: `scripts/check.sh` all housekeeping gates

**Interfaces:**
- Consumes: finished Tasks 1 to 6.
- Produces: ADR 0104 with *(user)* and *(Claude's call)* marks as in the design; docs in both languages with equal content.

- [ ] **Step 1: Write ADR 0104** (status Accepted, 2026-11-30): context (print 0.15.0 prints, issue #16), decision (call the program, print owns the layout, `.print` folder, lookup order, exit-code success, no parsing of print's text, `--reset-layout`), consequences (depends on print's command line, warnings instead of `init --update`, issue #17 follows).
- [ ] **Step 2: Update the manual, AGENTS.md, READMEs, changelogs, glossary**, replacing the by-hand steps; keep the sentence that the editor preview is courseplan's own drawing. Mention print 0.15.0 as the version tried.
- [ ] **Step 3: Run** `git add -A`, `scripts/check.sh tests --fix`, `scripts/badges.sh`, then `scripts/check.sh`, `scripts/check.sh doc architecture sbom` and `scripts/check.sh coverage msrv complexity hack` as CI does; `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo nextest run --workspace`, `cargo test --doc`. Expected: all pass.
- [ ] **Step 4: Run by hand once** against the real freemapper-print release in a scratch folder (the download of 0.15.0 is in the session scratchpad, or download it again): `print` on `examples/rummelsburger-bucht/rummelsburg-sprint.courseplan.toml` copied out of the repository; check one PDF exists; note the print version in the manual text.
- [ ] **Step 5: Commit** `docs: print integration (ADR 0104)`.

## Review Focus

1. A course name with `/`, a space or an accent (`Bahn A/B`, `Schüler`): it reaches print as one argument and the PDF is found by the run's start time, not by name. Test in Task 2 (`course_name_with_slash_and_accent_is_one_argument`) and Task 4.
2. print missing, too old, not executable, or only a relative path given: a clear one-sentence error, no program run from the map or project folder, no crash. Tests in Task 1 and 3.
3. A second run when the person edited `freemapper-print.toml`, kept their own `.ppen` export next to the project, or deleted the toml but kept `out/`: nothing of theirs is overwritten, `init` runs only when the toml is missing. Tests in Task 2.
4. print exits 1 after writing some PDFs, or exits 0 with notes and skipped courses (forks, loops, score): exit code and PDF list tell the truth; non-UTF-8 output does not panic. Tests in Task 2 and 3.
5. The editor: two clicks on "Print" at once (409), the layout editor child left running when the editor closes or Ctrl+C (killed), print output with markup (shown as text). Tests in Task 5 and 6.
