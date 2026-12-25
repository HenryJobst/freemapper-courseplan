# 0140: Forks and loops in the editor

Status: Accepted, 2026-12-25 *(Claude's call; editing forks in the editor is part of the goal *(user)*; design `docs/superpowers/specs/2026-12-24-m4-step2-edit-forks-design.md`, plan `2026-12-25-m4-step2c-editor-forks`)*.

## Context

ADR 0139 made the graph of a forked course editable from the command line and the assistant. The editor refused such a course: `overlay` answered with an error, and the page assumed that every course has a stop list. The editor draws a score course without a running order already (ADR 0069), with the mandatory links as plain lines between controls.

## Decision

- **Drawing.** The overlay of a forked course has the controls its graph names, the start and the finish, and one straight line per edge of the graph (`links`, with `plain` set). Each line leaves the symbol of its two ends, as a leg does. The edges are every `next`, the further branches of a fork from the node in front of the first one, and the body of a loop from the node that enters its exit. No bends, gaps, numbers or taped marks are drawn, and nothing can be selected on a line. All branches have one colour.
- **No legs.** A forked course has no leg to select, no stop list, no course mode and no print preview in the page, as a score course. The course data and duplicate buttons are left out, because `set_course_details` and `duplicate_course` refuse it.
- **Operations.** `add_fork`, `add_loop`, `set_branch` and `remove_split` leave `EDITOR_EXCLUDED` and join `EDITOR_TOOLS`, so the page runs them through `api/op`, each as one undo step with its own label. The page sends text, `31,32` for a branch and `32,33; 34` for the branches of a fork, and the tool refuses what core refuses; the page shows that sentence unchanged and writes nothing. What was typed in the add form stays while the project does not change.
- **Panel.** `api/state` gives each forked course the `forks` that `list_courses` gives. The panel lists them, with a field and a button for each branch and a remove button for each entry. The add form takes a place (directly behind the start, or behind a stop along the first branches) and sits under the stop list of an individual course too, because that is where the first fork is made.

## Consequences

- A relay or butterfly can be set and checked by eye in the editor. The branches are not told apart on the map; the panel shows which controls belong to which branch.
- Dragging a control of a forked course moves it for every course that visits it, as for a score course. The editor does not offer to move it for one course only.
- The page's size budget grew by 10 KiB.
- Cost if wrong: one overlay function, one script file and the four lines in `EDITOR_TOOLS`.

Source: plan 2026-12-25.
