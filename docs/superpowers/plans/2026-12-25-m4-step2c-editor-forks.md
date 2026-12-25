# M4 step 2c: forked courses in the editor

Spec: `docs/superpowers/specs/2026-12-24-m4-step2-edit-forks-design.md` (section 2c). ADR 0139 covers the library.

**Goal:** the editor opens, draws and edits forked courses with the same four operations CLI and MCP have.

**Decisions (Claude's call):**
- Drawing follows the score course (`score_overlay`, `web/js/overlay.js` links): all stops of the graph are controls,
  every edge of the graph is one straight, non-selectable line without circles (like a mandatory link). No bends, gaps,
  taped marks or numbers on a forked course; the page says so in the status line when the person tries.
- Branch colouring: none in 2c (one purple). Fork and loop are told apart in the panel, not on the map.
- A "Forks" panel replaces the stop list in `web/js/props.js` (as `score.panel` does for score courses): one row per
  split (number from 1, kind, controls per branch), buttons "Add fork", "Add loop", per branch "Change", per split "Remove".
  Input is a text field of codes (`31,32`), same grammar as the CLI; the operation's refusal text is shown unchanged.
- The four tools leave `EDITOR_EXCLUDED` and join `EDITOR_TOOLS`; the editor runs them through `runOp`, so each is one undo step.
- Print preview stays off for forked courses (as for score courses). `print` still skips them.
- New Fluent texts in de and en, bilingual manual and changelog entries, ADR 0140 (editor drawing of forks), glossary only if a new term appears.

## Tasks (strict TDD, one commit each)
1. `overlay()` returns an overlay for `CourseKind::Forked` (controls, `links` as edges, start, finish, specials); test in `editor/tests.rs`; `course_legs` callers keep refusing team/relay.
2. API: `POST api/op` runs the four fork tools; parity test lists them in `EDITOR_TOOLS`, not in `EDITOR_EXCLUDED`; undo/redo test for one step.
3. Web: draw edges, forks panel with forms, disabled leg/number tools with status text; Fluent de/en.
4. Browser check: add `tests/e2e/forks.test.mjs`, run `FREEMAPPER_PRINT=<freemapper-print> scripts/e2e.sh` (find the binary under `../freemapper-print`); report honestly if it cannot run.
5. Docs: manual de/en, both changelogs, AGENTS.md ("editor's drawing of forks" no longer missing), README line about the editor, ADR 0140.

Gates as in CLAUDE.md (fmt, clippy -D warnings -D clippy::cognitive_complexity, tests, `scripts/check.sh tests --fix`, `sbom --fix`, `badges.sh`, `check.sh`).
