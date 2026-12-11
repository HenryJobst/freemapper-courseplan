# 0112. Event audit checks

Date: 2026-12-11
Status: Accepted

## Context

Purple Pen has an Event Audit that lists what a course setter tends to overlook before printing: a control visited
twice in a row, a leg run both ways, unused controls, empty description boxes, missing climb and controls with the
same feature close together. `check` tested none of this. The scope is *(user, spec)*; everything below is
*(Claude's call)*.

## Decision

- Seven rules in the base profile `wkb-2026`, ids `wkb2026.audit.*`, with the source `PPA` (Purple Pen, Event
  Audit). They have no filter for discipline, map kind or print scale. `finding accept` works as for any rule.
- Severities: a control twice in a row in an individual course and a code listed twice by a score course are
  warnings. Everything else is a hint. No audit finding is an error, so `check` keeps its exit code.
- `closeness` compares only controls with the same symbol in column D, at 100.5 m or less on the ground, as Purple
  Pen does. Reporting every pair within 100 m would flood a sprint, and the distance rules of the WKB stay.
- `reversed_leg` looks at legs between controls of individual courses, once per pair of controls. Two legs of one
  course that run against each other stay with `opposing_legs`.
- `unused_control` counts courses of every kind, so a control that only a relay or team course visits is used.
- `empty_box` reports a control on a course whose column D is empty, or whose column E is empty while column F holds
  10.1 (crossing) or 10.2 (junction) or column G holds 12.14 (between). These are the IOF 2024 numbers that the
  project file stores. It names one column per control.
- Not taken from Purple Pen: "load unset while other courses have one", because the load is optional course data,
  and "missing punch pattern", because the model has no punch patterns yet.

## Consequences

- Existing events get new findings. An event without descriptions gets one hint per used control.
- The overlay `nor-bb-2021` inherits the rules.

Source: `docs/superpowers/plans/2026-12-11-m1-s5-audit-reports.md`.
