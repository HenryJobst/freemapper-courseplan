# 0117: Core's course event is the contract between courseplan and print

Status: Accepted, 2026-12-15 *(Claude's call, agreed with freemapper-print)*. Settles H1 of the M2 design.

## Context and decision

courseplan keeps an `Event` in its project file. freemapper-print reads core's `freemapper_course::CourseEvent` from a `.ppen`, which courseplan writes through core (ADR 0104). The question was whether a third model crate should sit between them, or print should read the project file, which print refuses *(agreed with freemapper-print)*.

- `CourseEvent` stays the shared model and the `.ppen` the carrier. No new crate: it would copy the model. Contracts stay `.ppen`, IOF XML and `freemapper.toml` (print's ADR 0050).
- `tests/suite_loss_audit.rs` compares two `RawEvent`s field by field (0.0025 mm, so a number box that moves 2 micrometres counts as equal), exports the seven fixtures as a new file, and exports projects with score, team and relay courses. Each difference must be exactly one gap of the table, and the test keeps its ids equal to the table.

## Gaps

An export onto the file the project came from loses nothing, but that is weak evidence, because a no-op patch keeps the base; one test edits a control and a first number and sees only those. The audit has two harness limits: it gives the new file the original title, and it drops the descriptions box of `sampleevent8` from the original, because the frame map (the box of the controls) leaves it out. The print rows come from print's ADRs 0033 and 0037 and its changelog, not from the audit. No gap belongs to core.

| gap | field or form | owner | state |
|---|---|---|---|
| gap-score-course | Score course: the `.ppen` carries controls and points; time limit, penalty and mandatory links have no place in it, and the export says so in a note | courseplan | known, Purple Pen has none |
| gap-score-points-from-code | A score course read from a file without `points` gets the value its code carries, so a new file holds `points` the original lacked (ADR 0120) | courseplan | known, meant |
| gap-team-relay-course | Team and relay courses: skipped with a note | courseplan | known, Purple Pen has none |
| gap-import-skipped-courses | A course the import skips (no finish, forks, alternative controls) is missing from a new file | courseplan | known |
| gap-map-exchange | Map exchange: control, stop kind and map flip are lost | courseplan | known, the model has none |
| gap-description-standard | A new file writes the 2018 standard, `10.2` as `10.2single`, and omits a symbol its column lacks | courseplan | known, meant |
| gap-circle-gap-precision | Circle gap angles keep two decimals (224.4232 becomes 224.42) | courseplan | known, under 0.01 degree |
| gap-print-first-number | The description box counted from 1, not from the first control number | print | fixed in print, unreleased: needs the release after 0.19.0 |
| gap-print-flag-part | `flag_part` (partial flagging) is noted and not honoured (print's ADR 0033) | print | open |
| gap-print-forks | Courses with forks print only the chosen variations, one PDF each (ADR 0033) | print | by design |

## Consequences

- No file format changes and no release. Each courseplan gap is bigger than a few lines; `gap-map-exchange` needs a model change. The order of the print wishes is open *(user)*; print's own estimate is first control number, then `flag_part`, then score.
