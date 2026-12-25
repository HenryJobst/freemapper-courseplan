# 0138: Courses with forks and loops are kept read-only

Status: Accepted, 2026-12-24, in part superseded by ADR 0139 (editing and writing) *(Claude's call; the order, reading and round trip first, is *(user)*; design `docs/superpowers/specs/2026-12-24-m4-forks-loops-design.md`)*.

## Context

Purple Pen stores a course with forks and loops (relays, butterflies) as a graph of course-controls. Until now `import` skipped such a course with the note "variations", and the model's `RelayPart` list cannot hold nested splits or loops. freemapper-core 0.54.0 exposes the graph (`VariationCourse::nodes`, `splits`). Its patch writer leaves a variation course alone when the event does not hold it and refuses when the event does (`patch.rs`), and no writer builds one from scratch.

## Decision

- **Model.** `CourseKind::Forked { variations, nodes, splits }`: `nodes` are the course-controls (`cc`, `control`, `next`, `split`), `splits` the forks and loops (`kind`, `end`, `members`), all links as indices. `variations` is the count as core gives it. `validate` refuses an index outside the graph (`ModelError::ForkGraphIndex`) and checks that every control is defined. `FORMAT_VERSION` stays 1; a file without such a course loads unchanged.
- **Read-only.** No command edits the graph. Operations that name controls (rename, remove, transform) follow it, but none changes its shape.
- **Export.** A forked course is not written to a new file; the note says so. An export onto the linked file leaves the course in it as it is, because the event does not hold it for the patch.
- **Release.** Writing the graph, in a new file and in a patch, is part of the step that lets the person edit forks.

## Consequences

- A relay with forks from Purple Pen shows in lists, reports and prints, and survives export and sync in the linked file.
- A forked course is lost when exporting to a new file until the writer exists; the note names it.
- Cost if wrong: one enum variant and its arms.

Source: design 2026-12-24, core 0.54.0.
