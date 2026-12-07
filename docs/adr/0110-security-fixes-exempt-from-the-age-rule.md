# 0110. Security fixes are exempt from the two-week rule

Date: 2026-12-07
Status: Accepted

Amends ADR 0006, as freemapper-core ADR 0052 amends its ADR 0004 and freemapper ADR 0244 its ADR 0012.

## Context

ADR 0006 holds every dependency at least two weeks old. On 2026-12-07 RustSec published RUSTSEC-2026-0649 for
`serde_json` 1.0.131 to 1.0.156: deserializing a `RawValue` from a `Map` skips the JSON check. The fix, 1.0.157,
appeared the same day. `cargo deny` fails every branch until the lock moves, and freemapper-core pinned
`serde_json = "=1.0.154"`, so the project could not move without a new core release.

freemapper-courseplan does not use `RawValue`.

## Decision

A version that fixes a RustSec advisory against a dependency in use may be taken on the day it appears. The
changelog names the advisory. The exemption covers the fixing release only; the next ordinary update follows
the two-week rule again.

For RUSTSEC-2026-0649 the core pin moves from v0.34.0 to v0.39.0, which pins `serde_json` 1.0.157. The same
lock change takes `pin-project-lite` from the yanked 0.2.17 to 0.2.19 (2026-12-02), because cargo-deny denies yanked
crates and 0.2.14 to 0.2.18 are all yanked; freemapper-print took the same step on 2026-12-05 (its ADR 0006). No
other third-party crate changes in `Cargo.lock`. The core versions in between add fields that the project fills:

- `Course::load`, `Course::hide_from_reports` and `Course::first_control_number`, and `Leg::flag_part` (core
  v0.36.0, Purple Pen course options and partial flagging). A fresh export writes none of them (no load, not
  hidden, first number 1, no flagging), which is what the file got before. The overlay of a patch takes the
  three course fields from the base course, like the other fields the project does not hold: the core writer
  compares them, and a fixed first number 1 would reset a base file's other number.
- `MapDocument::import_notes` (core v0.38.0, OCAD reader), empty in the test maps.

## Consequences

- `cargo deny` turns green again on every branch once this is on `main`.
- Cost if wrong: a fault in a fresh fix release reaches the project at once; the tests and `cargo deny` stay the
  guard.

Source: user decision, 2026-12-07; RUSTSEC-2026-0649; freemapper-core ADR 0052; freemapper ADR 0244.
