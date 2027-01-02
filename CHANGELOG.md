# Changes

[Deutsche Version](CHANGELOG.de.md) · [User manual](docs/manual/en.md)

This file lists all notable changes to freemapper-courseplan, newest first. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Changed

- The READMEs link to the freemapper accounts on Instagram and Facebook.
- The README has a badge for supporting the project through GitHub Sponsors or Ko-fi.
- English comes first: `README.md`, `CHANGELOG.md` and the other documents are English, German is in `X.de.md`.
- freemapper-core v0.59.0 (before: v0.55.0). It knows NZTM2000 (EPSG:2193), the grid of New Zealand.

### Fixed

- The page of the editor limits the number of open connections and the time a request may take to send its headers.
- On Windows, `update` and `update --rollback` try again when another program, such as a virus scanner, still holds the file.

## [0.37.0] - 2026-12-25

### Added

- The editor draws forked courses and edits them (ADR 0140). A forked course is drawn as straight lines along the edges of its graph. Its properties show a Forks and loops panel: one entry per fork or loop with the controls of each branch, a field and a Change button per branch, a Remove button per entry, and a form that adds a fork or a loop at a place of the course. The same form sits under the stop list of an individual course. Each button runs `add_fork`, `add_loop`, `set_branch` or `remove_split`, is one undo step and shows the sentence of a refusal. A forked course has no legs, bends, gaps, numbers, course mode or print preview in the editor.

## [0.36.0] - 2026-12-25

### Added

- Forks and loops can be set and edited (ADR 0139): `course fork add|set|remove` and `course loop add` on the command line, `add_fork`, `add_loop`, `set_branch` and `remove_split` in the MCP server. `list courses` and `list_courses` show them with their number and the controls of their branches (`forks`). An individual course becomes a forked one with its first fork and an individual one again when the last is removed; the bends, gaps and number placements of its stops are not kept when it is converted, and the answer says so. freemapper-core checks every graph before it is kept; a shape that no Purple Pen sample confirms is refused with its reason. The editor does not draw forks yet.
- `export --ppen` writes forked courses into a new file and into the linked file; there the legs, circle gaps and stop data of the controls that stay are kept. An export without a change gives the file back. `sync` merges the graph as one value: when only one side changed it, that side wins, and when both did it is a conflict. A file written this way has not been opened in Purple Pen yet.

### Changed

- freemapper-core v0.55.0. `print` and the IOF XML export still leave forked courses out and name them in a note.

## [0.35.0] - 2026-12-24

### Added

- Courses with forks and loops from Purple Pen (relays, butterflies) now arrive instead of being skipped. The project keeps the graph and the number of variations (`list courses`, MCP `list_courses`: `kind` `forked`, `variations`, `splits`) and does not edit it (ADR 0138). `export` onto the linked file and `sync` leave the course in the file as it is. It does not go into a new file or into `print`; a note names it. Writing the graph and editing forks follow in the next step of M4.

### Changed

- freemapper-core v0.54.0.

### Fixed

- The first `sync` of a project with a Purple Pen file no longer reports a conflict in `event/description-language` (or `event/description-standard`) when the project sets neither. The project's side showed a made-up `en` and 2018 against the file's own values. The value of the file stays.
- freemapper-print has drawn a partial flagging since 0.20.0; AGENTS.md and the manual said it did not.

## [0.34.0] - 2026-12-23

### Added

- The Purple Pen export writes a map issue point before the start into a new file too. Until now it wrote one only into a file that already had it. The place of the point in its leg (beginning, middle or end) is kept from a Purple Pen file, stored as `issue_at` in the project file, and merged by `sync`. A point directly after the start still goes only into a file that has it (ADR 0137).

## [0.33.1] - 2026-12-19

### Fixed

- The map layer of the appearance is limited to 0 to 1000. `event appearance --layer`, `set_appearance` and the project file refuse other values; a value out of range in a Purple Pen file is left out on import and reported (ADR 0136).
- In the appearance form, a purple with only one to three of its four values now shows an error instead of being ignored. Pressing Apply with no change says there is nothing to change. A set value goes back with "Not set"; for this there are `--unset NAME` and the `unset` parameter of `set_appearance`.

## [0.33.0] - 2026-12-19

### Added

- The appearance of an event: circle size, line width, centre dot, size, weight, font and outline of the numbers, the automatic leg gap, the scaling of the symbol sizes, how the purple meets the map, the purple itself, the colour of the description sheet and the OCAD overprint colours. Set them with `event appearance`, the tool `set_appearance` or the editor; `event_info` shows them as `appearance`. They come from a Purple Pen event, go back into it and merge in `sync`, each value alone (ADR 0136). A project linked to a file by an earlier release takes over the file's values at its first `export` onto that file or `sync`. A value the project removes stays in the file. Purple Pen applies them; the editor preview and freemapper-print do not draw them.

### Fixed

- The `print` warning for rectangles and ellipses no longer names a version that freemapper-print has not confirmed. It says that the installed print does not draw them and that freemapper-print has not yet said from which release it does (ADR 0133).

## [0.32.0] - 2026-12-19

### Added

- Punch patterns and the punch card. A normal control takes a punch pattern, a square grid of 1 to 32 by 1 to 32 dots, and the event takes a punch card with rows and columns (1 to 16) and the direction of numbering; a value never set stays empty. They are set with `control punch` and `event punch-card`, the tools `set_punch_pattern` and `set_punch_card` and the editor, come from a Purple Pen event, go back into it and merge in `sync`, each pattern and the card alone (ADR 0135). A project linked to a file by an earlier release takes over the file's patterns and card at its first `export` onto that file or `sync`, so that writing does not delete them. `print` does not draw them.
- `check` gives the hint `wkb2026.audit.missing_punch` for a control on a course without a pattern when another control has one.
- `list_controls` shows the pattern as `punch`, `event_info` the card as `punch_card`.

## [0.31.0] - 2026-12-19

### Added

- Texts on the description sheet. A control, a start and a finish take their own text (it replaces the symbols in the row) and a line above and a line below the row. A visit of a control in a course takes the two lines for that course. They are set with `control text`, `special text-lines` and `course text`, the tools `set_control_text`, `set_special_text_lines` and `set_visit_text`, and the properties of the editor, and they come from a Purple Pen event, go back into it and merge in `sync`, each text alone (ADR 0134).
- The event holds the description standard (2004 or 2018), the language of the descriptions and custom texts for symbols per language, with plural, gender and case. `event descriptions` and `event symbol-text`, the tools `set_description_settings` and `set_symbol_text` and the block "Descriptions" of the editor set them. A new Purple Pen file is written in that standard and language, and with 2004 the export names each symbol that 2004 does not have.
- `list_controls`, `list_specials`, `list_courses` and `event_info` show the texts and settings.

### Changed

- A project linked to a `.ppen` before this release takes over the texts of the file at its first `export` onto it or `sync`, with a note for each, and records it as `sources.ppen_extras = 1`. Until then the texts of the file stay as they are; from then on a text you clear is removed from the file. Purple Pen's punch patterns and punch card are not touched.
- The editor's size limits rise a little for the new fields.

## [0.30.0] - 2026-12-18

### Added

- Rectangles and ellipses are special objects. `special add --kind rectangle|ellipse --from X,Y --to X,Y` (tool `add_special`, the add menu of the editor) draws one between two corners, with no fill. Both take the look of a line (`special line-style`, tool `set_line_appearance`, the "Look" block of the editor), and a rectangle has a corner radius of 0 to 50 mm (`--corner-radius`, `corner_radius_mm`). They come from a Purple Pen event, go back into it and merge in `sync`. Neither can be rotated, and `event transform --rotate` refuses an event that holds one, as for an image. A stretch moves the corners and leaves line width and radius as they are. `print` warns when the installed freemapper-print is older than 0.21.0 and a course holds one, because older versions do not draw it (ADR 0133).

### Changed

- freemapper-core v0.47.1 replaces v0.46.0.

## [0.29.0] - 2026-12-18

### Changed

- The editor and the start page have the suite's new look, as freemapper-print does: flat colour, the orange of the control flag for the selection and the one main action, a pictogram before every tree row and every finding, a dark title bar, light and dark. The map stays light in the dark scheme too. Purple is left only as the course overprint on the map; marks on the map are blue (ADR 0132). In narrow windows (up to 800 px) everything is in one column and the properties no longer cover the map, and the status line wraps instead of cutting fields off. The Tab key reaches the menu before the panes. Buttons are at least 24 px high, and the text follows the font size set in the browser.
- The pictures in the manual show the editor in the new look; the captions name the findings and menu entries that are visible now.

## [0.28.1] - 2026-12-17

Version 0.28.0 was not published. Its changes are listed below and are part of 0.28.1.

### Changed

- A map issue point belongs to the start of a course, before it (as in Purple Pen) or directly after it. `course issue` takes `--before-start` or `--after-start` in place of `--from-start`, the MCP tool `set_map_issue` takes `before_start` or `after_start`, and the editor offers both on the leg from the start. A new point further back is refused; one in an older project file still loads and can be removed (ADR 0131).

### Fixed

- Importing or syncing a Purple Pen course that begins with a map issue point keeps its start. Before, the issue point became the start and the real start a map issue point inside the course. A project imported that way is not repaired by itself: import the `.ppen` again.

## [0.28.0] - 2026-12-16

### Added

- `event transform` moves, scales and rotates every position of an event at once: controls, start and finish, special objects, bends, print areas and rejected sites (`--move DX,DY`, `--scale F`, `--rotate DEG`, `--pivot X,Y`, `--dry-run`). Circle gaps and the direction of control numbers turn with a rotation, leg gaps and text sizes follow a scale. A result off the map changes nothing. The MCP tool is `transform_event`, and the editor has "Move event..." in the Event menu with a preview and one undo step (ADR 0127).
- `event set-map` (MCP `set_event_map`) points an event at another map file of the same scale. It is refused when the scale differs or a control or special object would lie outside the new map (ADR 0128).
- Map exchange and map issue point are stops of a course now (`course exchange`, `course issue`, MCP `set_map_exchange` and `set_map_issue`, "Map exchange on this leg" in the editor). An exchange is a point of its own or a normal control that is an exchange as well, and it can flip the map. The `.ppen` import and export carry them, `sync` merges them, and the legs on both sides keep their gaps. Before, an exchange became a bend of one leg and its gaps and flip were lost. IOF XML leaves both out. A map issue point is written to a Purple Pen file only when that file has it already; any other export leaves it out with a note (ADR 0129).
- The layer order of special objects: `special order ID --front|--back|--to N` and the MCP tool `order_special` say which object lies on top. The order is the list order, as in a Purple Pen file; the `.ppen` export writes it, and `sync` merges a reordering from either side (conflict key `special/order`). In the editor, Shift plus click selects several special objects, and moving or deleting them is one undo step each. A single object has "Bring to front" and "Send to back" buttons (ADR 0130).

### Changed

- A map exchange read from a `.ppen` is no bend any more, so the three import notes about it are gone. An old project that holds such a bend keeps it.

## [0.27.0] - 2026-12-16

### Added

- The column of the control description that shows the points of a score course is a setting now: `score course set --column a|b|h|none`, the MCP tool `set_score_course_details` with `score_column`, and a list in the Score panel of the editor. It goes to Purple Pen and freemapper-print and comes back with `import` and `sync` (ADR 0126).
- `AGENTS.md` describes one workflow from the map to the PDFs (map, `init`, courses, `check`, `print`, exchange) and names the parts of the other two programs. Two new tests keep it true: every MCP tool and every CLI command must be named in it (ADR 0125).
- `print` warns when the installed freemapper-print is too old to draw something your courses use: a first control number other than 1 (needs 0.19.0), the points of a score course or a partly flagged leg (0.20.0). The warning names both versions; the PDFs are still made (ADR 0124).
- `check` also tells which courses print at a scale that the layout of freemapper-print has no sheet for, in a group "print" (CLI) or the field `print` (MCP, `--json`). The notes are no findings: they do not change the counts or the exit code (ADR 0123).
- `print` names stops that lie outside the map, for example after the map was trimmed in freemapper, in a warning with their codes; the PDFs are still made (ADR 0122).
- One step from a map to PDFs: `init --print` (with `--ppen`, `--print-bin`, `--open`) and the MCP tool `init_event` with `ppen` and `print` start an event and print it through freemapper-print in one call. An event without an individual or score course is no failure: the project is written and the answer says there is nothing to print yet (ADR 0121).
- `import` and `sync` read score courses from a Purple Pen event. An edit of one in Purple Pen (controls added, removed or reordered, a course added or deleted) now reaches the project instead of being overwritten. Time limit, penalty and mandatory links are not in a `.ppen` and stay as they are; an imported course gets a time limit of 45 minutes and a note asks you to set the real one. Points that differ from the value of the code are left out with a note (ADR 0120).

### Changed

- Core 0.46.0: the pin moves up. The `.ppen` export names the points column of score courses (A, print's default) and keeps one that a base file holds. The editor's print preview still draws a partly flagged leg whole, while print now draws the flagged part dashed (ADR 0119).
- `print` hands score courses to freemapper-print too. Print draws the controls without legs, with the code as number; it does not show the value of a control yet. A score course has no print scale of its own, so set one with `course set --print-scale` when the sheet cuts it off (ADR 0118).

## [0.26.0] - 2026-12-15

### Added

- The Purple Pen export writes score courses: start, controls with their values as `points`, finish. Purple Pen has no place for the time limit, penalty and mandatory links, so they stay in the project and a note says so. Needs freemapper-core 0.44.0. `print` still leaves score courses out of the file it hands to freemapper-print (ADR 0118).

### Documented

- ADR 0117 records that core's course event is the model shared with freemapper-print and that the `.ppen` stays the carrier. A test (`suite_loss_audit`) compares the events before and after the export and lists each gap with its owner.

## [0.25.1] - 2026-12-15

### Fixed

- On Windows `check` overflowed the stack of the main thread on maps with several special objects. The program now works on a thread with a 16 MiB stack.

## [0.25.0] - 2026-12-15

### Added

- Five more special object kinds: registration mark, optional crossing point, temporary construction, image and descriptions box (ADR 0116). They come from a Purple Pen event, can be added in the editor, with `special add` and with `add_special`, can be moved, and are written back to the `.ppen`. An image comes only from a file (`--file`, `file`, a file pick in the editor). Rotating an image or a descriptions box and stretching a registration mark are refused. Without an id each kind numbers its own (`REGMARK1`, `OPTCROSS1`, `TEMPCON1`, `IMAGE1`, `DESCRIPTIONS1`).
- A text keeps font, bold, italic, box and colour; a line keeps kind (single, double, dashed), colour, width, gap and dash. New commands `special text-style` and `special line-style`, new tools `set_text_style` and `set_line_appearance`, and a "Look" block in the properties of the editor.
- The editor draws the new kinds, texts with their font and colour, and lines with their kind and width.
- The print preview of the editor whitens the map under a white-out.

### Changed

- A text you create or change now reaches the `.ppen`. A new text has no box, so the export estimates one and names the text in a note.
- A line you create without a look still gets Purple Pen's default. A line with a look keeps it in the file.
- The import no longer reports the descriptions special as ignored.
- All `freemapper-*` dependencies move to core v0.42.0.

### Fixed

- A text or line reset to Purple Pen's default look now reaches a linked `.ppen` that holds another look; before, the file kept its old look.
- An image in a `.ppen` whose bytes are not the format it names is left out on import and noted. The editor's temporary file for an uploaded image now gets a random name and mode 0600 and never follows a symbolic link.
- A dry run of `remove_unused_controls` or `renumber_controls` over MCP no longer rewrites the project file. The editor's page test for `runOp` calls now reads single quotes, template strings, calls spread over lines and ignores comments, and it names the calls whose tool name is a variable. After a refused un-reject in the Score panel the focus stays where it was.

## [0.24.0] - 2026-12-14

### Added

- `--json` for every command that has an MCP tool (ADR 0115). It prints the answer of the tool of the same name, `"ok": true` included. The last commands without it were `info`, `check`, `init`, `export`, `import`, `print`, `update --check`, and the `control`, `special`, `class`, `course`, `finding` and `event` commands. The text output stays as it was. Only `edit`, `start` and `mcp` take no `--json`, because they are servers.
- Every command lists its exit codes in `--help`, for example 1 for a refused change and 10 for `update --check` when a newer version exists.
- The Score panel of the editor adds a mandatory link between two controls of the course and lists the rejected sites, each with a "Take back" button (`add_score_link`, `unreject_site`).
- Parity tests compare the MCP tools, the CLI commands and the operations of the editor page. A tool, command or operation that exists on one surface only fails the test until a table says why.

### Changed

- The MCP tool `check` takes `all`. Without `all: true` it leaves out `accepted`, `unmatched` and the skipped rules, as `check` does without `--all`; the counts stay. Pass `all: true` to get the full answer as before.
- The edit commands refuse a project file that changed since it was read with the MCP wording: "changed on disk after it was read, so nothing was written. Read the project again and repeat the change".
- `course gap --no-same-scale` reads the map, as the MCP tool does, so a map that cannot be read refuses it.

## [0.23.0] - 2026-12-14

### Added

- Four editing tools (ADR 0114). `course duplicate FROM TO` copies a course under a new name, with bends, flagging, gaps and course data but without classes and accepted findings. `control prune [--dry-run]` removes the controls no course uses. `control renumber [--start N] [--keep-invertible] [--dry-run]` numbers the controls in the order the individual courses visit them and skips codes that read as another number when turned. `control move --course NAME [--new-code CODE]` moves a shared control for one course only: the course gets a new control, the other courses keep the old one. The MCP tools are `duplicate_course`, `remove_unused_controls` and `renumber_controls` (70 tools). The editor has "Duplicate course" in the course properties, "Remove unused controls..." and "Number controls..." in the Event menu (both show the changes before they apply) and a question when you drag a control that several courses visit.
- Code rules. A code with white space inside is refused. A code with more than 3 characters, with a leading zero or one that reads as another number when turned is accepted and comes back as a warning (`warnings` in `add_control` and `set_control_code`, a line from `control add` and `control code`, and the editor's status line). Codes already in a file are not tested.
- `control code --swap` and `swap` in `set_control_code` exchange the codes of two controls when the new code is taken. Without it the error says so. The editor asks "Swap the codes?".

### Changed

- `move_control` answers with `code`, `split`, `cleared_legs` and `dropped_acceptances`, and takes `course` and `new_code`.

## [0.22.0] - 2026-12-11

### Added

- `check` runs the checks of Purple Pen's Event Audit (ADR 0112). It warns when a course visits a control twice in a row and when a score course lists a code twice. It gives a hint for a leg that two courses run in opposite directions, a control on no course, an empty column D or E of a control description, a course without climb, and two controls with the same column D symbol at most 100.5 m apart. Existing events will show new hints; `finding accept` records the ones you want to keep.
- Four reports on the courses: `report courses` (course summary), `report cross-reference` (control cross-reference), `report leg-lengths` (leg lengths with shortest, longest and mean leg) and `report load` (control and leg load), each also with `--json`. The MCP tools are `report_courses`, `report_cross_reference`, `report_leg_lengths` and `report_load` (67 tools). Courses hidden from reports are left out.
- The editor has a "Reports" button. It opens a window with one tab for each of the four reports.

## [0.21.0] - 2026-12-11

### Added

- Course data: secondary title, length override (replaces the measured length), load, "hide from reports" and first control number. You set them in the editor's "Course data" section, with `course set` (`--secondary-title`, `--length`, `--load`, `--hide-from-reports`, `--first-number` and their counterparts; now also with `--json`) or with the MCP tool `set_course_details`. `check` and `score` keep using the measured length. A score course takes no length override and no first control number (ADR 0111).
- Partial flagging of a leg: beginning, end or middle at one of its bends, in the editor with the "Flagging" select (it replaces the "Taped" box), with `course leg --flag beginning|end|middle --flag-bend N` and `--no-flag`, or with `flag` and `flag_bend` in `set_leg`. The editor draws it as a wide, translucent band with the letter B, E or M. It does not appear in print or in the IOF XML.
- The Purple Pen import takes over the course data and partial flagging, the export writes them and `sync` merges them. The import note about the secondary title of a course is gone.

### Changed

- freemapper-core moves to v0.41.1 and serde to 1.0.230, because serde 1.0.229 was yanked. With the new version the course symbols grow at a free scale inside the range of the map kind, for example to double size on a sprint map at 1:2000.
- `info`, `list courses`, `event_info`, the editor and `Length` in the IOF XML show the length override when one is set; `info` gives the measured length beside it. `list_courses` and `event_info` also return `measured_length_m` and, for each leg, `taped`, `flag` and `flag_bend`.
- When `course leg` or `set_leg` gives neither a whole-leg nor a partial flagging, a partial flagging stays as long as its bend point is among the new bends.

### Fixed

- Since 0.20.0, the export and `sync` could delete the circle gaps and leg gaps of a `.ppen` for a project that had been linked to it by 0.19.0 or earlier. A project without a single gap now takes over the file's gaps at its first export or `sync` and names them in a note; the same holds for course data and partial flagging. The new project key `sources.ppen_course_data` records that this happened, for the gaps too, and from then on a missing value counts as removed. If you removed every gap of a project in 0.20.0 and have not written the `.ppen` since, they come back once with a note; remove them again. A project that still has a gap of its own keeps only its own, and a note names the gaps that writing removes from the file. If 0.20.0 has already written the file without the gaps, only an earlier copy of the `.ppen` helps: put it back and run `export` or `sync` (ADR 0111).
- Since 0.19.0, the export and `sync` could delete the column F texts and the descriptions of start and finish from a `.ppen` for a project that had been linked to it by 0.18.1 or earlier. The export gave no note. A project that holds none of these now takes them over from the file at its first export or `sync` and names each in a note. If you removed all of them in 0.19.0 or 0.20.0 and have not written the `.ppen` since, they come back once with a note; remove them again. The same holds for anything you remove after the update but before the first export or `sync`. A project that holds any column F text or any start or finish description keeps only its own, and notes name what writing removes from the file. If 0.19.0 or 0.20.0 has already written the file without them, only an earlier copy of the `.ppen` helps (ADR 0111).

### Limits

- A first control number other than 1 shows on the map only with freemapper-print 0.19.0 or newer. The control description box counts from 1 in every freemapper-print version so far, 0.19.0 included. freemapper-print does not draw a partial flagging.

## [0.20.0] - 2026-12-07

### Added

- Gaps in circles and legs are now part of the project. The Purple Pen import takes them over, the export writes them, and `sync` merges them, the gaps of a circle per stop and course, those of a leg per pair of controls. `freemapper-courseplan course gap` sets them (`--control N`, `--finish`, `--leg-after N` or `--leg-from-start`, with `--range A,B` or `--clear`; circle gaps go to every other course at the same print scale and to every visit of the control, as Purple Pen shares them; `--no-same-scale` or `same_scale: false` changes only the named course). The MCP tools `set_circle_gaps` and `set_leg_gaps` do the same (59 tools). In the editor the selected control shows handles at the ends of its circle gaps and the selected leg shows handles along the line; "Add gap" creates one, dragging changes it, Delete removes it. The editor and the print preview draw the gaps. The program does not store gaps that Purple Pen computes itself. Gaps of a leg across a map exchange are dropped on import with a note; they stay in the `.ppen` while the project leaves that leg alone (ADR 0108).
- Four more kinds of special objects: boundary, line, white-out and text. The Purple Pen import takes them over (a white-out with several rings becomes one object per ring), the export writes boundaries, lines and white-outs, and `sync` merges their shape and, for a text, its content and size (`special/<id>/text`). You add them with `special add --kind boundary|line|white-out|text` (`--point X,Y` per point; a text takes `--at`, `--text` and `--size-mm`), change a text with `special text` and the MCP tool `set_special_text`, and draw them in the editor (signs B, L, WO, T; the text comes from fields in the panel). `check` is unchanged. The import note "special object skipped" is gone (ADR 0109).
- Move, rotate and stretch for every special object, a start or finish included: `special move --by DX,DY`, `special rotate --degrees D` and `special stretch --factor F` (or `--factor-x` and `--factor-y`), each with `--pivot X,Y` and `--json`, and the MCP tools `move_special`, `rotate_special` and `stretch_special` (63 tools). Without a pivot the centre of the bounding box is used; an object of one point needs a pivot. A result outside the map is refused and changes nothing. In the editor you drag a selected object to move it (Esc cancels), and the properties have fields and buttons to rotate and stretch about the centre. The editor's "no move" rule of ADR 0049 is gone (ADR 0109).
- Edits refuse a position more than 100000 mm from the origin, also without a map extent, and a special object with more than 200000 points is invalid. Moving a text moves only its corner, and the move is not exported to the `.ppen` (ADR 0109).

### Changed

- freemapper-core moves to v0.39.0. When the export changes a course of an existing `.ppen`, the course keeps the expected number of starters, the "hide from reports" setting and the number of its first control from the file (ADR 0110).

### Security

- `serde_json` 1.0.157 fixes RUSTSEC-2026-0649. The program does not use the affected `RawValue`. The version is younger than two weeks; security fixes are exempt from that rule (ADR 0110).
- `pin-project-lite` moves from 0.2.17 to 0.2.19, because every version from 0.2.14 to 0.2.18 is yanked and `cargo deny` refuses yanked versions (ADR 0110).

### Limits

- A text that is new or changed in the project is not written to the `.ppen`, because core cannot write a text yet. The file keeps the text it has, and the export names the object in a note. Core's renderer ignores white-outs, so the print preview and freemapper-print do not whiten the map. A line you create gets Purple Pen's default look; an imported line keeps its colour and width when you move its points. Registration marks, optional crossing points, temporary constructions, images and the descriptions special still only appear as notes on import and stay untouched in the file.

## [0.19.0] - 2026-11-30

### Added

- The text in column F of a control description and the descriptions of start and finish are now part of the project. The Purple Pen import takes them over, the export writes them, and `sync` merges them (keys `control/<code>/column-text`, `special/<id>/column/<c>` and `special/<id>/column-text`). You set them with `control describe --f-text TEXT` (`--clear-f-text` removes it), with `special describe`, with the MCP tools `describe_control` (`f_text`, an empty text clears it) and `describe_special` (new, 57 tools), and in the editor. The text has at most 200 characters; a crossing point and a finish have none. A start takes all six columns, a finish only column C with the IOF 2024 ids 16.3, 16.1 and 16.2. The import notes for both are gone (ADR 0107).
- Starting the program without a command on a console opens a start page in the browser, as freemapper does: the projects opened lately and a folder browser for maps and projects; a map gets its project file next to it, and the editor opens. `freemapper-courseplan start` does the same from anywhere (`--no-browser`, `--port`). Scripts without a console still get the usage message (ADR 0106).
- Browser tests of the editor against a real freemapper-print in `tests/e2e/`, started with `scripts/e2e.sh` (Playwright, not part of `cargo test` or CI, ADR 0105). A first run found the empty tooltips of the print buttons; they are fixed.
- Printing runs through freemapper-print (0.15.0 and later, stays optional): `freemapper-courseplan print PROJECT` writes the courses as a Purple Pen file to `<name>.print/event.ppen`, lets freemapper-print make its layout file once and then write one PDF per course to `<name>.print/out/`. The layout in `freemapper-print.toml` is never overwritten; `--reset-layout --yes` moves it aside and starts over, and a print scale without a layout gives a warning. The program is found by `--print-bin`, `FREEMAPPER_PRINT`, `settings.toml`, its own folder and `PATH`, never in the map or project folder. The MCP tool `print_courses` and the editor buttons "Print" and "Edit layout" (key Shift+P) do the same; the layout editor is a child process that ends with the editor, also on Ctrl+C and SIGTERM (ADR 0104).
- The manual has a section "Printing with freemapper-print" (from 0.15.0): export courses as a Purple Pen file or IOF XML, write one PDF per course with `init --courses`, `check` and `export`, and how the two file types differ (description box, print scale, marked legs). README and AGENTS.md no longer say that printing is missing. The route has been run with the example `rummelsburg-sprint`.
- The README shows version, downloads, commits and CI as badges in three groups, like freemapper. A daily workflow counts the downloads of the program archives (not the checksums or update files) and keeps the result on the branch `badges` (as in freemapper, ADR 0177).
- Issues of users stand out: a workflow sets the label `von-nutzer` on every issue that does not come from the owner or a collaborator; two forms (bug, request) ask for the version, the map and what happened (ADR 0103).
- ADR 0102 records the findings on running tests and mutation tests: how the `mutants` gate ends, why a calculation needs a test that fixes its value, and why part of the coverage rise is a measurement artefact (two test servers are still ended with a kill).
- Two badges in the READMEs: the number of tests and the test budget (15 min). `docs/tests.json` holds both; `scripts/check.sh tests` counts the `#[test]` in the sources and fails on a difference (`tests --fix` rewrites it), and the Linux test run in CI fails when it exceeds the budget (ADR 0101).
- `scripts/check.sh architecture` fails when the model, library or CLI crate depends on another against the layer order, or on a crate only the CLI may use (command line, servers, network client); the model knows neither the suite nor XML (ADR 0100).
- CI mutates the Rust lines a branch changes (`cargo-mutants --in-diff`, job `mutants`) and fails when a test does not catch a mutant; a job `hack` checks the workspace with each feature alone; `scripts/check.sh complexity` fails above the cognitive complexity of 54 (`clippy.toml`); `scripts/check.sh sbom` compares `docs/sbom.cdx.json`, the CycloneDX list of the CLI's dependencies, with a fresh one (ADR 0099).
- A property test with `proptest` for `ControlCode`: any code survives the TOML round trip (ADR 0099).

- rmcp 3.9.0 instead of 3.6.0; the two ignores for the rmcp advisories in `deny.toml` are gone (ADR 0095, amendment).
- The READMEs carry badges for line coverage, MSRV, ADRs, the number of checks and the licence. `scripts/badges.sh` writes them from the data in the repository, and the check fails when they are out of date (amendment to ADR 0098).
- `scripts/check.sh` bundles the gates for the licence line, the spelling of the English documents, internal links, secrets in the history, declared but unused dependencies, action pins, the ADR index, the changelog pair, rustdoc without warnings, line coverage and the MSRV (ADR 0098). `lefthook.yml` runs the fast gates before a commit and `secrets` before a push; every Rust file carries the line `// SPDX-License-Identifier: AGPL-3.0-or-later`.
- The website <https://freemapper.de> shows the programs of the suite, the manuals and the changes; README and manual link to it. After a release the release workflow starts its rebuild when the secret `SITE_DISPATCH_TOKEN` is set; otherwise it follows with its daily build (ADR 0097).
- freemapper-core pin v0.29.0: fonts are read by `skrifa` instead of the unmaintained `ttf-parser`; the ignore in `deny.toml` is gone (ADR 0096).
- `cargo deny check` tests the licences, advisories, sources and duplicates of the dependencies (`deny.toml`, own CI job, ADR 0095).

### Changed

- The `check` job runs the tests with `cargo-nextest`, about twice as fast, and the doc tests with `cargo test --doc` (ADR 0099).
- The coverage job reports the measurement on every run and catches a `docs/coverage.json` that is not committed yet; both were invisible before.
- `deny.toml` ignores `RUSTSEC-2026-0543`: `chrono` is unmaintained but reaches courseplan through rmcp and schemars, and neither can drop it; the advisory names missing maintenance, not a vulnerability (amendment to ADR 0095).
- freemapper-core moves to v0.29.1: its manifest sets `default-features = false` on the workspace entry now, so cargo before 1.99 reads it again. The MSRV therefore stays 1.88 and is checked with 1.88.0 from now on (ADR 0098, amendment).
- Line coverage is measured: 91.0 %. `docs/coverage.json` holds the measurement, the floor sits at 89.0 %, and a run below it fails.
- Two ADR references named the renamed file `0062-score-candidates.md`, and the changelog linked the removed example `luebeck-sprint.ppen`; both name the right thing now, and the example stays as a name without a link.

## [0.18.1] - 2026-11-15

### Changed

- freemapper-core pin v0.28.0 (AGPL core, ADR 0094). No change in behaviour.
- Licence: AGPL-3.0-or-later instead of GPL-3.0-or-later (ADR 0093), like freemapper, freemapper-core and the other app. Whoever runs a modified version as a network service must offer its source. Releases up to now stay GPL-3.0-or-later.

## [0.18.0] - 2026-11-14

### Added

- Forest maps in ISOM 2017-2 (ADR 0092). `init` accepts a forest map at 1:5000 to 1:15000 whose symbol set is `ISOM 2017-2`, and you set courses on it by hand with the same commands as on a sprint map, in the editor, on the command line and through MCP. `check` uses the forest variants of its rules, and the symbol numbers they read are confirmed against ISOM 2017-2 (`docs/research/2026-11-14-isom-2017-2-symbols.md`). On a forest map the limit for the mapped area (`map.inside`, `map.margin`) is 10 mm on the sheet, which is 100 m at 1:10000. Rules for sprints only are listed as not for forest maps, the Lkm rules of `nor-bb-2021` as not checked without a climb.
- `score suggest`, `score draft` and `score length`, their MCP tools and the editor's Score panel refuse a forest map: the route search has no elevation and no vegetation speed. A score course set by hand works; `check` lists its length bands as not checked.

### Changed

- A forest map in another symbol set (ISOM 2000, the first edition ISOM2017) is refused by `init` with a message that names the set found, instead of the general refusal of forest maps.
- freemapper-core goes from v0.19.0 to v0.24.0 (ADR 0091). Print preview and editor map look the same. Code that writes PDF or SVG from the core now leaves out objects wholly outside the visible frame and writes paths more compactly, so PDFs and SVGs from the core are smaller; courseplan itself writes none yet.

## [0.17.0] - 2026-11-13

### Added

- The event has a date and an organizer (ADR 0090), requested by freemapper-print for its title block. `event set PROJECT --date YYYY-MM-DD --organizer TEXT` sets them, `--no-date` and `--no-organizer` remove them. The tool is `set_event_details`, the event settings of the editor have a "Date" and an "Organizer" field, and `info` and `event_info` show both. The project file gets the optional key `organizer` in `[event]` (format stays 1; a program from before this version refuses a file that has it). The IOF XML export writes a set date as `Event/StartTime/Date` and a set organizer as `Event/Organiser/Name`, and nothing for a field that is not set. Purple Pen has no field for either, so `.ppen` export, import and `sync` leave them alone.
- You can reject candidate sites (ADR 0089). `score reject --at X,Y` stores the position in the project file (new optional key `rejected_sites`, format stays 1), and `score suggest`, `score draft` and the candidate list of the editor leave out every site within 3 m of it. `score unreject --at X,Y` takes the rejection back. The tools are `reject_site` and `unreject_site`, the editor has a "Reject" button beside "Accept" in the candidate table. A program from before this version refuses a project file that has the new key.

### Changed

- The mapped area reaches 50 m beyond the map objects instead of 40 m (rule `wkb2026.map.inside`, `metres`, ADR 0088), the same number as the default margin. With the defaults, a control may stand at the outline of the objects; before it had to stand 10 m inside. Profiles that set `metres` themselves keep their value.

## [0.16.0] - 2026-11-13

### Added

- Three recommendations of the project owner, each with a setting in the `[score]` table (ADR 0085 to 0087). A manual course may deviate; `check` only warns, hints or reports, and `score suggest` and `score draft` keep to them.
  - Dead ends: `check` warns when a control stands deeper in a dead end than `dead_end_max_m` (default 60 m, 20 to 300; rule `wkb2026.control.dead_end`, sprint and schoolyard maps). The depth is the walk from the control to where the path network offers a choice again; open areas and courtyards are no corridors. A control beside a wall, fence or thin building is also judged from the free cells a few metres around it, and the deepest answer counts. The draft and the suggestion leave such sites out. On the Gleisdreieck map a quay spur of 208 m is the case; a control that stood 68 m deep on it set the default (ADR 0085).
  - Start and finish: `check` gives a hint when they are more than `start_finish_max_m` (default 400 m, 50 to 2000) apart in a straight line (rule `wkb2026.course.start_finish_distance`). `score draft`, and `score suggest --course`, refuse such a start and finish with a message that names both positions, the distance, the limit and the setting (ADR 0086).
  - Margin from the edge of the mapped area: `check` reports a start, finish, control or crossing point closer than `map_margin_m` (default 50 m, 0 to 200) to the edge as an error (rule `wkb2026.map.margin`). The edge is where no map object lies within 40 m any more; the distance is measured on a raster, to about 2 m. The draft leaves such sites out and refuses a start or finish that is too close (ADR 0087).
  - The settings come with `score settings --dead-end-max M --start-finish-max M --map-margin M`, the tool `set_score_settings` and three fields in the Score settings panel of the editor.
- `check` reports a start, finish, control or crossing point in the blank part of the sheet as an error. The new rule `wkb2026.map.inside` (source BL02, as the research file cites it) measures against the map objects themselves: a position counts as mapped when a map object lies within 40 m of it. The sheet frame (an axis-aligned rectangle line that spans 80 percent of the terrain) and layout symbols such as the north lines pattern (601, 602) do not count as objects. The message names the position, the nearest object and the limit. `map_edge` stays as it was; it measures against the box around the map objects and did not see a position in the blank corner of a diagonal map. Score courses are tested with start, controls and finish. See ADR 0084.
- The pictures of the examples: the examples page and both example READMEs show the course in the editor, with start and finish on the map. The Gleisdreieck picture is new (`docs/manual/images/gleisdreieck-course.jpg`).

### Changed

- The example "Gleisdreieck" is redrafted under the new limits: 32 minutes, 26 controls, 63 points, the very good runner inside the band and the good runner near the target (before: 34 minutes, 33 controls, 95 points). Control 54 of the old version stood at the tip of the quay spur, 208 m deep, and six more controls were 39 to 47 m from the edge of the mapped area. Project file, IOF XML, control list, sheets, transcripts, `check` output, READMEs, the manual and its four Gleisdreieck pictures follow; the files `score-34.*` became `score-32.*`. `check` is quiet apart from four accepted warnings (three alike code pairs and the share of hard controls).
- The score drafts on the Rummelsburger Bucht reach 11 minutes with both runners inside their bands and 12 near the target (before: 16 and 17), since sites keep 50 m from the edge of this narrow strip. Start, finish and the four controls of the example course already kept the margin and stay.
- The score draft keeps its sites off the sheet frame by the same test as the new rule, with the extent of the terrain objects instead of the extent of all objects. On the Rummelsburger Bucht the frame was not recognised before, so a draft could take sites at its corners. The largest draft with both runners in their bands on that map is now 16 minutes (17 near the target). See ADR 0084.
- The README of the Rummelsburger Bucht example and the manual (captions, section "Checking") follow the new course, and the manual pictures of the example are new.

### Fixed

- The example "Rummelsburger Bucht" had its finish in the blank part of the sheet, beside the map, and its start far from it. Start and finish now stand in the park in the middle, 34 m apart, and the course is a loop of four controls and 905 m (before: five controls, 1226 m). Project file, IOF XML, Purple Pen file, outputs, READMEs and all editor pictures of the example follow. `check` is clean. The example "Gleisdreieck" was checked: its start and finish (60 m apart) and all controls lie on the map.

## [0.15.0] - 2026-11-12

### Added

- `check` reports a control that stands in an out-of-bounds area as an error. The new rules `wkb2026.control.in_forbidden` (forest maps) and `wkb2026.control.in_forbidden_sprint` (sprint and schoolyard maps) cite WKB26 A 2.2. An area is a special object of the kind out-of-bounds area that belongs to the course of the control or names no course, and any map area with the symbol 520 or 709, on sprint and schoolyard maps also 714. A control on the edge stands in the area. The rule does not test start, finish, crossing points or controls that are on no course. See ADR 0081.
- The length bands of the score draft are targets with a tolerance. A runner is in the band, near the target (up to 3 percentage points outside, exactly 3 still counts) or misses the band. Near the target is a success: `score draft` and `score length` exit with 0 and name the deviation, and the JSON answers and the MCP tools carry `length.state`. Only a miss beyond the tolerance exits with 1 and is a finding of `check`. The draft still aims at the band; the tolerance only decides what it may return. See ADR 0083.
- The bands and the tolerance are settable: a new setting `band_tolerance_percent` (0 to 10, default 3), `score settings --good-band MIN-MAX --very-good-band MIN-MAX --band-tolerance N`, the parameters `good_band_percent`, `very_good_band_percent` and `band_tolerance_percent` of `set_score_settings`, and input fields in the Score panel of the editor, whose length report says "in the band", "near the target" or "missed". The very good band must not start below the good band.

### Changed

- `check` no longer tests the straight line between two controls against out-of-bounds areas. The warning "the straight leg crosses ..." is gone: WKB26 B 7.2.6 is about the running route, and a straight line over an out-of-bounds area is normal. The rules `wkb2026.leg.through_forbidden` and `wkb2026.leg.through_forbidden_sprint` stay in the rule profile and now appear in `check --all` among the rules that were not checked, until the route analysis exists. If you accepted a finding of these rules, the exception stays valid and shows at most among the acceptances that match no finding. See ADR 0080.
- The example "Gleisdreieck" is redrafted: 34 minutes, 33 controls, 95 points (before: 33 minutes, 27 controls, 83 points). Six controls of the old version stood in map areas with the symbol 520 (ADR 0082). The good runner is at 94.7 percent, near the target (ADR 0083); `check` shows four accepted warnings about alike codes. Files, outputs, pictures and the numbers in the READMEs and the manual follow.
- The example "Rummelsburger Bucht" now has five controls and only straight legs, with no bends and no marked leg. A leg is the straight line from control to control, and bends are the exception. IOF XML, the Purple Pen file, the outputs and both READMEs follow the new course.
- The screenshots in the manual show the new course. The picture for bends has bends for illustration only, and its caption says so. The findings pictures show three angle hints that came from moved controls in a working copy. The section "Legs and bends" now says that a leg is straight until you bend it.

### Fixed

- `score suggest` and `score draft` no longer propose control sites that lie inside or on the edge of a map area with the symbol 520, 709 or 714, nor on the edge of an out-of-bounds special object. Before, a draft on Gleisdreieck had six controls in "do not enter" areas, which `check` has reported as an error since ADR 0081. Draft and check use the same geometry and the same symbol list (ADR 0082).

## [0.14.1] - 2026-11-12

### Added

- Screenshots in the user manual, chapter 4. Fourteen pictures per language show the editor on the example maps by Remo Madella (Rummelsburger Bucht for the sprint course, Gleisdreieck for the score course): the whole page, a control, a course with its categories, a bent and taped leg, control numbers, control descriptions, a special object, findings, the Event menu, the Purple Pen export dialog, and the Score panel with candidates, a draft and the applied course. The German manual shows the German interface and the English manual the English one. Each caption names the map and points to the `ATTRIBUTION.txt` of the example.

### Fixed

- Editor: when you select a leg, "Length" now shows the length of that leg. It used to show the length of the whole course.
- Editor, Score panel: the candidate table fits the panel, and the Accept column is no longer cut off. The note "No free code" appears only when no candidate has a code. If only the rest of the list has none, the rows say so themselves.
- Editor: the dialog for a new score course is titled "New score course", not "New course".
- Editor: the status bar stays on one line. A long message ends in an ellipsis and shows in full as a tooltip, and the area above no longer jumps.
- Editor: the findings drawer covers the properties and map area completely. A strip of the properties pane used to show above it.
- `edit`: for undo, redo and quit the server now reads the request body before it answers. Otherwise a client on macOS could now and then see "Connection reset by peer" instead of the answer (ADR 0079).

## [0.14.0] - 2026-11-12

### Added

- Self-update (ADR 0076). `freemapper-courseplan update` replaces the program in place with the newest signed release, after asking (`--check` exits with 10 when a newer version exists, `--yes`, `--version X.Y.Z`, `--rollback`, `--mode notify|install|off`). The release is checked with minisign against a key built into the program, then by SHA-256 of the download and of the unpacked file, and the new file must answer `--version` before anything is swapped. The old file stays as `freemapper-courseplan.previous`. A release build looks for a newer version at most once a day, after `info` and when the editor starts, and prints one line on stderr; the editor shows it in its status bar. The MCP tools `check_update` and `install_update` (only with `confirm: true`) tell the assistant, which asks you first; the first tool result carries a note once. Builds from source never update themselves. The program sends only a fixed User-Agent to the GitHub release servers. The release workflow now signs a manifest with the secrets `MINISIGN_SECRET_KEY` and `MINISIGN_PASSWORD` of the environment `release`; the environment has a required reviewer, so a release asks for approval once, before it is signed and published. Unpacking by hand stays the way to reach the first release with the updater. User manual, chapter 2.
- Examples on two maps by Remo Madella (MOO Challenge Berlin 2025), who released them on 2026-11-12 for use within the freemapper suite; this is not an open licence (ADR 0077). `examples/gleisdreieck` holds a 33-minute score course (27 controls, 83 points; the good runner scores 92.8 percent, the very good runner finishes after 96.1 percent of the limit), and `examples/rummelsburger-bucht` a sprint course with four controls, bends, a marked leg, a first aid post and three accepted hints, with its IOF XML and Purple Pen export. Both come with transcripts and check output in English and German; each folder has an `ATTRIBUTION.txt`. 45 minutes does not work on either map: the READMEs give the tries and the real limits. The Purple Pen file of the new example has not been opened in Purple Pen.
- Wider pool of control sites for score courses (ADR 0073). `score suggest` now also uses the free ends of walls, fences, hedges, step lines, stairways and bridges, path ends and path junctions, bends and edges of paved ground, small buildings, canopies, water banks and more point symbols, each with a clarity that lowers the difficulty and never removes a site. A closed line gives all its corners. A site that cannot be routed no longer removes every site within 100 m, only those within 30 m. On the Lübeck map `suggest` finds 31 sites instead of 19; on a 1.8 x 2.0 km map of Berlin-Kreuzberg 183 instead of 137. Both maps hold mostly buildings, so the gain is modest; on the Kreuzberg map the draft ends at 13 controls for 30 minutes and 26 to 28 for 45, no longer bound by the pool but by the time of the very good runner.
- Four distance settings for score courses, in metres on the ground: `value1_min_m` (150) keeps every control away from start and finish, so value 1 starts there; `min_gap_m` (100, not lower) is the least distance between two controls and replaces the scale-derived default of `score suggest`; `max_reach_m` limits the distance from the start (automatic: a quarter of the ground the good runner covers in the time limit); `high_value_gap_m` (200) is the least distance between two high-valued controls, the values above 0.6 of the highest. `score settings` (`--value1-min`, `--min-gap`, `--max-reach`, `--auto-reach`, `--high-value-gap`), the tool `set_score_settings` and the editor's Score panel set them; older project files load with the defaults. The draft keeps the high-value gap, and `check` warns when a score course falls below either gap (`score_min_gap`, `score_high_gap`; ADR 0072).

### Fixed

- `score suggest` and `score draft` no longer take the corners of a map frame as sites (ADR 0078). The Gleisdreieck map has a closed rectangle of symbol 501.1 around its content, and a draft used its four corners as controls.
- `score draft` and `score length` (and `check`) now agree on a set. The same leg time came out a few digits apart depending on the search that made it, and the tour heuristic turned that into another tour: at the start 40,-40 of the Berlin example the draft promised 97 points and 99.8 percent, the applied course gave 96 points and 100.7 percent of the limit. Leg times are now rounded to a millisecond where they are made (ADR 0075).
- `score draft` finds a set that meets both bands where one exists, and runs faster (ADR 0074). After the prefix search it now searches locally: it swaps, adds or drops a control, or moves a value up to two steps off its quantile, for at most 150 tour evaluations with the seed of the settings. On a 1.8 x 2.0 km map of Berlin-Kreuzberg every start and limit we tried (30 and 45 minutes, three starts) now meets both bands; before, the good runner landed 0.3 to 3 points above his band every time. The values of a draft are therefore not always exact quantiles. A pool that is too small still fails: on the Lübeck map 30 and 45 minutes give the good runner every point.
- Faster route searches. The shortest-path search uses A*, one search per control reads its legs to all others, the route-choice searches of `score suggest` and `score draft` run on several threads, and the or-opt step of the tour heuristic no longer copies the tour. On the Kreuzberg map the CPU time of `score draft` fell from 44 to 63 s to 24 to 35 s; most of what is left is the route search of `score suggest` (ADR 0074).
- Score suggestions sit less at the rim of the map and closer to the start: the pick spaces sites more densely near the start and weighs down sites at the rim. On the Lübeck example the candidates within 48 m of the rim fell from 21 of 60 to 3, and the value-1 controls moved from 360 m to 230 m from the start (ADR 0071).

### Changed

- The documentation examples `examples/luebeck-sprint` and `examples/berlin-kreuzberg` are gone, replaced by the two examples above. The Lübeck project, its Purple Pen and IOF XML exports and its score project stay as test fixtures in `tests/fixtures/luebeck-sprint/`. The test `berlin_score_example_meets_its_bands_and_check_is_quiet` became `gleisdreieck_score_example_meets_its_bands_and_check_is_quiet`.

## [0.13.0] - 2026-11-11

### Added

- The Lübeck example has a score course in a second project file, `luebeck-score.courseplan.toml`: 9 controls, 25 points, 15 minutes, from `score draft`, with its transcript, check output, IOF XML, CSV list and evaluation sheet in English and German. A draft at 45 minutes fails because the free codes run out (30 controls at the highest value 5, 54 at 9), not because the map is small; the README says so.
- `score suggest` takes `--course NAME` (tool parameter `course`): start and finish of that score course. The editor's Suggest sends the selected course; before, it used the first start of the event, which can lie inside a building.
- A failed draft whose control count is capped by the free codes says so (hint "raise the highest value or free codes") instead of blaming the map.
- `info` names controls, points and time limit of a score course. It used to say that the length was not supported.
- Score courses in the exports. The IOF XML now holds score courses with the value of each control in `CourseControl/Score`; time limit, penalty and mandatory links sit in an `Extensions` element, because the schema has no place for them. New `export --csv FILE --course NAME` writes code, value and position of the controls, and `export --sheet FILE --course NAME` writes an evaluation sheet with the time limit, the penalty, the rule that the faster runner wins on equal points and the rule that a runner who skips a link is disqualified (tools `export_score_csv`, `export_score_sheet`). The Purple Pen export still skips score courses and says so. The IOF XML has not been tried in OE (ADR 0070).
- The editor draws score courses and has a Score panel: a suggestion with candidate markers and their values, "Accept" for a single candidate, a draft with a length report, "Apply" and a progress line while the program computes. Mandatory links appear as dashed lines between their controls. Candidates and drafts are not saved until you accept or apply them. A long run no longer stops the editor from noticing changes to the file (ADR 0069).
- `score suggest`, `score draft` and `score length` (tools `score_suggest`, `score_draft`, `score_length`): ranked control sites from the map, a draft of a score course whose length meets the bands of both runner profiles, and the length analysis of an existing course. Only `draft --apply` writes; it creates the course or replaces the controls of a score course, and the editor can undo it. A draft that misses a band exits with 1 and names each miss and a hint. Sites stay 4 m away from forbidden routes (ADR 0068).
- Editing score courses on the command line, over MCP and in the editor's operations: `course add --kind score --time-limit N`, `score controls`, `score value`, `score link add|remove`, `score settings` and `score course set`, with the tools `add_score_course`, `set_score_controls`, `set_control_value`, `add_score_link`, `remove_score_link`, `set_score_settings` and `set_score_course_details`. The code decides a control's value, so a different value is refused. Without a penalty a score course stores none and uses the default (the highest control value, at least `value_max`); `--no-penalty` goes back to it. Recoding a control gives it the value of its new code. `rename`, `remove`, classes and print scale work on score courses; legs, bends and numbers stay with individual courses (ADR 0067).
- Score courses: the project has a `[score]` table with the value range, runner profiles and seed, and a score course can name mandatory links between two controls. Loading a project refuses links to unknown controls, duplicate links and branching chains (ADR 0060).
- `check` now checks score courses: value in the code, codes, ring and order of the controls, length, time limit, penalty, mandatory links and mix. Team and relay courses stay skipped (ADR 0066).

### Changed

- Score fixes before the first release: a suggested control always has a route in the tours, a length report never says "inf percent", the speed table treats forest 405 as good running (1.1) and the railway helper 515.1 as no wall, and `score suggest` shows route choice and difficulty to two decimals and seconds to one. `score settings --value-max` refuses a value below that of an existing control.
- Score fixes before the first release: a suggested control always has a route in the tours, a length report never says "inf percent", the speed table treats forest 405 as good running (1.1) and the railway helper 515.1 as no wall, and `score suggest` shows route choice and difficulty to two decimals and seconds to one. `score settings --value-max` refuses a value below that of an existing control.
- The tool descriptions of `check` and `export_iof_xml` no longer say that score courses are not checked or written. README, manual, glossary, design and AGENTS.md describe score courses as built.
- Internal: the map kind, the sidecar reader and the object class now come from `freemapper-core` v0.19.0 (`freemapper-contract`) instead of local copies. Names and output stay the same.

## [0.12.0] - 2026-11-11

### Added

- `list controls|courses|specials|classes` list the details of a project as a table, and `map extent` and `map near --at X,Y --radius MM` report the map extent and the map objects near a point. With `--json` each prints the answer of the matching MCP tool unchanged (ADR 0059). `event start-window --none` removes the start window, as `set_start_window` with `no_start_window` does.

### Changed

- `AGENTS.md` puts the command line first and MCP second. An assistant that can run commands needs fewer turns; MCP stays for assistants without a shell, such as Claude Desktop. The command line section points to `--help`, names output and exit codes, says that `edit` blocks, and lists what the command line cannot do compared with the MCP tools.

## [0.11.1] - 2026-11-11

### Changed

- freemapper-core 0.16.1. The shared placement cases use the renderer's number box (0.8083747 x height x digits) and pass without exceptions.
- At scales the standard does not foresee (a sprint map at 1:5000, for example), the course symbols keep their base size, as in freemapper-print (ADR 0058). The overlay, the print preview, the placement and the checks measure with the same factor; circles used to shrink to 4.8 mm there. The check notes on such maps that the course is only fit for training.

## [0.11.0] - 2026-11-11

### Added

- The editor has a print preview (ADR 0057). The "Print preview" button or the P key shows the selected course the way freemapper-print draws it. The server hands the course to the renderer (freemapper-core 0.16.0), which paints start, controls, finish, legs, special objects and numbers as purple layers into the map image. The overlay is hidden and nothing can be edited meanwhile: the tree, the properties, undo and redo and the keys are switched off. A test compares the overlay's circles, legs, marked legs, crossing points and number boxes with the renderer's, for sprint, schoolyard and forest sizes.

### Fixed

- The number box is as wide as freemapper-print draws it (3.23 mm instead of 2.4 mm for one digit, ADR 0030). Stored number positions (direction and gap) are drawn about 0.4 mm differently, and the automatic placement, the checks and the positions in the Purple Pen and IOF XML exports use the new width. The example's Purple Pen file and the IOF XML are regenerated.
- The overlay's crossing point is the 3 mm symbol turned along the course, and a marked leg has the print's dashes. A map without a scale no longer gives infinite symbol sizes.
- The overlay draws start and finish at the IOF sizes and ends legs where the renderer ends them: at the start triangle's corner, at the outer finish circle, at the control circle, at the crossing point itself. Before, it cut every leg at both ends by the control circle's radius.

## [0.10.0] - 2026-11-11

### Added

- `AGENTS.md`, instructions for AI agents: what the program can and cannot do, installing it from the release archives, registering it over MCP (every tool with its parameters), the command line, troubleshooting. It is part of every release archive. The READMEs and chapter 3 of the manual explain how an assistant that can run commands installs and registers the program.
- The editor: `freemapper-courseplan edit <project>` shows the event in the browser (ADR 0042, 0045, 0046). On the left is the tree of courses, categories, controls and special objects. In the centre the view shows the selected course with circles, legs and numbers over the map; on the right are the properties. The status bar is at the bottom.

- The editor can place, move and delete controls, and undo and redo each step (ADR 0043, 0047). Click with the "Place control" tool to place one, drag a circle or change X and Y in the properties (a comma or a dot works) to move it, press Delete or Backspace to remove it. Arrow keys move the selected control by 0.1 mm, with Shift by 1 mm. Every change is saved at once through the same operations as the CLI and the MCP tools, so the checks and messages are the same. If the project file changed outside the editor, the editor refuses the change, shows a message and loads the current state. When a course visits the control, deleting it asks first. Ctrl/Cmd+Z undoes, Ctrl/Cmd+Shift+Z or Ctrl+Y redoes, and `?` lists all shortcuts. The undo history holds up to 100 steps and at most 64 MiB of file copies. If another program wrote the file, the next undo or redo refuses and clears the history. Undo and redo also refuse when the page shows an older state than the file, for example in a second tab.
- The editor lists the map objects near a selected control in the properties.
- The editor sets control descriptions (ADR 0051). The properties of a control list the columns C to H, each folded and showing its current symbol. Open a column to pick a symbol from a grid of icons with numbers and texts, by mouse, arrow keys or by typing a number such as `1.3`. Direction symbols are offered with their direction (`12.1N`), column E also offers the symbols of column D, and "No symbol" empties a column. Each pick is one step for undo. The number symbols 9.1 to 9.4 are not offered, because the project file holds no value for them. Setting a description now refuses a symbol that does not fit its column, on the command line, in the MCP tools and in the editor alike; symbols already in a file stay as they are.
- The editor builds courses, categories and event settings (ADR 0048, 0049). "New course..." makes a course with the event's start and finish. In course mode a click on a control appends it, and a click on a leg and then on a control inserts it there. The stop list reorders with Alt+Up and Alt+Down. Climb, planned print scale, categories, rule category, expected starters, rule profile with overlays and start window are fields in the properties.
- Legs get bends and tape in the editor: drag a leg's line to add a bend, drag a bend to move it, press Delete to remove it, and tick "Taped" for a taped leg. The course length follows each change.
- Control numbers can be dragged to a new place. The editor stores direction and gap for the course, or on the control when "for all courses" is ticked. "Place numbers" places the automatic ones and leaves set numbers alone, unless "also replace placed numbers" is ticked. The new route `api/number-at` turns a drop point into direction and gap.
- Special objects can be drawn in the editor (start, finish, first aid, water, marked route, forbidden route, out-of-bounds area, dangerous area), assigned to courses and deleted. Lines and areas end with Enter or a double click. The editor has no move for special objects; delete and redraw.
- A control gets a new code and a course a new name: `control code <project> <from> <to>`, `course rename <project> <from> <to>`, the MCP tools `set_control_code` and `rename_course`, and the "Code" and "Name" fields in the editor's properties (ADR 0024). Courses, special objects and accepted findings that name the control or course follow. A code or name that is taken, empty, padded with spaces or too long is refused and the file stays as it was.
- Control codes may have at most 64 characters, course and class names and the notes of accepted findings at most 200. Longer texts are refused with a message, in the editor, on the command line and by the MCP tools alike; existing project files stay valid.
- The editor shows the findings of the check (ADR 0052). Half a second after each change it runs the same check as `check`. The status bar counts errors, warnings and hints; a drawer lists open and accepted findings and the rules that did not run. The properties list the findings of the selection, and the map marks them with a ring or a dashed line and a sign per severity. A gap outside the rule range gets a warning sign at the number box. "Accept..." stores an exception with a note of up to 200 characters; "Remove acceptance" brings the finding back. Each is one step for undo.
- The Event menu exports and imports (ADR 0053). "Export IOF XML" downloads the file, "Export to Purple Pen" writes the linked `.ppen` or downloads a new one, and "Import Purple Pen file" reads an upload. The browser names no file; only the file `sources.ppen` names is written. Importing into a project that already has content needs "Replace". Writing to the linked file and importing clear the undo history. An empty event now shows correctly in the page.
- The Event menu syncs with Purple Pen (ADR 0054). A warning asks you to close the event in Purple Pen first; it can be silenced for the session. The panel lists the changes and the conflicts with the values from the base copy, courseplan and Purple Pen. You choose a side for each conflict, or "All courseplan" or "All Purple Pen" to sync at once. A sync that wrote files clears the undo history; if Purple Pen or another program saves a file during the sync, nothing is written and the editor loads the current state.
- The editor shows the real map (ADR 0056, 0046). The shared renderer freemapper-render draws it as SVG, and the course overlay lies on top. The page asks for the visible section 150 ms after the view stops moving; the server keeps the page per file state and the last section per view. A map larger than one A3 sheet at map scale is drawn clipped to the middle part, and the status bar says so. If the renderer leaves out or shortens objects, the status bar says the map area is incomplete. A section too large to draw is refused with a message, and the overlay stays. Not built yet: the print preview and the test that compares the overlay with the print overprint; both wait for freemapper-print's course layer.

### Changed

- Saving a project file now refuses when the file changed since the command read it (CLI, MCP tools and editor alike). Nothing is written, and the CLI exits with code 1 and prints `<file> changed since it was read; nothing was written`. Run the command again. This closes the lost-update limit of the sync (ADR 0044, 0040).
- The shared building blocks come from freemapper-core v0.14.1. The editor draws the map with `freemapper-render` and uses its list of description symbol ids (`description_symbols::ids`) and the drawings and texts of the symbols (`render`); the rest of the program does not change. The lock file pins `crc32fast` 1.5.3 and `flate2` 1.1.10 because newer releases were younger than two weeks (ADR 0006, 0056).
- Tests: every test run now reads four maps from freemapper (schoolyard 1:1000, sprint 1:4000, a map from freemapper 0.9.0 and one with an unknown map kind) and compares map kind, title, sheet objects, base area and map extent with the expected values from `freemapper-contract` (ADR 0041). If freemapper changes a tag or a key of `freemapper.toml`, these tests fail.

### Fixed

- The source check (clippy) failed on Windows because an error type of `sync` was too large there. The program behaves as before.

## [0.9.0] - 2026-11-10

### Added

- `sync` merges the project with its linked `.ppen` in both directions (ADR 0040). It compares, field by field, the base copy `X.courseplan.ppen-base` (belongs in git; `sync` removes the map's `absolute-path` from it), the file now and the project now. If both sides changed the same field differently, or one side deletes what the other edited, `sync` lists both values and writes nothing. `--take ours`, `--take theirs` or `--take KEY=SIDE` pick a side, `--dry-run` writes nothing, and `--json` prints the result for machines. The next run finishes an interrupted sync. The sync refuses files from an unknown Purple Pen version. Classes, accepted findings and team, relay and score courses stay in the project.
- New MCP tools `sync_ppen` and `resolve_sync_conflict`.
- The project file has an optional `[sync]` table with the link, a hash of the base copy and stored decisions. The format stays 1.

## [0.8.0] - 2026-11-10

### Added

- The IOF XML export writes latitude and longitude (`Position`, six decimals) for start, controls and finish when the map is georeferenced (ADR 0039). Without usable georeferencing the file keeps map positions only, and `export` says so. The MCP tool `export_iof_xml` also returns `geo_positions`.

## [0.7.5] - 2026-11-10

### Changed

- freemapper-core 0.6.1: automatically placed numbers store their direction in clean tenths of a degree again
  (ADR 0036). The rounding workaround in courseplan is gone.

## [0.7.4] - 2026-11-10

### Fixed

- The Purple Pen export writes the variant `single` into the right box. The same feature in columns D and E over
  a crossing or junction in column F now comes out as `single` in column F.
- The export leaves out description symbols that the standard of the file does not have, such as 2.10 in a 2004
  file, and names each symbol it left out (ADR 0037).
- The export normalises the directions `0.1` and `0.2`. It writes plain 9.1 and 9.3 as `9.1high` and `9.3high`
  and says so in a note.

### Changed

- Number placement and the description symbol tables now come from freemapper-core 0.6.0, the same code
  freemapper-print uses. Positions change only in two edge cases: a bend closer to the circle than one line
  width, and a rule minimum with three decimals. In the `luebeck-sprint` example no number moves (ADR 0036,
  ADR 0037).

## [0.7.3] - 2026-11-10

### Fixed

- The scale bar and the base area that freemapper 0.9.0 writes into the map (`freemapper:source=scale-bar` and
  `base`) no longer count as map objects and no longer move the map edge. The `map_edge` check finds controls at
  the south edge again.

### Changed

- The map kind comes first from `map_kind` in the `freemapper.toml` next to the map, then from the symbol set
  name (case does not matter) and the scale, as freemapper-print decides it. An unknown value or a broken file
  is skipped, not reported (ADR 0038).

## [0.7.2] - 2026-11-10

### Fixed

- Purple Pen 4.0 crashed while opening a `.ppen` written by `export --ppen`: a finish without a description symbol
  broke the description view. The export now gives every finish, crossing point and map issue point Purple Pen's
  own symbol (14.3, 13.3, 13.6), and an export onto an older file repairs the missing ones. freemapper-core 0.4.2
  checks the output against the loader's requirements in more depth. The example `luebeck-sprint.ppen` is
  regenerated.

## [0.7.1] - 2026-11-10

### Fixed

- `export --ppen` wrote courses that Purple Pen 4.0 refused to open: `<options>` lacked the required attribute
  `description-kind`. Files written by 0.7.0 load again after the next export onto them. freemapper-core 0.4.1
  checks everything the writer produces against the attributes Purple Pen's loader requires. The example
  `luebeck-sprint.ppen` is regenerated.

## [0.7.0] - 2026-11-10

### Added

- `freemapper-courseplan export <project> --ppen <file> [--new]` writes the individual courses as a Purple Pen
  event. It changes an existing file in place and leaves alone whatever the project does not know (gaps in circles
  and legs, map exchange, column F text, course length); `--new` writes the file from scratch. The export never
  deletes: what is in the file but not in the project stays and is reported as kept. What it writes differently or
  not at all (team, relay and score courses, symbols with no Purple Pen counterpart, partial flagging after
  changed bends) is named in a note. A newly created file is recorded in the project as `sources.ppen` when none
  is set yet; for that file the Purple Pen ids are stored in the project. The AI assistant has the tool
  `export_ppen`. The writer comes from freemapper-core v0.4.0 (`freemapper-course`). **Not yet opened in
  Purple Pen 4.0** (ADR 0035).
- The example `luebeck-sprint.ppen`; a test compares it with a
  fresh export, another reads it back and exports onto it.
- A test reads the IOF XML export (the Lübeck example and an event with a crossing point) back through the IOF
  reader of freemapper-course and compares controls, positions, courses, order of stops and number positions.

### Changed

- The documentation now states what is verified: the export passes the IOF schema and reads back. An import into
  OE, Purple Pen or Condes has not been tested, because nobody on the project has OE (ADR 0033, addendum).

## [0.6.0] - 2026-11-09

### Added

- `freemapper-courseplan init <map> --ppen <file>` and `import <project> --ppen <file> [--replace]` take over a
  Purple Pen event: controls, descriptions (renumbered to the 2024 standard), individual courses, bends, marked
  routes, number positions and special objects. The AI assistant has the tool `import_ppen`. What the model cannot
  hold is named in a note. Without `--replace`, `import` refuses to overwrite a project that has content (ADR 0034).
- Controls and courses remember their Purple Pen id (`ppen_id`) for the later sync.

### Changed

- The map is now read by `freemapper-omap` and the `.ppen` by `freemapper-course` from freemapper-core 0.3.0,
  instead of a local copy. `freemapper-text` and `freemapper-rules` are on the same tag.
- A forbidden route may consist of one point, as Purple Pen stores it.

## [0.5.0] - 2026-11-09

### Added

- `freemapper-courseplan export <project> --iof-xml <file>` writes the individual courses as IOF XML 3.0
  (`CourseData`) for scoring software. The AI assistant has the tool `export_iof_xml` for it. Team, relay and
  score courses are skipped and named. Geo positions and taped legs are missing for now (ADR 0033). The output is
  checked against the IOF schema; an import into OE is still to be tested. An example is in
  `examples/luebeck-sprint/course-data.xml`.

### Changed

- Program texts now come from `freemapper-text` (freemapper-core 0.1.0) instead of a copy of the code in this
  repository. Nothing changes for users.
- `freemapper-rules` (freemapper-core 0.2.0) now reads the rule profiles. The loader also checks value ranges by
  unit; the embedded profiles are unchanged.

## [0.4.0] - 2026-11-09

### Added

- `check` warns when the gap between a control number and its circle is outside 0.5 to 5 mm
  (`wkb2026.number.gap`, values `min_gap_mm` and `max_gap_mm`). No standard gives a value; the user set the
  limits (ADR 0032). Stored numbers stay where they are; old gaps above 5 mm are now reported.

### Changed

- Automatic placement tries gaps from the minimum of the rule profile upward in steps of 0.5 mm, up to the
  maximum. A larger gap in the preferred direction beats another direction at a smaller gap. Without an
  applicable rule it stays at 0.5 mm. Newly placed numbers can therefore stand farther out.

## [0.3.0] - 2026-11-09

### Added

- `check` hints at almost straight angles at controls: when the legs at a control form an angle above 170°,
  it gives a hint (`wkb2026.leg.straight_angle_hint`). Crossing points are left out.

### Changed

- Automatic placement puts a control number behind the circle, in line with the leg that leads to the control.
  When the next leg runs along that line (an almost straight angle), the number goes outside, at the tip of the
  angle. The number covers no point or line symbol of the map as long as a free place is left; it may cover
  areas and magnetic north lines (symbol 601). Legs, circles and other numbers weigh more than map symbols. If
  the preferred place is taken, placement picks the free place that deviates least, in steps of 15°; the
  direction is rounded to 0.1°. Newly placed numbers therefore often stand differently than before (ADR 0031). freemapper-print builds the
  same rules into its shared placement module.
- The gap of a control number (`--gap`, `gap_mm`) now starts at the outer edge of the circle line and means
  the shortest distance to the number box, in every direction. It used to start at the centre of the circle
  line, and on the diagonals the number stood farther away than given. freemapper-print computes it the same
  way from its M3 on. Stored number placements stay valid. Straight above, below or beside the circle a number
  moves 0.175 mm outwards; on the diagonals it moves up to 0.6 mm closer.

## [0.2.0] - 2026-11-09

### Added

- `check <PROJECT>` checks the individual courses against the rule profile of the event and its overlays. The
  findings are grouped by course, each with severity, place, explanation, rule id and source, followed by a
  summary. `--all` also lists the accepted findings with their notes and the skipped rules with the reason. A
  rule whose filters (discipline, map kind, print scale) do not fit counts as skipped and is reported as such.
  Team, relay and score courses are not checked yet. The exit code is 0 without an error finding, 1 with one or
  when the check is refused, and 2 for a wrong call.
- `finding accept <PROJECT> <RULE> --note TEXT` accepts a finding as an intended exception. Give its place with
  `--controls 31,32`, `--leg A:3` or `--course A`, or none of them for a finding of the whole event. Accepting
  the same finding again replaces the note. `finding remove` takes it back and refuses an accepted finding that
  does not exist.
- `event profile <PROJECT> <BASE> [--overlay ID …]` sets the rule profile and the overlays after loading them.
  `info` shows both.
- MCP: the tools `check`, `accept_finding`, `remove_accepted_finding` and `set_rule_profile`. `check` returns
  findings, accepted findings and skipped rules as JSON, with machine fields and the text in the server's
  language. `event_info` names the rule profile and the overlays.
- `check` now measures distances on the map: controls closer together than the minimum distance (the start and
  crossing points count), controls at similar features too close together, controls, start and finish near the
  map edge, legs that pass through another control of the same course, and straight legs through an out-of-bounds
  area, as a warning that the best route may lead through it. Taped legs may lead through out-of-bounds areas.
  Buildings, walls, fences and water wait for the later route analysis. Each finding gives the measured value and
  the limit, such as "control 31 and control 32 are 12 m apart, at least 15 m required". A pair or a control is
  reported once, even when several courses use it. Start and finish can be the place of a finding: `finding
  accept … --controls 31,S1`.
- `finding accept` refuses a place where the rule never reports a finding, such as `--course A` for the minimum
  distance, which always concerns two controls.
- `check` now looks at the shape of legs. Where the incoming and the outgoing leg meet at a control or crossing
  point at an acute angle, it reports a warning below 45° and a hint below 90°, but only the stricter of the
  two. Two legs of one course that run in opposite directions at most 10 m apart for 30 m or more give a
  warning that names both legs. The first 10 m around a control where both meet do not count, also at the
  centre of a butterfly loop. Accept such a finding with both legs: `finding accept … --leg A:2 --leg A:5`.
- `check` now looks at control codes: a numeric code outside 31 to 599 is an error and a code that is no number
  a warning; both codes of a forbidden pair (66 and 99, 68 and 89, 86 and 98) used anywhere in the event are an
  error, also in different courses; two consecutive controls whose codes look alike upside down or differ only
  by 6 and 9 give a warning. Crossing points, start and finish have no code and are left out, and a crossing
  point between two controls does not break their pair. A control at a point symbol that occurs again within
  its circle gives a warning when column C of the control description is empty; lines and areas are not
  compared. Each code or pair is reported once, even when several courses use it.
- `check` now looks at the start. Courses use the same start minute only at the same start. For each start, the
  expected starters of the classes on its courses, divided by the start window, give the number of different
  first controls needed per minute; if the courses have fewer, a warning at the start names the first controls
  shared by several courses. Without a start window the rule is skipped, and a start with a class that has no
  expected starters is skipped with the class names. As a hint, two courses at one start with different first
  controls whose first legs differ in direction by less than 30° are reported once per pair of first controls.
  The direction runs to the first start bend, or else to the first stop.
- `check` now looks at the course tables. At long, middle and ultralong distances, a course whose length is
  outside the range of its category row, as a percentage of the HE course, gives a warning (WKB Anlage 5);
  without an HE course, or with one of length 0, the rule is skipped, and with two the first serves as the
  reference and a hint says so. A course with easy and hard categories (levels 1 and 2 against 3 to 5) is an
  error that names both sides. With the NOR overlay, the performance kilometres (length plus climb ×
  10 / 1000) outside the target of the category row ±6 % give a warning, shown with up to two decimals; a
  course without climb is skipped. A category in no row of the table skips the course for that category, in
  the length table and in the NOR table alike. A course whose categories hit several rows gets one finding
  that names every violated row. A class without rule category skips the course and is named.
- User manual, chapter 8 "Checking: reading findings, giving reasons for exceptions": how to read a line of
  `check`, what severity, exit code and skipped rules mean, how to accept and take back exceptions, and how to
  choose the profile and overlays. The Lübeck example shows the output of `check` and one accepted hint in
  `check.en.txt` and `check.de.txt`; the project file holds it.
- `event start-window <PROJECT> <MINUTES>` sets the start window that the start capacity check needs; 0 is
  refused. `class set <PROJECT> <CLASS> [--rule-category C] [--starters N]` changes the rule category and the
  expected starters of a class, and `--no-rule-category` and `--no-starters` remove them. Over MCP the tools are
  `set_start_window` and `set_class`. When one of these values is missing, `check --all` names the command that
  sets it in the skipped rule.
- `check --all` lists under "not matched" the accepted findings that match no finding any more, for example
  because a control or a course was removed, with their notes and a pointer to `finding remove`. The summary
  counts them; they do not change the exit code. MCP `check` returns them in `unmatched`.
- A rule that an overlay switches off is listed among the skipped rules by `check --all`, with a reason that
  names the overlay: "rule profile nor-bb-2021 switches the rule off".
- `check --all` prints the note of each finding's rule in the chosen language below it. A value the program
  proposes because no source gives a number names its source as "proposal of freemapper-courseplan".

### Changed

- Output names a leg by its ends: "leg 36–37", "leg start–31", "leg 37–finish", and two legs as "legs 31–32
  and 35–36". As places, start and finish read "start S1" and "finish F1". Within a course the course comes
  first, then its legs in running order. Input stays `--leg A:6`, the leg from position 6 of the course with
  crossing points counted; the help says so.
- An accepted finding on a leg stores the leg's ends (`from`, `to`). When the leg later runs between other
  controls, `check` reports the finding again. `finding remove --leg A:6` removes the exception for the leg as it
  runs now; if there is none, it removes the older ones at that position.
- Texts: limits read "at least 15 m required", and a leg over a control "the leg runs over control 31" instead of
  "passes 0 m from control 31". Start and table findings no longer repeat their place in the text. An empty
  note is refused with a message of its own.

## [0.1.0] - 2026-11-09

### Added

- First example: a sprint course in Lübeck's old town in `examples/luebeck-sprint`, with project file, commands
  and a sketch that the README shows too.
- MCP server: `freemapper-courseplan mcp` serves course setting to AI assistants over MCP (stdin and stdout).
  25 tools read and change a project: `event_info`, `list_controls|courses|specials|classes`, `add_control`,
  `move_control`, `remove_control`, `describe_control`, `set_control_number`, `add_special`, `remove_special`,
  `set_special_courses`, `add_class`, `remove_class`, `add_course`, `remove_course`, `set_course_controls`,
  `set_leg`, `set_course_details`, `place_numbers`, `set_course_number`, `map_features_near`, `map_extent` and
  `init_event`. Positions are objects with `x` and `y` in map millimetres. A control code may be a string or a
  whole number. `set_course_controls` and `remove_control` list the legs that lost their bends in
  `cleared_legs`. Each call loads the project file, applies one change and saves only on
  success. The server refuses relative paths. Descriptions, hints for the assistant and error texts come from the
  catalog in the language of `--lang`, `FREEMAPPER_LANG` or the system; tool and field names stay English. The
  manual covers this in chapter 3.
- Commands for courses: `course add`, `course controls`, `course leg`, `course set`, `course number`,
  `course numbers` and `course remove`. Adding and changing work for individual courses only. `course leg --after
  N` counts from 1 as on the map, crossing points included. Give bends with a repeated `--bend X,Y`; without
  `--bend` the leg loses its bends, and without `--taped` it loses the marked-route flag. When `course controls`
  or `control remove` makes a leg run to another stop, the leg loses its bends and its taped flag, and the
  command prints a line for it, so old bends cannot change the length unseen. `course number --after N` sets or
  clears the number placement of one control in a course. `course numbers` places the other control numbers
  clear of legs and circles; it runs only when you call it, and it keeps central and course numbers. Number
  directions are brought into 0 to 360 degrees, and a gap must be more than 0 and at most 10 print mm. Output
  uses the decimal comma in German, while input keeps the dot.
- `info` prints one line per course with the number of controls, the length in kilometres and the climb. Crossing
  points do not count as controls, here and in the line with the totals, which counts them apart. The length follows WKB B 7.2.5: straight lines, detours as bends, marked routes
  along their bends. Team, relay and score courses show no length yet.
- Commands for controls, special objects and classes: `control add|move|remove|describe|number`,
  `special add|courses|remove` and `class add|remove`. Each change is checked first and saved after; if the check
  fails, the file stays as it was. Points are in map millimetres with a dot as decimal separator. The program
  refuses points outside the map. `special courses <PROJECT> <ID> (A,B | --all)` assigns a special object to
  courses. Removing the only course of a special object is refused with a message that says what to do. Codes,
  ids, names and the items of comma-separated lists lose surrounding spaces, so `--controls "31, 32"` works.
  `help control add` shows the help of a subcommand. German help shows the possible values in German words, and
  an invalid value lists the valid ones.
- Library: course legs, course length and control numbers. The program computes legs with bends, the length of a
  course at a map scale and the numbers of the controls (crossing points get none). It places a number beside the
  circle without touching legs, circles or other numbers. Overprint sizes follow the map kind and stay the same size
  on the map for enlarged prints.
- Map index: the program looks up each map symbol once per symbol instead of once per object. This speeds up
  checking points against the map; results are unchanged.
- Data model: crossing points, ids for special objects, bends and marked-route flag for the leg from the start,
  and a print area per course.
- The project file refuses empty or space-padded control codes, special ids, course and class names, a control
  code that is also a special id, a course listed twice in one special object, lines with fewer than two points
  and areas with fewer than three.
- German program texts use the terms of the glossary: Pflichtstrecke, abgeflaggte Strecke, Querungsstelle,
  Gefahrenbereich, Erste-Hilfe-Stelle, Verpflegungsstelle, verbotene Route, Nummernlage, Strecke and
  Knickpunkt.
- Program texts come from Fluent files, one per language (`crates/freemapper-courseplan/i18n/`). German and
  English ship now. `--lang`, then `FREEMAPPER_LANG`, then the system language picks the language; help and
  messages follow it. Adding a language takes one new folder. Placeholders in the usage line and rare
  command-line parse errors stay English.
- Project file `*.courseplan.toml` with individual, team, relay and score courses. The program checks it on load
  and rejects unknown keys, so a typo shows up. When it saves the file, your comments and layout stay as they
  were.
- `freemapper-courseplan init <map>` starts a project from a sprint or schoolyard map. `--title` and `--project`
  set the title and the project file. Forest maps are refused for now.
- `freemapper-courseplan info <project>` prints the title, map, map kind, controls, courses by kind and classes.
- Reading OOM maps (`.omap`). The program refuses a map in the old binary format and tells you to save it again
  in OOM.
- Project skeleton modelled on freemapper-print: Rust workspace with a data model, a library and the
  `freemapper-courseplan` program, CI for Linux, macOS and Windows, release workflow.
- Draft design, glossary, the first architecture decisions and a collection of course-setting rules from German
  and international rule books.
