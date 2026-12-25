# 0139: Forks and loops are written and edited

Status: Accepted, 2026-12-25 *(Claude's call; the goal, setting relay and butterfly courses, is *(user)*; design `docs/superpowers/specs/2026-12-24-m4-step2-edit-forks-design.md`)*. Supersedes the read-only parts of ADR 0138.

## Context

ADR 0138 kept the graph of a course with forks and loops but let nothing change or write it. freemapper-core 0.55.0 (its ADR 0066) can now write a `VariationCourse` into a new file and patch it into an existing one, and `VariationCourse::from_graph` runs the walk Purple Pen's reader runs.

## Decision

- **Core checks every graph.** The operations in `fork_edit` (`fork_add`, `loop_add`, `branch_set`, `split_remove`) change a copy of the nodes and splits and let core walk it. A graph core refuses, including the shapes it does not verify (a loop in front of the finish, a loop in a loop body), is an `EditError::Fork` with core's reason, and the project stays as it was. The model keeps no second set of rules.
- **Addressing.** `after` counts the stops along the first branch of every fork, from 1 as in `course exchange`; `--from-start` is directly behind the start. A fork ends at the stop that follows, and a loop runs its body in front of that stop. Fork and branch numbers count from 1 as `list_courses` shows them (`forks`).
- **Conversion.** An individual course becomes a forked one with its first fork or loop and an individual one again with its last removal. The nodes hold no bends, gaps, number placements, exchange marks or sheet texts, so those are lost on the way in, and the answer says so (`stop_data_dropped`). A course with a map issue point is refused.
- **Removing.** A fork keeps its first branch on the course, a loop its exit. A branch that holds the members or the end of another split is refused for `set_branch` and `remove_split`; that split is changed first. `course fork remove` takes loops as well, so there is no `course loop remove`.
- **Export.** A new file gets `from_graph`; the linked file gets `with_graph` on the file's own course, nodes that keep their course-control id keep their stop and legs, and course data counts only where the project differs from what the import made of the file. An export onto a file that is not the linked one numbers the nodes anew. `print` and the IOF XML still leave forked courses out and say so.
- **Sync.** The graph is one field of the course. Control identities stand in for codes, so renames merge as before. One side changed: that side wins, and a change by Purple Pen replaces the project's graph. Both sides changed it differently: a conflict the person settles. Parts of a graph are not merged.
- **Surfaces.** CLI `course fork add|set|remove` and `course loop add`, MCP `add_fork`, `add_loop`, `set_branch`, `remove_split` with equal answers. The editor draws forks in step 2c.

## Consequences

- A relay or butterfly can be set from a script and opens in Purple Pen, in principle: no file written by the new writer has been opened in Purple Pen.
- A graph that is valid for Purple Pen but not among core's verified shapes cannot be made here until core verifies it.
- Cost if wrong: one module, one sync field, four tools.

Source: design 2026-12-24, plan `2026-12-24-m4-step2b-edit-forks`, freemapper-core 0.55.0.
