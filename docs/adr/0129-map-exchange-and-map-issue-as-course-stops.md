# 0129: Map exchange and map issue point as course stops

Status: Accepted, 2026-12-16 *(Claude's call)*. Closes the gap `gap-map-exchange` of ADR 0117. Follows the design of M3 (part P2). ADR 0131 amends the map issue point: it sits before the start or directly after it. ADR 0137 amends the export: a point before the start is written from scratch.

## Context

Purple Pen has a map exchange (where runners change maps, with an optional flip) and a map issue point. The import turned an exchange control into a bend of one leg and noted it; an exchange at a normal control was dropped; the gaps of the two legs around an exchange and the flip were lost, and a map issue point became a start. freemapper-print splits a course at an exchange, so the loss mattered on paper.

Core 0.46.0 reads and writes a map exchange completely: a control of kind `MapExchange`, and for a normal control the stop kind and `map_flip`. It reads a map issue point as a start. Its writer knows a map issue point only from a base file (`is_map_issue` in the patch), never from scratch.

## Decision

- **Two control kinds.** `ControlKind` gets `MapExchange` and `MapIssue` (file `map_exchange`, `map_issue`). They are controls of the event with a position, listed in a course like a crossing point: no number, no circle, and `ControlKind::ends_no_leg` says that a leg runs on through them in reports and lengths. Codes are `XCHG<n>` and `ISSUE<n>`.
- **Two fields on the visit.** `CourseControl.exchange` marks a visit of a normal control as an exchange too; `CourseControl.flip` turns the map over, at an exchange point or a marked visit. Both default to false and stay out of the file. Validation refuses `exchange` on any other kind and `flip` without an exchange.
- **Format.** `FORMAT_VERSION` stays 1 (the rule of ADR 0107 and 0116). Old files load and save unchanged; an older program refuses a file with the new kinds like any unknown kind.
- **Operations.** `add_passage`, `remove_passage` and `set_stop_exchange` in the library; CLI `course exchange` and `course issue`; MCP `set_map_exchange` and `set_map_issue`, which the editor runs through its operation route. A new point splits the leg it lies on: bends go to the side they lie on, taped stays taped, gaps of that leg are dropped and the answer says so. The leg into an exchange is taped, as Purple Pen flags it by itself.
- **Reports and checks.** An exchange and an issue point end no leg in `report leg-lengths`, and the length of a course is the same as with a bend at the same place. `check` ignores them for control rules (minimum distance included) and still tests their position against the map. IOF XML leaves them out and adds the length of their legs to the next stop.
- **Import.** An exchange control is a stop; an exchange at a normal control sets `exchange` and `flip`; a stop of kind start in the middle of a course (core's reading of a map issue point) becomes a `MapIssue` control, unless some course starts at it. A map issue point as first stop is the start, with the note `MapIssueAsStart`. The notes `MapExchange`, `MapExchangeAtControl` and `LegGapsAcrossMapExchange` are gone.
- **Export.** An exchange is written as core wants it. A map issue point is written only when the base file has a start-kind control of that code, which the patch keeps as a map issue point; any other export leaves the stop out, joins the legs and notes `MapIssueNotWritten`. The overlay no longer takes exchange controls from the base file, and `same_course` compares the new fields.
- **Sync.** The three kinds pair as crossing points do (by shape and order). `course/<name>/exchange/<code>` and `course/<name>/flip/<code>` are new fields of one visit; stops carry them through a merge of the stop list.
- **Editor.** A button pair on a chosen leg adds a point in the middle of it, a chosen stop has the exchange and flip boxes and a remove button. Each is one operation and one undo step.

## Consequences

An exchange survives import, export and sync with its flip and the gaps of its legs. A project that holds an old bend in place of an exchange keeps it; the person can add the exchange by hand. Writing a map issue point into a new file needs a change in freemapper-core (a `MapIssue` control kind in the writer). Until then the Purple Pen export of a new map issue point is a note, and `print` does not draw it. Cost if wrong: another field on `CourseControl`, which the sync field model and the overlay already carry.
