# 0105: End-to-end tests of the editor run in a real browser

Status: Accepted, 2026-11-30 *(agreed with freemapper-print: same layout, same tool, same pin)*.

## Context

The editor page is plain JavaScript. The Rust tests read it as text (`src/editor/tests.rs`) and talk to the server over
HTTP, but nothing ran the page. A first run in a real browser against a real freemapper-print found a tooltip that stayed
empty, because the page remembered its title before the texts were loaded, and a layout editor of freemapper-print that
outlived the courseplan editor after SIGTERM. Both had passed every Rust test (ADR 0104). The user asked for these tests
to live in the repository under `tests/e2e/` and to match freemapper-print *(user)*.

## Decision

- `tests/e2e/` holds `package.json`, `package-lock.json` and the test files (`*.test.mjs`), run by Node's own test runner
  (`node:test`). The only dependency is `playwright-core`, pinned exactly (1.65.1). It brings no browser: the tests start
  the Chrome, Chromium or Edge named by `CHROME`. The lock file is made with `npm install --before=2026-11-16`, so the
  version and everything below it are at least two weeks old (ADR 0006) *(agreed with freemapper-print)*.
- `scripts/e2e.sh` is the way in. It needs `FREEMAPPER_PRINT` (a freemapper-print 0.15.0 or newer), finds a browser, builds
  the courseplan binary when `FREEMAPPER_COURSEPLAN_BIN` is not set, runs `npm ci` and the tests.
- They are not part of `cargo test` and not yet part of CI: they need Node 22.12 or newer, a browser and a downloaded
  freemapper-print. A test whose programs are missing skips itself and says why *(Claude's call)*.
- Playwright and not puppeteer-core, because its automatic waiting replaces our own wait loops *(agreed with
  freemapper-print)*. The first version used puppeteer-core and failed now and then: a new tab opened by `window.open`
  takes the foreground, and the page that waits for its answer is polled no more.
- The tests use the real freemapper-print, not a stub. The stub of the Rust tests stays for what needs no browser.
- Shared test scaffolding goes to freemapper-core only when freemapper-print needs the same code, not before.

## Consequences

- A change of print's address line (`edit --no-browser --port 0`) or of its exit codes shows up here first.
- Somebody has to run `scripts/e2e.sh` before a release that touches the editor page; until CI runs it, the release
  checklist says so.
- Cost if wrong: another npm package in the repository, pinned and out of the Rust build.
