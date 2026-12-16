# 0126: The points column of a score course is a setting

Status: Accepted, 2026-12-16 *(Claude's call)*. Follows ADR 0119, which pinned core 0.46.0 and left `score_column` at `A`.

## Context and decision

Core 0.46.0 gives a course `score_column` (A, B, H or none): the description column in which freemapper-print and Purple Pen show the points of the controls. courseplan wrote `A` for every score course and kept a different value only in an existing file. Now it is a field of the project's course, `ScoreColumn`, default `A`, left out of the project file when it is `A`.

- Surfaces: `score course set --column a|b|h|none`, the MCP tool `set_score_course_details` with `score_column`, a list in the editor's Score panel. The answer of `list_courses` and `event_info` shows it as `score.column`.
- `.ppen`: the export writes it for score courses (`options/@score-column`); the import reads it; `sync` merges it as its own field, so an edit in Purple Pen reaches the project and the other way round. The overlay patch counts a changed column as a changed course.
- Two gaps of ADR 0119 stay open and are decided here: the print scale of a score course is not set automatically, because the right scale depends on the sheet size and the layout that freemapper-print owns (`course set --print-scale` works as before); and the print preview of the editor still shows a partly flagged leg without the dashed part, because it is a drawing aid and the PDFs of freemapper-print 0.20.0 and later draw it.

## Consequences

A person or an assistant can choose the column without editing the `.ppen`. Older project files read as column A.
