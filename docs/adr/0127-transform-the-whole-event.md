# 0127: Move, scale and rotate the whole event

Status: Accepted, 2026-12-16 *(Claude's call)*. Follows ADR 0109, which moves, rotates and stretches one special object.

## Context and decision

A map is often redrawn, shifted or turned in Mapper after the courses are set. Moving every control and special object one by one is long work and easy to get wrong. `event transform` (MCP `transform_event`, a dialog in the editor) applies one similarity to the whole event: scale about a pivot, rotate about the pivot, then move.

- **What moves.** Controls, every point of every special object, the bends of every course kind, the print area of a course, and the rejected sites. A print area becomes the box around its four moved corners, so a rotation can grow it; it is not held to the mapped area, because a sheet may reach past the map (ADR 0109 checks points only).
- **What follows.** A rotation turns circle gaps (clockwise degrees, plus the angle) and the direction of a number placement (counter-clockwise degrees, minus the angle); an optional crossing point adds the angle to its orientation. A scale multiplies leg gaps (map millimetres) and the stretch of an optional crossing point, and the font height and box of a text, by the same rules as `stretch_special`. Circle gaps, number gaps and line looks are print millimetres or degrees and stay under a scale.
- **Pivot.** The one given, or the centre of the bounding box of all controls and special objects; without a pivot the origin of the sheet would throw the event off the map.
- **Refusals.** Every new point is checked against the map extent and the coordinate limit. Nothing is written when any point, text size or angle is refused (the change runs on a copy). An image or a descriptions box is an axis-aligned box and refuses a rotation, as `rotate_special` does. A scale outside 0.01 to 100, an angle outside -360 to 360, a non-finite number, and a call that changes nothing are refused; an event without a control and without a special object has nothing to transform.
- **Dry run.** `--dry-run` (`dry_run`) reports the number of controls and special objects and the box around them afterwards, and writes nothing. The editor uses it for its preview.
- **Editor route.** The editor runs the tool through its operation route like every other edit, so one dialog is one undo step; no route of its own.

## Consequences

An event can follow a redrawn map in one call. A text that would leave the size range of 1 to 50 mm blocks a scale for the whole event; the person scales in smaller steps or resizes the text first.
