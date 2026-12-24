# M4 step 2: writing and editing forks and loops

Date: 2026-12-24. Follows [the M4 design](2026-12-24-m4-forks-loops-design.md) and ADR 0138. Status: proposal
*(Claude's call)* until the user objects; the user approved "forks, loops, relay" for M4 and said "weiter".

## Intent

After step 1 a Purple Pen course with forks is read and kept, but nothing can write its graph and nothing can make
one. Step 2 closes that: a person (CLI, MCP, editor) turns an individual course into a forked one, changes the
branches, and the program writes the result into a `.ppen` that Purple Pen opens. This is the part of M4 that
makes courseplan better than reading Purple Pen: relay and butterfly courses can be set from a script.

## Goals, non-goals

- Goals: write the graph to new and existing `.ppen` files; operations to add a fork, add a loop, change the
  controls of a branch, remove a split, convert a forked course back to an individual one when it has no splits;
  the same operations as CLI commands, MCP tools and editor controls; `check` and reports keep ignoring forks
  until step 3.
- Non-goals: team assignment and variation report (step 3, 4), IOF XML with teams, fairness checks, shapes that
  core's reader refuses as `Unverified` (loop in loop body and the others; the editor must not offer them).
- Anti-goal: a file Purple Pen cannot open. Nothing is written unless core's walk check accepts the graph.

## Approaches

1. **Graph editing in the model, core writes it (recommended).** Core gets a checked constructor
   `VariationCourse::from_graph(...)` and writes a `VariationCourse` in `write` (new file) and `patch` (matched
   course). The model edits `nodes`/`splits` with small pure operations and asks the constructor to validate.
   One walk check, shared with the reader.
2. **Validate in the model, core only serialises.** Duplicates the walk rules in two repos. Rejected.
3. **Generate the XML in courseplan.** Bypasses core's patch, which owns ids, legs and gaps. Rejected.

## Design

Three sub-steps, each its own plan, branch and release:

- **2a core** (own repo, additive release, then pin): `VariationCourse::from_graph(name, kind, nodes, splits, ...)`
  with the existing checks; `Event` carries variation courses; `ppen::write` writes them; `patch` rewrites the
  course-control chain of a matched variation course instead of refusing with `Unsupported`, keeps legs and gaps
  of controls that stay, and deletes unused course-controls. Tests: round trip of every variation fixture
  through patch with no change gives the same file; an edited graph reads back equal.
- **2b courseplan library, CLI, MCP**: model operations `fork_add`, `loop_add`, `branch_set`, `split_remove`,
  `fork_to_individual`; `ppen_export` writes nodes; `sync` merges per course-control. CLI `course fork add|set|remove`
  and `course loop add|remove`; MCP `add_fork`, `add_loop`, `set_branch`, `remove_split`; parity tables, manual,
  AGENTS.md. A fork is addressed by the number of the stop it follows (counted from 1 as in `course exchange`).
- **2c editor**: draw the branches, buttons for the same operations, undo as one step. Last, because it
  needs the browser check that earlier steps could not run.

## Left to the builder

Shape of the CLI arguments (branches as `--branch 31,32 --branch 33,34`), field names of the TOML tables
(already fixed in step 1), wording of the texts.

## Open

- Whether Purple Pen opens a file with a fork written by the new writer is tested only by the user
  (as with earlier writers). Core's own samples are the oracle until then.
