# 0133: Rectangle and ellipse special objects, and freemapper-core v0.47.1

Status: Accepted, 2026-12-18 *(Claude's call, from group B1 of the plan `2026-12-16-m3-p4-core-release`; the scope is *(user, spec)*)*. The plan names this ADR 0132; that number was taken by the signage look on 2026-12-17.

## Context

Purple Pen has two more shapes than courseplan could keep: the rectangle and the ellipse. Both have two corners, the look of a line (kind, colour, width, gap, dash) and, for the rectangle, a corner radius. Purple Pen has no fill for either. freemapper-core v0.47 reads and writes them as `Special::Rectangle` and `Special::Ellipse` and draws them in the overprint (core ADR 0059). v0.47.0 had a failing CI gate, so every pin goes to v0.47.1.

## Decision

- **Pin.** All `freemapper-*` dependencies move from v0.46.0 to v0.47.1. Core is the user's own library, exempt from the age rule as in ADR 0091.
- **Model.** `SpecialObject` gets `Rectangle { id, ppen_id, from, to, corner_radius_mm, appearance, courses }` and `Ellipse { id, ppen_id, from, to, appearance, courses }`, in the file as `rectangle` and `ellipse`. The look is the `LineAppearance` of a line, so the same rules apply (ADR 0116). The corner radius is 0 to 50 mm and skipped in the file when 0. The two corners must differ in both directions and lie on the sheet. `FORMAT_VERSION` stays 1; an older program refuses a file with the new kinds like any unknown `kind`.
- **Ids.** Import and `add_special` without an id number the kinds `RECT<n>` and `ELLIPSE<n>`. The editor proposes `rectangle-<n>` and `ellipse-<n>` like its other kinds.
- **No turn.** Purple Pen's shapes are parallel to the axes of the page. `special rotate` and `event transform --rotate` refuse them and change nothing, as for an image (ADR 0116). A stretch scales the two corners about the pivot. It does not scale the line width or the corner radius.
- **Look and radius in one operation.** `set_line_appearance` (CLI `special line-style`) works on a line, a rectangle and an ellipse, and takes `corner_radius_mm` (CLI `--corner-radius`) for a rectangle. A new tool for the radius alone would have added a command, a tool and an editor control for one number. Nothing else changes in the tool list. The tool count stays the same.
- **Import and export.** Import reads both with the look from `SpecialStyles.lines`, clamps a radius to 0 to 50 mm and notes it. The export writes them in a new file and in a patch. The look goes through `styles_to_raw`, keyed by the index in the raw event, so it follows its object. In a linked file the base object is kept when both corners and the radius are equal, which keeps its bytes. A look reset to the default is written out onto a file with another look, as for a line.
- **Sync.** The shape merges in `special/<id>`, the look in `special/<id>/appearance` and the radius in `special/<id>/corner_radius`, so a move on one side and a new colour on the other merge without a conflict.
- **Editor.** Both are drawn as outlines in the overlay, in the colour, kind and width of their look. A double outline is two shapes `(gap + width) / 2` outside and inside, a dashed one has a dash pattern, and a rounded rectangle has rounded corners. Only the outline takes clicks, so the inside stays free for the controls below it. The add menu has two entries, each takes two corner clicks. The "Look" block of a line serves both and has a corner radius field for the rectangle. Rotate is off for both. The print preview hands both to core's overprint (core ADR 0059); how much of the look and radius core draws there was not checked.
- **Print.** freemapper-print draws the shapes only from the first release built on core 0.47. `print` adds the warning `print-warning-needs-shapes` for a course that a rectangle or ellipse belongs to, when the installed print is older than 0.21.0 (ADR 0124). Amended 2026-12-19: freemapper-print has not confirmed a version and asked for no fixed number. The warning now says only that this print does not draw them and that freemapper-print has not yet said from which release it does; the check still fires below 0.21.0, because 0.20.0 and older are built on core 0.46 and cannot draw them, and a newer print gets no warning.

## Consequences

- A `.ppen` with a rectangle and an ellipse makes a byte-identical round trip through import and a no-op export patch.
- A rectangle with rounded corners and a dashed look is stored and written in full. How the preview and freemapper-print draw radius and look depends on core and was not checked.
- The test fixture `ppen/s3b-shapes.ppen` is made by hand from Purple Pen's `EventDB.cs`. Purple Pen 4 has not read it (plan question Q2 is open).
- The pin change adds no behaviour of its own.

Source: plan `docs/superpowers/plans/2026-12-16-m3-p4-core-release.md`, tasks B1.1 and B1.2; freemapper-core ADR 0059.
