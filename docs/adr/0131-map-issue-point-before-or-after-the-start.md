# 0131: A map issue point before the start or directly after it

Status: Accepted, 2026-12-16 *(user)*; the data shape and the operation names are *(Claude's call)*. Amends ADR 0129 where it places a map issue point anywhere in the middle of a course. ADR 0137 amends its export limit: a point before the start is written from scratch.

## Context

A map issue point is where runners get the map. Purple Pen puts it first in a course, before the start, and draws the leg to the start as a marked route. ADR 0129 knew only a stop behind the start. The import therefore read a Purple Pen course `[map issue, start, control, …]` the wrong way round: the issue point became the start, and the real start became a map issue point inside the course.

A map exchange in the middle of a course needs no map issue point. That stays as it was.

## Decision

- A map issue point belongs to the start. A course has at most one, either before the start or directly after it (start, map issue point, first control). Both places are equal features *(user)*. A new point further back is refused. A project file that has one there still loads, the point can be removed, and the Purple Pen export leaves it out with a note unless the linked file has it.
- Before the start the course holds `map_issue`: the control code, the bends and the gaps of the leg to the start (`IssueLead`). Individual and score courses can have it. The control has the kind `map_issue` as before. The leg is always a marked route and is no part of the course length, the leg reports or the circle and number placement.
- After the start the point stays what ADR 0129 made it, the first visit of an individual course. Its two legs count like any others.
- `course issue NAME --before-start | --after-start` and `set_map_issue` with `before_start` or `after_start` add and remove it. `after N` only removes a point further back. The editor offers both places on the leg from the start and the place before the start on a score course.
- `check` tests the position of a point before the start against the map like every stop, and the audit counts it as used. IOF XML leaves it out. `print` preview draws it and its marked leg.
- Import reads a Purple Pen point before the start into `map_issue`. A code that some course has before its start, or that no course starts at, is a `MapIssue` control. A course that consists of nothing but a start at such a point has no start and is skipped with a note.
- Export writes `map_issue` back only into a file that has the point already (core 0.46.0 cannot write one from scratch, ADR 0129). Any other export leaves it out and says so. Sync merges `course/<name>/map_issue` as one field: code, bends and gaps.
- `FORMAT_VERSION` stays 1. A file without the field loads and saves unchanged.

## Consequences

A Purple Pen course with a map issue point keeps its start. A project imported by 0.28.0 with the two swapped is not repaired by itself: import the `.ppen` again, or move the stops by hand. Writing the point into a new `.ppen` still waits for core (plan M3 P4, tasks A6 and B5). The bends and gaps of the leg before the start can only be changed in Purple Pen; courseplan keeps them, moves them with `event transform` and drops them with the point. Cost if wrong: one optional field on `Course`.
