# 0118: Score courses in the `.ppen` export

Status: Accepted, 2026-12-15 *(Claude's call)*. Follows ADR 0117 (gap `gap-score-course`).

## Context and decision

Until now the `.ppen` export skipped score courses, so Purple Pen and freemapper-print never saw them. Core 0.44.0 holds the score of a control as `Stop::points` (core ADR 0056), and Purple Pen keeps it as `course-control/@points`. The export therefore writes a score course:

- Start, the controls in the project's order and the finish, joined by plain legs without bends, flags or gaps. The course kind is `score`.
- Each control stands with its value as `points`. The value is the control value of the project, which the code carries (ADR 0060). Purple Pen does not tie the points to the code, so the export writes whatever the project holds.
- Time limit, penalty and mandatory links have no place in a `.ppen`. They stay in the project, and each score course gets the note `ScoreDetailsNotStored`.
- Purple Pen keeps the circle gaps of a control once for all courses at one print scale. A score course has none of its own, so each stop takes the gaps of the same control from an individual course at that scale. Without this, the file would hold two answers and core's writer refuses it.
- `print` hands score courses to freemapper-print like individual courses *(freemapper-print checked a courseplan file: it draws the controls without legs, the code as number, the description by code)*. The value of a control appears on the sheet once print draws it. A first version that kept them out of print's file is superseded.
- The import still skips score courses (`gap-import-skipped-courses`), so `sync` does not see them: it writes the project's score courses into the file every time, and an edit of one in Purple Pen (a changed `points`, a deleted course) is overwritten without a conflict or a note. Reading them back is a later step; until then the score course is edited in courseplan only.
- Known limit: the shared gaps are matched by print scale. A base file whose items scale relative to the map keys gaps by map scale, so a score course at another print scale gets none there.

## Consequences

Purple Pen opens a project's score courses. Team and relay courses stay skipped. The value on the printed sheet will be a layout option in print, because the code often carries the value in its last digit *(user)*.
