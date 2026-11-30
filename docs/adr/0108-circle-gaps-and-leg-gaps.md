# 0108: Circle gaps and leg gaps

Status: Accepted, 2026-11-30 *(Claude's call, from the parity roadmap items A3 and A4)*.

## Context

Purple Pen lets a course setter cut a gap into a control circle and into a leg, so that a symbol of the map stays
readable. The project did not know either kind. The import read the gaps and only noted that it dropped them. The
export wrote empty gaps, and the patch overlay copied the circle gaps of the base file into every stop, so a round
trip kept them by accident and no course could ever lose or change one.

Purple Pen shares circle gaps by control and circle-gap scale, so every course at that scale draws the same ones. It
shares a leg by the ordered pair of controls. freemapper-core v0.29.1 reads and writes both kinds and draws them, and
its writer refuses two courses that give one control different circle gaps (`SharedCircleGaps`) or one leg different
gaps (`SharedLeg`).

## Decision

- **Types.** `CircleGap { start, end }` holds degrees on the map: y down, from east towards south, which is clockwise
  on the paper. The import flips the file's frame (Purple Pen counts counter-clockwise), and the export flips it
  back. `LegGap { from, to }` holds map millimetres along the leg, through its bends, from the centre of its first
  control. Both are rounded (0.01 degree, 0.001 mm) and stored as `[a, b]` pairs.
- **Normal form.** A circle gap has `start` in 0 to 360 and `end` in `(start, start + 360]`, so a gap across east has
  `end` above 360. A leg gap has `0 <= from < to`. Ranges are sorted, and overlapping or touching ranges are merged.
  Full coverage of a circle is `[0, 360]`.
- **Refusals.** A range without extent, longer than a full circle, beyond 720 degrees, not finite, or a leg gap that
  starts below 0 or ends beyond the length of the leg (checked where the length is known), and more than 64 ranges at
  one place. An unsorted or overlapping list is merged, not refused.
- **Storage.** Per course, on individual courses only: `circle_gaps` and `leg_gaps` on each stop (the circle at this
  visit, the leg that leaves it), `start_leg_gaps` for the leg from the start and `finish_circle_gaps` for the finish.
  The keys have a serde default and stay out of the file while empty, as in ADR 0107, so `FORMAT_VERSION` stays.
- **Sharing.** The edit operation takes `same_scale`. When set, the same ranges go to every other individual course
  that visits the control, or ends at the finish, at the same effective print scale (the planned print scale, else the
  map scale). The ranges always go to every visit of the control in the edited course, because the writer refuses
  two lists for one circle. The CLI and MCP set `same_scale` by default (`--no-same-scale`, `same_scale: false` opt
  out) like the editor, so a shared control does not fail at export *(Claude's call)*. Leg gaps have no switch and
  belong to the named course only, as bends do (`set_leg`); the same leg in another course needs the same call, and a
  disagreement shows as `SharedLeg` at export. Sync works per visit; it exports the project first, so a hand-edited
  project whose visits disagree stops with `SharedCircleGaps`, and a merge cannot make them diverge.
- **Import.** Gaps go to the stop or the leg they belong to. The notes about unsupported gaps are gone. A leg whose
  two halves the import merged across a map exchange into one leg with bends loses its gaps, with the note
  `LegGapsAcrossMapExchange`. More than 64 ranges at one place are cut with the note `GapsLimited`.
- **Export overlay.** A stop or leg whose gaps equal what the import made of the visit takes the base file's gaps, so
  its bytes stay. Otherwise the project's value is written. A stop with no imported counterpart keeps its own gaps,
  and when it has none it takes the base file's gaps of its control at its scale, so a new course next to a gapped one
  does not trip `SharedCircleGaps`. A gap that the project clears is gone from the file. If another course at the same
  scale still draws it, the writer's `SharedCircleGaps` error names the disagreement, and the old gap is not copied
  back. A leg gap across a map exchange stays in the file while the
  project leaves that leg alone.
- **Sync.** Circle gaps merge per stop (`course/<name>/circle-gaps/<code>`, with `#<visit>` from the second visit, and
  `course/<name>/finish-circle-gaps`), leg gaps event-wide per leg (`leg/<from>-<to>/gaps`).
- **Surfaces.** The library has `set_circle_gaps` and `set_leg_gaps`. The CLI has `course gap` with `--control`,
  `--finish`, `--leg-after`, `--leg-from-start`, `--range A,B` (repeatable), `--clear` and `--no-same-scale`. MCP has the
  tools `set_circle_gaps` and `set_leg_gaps`; the tool count goes from 57 to 59. Both replace the whole list, and an
  empty list clears it. The editor shows handles at the ends of the gaps of the selected control and along the
  selected leg, with "Add gap" and "Same scale" in the properties, and sends the whole list through the same
  operations.
- **Editor limits.** Finish circle gaps are drawn but have no handles; they are set by CLI or MCP. A drag
  redraws the arcs after the drop, not during it.
- **Drawing.** The editor overlay and the print preview cut circles and legs at the gaps. `print_layer.rs` hands them
  to the renderer of freemapper-core, so the preview and freemapper-print draw what the overlay draws, and `print`
  writes them into its `event.ppen` through the export.
- **Automatic gaps** (a leg crosses a later leg or passes a circle, circles that touch) are not stored. Purple Pen
  computes them when it draws.
- **Checks.** No rule changes. `check` and the number placement still treat circles and legs as whole *(Claude's
  call)*: a number may stand in a gap, and the rules measure the printed symbol.

## Consequences

- A `.ppen` with manual gaps makes a round trip through import, edit, export and sync without losing them. The sample
  file Lincoln Park, with a circle gap and a leg gap, imports, exports onto itself byte for byte and imports again
  equal.
- `SharedCircleGaps` and `SharedLeg` now show up when courses disagree, where the old overlay hid the question.
- A leg gap is a distance, so moving a control can leave it beyond the shortened leg. Export and drawing clip it and
  the file keeps the stored value. A change to the stops that sends a leg to another stop removes its gaps with its
  bends and tape (ADR 0024, ruling R12). Circle gaps are angles and stay with the control visit.
- A control visited twice shows and edits the gaps of its first visit in the editor. The CLI and MCP address each
  visit by position.
- Project files written by this version carry gap keys that older versions do not know. Older files load unchanged.
- Purple Pen 4 has not read a file that this version wrote with a gap across east or a gap at a finish; the
  hand-made cases are tested against the reader of freemapper-core only.
