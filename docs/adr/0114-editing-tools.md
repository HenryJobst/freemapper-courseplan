# 0114. Editing tools

Date: 2026-12-14
Status: Accepted

## Context

Purple Pen has everyday editing tools that courseplan lacked: copy a course, number the controls, remove the
controls no course uses, move a shared control for one course only, and codes with rules. Slice S6 of the lossless
round trip adds them to the library, the command line, the MCP server and the editor with the same answers
*(user, spec)*. The rulings below are *(Claude's call)*.

## Decision

- **Code rules.** A code that a user adds or changes (`add_control`, `set_control_code`, the new control of a split)
  is refused when it has white space or a control character inside. Everything else is allowed. A code with more
  than 3 characters (`too_long`), with a leading zero other than "0" (`leading_zero`) or one that reads as another
  number when turned by 180 degrees (`invertible`) comes back as a warning, `warnings: [{code, rule}]`. Score
  courses use longer codes, so refusing them would break working practice. A code already in a file is never
  tested, so old projects load and edit as before. Empty codes and white space at the ends stay with the model's
  validation.
- **Invertible.** The turned reading maps 0, 1 and 8 to themselves, 6 to 9 and 9 to 6, reverses the digits and
  compares. A code with any other digit is not invertible. 6, 9, 68, 100 (reads 001) and 106 are invertible. 8, 11,
  69 and 88 are not, because they read the same turned. The check reuses the function behind the rule
  `code_confusable_next`.
- **Swap.** `change_code` takes `swap`. Without it a taken code is refused, and the error text names `swap` as the
  way out. With it the two controls exchange their codes everywhere: courses, score values (each score control takes
  the value its new code carries), accepted findings and stored sync decisions. The exchange runs through a
  temporary code (`~swap0`, the first one no control uses), so no step meets a taken code. The answer has
  `swapped_with`. The editor asks "Swap the codes?" before it sends `swap`.
- **Move scope.** `move_control` takes a course name (`--course`, `course`) and optionally `new_code`. Without a
  course the control moves for every course, as before. With one, the course must be an individual course that
  visits the control, or the call fails with "does not visit". Three cases follow:
  - Only that course visits the control: a plain move.
  - Other individual courses visit it too: the control splits. A new control gets `new_code` or the next free code
    from 31, copies kind, description and number placement, stands at the new position and replaces every visit of
    the original in that course (a butterfly course replaces all of them). The other courses keep the original.
    A `new_code` is held to the code rules and must be free.
  - A score, team or relay course visits it: the call is refused, because its stops are not edited this way.

  Legs to or from a replaced visit lose bends, flagging and gaps (ruling R12 of remove_control, the same helpers
  `clear_changed_legs` and `remap_accepted_legs`). Accepted findings of that course follow the new code, and those
  on a leg that no longer exists are dropped. The answer has `code`, `split`, `cleared_legs` and
  `dropped_acceptances`. In the editor, dragging a control that several courses visit opens a dialog with "All
  courses", "Only in <course>" and "Cancel".
- **Remove unused controls.** `remove_unused_controls` removes every control, crossing points included, that no
  course of any kind uses. A control in a score, team or relay course counts as used. Start and finish are special
  objects and stay. `dry_run` lists the codes and changes nothing.
- **Automatic numbering.** `renumber_controls` gives codes from `start` (default 31) upward, in the order of first
  visit: courses in event order, stops in running order, then the controls no individual course visits in their
  current order. A crossing point keeps its code, and no control gets that code. Invertible codes are skipped unless
  `keep_invertible`. A control that already has its target code is not in the answer. The call is refused when a
  score, team or relay course uses a control, because the code of a score control carries its value. The renames
  go through temporary codes (`~renum<n>-<i>`), first all to temporary, then all to target, so an overlap between
  old and new codes cannot lose a control. `dry_run` returns the mapping and writes nothing.
- **Duplicate course.** `duplicate_course` copies an individual or score course under a new name: controls, bends,
  flagging, gaps, climb, print scale, course data and number placements. It does not copy classes, because a class
  belongs to one course, and it does not copy accepted findings. The copy has no `.ppen` id. Every special
  object that lists the source also lists the copy; an object for all courses (empty list) stays so. The name follows the rules of `rename_course`. Team and relay courses are refused.
- **Surfaces.** CLI: `control add` (also `--json` warnings), `control move --course NAME [--new-code CODE]`,
  `control code --swap`, `control prune [--dry-run]`, `control renumber [--start N] [--keep-invertible]
  [--dry-run]`, `course duplicate FROM TO`, each with `--json`. MCP: `remove_unused_controls`, `renumber_controls`
  and `duplicate_course` are new (70 tools), and `add_control`, `move_control` and `set_control_code` have the
  parameters and answers above. Editor: a swap question, the move dialog, "Remove unused controls..." and "Number
  controls..." in the Event menu (each shows the dry run first), "Duplicate course" in the course properties, and
  the code warnings in the status line.

## Consequences

A project that holds a code longer than 3 characters or with a leading zero keeps working, and only the codes the
user adds or changes are tested. Renumbering is all or nothing, and a project with a score course that uses
controls cannot be renumbered; the person changes those codes one at a time. A copied course needs classes
assigned again.

A split of a shared control leaves stored sync decisions alone that name the old code for the changed course. The new
control is a new control for a `.ppen` sync, so nothing refers to it yet.
