# 0137: The map issue point written into a new Purple Pen file

Status: Accepted, 2026-12-22 *(Claude's call, from group B5 of the plan `2026-12-16-m3-p4-core-release`; the goal is *(user, spec)*)*. Amends ADR 0129 and ADR 0131, which let the export write a map issue point only into a file that already has it.

## Context

ADR 0129 and ADR 0131 left a gap: freemapper-core could write a map issue point only from a base file, so every other export dropped it and said so. freemapper-core 0.47.1 writes it from scratch. A control of kind `start` takes the entry `ControlExtras.map_issue` (`MapIssueAt`: `beginning`, `middle` or `end`, the attribute `map-issue-location`), and the writer then gives it the Purple Pen kind `map-issue`, the symbol 13.6 and a marked route out of it. The reader still gives a map issue point as a start.

## Decision

- **Model.** `Control.issue_at` is an `IssueAt` (`beginning`, `middle`, `end`) on controls of kind `map_issue`. `beginning` is the default and stays out of the file. A control of another kind with a place other than `beginning` is refused (`ModelError::BadIssueAt`). `FORMAT_VERSION` stays 1; an older file loads unchanged.
- **Import.** The place comes from the `map-issue-location` of the file. A missing or unknown value is `beginning`, as Purple Pen reads it.
- **Export.** Every map issue point that a course has before its start (`Course.map_issue`) is written, into a new file and into a patched one: the export gives the control an entry `map_issue` in the event extras. For a patch the entry carries over what the base file holds for that control besides the place (an entry is the whole truth for its control). The note `MapIssueNotWritten` no longer applies to such a point. A point behind the start (a stop of the course, which only project files of 0.28.0 and later can hold) keeps the rule of ADR 0129: it is written into a file that already has it, otherwise left out with the note and the leg runs on. Writing it from scratch is possible with the same entry but is not wanted now, because ADR 0131 makes the place before the start the normal one *(Claude's call)*.
- **Operations.** None new. A new point is added before the start with `course issue --before-start` and has the place `beginning`, the place Purple Pen gives a new point. `middle` and `end` come only from a Purple Pen file. A command that sets them would have no reader of its own (freemapper-print does not draw them), so `issue_at` is kept and written back, and nothing more *(Claude's call)*.
- **Sync.** `control/<name>/issue_at` is a field of a map issue control and merges on its own (no value is `beginning`). A place changed in Purple Pen alone is taken over; a place changed on both sides is a conflict like any other field.
- **Print.** `print` writes `event.ppen` through the same export, so the point is in the file that freemapper-print gets.

## Consequences

- A project with a map issue point before the start exports to a new file, to `print` and to Purple Pen without loss. Reading the file back gives the same point, the same bends and the same start.
- Purple Pen has not opened a file with a point written from scratch. The check is a read back through core and courseplan.
- Cost if wrong: one optional field on `Control`.

Source: plan `docs/superpowers/plans/2026-12-16-m3-p4-core-release.md`, task B5.1; ADR 0129, 0131, 0136; freemapper-core ADR 0060.
