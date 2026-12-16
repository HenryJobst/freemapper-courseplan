# M3: special objects, appearance and descriptions complete (design)

Status: proposed, 2026-12-16. Roadmap: `docs/superpowers/plans/2026-11-30-purple-pen-parity-roadmap.md`, M3.
Statements are marked *(user)* for what the user decided and *(Claude's call)* for what is only proposed.

## Intent

*(user)* The user asked for M3 right after the M2 gaps (2026-12-16). The roadmap goal stands: a Purple Pen event
with all 16 special kinds imports, shows, edits and exports without loss, and the description sheet and the
appearance match Purple Pen. Every function exists as CLI, MCP tool and editor operation (ADR 0115, 0125).

## What is already done (the roadmap table is out of date)

- A7: crossing point orientation and stretch go both ways (S3b, ADR 0116). Done.
- B1, B3, B6: boundary, registration mark, optional crossing, temporary construction, image, descriptions box,
  white-out, move/rotate/stretch (ADR 0109, 0116). Done.
- B2 partly: text and line keep font, colour, box, line kind (ADR 0116, `set_text_style`, `set_line_appearance`).
- B4, B5: image and descriptions box exist as special objects and round-trip.

## What is open

| Part | Items | Needs core |
|---|---|---|
| P1 Move the whole event | E3 move, scale, rotate all controls and specials; E2 change the map file | no |
| P2 Map issue and map exchange | B7: course items with flip instead of a bend or a start | no (core 0.46 reads and writes `MapIssue`, `MapExchange`) |
| P3 Selection and order | F: layer order of special objects, multi-select in the editor | no |
| P4 Core release | B2 rectangle and ellipse; A8 punch pattern per control and punch card; A9 custom description text, key, standard per event; A10 appearance settings; A1 text lines before and after a description | yes (core 0.47) |

## Approaches

1. **One big plan.** One branch for all four parts. Rejected: P4 waits on a core release and would hold P1 to P3
   back; a review of one huge diff is weak.
2. **Four plans in order P1, P2, P3, P4** *(Claude's call, chosen)*. P1 to P3 ship in courseplan alone, P4 starts
   with the core change and ends with a courseplan release. Each part is testable alone and merges on its own.
3. **P4 first.** Rejected: the core work is the largest and slowest part, and nothing else depends on it.

## Design

### P1 Move the whole event (E3, E2)

- `event transform [--move DX,DY] [--scale F] [--rotate DEG] [--pivot X,Y]` and MCP `transform_event`: one
  affine change on every control, start, finish, special object, bend and number placement. Refused when a point
  would leave the map; nothing is written then. Rotation turns images, descriptions boxes and texts only by their
  corner, as `rotate_special` does (ADR 0109). `--dry-run` reports the new extent.
- `event set-map FILE` and MCP `set_event_map`: points the project at another `.omap` or `.xmap` of the same
  scale; refused when the scale differs or when points lie outside it, unless `--transform` is given with a move.
  The `.ppen` link keeps its path. Rationale: the map is redrawn or shifted in Mapper often.
- Editor: one dialog "Move event" with the same three fields; set-map stays CLI and MCP (the person rarely does
  it) *(Claude's call)*; the parity registry names it as not in the editor with a reason.

### P2 Map issue and map exchange (B7)

- Model: a course stop kind `MapIssue` and `MapExchange` as course items with a `flip` flag (the part of the map
  that changes side) instead of a bend. An exchange at a normal control keeps the control and adds the item.
- Import and export carry them as Purple Pen does; `check` reads them as part boundaries only for the print note
  (print splits at an exchange). Unknown-to-print is a note, not a finding.
- CLI `course exchange NAME --after N [--flip]`, `course issue NAME --after N`, MCP `set_course_item`.
- Editor: a context action on a leg, drawn with the Purple Pen symbols.

### P3 Selection and order (F)

- `Special.order` (integer, default by id order); `special order ID --front|--back|--to N`, MCP `order_special`;
  the `.ppen` list order carries it. Editor: shift-click multi-select, move and delete a selection, "bring to
  front" and "send to back". Selection moves are one undo step *(Claude's call)*.

### P4 Core release (core 0.47, then courseplan)

- Core: read and write `rectangle` and `ellipse` specials (colour, line width, fill), `punch-pattern` and
  `punch-card` per control and per event, `custom-symbol-text` per language with the description standard,
  `appearance` of the event, text lines before and after a description. Each gets a fixture from a real Purple Pen
  event or one made by hand and checked in Purple Pen 4.0, with source and date in the fixtures README.
- courseplan: model fields for each, round trip in `import`, `export`, `sync` (field keys in `sync/fields.rs`),
  CLI, MCP, editor. Appearance belongs to the print side (A10, H1): courseplan stores and round-trips it, and
  `print` passes it on in `event.ppen` (ADR 0104), without a rule of its own.
- The core change is its own plan in the core repository and ships first; courseplan then raises the pin.

## Goals

- All 16 Purple Pen special kinds round-trip, with their look.
- The description sheet text and punch data survive the round trip in both directions.
- Each part ends releasable.

## Non-goals

- No new print layout. freemapper-print draws; courseplan hands over the event.
- No route analysis, no forks or relay (M4).
- No handles for rotate and stretch in the editor (stays numeric, ADR 0109).

## Constraints

- ADR per significant decision (P1: transform and set-map; P2: course items; P3: order; P4: one per core feature).
- Bilingual docs and changelogs, Fluent texts in both languages, parity tests green, strict TDD.
- Core pinned by tag; P4 raises it to v0.47.0.

## Left to the builder

- Exact flag names beyond those above; the editor layout of the dialogs; the fixture contents.
- Whether `transform_event` shares code with the existing special-object affine helper (it should).

## Order and size

P1 about 3 days, P2 about 4 days, P3 about 3 days, P4 about 6 days plus the core release. Release after P3 as 0.28.0,
after P4 as 0.29.0 *(Claude's call)*.
