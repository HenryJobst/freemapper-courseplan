# M4: forks, loops and relay, step 1: read and round trip

Date: 2026-12-24 (approved by the user the same day). Roadmap: `docs/superpowers/plans/2026-11-30-purple-pen-parity-roadmap.md`, M4 (C2, C3, C4, D4,
G2, G7, C6 relay part). Marks: *(user)* decided by the user, *(Claude's call)* proposed.

## Intent

Purple Pen courses with forks and loops (relays, butterfly loops) must survive a trip through courseplan: read
from a `.ppen`, kept in the project file, written back, merged by `sync`, listed as variations and printed.
Today `import` skips them with the note "variations" (`ppen_import.rs:324`) and the model holds only a flat
`RelayPart` list (`types.rs:933`), which cannot express nested splits or loops.

## Decision *(user, 2026-12-24)*

M4 starts with reading and the round trip. Creating forks in CLI, MCP and editor, relay team assignment,
reports and checks follow as M4 steps 2 to 4, each with its own plan.

## Goals

- A `.ppen` with forks and loops is imported without loss, exported and synced unchanged.
- `list courses`, `info` and the editor show such a course and its variation count.
- `print` hands each variation to freemapper-print (print 0.18.0 reads variations).
- A shape that core refuses (`Shape`, `VariationError`) is skipped with the reason, as now.

## Non-goals (step 1)

Editing forks, team assignment, IOF XML with teams, fairness checks, per-part print areas (C4).

## Scope change *(Claude's call, 2026-12-24, after reading core's patch writer)*

`ppen::write::patch` leaves a course with forks alone when the event does not hold it, but refuses with
`Unsupported` when the event matches one (`patch.rs:603`). A graph writer means rewriting that 2600-line module.
Step 1 therefore reads and keeps: the project stores the graph read-only, shows it, prints it and leaves the
course in the linked file as it is. An export to a new file skips such a course with a note. Writing the graph
moves to step 2 (editing forks), where it is needed anyway.

## Findings

- Core v0.53.0 (we pin v0.47.1) reads the graph (`read_ppen_with_variations`, `VariationCourse`) but keeps nodes
  and splits `pub(crate)`. It exposes only `count`, `codes`, `variation_path`, `expand`, `visits`, `controls`.
  Neither read access to the graph nor a writer for it exists, so **a core release is needed** (roadmap says so).
- `ppen::write::patch` in core patches an existing `.ppen`; whether it keeps variation elements untouched is
  to be tested first.

## Approaches

1. **Opaque.** Keep the course's `<course-control>` XML as a blob in the project, show only count and codes.
   Smallest, loses every later edit, no model for step 2. Rejected.
2. **Graph in the model (recommended, Claude's call).** New `CourseKind::Forked { nodes, splits }` mirroring
   Purple Pen's structure (course-control id, control, next, split membership, `Fork`/`Loop`, join). Core gets
   public read access and a writer; the project file stores the graph as TOML tables. Step 2 edits the same
   graph.
3. **Expand to variations.** Store each variation as its own individual course. Breaks the round trip (3000
   courses, letters lost) and the shared identity. Rejected.

## Design

- Core (own repo, additive release): `VariationCourse::nodes()/splits()` accessors with public `Node` and
  `Split`, and a constructor from nodes and splits that runs the existing walk checks; `ppen::write` writes a
  `VariationCourse`.
- Model: `CourseKind::Forked` as above; validation reuses the core walk checks (depth, letters, join).
- Library: `ppen_import` reads with `read_ppen_with_variations`; `ppen_export` writes nodes back; `sync` field
  keys per course-control; refused courses stay skipped with the reason from `VariationError`.
- Glossary rows: fork, loop, variation, variation code, join. ADR for the graph model.
- Test source: Purple Pen's own samples (`variation` fixtures in core) copied with source and licence into
  `tests/fixtures/`.

## Left to the builder

TOML shape of the graph, order of field keys in sync, wording of texts (Fluent, de and en).

## Open

Whether `patch` keeps unknown variation XML intact is checked in task 1 of the plan; if not, core fixes it in
the same release.
