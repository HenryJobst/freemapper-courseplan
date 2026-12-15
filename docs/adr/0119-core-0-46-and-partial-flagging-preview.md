# 0119: Core 0.46.0 and the preview of a partly flagged leg

Status: Accepted, 2026-12-15 *(Claude's call)*. Follows ADR 0118.

## Context and decision

Core 0.46.0 (freemapper-print's release, core ADR 0058) adds `Course::score_column` (`ScoreColumn` A, B, H, None; default A), `Default` for `Course` and `CourseKind`, and the render option `ScoreLabelStyle`. Core 0.45.0 made the course overprint draw a leg flagged in part: the flagged part dashed, the rest solid.

- courseplan pins core v0.46.0. The `.ppen` export names `score_column: A`, which is print's default. The overlay patch keeps the base file's value, so a column that someone set in a file survives a second export.
- The editor's print preview does not draw a partial flagging yet. The comparison test between preview and renderer leaves out that one leg and says so. Drawing it in the preview is a follow-up.
- Not decided here: a project setting for `score_column`, and for the layout key `score_points` of freemapper-print, which belongs to print's layout file.

## Consequences

The sheets of freemapper-print show the points of score courses in column A once print 0.46 is released. The preview shows a partly flagged leg whole until the follow-up is done.
