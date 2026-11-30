#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Runs the end-to-end tests of the editor (tests/e2e, ADR 0105): the print buttons in a real browser, against
# a real freemapper-print. They are not part of `cargo test` or of CI, because they need Node 22.12 or newer, a
# browser and a downloaded freemapper-print 0.15.0 or newer.
#
#   FREEMAPPER_PRINT=/path/to/freemapper-print scripts/e2e.sh
#
# Optional: CHROME (Chrome, Chromium or Edge; found in the usual places otherwise) and
# FREEMAPPER_COURSEPLAN_BIN (default: target/debug/freemapper-courseplan, built here when missing).
set -euo pipefail
cd "$(dirname "$0")/.."

if [ -z "${CHROME:-}" ]; then
  for candidate in \
    "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" \
    "/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge" \
    "$(command -v google-chrome || true)" "$(command -v chromium || true)" "$(command -v chromium-browser || true)"; do
    if [ -n "$candidate" ] && [ -x "$candidate" ]; then CHROME="$candidate"; break; fi
  done
fi
if [ -z "${CHROME:-}" ]; then echo "e2e.sh: no browser found; set CHROME" >&2; exit 1; fi
if [ -z "${FREEMAPPER_PRINT:-}" ] || [ ! -x "$FREEMAPPER_PRINT" ]; then
  echo "e2e.sh: set FREEMAPPER_PRINT to a freemapper-print binary (0.15.0 or newer)" >&2
  exit 1
fi
if [ -z "${FREEMAPPER_COURSEPLAN_BIN:-}" ]; then
  cargo build -p freemapper-courseplan-cli
  FREEMAPPER_COURSEPLAN_BIN="$PWD/target/debug/freemapper-courseplan"
fi

export CHROME FREEMAPPER_PRINT FREEMAPPER_COURSEPLAN_BIN
cd tests/e2e
npm ci --ignore-scripts --no-audit --no-fund
npm test
