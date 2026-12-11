# 0112. Event audit checks

Date: 2026-12-11
Status: Accepted

## Context

`check` lacked Purple Pen's Event Audit. The scope is *(user, spec)*; everything below is *(Claude's call)*.

## Decision

- Seven rules in the base profile `wkb-2026`, ids `wkb2026.audit.*`, with the source `PPA` (Purple Pen, Event
  Audit), without a filter for discipline, map kind or print scale. `finding accept` works as for any rule.
- A control twice in a row in an individual course and a code listed twice by a score course are warnings. All other
  audit findings are hints. None is an error, so `check` keeps its exit code.
- `closeness` compares only controls with the same symbol in column D, at 100.5 m or less on the ground. The column D
  restriction is our own: every pair within 100 m would flood a sprint. The distance rules of the WKB stay.
- `reversed_leg` looks at legs between controls of individual courses, once per pair of controls. Two legs of one
  course that run against each other stay with `opposing_legs`. `unused_control` counts courses of every kind.
- `empty_box` reports a control on a course whose column D is empty, or whose column E is empty while column F holds
  10.1 (crossing) or 10.2 (junction) or column G holds 12.14 (between), the IOF 2024 numbers that the project file
  stores. It names one column per control.
- Not taken from Purple Pen: "load unset while other courses have one" (load is optional course data) and "missing
  punch pattern" (the model has none yet).

## Consequences

Existing events get new findings, one hint per used control without descriptions. `nor-bb-2021` inherits the rules.

Source: `docs/superpowers/plans/2026-12-11-m1-s5-audit-reports.md`.
