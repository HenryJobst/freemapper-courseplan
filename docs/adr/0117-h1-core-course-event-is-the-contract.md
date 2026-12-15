# 0117: Core's course event is the contract between courseplan and print

Status: Accepted, 2026-12-15 *(Claude's call, agreed with freemapper-print)*. Settles H1 of the M2 design.

## Context

Two programs model a course event. courseplan keeps an `Event` in its project file (`*.courseplan.toml`). freemapper-print reads the model of freemapper-core, `freemapper_course::CourseEvent<P>`, from a Purple Pen event (`.ppen`). courseplan writes that file through core's writer (ADR 0104 has `print` write `<name>.print/event.ppen` and call freemapper-print on it). So the path from a project to a printed sheet runs project, `CourseEvent`, `.ppen`, print.

The question for M2 was whether a third, shared model crate should sit between the two, or whether print should read the project file. The second option needs print to learn courseplan's file format, which print refuses *(agreed with freemapper-print)*.

## Decision

- **`CourseEvent` stays the contract.** Core's model is the shared model. courseplan writes it, print reads it. No new crate, because it would copy `CourseEvent` and force both sides to migrate for no new capability. Since core v0.42.0 the `.ppen` holds every field of the model for individual courses.
- **The `.ppen` stays the carrier.** Print reads no courseplan file. The contracts between the programs stay the `.ppen`, IOF XML and `freemapper.toml` (print's ADR 0050).
- **A test measures the loss.** `crates/freemapper-courseplan/tests/suite_loss_audit.rs` compares two `RawEvent`s field by field (`tests/common/event_diff.rs`, tolerance 0.001 mm, controls by code, courses by name, special objects by kind and number within the kind). It runs the fixtures through import and export, once onto their own bytes and once as a new file, and it exports projects that hold a score, team or relay course. Each gap it finds has an owner, and the list in the test (`KNOWN_GAPS`) must equal the gap tables below, so a new loss or a closed gap fails a test.
- **Owners.** `courseplan` fixes gaps in its import, model or export. `core` would change `CourseEvent` or its reader and writer. `print` changes what it draws. The audit found no gap that core owns. Print's own behaviour is listed because it decides what the person sees on paper.
- **Order of print wishes.** Open *(user)*. Print's own estimate is first control number, then `flag_part`, then score courses. M2 only passes the wishes on.

## Findings

Exporting onto the file the project was imported from loses nothing in the seven fixtures (`sampleevent8`, `specials`, `course-data`, `s3b-all`, `s3b-kinds`, `lincoln-park`, `overlapper`): the base file keeps everything the project does not hold. Exporting as a new file loses the following. The test also finds that the looks of texts and lines survive a new file.

| gap | field or form | owner | state |
|---|---|---|---|
| gap-score-course | Score course in the project: the `.ppen` export skips it and names it in a note | courseplan | known, Purple Pen holds score courses and core has `CourseKind::Score`, so a writer is possible |
| gap-team-relay-course | Team and relay courses: the `.ppen` export skips them and names them | courseplan | known, Purple Pen has no such course |
| gap-import-skipped-courses | A course of the `.ppen` that the import leaves out: score course, no finish, variations, alternative controls | courseplan | known, a base file keeps the course, a new file lacks it |
| gap-map-exchange | Map exchange (`ControlKind::MapExchange`, stop kind `MapExchange`) | courseplan | known, the model has no map exchange |
| gap-description-standard | A new file writes descriptions in the 2018 standard with Purple Pen's symbol spellings (`10.2` becomes `10.2single`), and leaves out a symbol that its column lacks, with a note | courseplan | known, meant |
| gap-circle-gap-precision | Circle gap angles are stored with two decimals, for example 224.4232 becomes 224.42 | courseplan | known, below 0.01 degree |

What print does with each field, from its AGENTS.md:

| gap | field or form | owner | state |
|---|---|---|---|
| gap-print-first-number | First control number: the number on the map counts from it, the description box counts from 1 | print | open, first of print's wishes |
| gap-print-flag-part | `flag_part` (partial flagging of a leg): not drawn | print | open |
| gap-print-score | Score courses: not printed | print | open |
| gap-print-forks | Courses with forks: only the chosen variants print | print | open |

## Consequences

- Nothing about the file formats changes. No release is needed for this ADR.
- The six courseplan gaps are candidates for later plans of M2 and M3. None of them is fixed here: each is larger than a few lines, and a fix for `gap-score-course` or `gap-map-exchange` needs a model change.
- The wishes to print stay with the user until the order is decided.
