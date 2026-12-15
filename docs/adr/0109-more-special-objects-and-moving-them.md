# 0109: More special objects, and moving, rotating and stretching them

Status: Accepted, 2026-12-01 *(Claude's call, from slice S3a of the lossless round trip; the scope "move, rotate, stretch of every special object" is *(user, spec)*)*. Replaces the "no move operation" decision of ADR 0049.

## Context

Purple Pen has more kinds of special objects than the project. The import read boundaries, lines, white-outs and texts and then dropped them with a note. The export could not bring them back, so a round trip through the project lost them. ADR 0049 ruled out a move operation for the editor: a wrong object was deleted and drawn again. The spec of the lossless round trip asks for both changes in slice S3.

freemapper-core v0.34.0 already has the four kinds as `Special::Boundary`, `Line`, `WhiteOut` and `Text`. Reading the changes from v0.29.1 to v0.34.0 showed only additions to the crates this project uses, so the bump compiled unchanged. Three limits of core decide what the project can do:

- The writer refuses a `Special::Text` (the model keeps no box width) and writes a line with a default appearance.
- The renderer draws boundaries, lines and texts but ignores white-outs.
- Core reads the registration mark, the optional crossing point, the temporary construction and the image only as unknown elements.

## Decision

- **Pin.** All `freemapper-*` dependencies move from v0.29.1 to v0.34.0. Nothing in the code had to change for it. The lock file and `docs/sbom.cdx.json` follow.
- **Four new kinds.** `SpecialObject` gets `Boundary { points }`, `Line { points }`, `WhiteOut { polygon }` and `Text { map_mm, text, size_mm }`, in the file as `boundary`, `line`, `white_out` and `text`. All four take the course list of the other non-start kinds. A boundary and a line need two points, a white-out three. The old kinds and files are unchanged, and `FORMAT_VERSION` stays (the rule of ADR 0107).
- **Text rules.** `map_mm` is the top-left corner of the text box in the map frame, y down. The text has 1 to 200 characters, is not blank and has no control character except the line break. `size_mm` is the font height on the printed page, 1 to 50 mm, rounded to 0.01. The model has no box width and no font, because core has none.
- **Import.** The four kinds arrive with the ids `BOUNDARY<n>`, `LINE<n>`, `WHITEOUT<n>` and `TEXT<n>`, numbered as `OOB<n>` is. A white-out with several rings becomes one object per ring. A point outside the map leaves the object out with the existing note. The note "special object skipped" is gone, because nothing is skipped any more. The registration mark, the optional crossing point, the temporary construction, the image and the descriptions special still come as unknown elements.
- **Export.** Boundaries and white-outs are written through core's variants, a white-out as one ring. A line the project creates gets core's default appearance. When the points of an imported line change, core's patch rewrites only the `location` elements, so colour and width stay as the base file has them (tested with a double line of width 0.6). Core cannot write a text. The overlay therefore keeps the base file's text when the project's text equals what the import made of it. A text that is new or changed here is not written: an existing one stays as the file has it, a new one is left out, and a note says so in both cases. A text the project removed is removed from the file. The elements for the kinds in the last bullet of the context are not in the model, so the patch leaves their bytes alone.
- **Sync.** The shape of the four kinds merges in the field that exists for the other kinds, `special/<id>`. The text and its size merge in a new field, `special/<id>/text`. A text changed only in Purple Pen arrives. A text changed only here is not in the exported view, so the three-way rule leaves it alone.
- **Check.** No rule is new or changed. The rule sources do not regulate boundaries, free lines, texts or white-outs, and a white-out over a control is a drawing decision. A test shows that a project with all four kinds gets the same findings as one without them. The new kinds block no site in the score search.
- **Transform operations.** `move_special`, `rotate_special` and `stretch_special` work on every special object, a start or finish included. Controls are not transformed.
  - Move takes `dx` and `dy` in map millimetres, y down. Rotate takes degrees clockwise on the paper, -360 to 360. Stretch takes `factor`, or `factor_x` and `factor_y`, each 0.01 to 100; both factors 1 is refused as a no-op.
  - The pivot is the centre of the bounding box of the points, or a given point. An object of one point (start, finish, first aid post, water point, text, a forbidden route of one point) has no extent: rotate and stretch refuse it without a pivot, and with one they move the point.
  - Each result is rounded to 0.001 mm, the precision of an import, so moving by `(dx, dy)` and back restores the imported value and the base bytes. Every point must lie on the map, or the whole operation is refused and the event stays as it was.
  - A text moves its corner like a point. Its lettering is not rotated, because Purple Pen text is horizontal. A stretch multiplies `size_mm` by the square root of `fx * fy` and is refused when the result leaves 1 to 50 mm.
  - Number placements of the courses are left as they are, as after `move_control`. A moved start or finish changes the length of its legs by itself and keeps bends and flags.
- **Surfaces.** The library has the three operations and `set_special_text`. The CLI has `special move --by DX,DY`, `special rotate --degrees D [--pivot X,Y]`, `special stretch (--factor F | --factor-x FX --factor-y FY) [--pivot X,Y]` and `special text [--text TEXT] [--size-mm MM]`; `special add` takes the kinds `boundary`, `line`, `white-out` and `text` (`--text`, `--size-mm`). MCP has `move_special`, `rotate_special`, `stretch_special` and `set_special_text`, and `add_special` takes the four kinds with `text` and `size_mm`. The tool count goes from 59 to 63. The three operations take `--json`.
- **Editor.** Dragging a selected special object moves it: a 3 px threshold, one `move_special`, one undo step, Esc cancels, and a click without movement sends nothing. A start or finish is dragged the same way. Rotating and stretching are numeric fields with buttons in the properties ("Rotate by", "Stretch x and y" with a lock for equal factors), with no pivot field, so the pivot is always the centre. Both are disabled for an object of one point. Handles on a bounding box are hard to hit on thin symbols at 1:1000 to 1:15000, a number is exact, and the end-to-end test can drive it without pixel arithmetic. Handles for rotation can come later without a new operation. Moving a single vertex is not part of this slice. Drawing the new kinds follows ADR 0049: polyline gestures for boundary and line (two points), an area gesture for the white-out (three), one click for a text whose content and size come from fields in the panel. The signs on the map are B, L, WO and T.

## Consequences

- A `.ppen` with a boundary, a line, a white-out or a text now makes a round trip through import, edit, export and sync. The registration mark and the other kinds of S3b arrive as notes and keep their bytes.
- A text that is new or changed here does not reach the `.ppen` until core can write one. The export says so each time. The project keeps the text, and the editor and `list specials` show it.
- Moving or stretching a text moves only its corner. As a text is not written to the `.ppen`, the move is not exported.
- A position is at most 100000 mm (`MAX_COORD_MM`) from the origin, checked before rounding and also without a map extent; a special object holds at most 200000 points (`MAX_SPECIAL_POINTS`, `ModelError::TooManyPoints`).
- A white-out does not whiten in the editor's print preview or in freemapper-print, because the renderer of core ignores it. The overlay of the editor draws it as a white fill.
- A line created here has core's default look. The project does not model colour, width or dash.
- An older program refuses a file with one of the new kinds, as it refuses any unknown `kind`.
- ADR 0049 no longer holds on the missing move. Its other rulings stand.
- Text box width and font, line appearance, the writer for text, the mask for white-outs and the remaining kinds are S3b and need changes in core.

Source: plan `docs/superpowers/plans/2026-12-01-m1-s3a-specials.md`.
- ADR 0116 replaces the statements on texts that are not written, on the missing box width, font, colour and line width, and on the registration mark and the other kinds that arrive as notes.
