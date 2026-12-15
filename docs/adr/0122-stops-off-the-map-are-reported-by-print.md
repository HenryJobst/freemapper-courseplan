# 0122: Stops that fell off the map are named when printing

Status: Accepted, 2026-12-15 *(Claude's call)*. Follows the M2 design (P3) and ADR 0084.

## Context and decision

When the map changes in freemapper (a mapper trims or moves it), the project file still holds the old positions. `check` finds a stop with no map object nearby (ADR 0084, 0087), but nobody runs it before printing. `print` now compares every start, finish and control of the printed courses with the extent of the map's terrain objects (`check::stops_off_map`, the extent that `map.inside` already uses) and adds one warning with the ids: a control by its code, a start or finish by its id. The PDFs are still made.

- The editor's preview already follows a changed map file and project; a control moved in the project reaches the next `print` run, because every run writes the event file again. Tests pin both.
- Not decided here: refusing to print, and moving the stops. Both would change the person's data or work, so the person decides.

## Consequences

A stop off the map no longer ends up silently in a sheet that shows nothing there. The warning appears in the CLI, in `print_courses` (`warnings`) and in the editor's print answer.
