# 0120: Score courses back from the `.ppen`

Status: Accepted, 2026-12-15 *(Claude's call)*. Follows ADR 0118, which left the import out.

## Context and decision

The export writes score courses (ADR 0118), but the import skipped them, so `sync` wrote the project's score courses over every Purple Pen edit without a conflict. The import and the sync now read them.

- **Import.** A score course becomes `CourseKind::Score` with its controls in file order. A `.ppen` holds no time limit, penalty or mandatory links, so the course gets a time limit of 45 minutes, no penalty and no links, and the note `ScoreDetailsAssumed` asks the person to set the real time limit.
- **Value.** The code carries the value (ADR 0060). When `points` differ, the code wins and the note `ScorePointsIgnored` names the control. A code that carries no value takes `points`, else 1. A file without `points` therefore gains them on a new export (gap `gap-score-points-from-code`).
- **Sync.** A score course has the fields the course-level data of every course has, plus its chain of stops. Time limit, penalty and links never enter a field, so a Purple Pen edit cannot touch them. A control that Purple Pen removes leaves the score course and the links that used it. A new control takes the value its code carries; a kept control keeps its value.
- **Overlay.** A score course that equals its import keeps the base file's bytes. One that differs is written from the project.
- **Not merged:** `points` that someone edits in Purple Pen. They have no field, because the code carries the value; the next export writes the code's value back.

## Consequences

An edit of a score course in Purple Pen (controls added, removed or reordered, a course added or deleted) reaches the project, and the project's own details stay. Team and relay courses are still skipped.
