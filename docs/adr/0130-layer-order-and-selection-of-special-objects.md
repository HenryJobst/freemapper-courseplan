# 0130: Layer order and selection of special objects

Status: Accepted, 2026-12-16 *(Claude's call)*. Follows the design of M3 (part P3).

## Context

Special objects overlap: a white-out covers a boundary, a text sits on an area. Purple Pen draws them in the order of the file, so the order decides what is on top. courseplan kept that order in `Event.specials` but gave no way to change it, `sync` did not see a reorder, and the editor could select only one object at a time. The design proposed a `Special.order` integer.

## Decision

- **The order is the list order of `Event.specials`, back to front.** No `Special.order` field. Import keeps the file order and a new file is written in list order. The patch writer of the core keeps the elements of the base file in place, so the export moves the `special-object` elements afterwards into the slots of the project's order (`ppen_export/order.rs`); no change to the core was needed. the editor overlay draws the list in order. A second number beside the list could disagree with it; the list cannot. `FORMAT_VERSION` stays 1 and old files load and save unchanged.
- **Layer position.** Every special object except start and finish has a layer. Its position is its 1-based place among those objects, back to front. Start and finish are controls in Purple Pen and have no layer; they keep their slots in the list when others move.
- **Operation.** `special order ID --front | --back | --to N`, MCP `order_special`. The answer is `{ ok, id, position, count }`. A position outside 1 to `count`, a start or a finish is refused and nothing changes.
- **Sync.** One field `special/order` holds the order of the special objects that exist on base, ours and theirs. One side changed: that side wins. Both sides changed it differently: one conflict. Objects added or deleted on one side have their own outcomes and do not enter this field, so a new object in Purple Pen and a reorder in the project merge without a conflict.
- **Editor selection.** Shift-click adds a special object (start and finish included) to the selection or takes it out; a plain click selects one object as before. Controls are not multi-selected. Moving a control asks whether other courses move along and may split the control, which does not batch into one step, and the design does not ask for it. Dragging any member moves the whole selection, Delete removes it, Esc clears it.
- **One undo step.** Two operations that only the editor runs, `move_specials` and `remove_specials`, take a list of ids and change them in one write, all or nothing. They are no MCP tools and no CLI commands, as `score_apply_draft` (ADR 0069); assistants keep the single-object tools. The editor's operation route records one step per call (ADR 0043).
- **Buttons.** "Bring to front" and "send to back" work on one object. With several selected they are off: the design gives no rule for the order of the members among themselves.

## Consequences

An order set in the project reaches the `.ppen` and survives `sync`. Purple Pen 4.0 was not checked for whether it draws in file order or by object id; a linked file keeps the ids of its objects, so the order may not show in Purple Pen. Print through freemapper-print reads the file and is not checked either. A file with many objects costs one list copy per reorder, which is negligible. Cost if wrong: add `Special.order` later as an optional field, which old files need no step for.
