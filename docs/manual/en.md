# freemapper-courseplan user manual

[Website](https://freemapper.de/en/) · [Deutsch](de.md) · [README](../../README.en.md)

This manual takes shape along with the first usable version. It will lead step by step from the finished OOM map
to finished courses that OE evaluates and freemapper-print prints, even without command-line experience.

Planned chapters:

1. What freemapper-courseplan does
2. Installation
3. With an AI assistant
4. Without an assistant: editor and command line
5. Setting up an event: map, discipline, classes
6. Placing and describing controls
7. Setting courses: order, bends, control numbers
8. Checking: reading findings, giving reasons for exceptions
9. Exchanging with Purple Pen
10. Handing on: IOF XML for OE, printing with freemapper-print
11. Messages and what to do

## 2. Installation: keeping the program up to date

Unpacking the archive and registering the program is described in the [README](../../README.en.md#installing). This
chapter covers what comes after: how a new version reaches you.

### The notice

A release build looks for a newer version at most once a day. It does so after `info` and when you start the editor,
waits at most three seconds and prints one line on stderr:

```
freemapper-courseplan 0.15.0 is available (you have 0.14.0). Update with: freemapper-courseplan update
```

The editor shows the same news in its status bar. The commands that work only on your files (`init`, `check`, `export`
and the others) do not check, so a script never waits for the network. A slow or failed check stays silent and is tried
again the next day. No check runs when the variable `CI` is set. A build you made yourself from source never checks and
never updates itself; `update` then tells you to use `git pull` and `cargo build --release --locked`.

### Updating

```
freemapper-courseplan update
```

shows the newest version with its release notes and download size and asks before it installs. `--yes` skips the
question (needed when no terminal is attached), `--check` only looks and ends with exit code 10 when a newer version
exists, and `--version 0.14.0` installs a given version, an older one too.

The program checks the signature of the release against a key built into it, then the checksums of the download and
of the unpacked file. It starts the new file with `--version` before it swaps anything in. Nothing is installed when
one of these checks fails. The new version takes the place of the old one under the same path, so the registration with
your AI assistant stays valid. A running MCP server keeps the old version until the assistant restarts it.

The program folder must be writable for you. The program never asks for administrator rights. If it cannot write there,
it says which folder and installs nothing; unpack the new archive by hand in that case.

### Going back

```
freemapper-courseplan update --rollback
```

swaps the version before the last update back in. The old file stays next to the program as
`freemapper-courseplan.previous` (on Windows `freemapper-courseplan.previous.exe`) until the next update replaces it.

### What the daily check does

`update --mode notify` (the default) only tells you. `--mode install` installs a newer version by itself after a
command that worked, and tells you. `--mode off` stops the daily check. The setting is stored in
`settings.toml` in the folder `freemapper-courseplan` of your system's configuration folder (on macOS
`~/Library/Application Support/freemapper-courseplan`). The variable `FREEMAPPER_COURSEPLAN_UPDATE` overrides it for
one run. The MCP server never installs on its own, whatever the mode: it tells the assistant, and the assistant asks
you before it calls `install_update`.

### What is sent

The program asks `github.com` and `release-assets.githubusercontent.com` for one small file (the update manifest and its
signature) and, when you install, for the program file. It sends a fixed User-Agent with the name, version and
repository of the program, for example `freemapper-courseplan/0.15.0 (+https://github.com/HenryJobst/freemapper-courseplan)`.
It sends no project data, no names and no identifier. Other hosts are refused, also when a server redirects there.

### A release that cannot install itself

A release can raise the oldest version that may install it. Then `update --check` still exits with 10 and names the
release page; unpack that archive by hand once. The same holds for the first release with the updater: versions
before it have no `update` command.

## 3. With an AI assistant

The assistant sets the courses for you. For this, freemapper-courseplan is an "MCP server", a tool that AI
assistants can use. The program has no AI of its own. The assistant calls the same editing functions as the command
line, and each call saves into your project file.

### Set it up once

- **Claude Desktop:**
  1. Open *Settings > Developer > Edit Config*.
  2. Add this to the file `claude_desktop_config.json`, with your own path (on Windows with doubled backslashes
     `\\`):

     ```json
     {
       "mcpServers": {
         "freemapper-courseplan": {
           "command": "/Users/anna/Documents/freemapper-courseplan/freemapper-courseplan",
           "args": ["mcp"]
         }
       }
     }
     ```

  3. Restart Claude Desktop.
- **Claude Code:** type `claude mcp add freemapper-courseplan -- /path/to/freemapper-courseplan mcp` in a terminal.
- **Other assistants:** any assistant with MCP support takes the same entry: the program and the argument `mcp`.

The assistant reads the tool texts in the language of your system. To fix the language, write
`"--lang", "en"` before `"mcp"` in the arguments, or set `FREEMAPPER_LANG=en` in the environment of the
program. Tool names and field names stay English in every language.

### Let the assistant set it up

The archive holds, besides the program, the READMEs, the licence, this manual and `AGENTS.md`, instructions for AI
assistants. An assistant that can run commands on your computer (such as Claude Code or Codex) downloads the
program, checks and unpacks it by the steps in that file and then works through the command line; it needs no
registration. Only an assistant that cannot run commands needs the registration described above. Tell it:

> Read AGENTS.md from github.com/HenryJobst/freemapper-courseplan and set up freemapper-courseplan.

On a Mac it removes the block on unsigned programs and tells you so. Depending on its settings it asks before each
command. Claude Desktop runs no commands; there you register the program by hand as described above.

### Set a course

The assistant does not see the map. It can ask for the extent of the map and, for a point, for the map objects
around it, each with its symbol number, its kind (point, line, area) and its distance. It knows no names such as
"south door" or "gym", and the query does not tell it where exactly an object lies. So give it positions, in map
millimetres or relative to the extent of the map, for example:

> Start an event from ~/maps/hall.omap. Put the start a quarter of the way in from the left edge, at half the
> height, and the finish 10 mm to the right of it. Add three controls spread over the map and tell me for each
> which map objects lie within 2 mm. Make a course "Short" from them for class D10, place the control numbers
> and tell me the length.

The assistant then works like this:

1. It starts the event. The project file lands next to the map, named `hall.courseplan.toml`.
2. It asks for the extent of the map, that is its smallest and largest corner in map millimetres, the scale and
   the map kind, and works out the positions from it.
3. It adds the start, the finish and the controls at these positions.
4. For each control it asks for the map objects nearby and tells you their symbol numbers and distances, such as
   "symbol 521, area, 0.4 mm". Look up what a symbol means in the symbol set of the map.
5. It adds the course, places the control numbers and reads the length and the climb.

You can also continue in a later chat. Give the assistant the path of the project file and it picks up from
there.

### What to know

- Paths are absolute or start with `~`. A relative path is refused, because the assistant does not know the
  working folder of the program.
- Every change is saved at once. If the program refuses a change, for example a point outside the map or a
  code that is taken, the file stays as it was and the assistant gets the reason.
- If the project file changed after the assistant read it, for example because you moved a control in the editor,
  the program writes nothing. The assistant gets "<file> changed on disk after it was read, so nothing was
  written. Read the project again and repeat the change" and repeats the change with the new state.
- Positions are in map millimetres at map scale, with y pointing down. Look at every control position yourself
  on the map. `check` tests distances, angles and codes against the rules (chapter 8), but not whether the
  control stands at the right feature.
- The program places control numbers only when the assistant asks for it. If the assistant then changes legs or
  the order, it has to have them placed again. A number placement set for a control or in a course stays.
- Automatic placement puts a number behind the circle, in line with the leg that leads to the control. If the
  course hardly turns, the next leg runs there, and the number goes outside, at the tip of the angle. It stands on
  a point or line symbol of the map only when no free place is left; it may cover areas. If you dislike the
  position, set it yourself.
- The number stands 0.5 to 5 mm from the circle (distance from the circle line to the number box, rule
  `wkb2026.number.gap`). Automatic placement starts at 0.5 mm and moves outward in steps of 0.5 mm before it turns
  away from the preferred direction. `check` warns when a stored gap lies outside the range, for example a number
  set by hand at 6 mm.
- When the order of a course changes, every leg that now runs to another stop loses its bends, its taped
  flag and its gaps. The assistant gets a list of these legs.
- A gap leaves part of a control circle or of a leg undrawn, so that a symbol of the map stays readable. The
  assistant sets them with `set_circle_gaps` and `set_leg_gaps`, on the command line it is `course gap`. Positions
  count from 1 as on the map, crossing points included. A circle gap is a range of degrees, clockwise from east as
  on the map; a leg gap is a range in map millimetres along the leg, measured from the centre of its first control.
  Each call replaces the whole list; `--clear` or an empty list removes it:

  ```sh
  freemapper-courseplan course gap hall.courseplan.toml Short --control 2 --range 20,60 --range 200,240
  freemapper-courseplan course gap hall.courseplan.toml Short --leg-after 1 --range 2,4.5
  freemapper-courseplan course gap hall.courseplan.toml Short --leg-from-start --clear
  freemapper-courseplan course gap hall.courseplan.toml Short --finish --range 0,90
  ```

  Overlapping ranges are merged. A range with no extent, a range longer than a full circle and a leg gap that ends
  beyond the leg are refused. Purple Pen shares the circle gaps of a control between all courses at one print
  scale, the project keeps them per course. The command copies the ranges to every other course that visits the
  control, or ends at the finish, at the same print scale, and to every visit of the control in the named course;
  `--no-same-scale` leaves the other courses alone. If courses at one scale disagree, the Purple Pen export refuses
  and names the control. Leg gaps belong to the named course only, as bends do; give the same leg in another course
  the same gaps with another call. The editor draws the circle gaps of a finish but has no handles for them, so
  set those on the command line or through MCP. When you drag a handle in the editor, the arcs are redrawn after
  you drop it.
- Individual and score courses can be edited (see Score courses below). `info` gives the length of individual
  courses; for a score course it gives controls, points and time limit, and `score length` measures it. Team and
  relay courses cannot be edited yet; the program says so.
- The project file is plain TOML. `freemapper-courseplan info <project>` shows what the assistant did, and `list controls|courses|specials|classes <project>` lists the details; `map extent <project>` and `map near <project> --at X,Y --radius MM` report the map. All of them take `--json`. So does every other command that has an MCP tool: `--json` prints the answer of the tool of the same name, `"ok": true` included, and the exit code stays as it is. Only `edit`, `start` and `mcp` have no `--json`, because they are servers. `--help` of each command lists its exit codes (ADR 0115).

### Score courses

On a score course the runners visit the controls in any order within a time limit. Each control is worth points,
and every started minute over the limit costs points. These commands build such a course; `check` tests it
(section 8).

```sh
freemapper-courseplan course add hall.courseplan.toml Score45 --kind score --start S1 --finish F1 --time-limit 45
freemapper-courseplan score controls hall.courseplan.toml Score45 31,32,43,54
freemapper-courseplan score link add hall.courseplan.toml Score45 31 54
freemapper-courseplan score settings hall.courseplan.toml --value-max 5 --good-pace 4:10
freemapper-courseplan score course set hall.courseplan.toml Score45 --penalty 6
```

- The code carries the value: the second digit of a two-digit code, the last digit of a longer one. So 43 is worth
  3 points and 54 is worth 4. `score controls` reads the value from the code. A value you write after `=`, as in
  `43=3`, has to match it; if it differs, the program refuses and says to change the code. `score value` follows the
  same rule, so it only repairs a value in the file that no longer matches its code. A code that carries no value,
  such as `A1`, needs one: `A1=2`.
- Values run from 1 to the highest value of the event, 5 by default and at most 9 (`score settings --value-max`).
- Without `--penalty` the course stores no penalty and uses the default: the highest control value of the course, at
  least the highest value of the event, so a minute over never pays off. The default follows the controls.
  `score course set --penalty N` stores your own number, and `--no-penalty` goes back to the default.
- `score course set --column a|b|h|none` chooses the column of the control description that shows the points of the controls; A is the default, `none` shows no points there. Purple Pen and freemapper-print read the same setting (`score-column`), the Score panel of the editor has it as a list, and `sync` carries it both ways (ADR 0126).
- Changing a control's code (`control code`) gives it the value of the new code. A code that carries no value keeps
  the old value, and `check` reports the difference.
- A link names two controls that the runner has to visit directly one after the other, in either direction. A runner
  who does not is disqualified. A control takes at most two links, and links may not close a ring. A control with a
  link stays in the course until you remove the link (`score link remove`).
- `score settings` writes the `[score]` table of the event: value range, the target bands (`--good-band 87-93`, `--very-good-band 95-100`, in percent), their tolerance (`--band-tolerance 3`, 0 to 10 percentage points), the paces of a good and a very good runner
  (seconds per kilometre, or `4:10`), the share of hard controls and the seed. Four distances in metres on the ground
  decide where controls stand (ADR 0072): `--value1-min` (150 m) is the least distance of a control from start and
  finish, where value 1 begins; `--min-gap` (100 m, not lower) the least distance between two controls;
  `--high-value-gap` (200 m, at least `--min-gap`) the least distance between two high-valued controls, the upper four
  tenths of the values (4 and 5 at a highest value of 5); `--max-reach` the farthest distance from the start. Without
  it the reach is automatic, a quarter of the ground the good runner covers in the time limit (900 m at 15 minutes
  and 4:10 min/km); `--auto-reach` returns to that. A distance is a whole number of metres.
- Each of these commands takes `--json` and prints what the MCP tool of the same name answers
  (`add_score_course`, `set_score_controls`, `set_control_value`, `add_score_link`, `remove_score_link`,
  `set_score_settings`, `set_score_course_details`). The editor runs the same operations, and undo takes each back.
- Bends, legs, control numbers and `course controls` belong to individual courses; a score course refuses them.
  Classes, print scale, `course rename` and `course remove` work on both. Team and relay courses cannot be edited yet.
- IOF XML export writes score courses too (see Export below). The Purple Pen export writes their controls with the values as points and says that time limit, penalty and links stay in the project. The editor draws score courses and has a Score
  panel (see "The Score panel" in the editor chapter).

#### Lists and evaluation sheet

```sh
freemapper-courseplan export hall.courseplan.toml --course Score45 --csv score45.csv --sheet score45.md
```

`--csv` writes one row per control: `code,value,x_mm,y_mm`, ordered by code, with positions in map millimetres at map scale (y points down) and a dot as decimal separator. `--sheet` writes the evaluation sheet as Markdown, a text that prints well as it is: the time limit, the penalty per started minute (the stored one or the default), the rule that the faster runner wins on equal points, the mandatory links with the rule that a runner who does not run a link directly is disqualified, and a table of the controls with their values. Both need `--course` and refuse a course that is not a score course. An existing file is replaced. The tools are `export_score_csv` and `export_score_sheet`, with `project`, `course` and `path` (ending in `.csv` or `.md`). The decisions are in ADR 0070.

#### Suggestions, draft and length

These three commands read the map and search routes on a raster of its symbols (no elevation), so each takes a few
seconds on a large map. The start and the finish must lie outside buildings and blocked areas; if one does not, the
program says the start or finish cannot be reached.

```sh
freemapper-courseplan score suggest hall.courseplan.toml --limit 30
freemapper-courseplan score draft hall.courseplan.toml Score45 --time-limit 45
freemapper-courseplan score draft hall.courseplan.toml Score45 --time-limit 45 --apply
freemapper-courseplan score length hall.courseplan.toml Score45
```

- `score suggest` lists control sites, best route choice first, each with its position, the symbol code of the map
  feature, route choice and difficulty from 0 to 1, the time from the start for the good runner and the value it
  would get. It writes nothing. `--limit` sets the number (60 by default, at most 200), `--min-distance` the
  smallest distance in map millimetres (by default the setting `min_gap_m`, 100 m on the ground). Sites closer than
  `value1_min_m` to the start or finish are dropped, and with `--course` so are sites beyond the reach from the start.
  `score draft` also keeps the gap between high-valued controls; `check` warns when a course falls below it or below
  the minimum gap. `--course NAME` takes the start and
  finish of that score course (`--start` and `--finish` still win); without it the first start and finish of the event count.
  Sites in out-of-bounds and dangerous areas, on or inside map areas with the symbol 520, 709 or 714, and within 4 m of a forbidden route, are excluded. With `--json`
  and over MCP each candidate also has a free `code` that carries its value. It is `null` when no free code is left:
  only the best-ranked candidates get one.
- `score draft` picks controls from these sites and gives them values and codes, so that the good runner scores
  87 to 93 percent of all points by default within the limit and the very good runner takes every control and
  finishes after 95 to 100 percent of it by default. Both bands are targets, and so is their tolerance: a result up
  to 3 percentage points outside a band, by default, counts as near the target. The bands and the tolerance are
  settings of the event. Without `--apply` it only prints the draft. With
  `--apply` it adds the controls and creates the score course, or replaces the controls of an existing score course
  and removes the controls that only it used. A course of another kind is refused. The editor can undo the change.
- `--link "X,Y;X,Y"` makes two positions a mandatory link; each must be the position of a candidate from `score
  suggest`, run with a `--limit` of at least 60, the pool the draft uses. Repeat the option for more links.
- Each runner ends up *in the band*, *near the target* or *missed*. In the band and near the target are successes:
  the command exits with 0, and for a draft near the target it names the deviation, for example "1.7 percentage points
  above the band ... within the tolerance of 3 percentage points". A draft that misses a band beyond the tolerance
  exits with 1. It names each missed band with the size of the miss, and
  one hint: a longer or shorter limit, more suitable sites, free codes (the control count is capped by the code space: raise the highest value with `score settings --value-max`, 9 at most, or free codes on the map), a faster good runner, or that these inputs cannot work.
- `score length` analyses a course that exists, for example after you moved a control, and reports the same bands and
  deviations and says in which of the three states the course is. It never changes the course.
- The same answers come from the tools `score_suggest`, `score_draft` and `score_length`; `--json` prints them.
  The draft is the same on every run for the same project.
- `score reject --at X,Y` rejects a site: you know the place is wrong, for example a private yard or a corner nobody sees.
  The position goes into the project file (key `rejected_sites`), and `score suggest`, `score draft` and the candidate
  list of the editor leave it out from then on. A candidate within 3 m on the ground counts as the same site. `score
  unreject --at X,Y` takes it back and fails when the site is not rejected. A control that already stands there stays.
  The editor has a "Reject" button beside "Accept" in the candidate table; undo takes it back. The tools are
  `reject_site` and `unreject_site` with `project` and `at`, and `--json` prints their answer: `at`, `added` or
  `removed`, and `rejected_sites`, the number of rejected sites. The decision is ADR 0089.

## 4. The editor

The editor shows the event in the browser. You can place, move and delete controls, build courses and categories,
bend and flag legs, place control numbers, draw special objects, choose control description symbols and take each step back.
The map under the courses is the real one. The editor runs the check as you work and shows its findings. Export,
import and sync with Purple Pen are in the Event menu.

### The start page

Start the program without a command in a terminal (or double-click it, where the system opens a terminal for it):

```sh
freemapper-courseplan
```

The browser opens a page with the projects you opened lately and a folder browser. It starts in your documents folder and
shows folders, maps (`.omap`, `.xmap`) and projects (`.courseplan.toml`). Click a project to open it in the editor. Click a
map and courseplan makes the project file `<name>.courseplan.toml` next to it, as `init` does, and opens the editor; a
project file that already exists is opened and never overwritten. "Quit" on the page ends the program, and so does Ctrl+C.

Scripts and assistants get the usage message instead, because the page only opens on a console. `freemapper-courseplan
start` opens it from anywhere; `--no-browser` prints the address only, and `--port N` fixes the port. The decisions are
in ADR 0106.

### Starting it

```sh
freemapper-courseplan edit rummelsburg-sprint.courseplan.toml
```

The command loads the project, opens the browser and prints the address on a single line, such as
`http://127.0.0.1:47123/3f9c…/`. If the project file is broken, it names the file and exits with code 1 without
printing anything. It runs until you press Ctrl+C or choose "Close editor" in the "Event" menu. Both end it with
exit code 0.

- `--port N` picks the port. Without it the program takes a free one. If the port is taken, the program says so and
  exits with code 1.
- `--no-browser` does not open the browser. You open the printed address yourself. If the browser cannot be started,
  the program prints a hint and keeps running.
- The page speaks the program's language (`--lang en`, `FREEMAPPER_LANG` or the system language setting). The page
  has no language switch; to change the language, restart the editor.

One editor belongs to one project. To open a second project, start a second editor.

### What the page shows

- On the left is the tree of the event with the groups Courses, Categories, Controls and Special objects. "All
  controls" shows every control with its code.
- In the centre is the map. When you select a course, the editor draws its circles, start triangle, finish, legs and
  control numbers on top. A number box with a dashed outline was placed automatically; the project stores no position
  for it yet.
- On the right are the properties of the selection, for example name, length and climb of a course, or code, kind,
  position and description of a control. For a control the list also names the map objects within 3 mm. Below them
  are the findings of the selection.
- The status bar at the bottom names the map, the scale, the map kind and the cursor position in map millimetres.
  Messages appear there too.

![The editor with course A on the map Rummelsburger Bucht: the event tree on the left, the map with the course in the middle, the properties of the course on the right, the status bar with the finding counts below.](images/editor-overview-en.jpg)

*The editor with course A (four controls, 905 m) on the sprint map Rummelsburger Bucht; start and finish stand in the park in the middle. English interface. Map: Remo Madella, MOO Challenge Berlin 2025, see examples/rummelsburger-bucht/ATTRIBUTION.txt.*

### The map

The map is drawn by the renderer that freemapper-print uses too (freemapper-render in freemapper-core v0.14.1). The
editor shows it as SVG, so lines and text stay sharp at any zoom. Circles, legs and numbers lie on top and sit at
the map position they belong to. The status bar and the properties give positions in map millimetres, not page
millimetres.

The page asks for the part of the map you see, plus a margin, 150 ms after the view stops moving. While you drag the
view, nothing is requested; the new section appears when you let go. When the map file changes, the editor draws it
again.

Three limits can show up in the status bar:

- **The map is larger than one A3 sheet at map scale.** The renderer can only draw a page of A4 or A3. The editor
  draws the middle part and says so. Courses and controls outside that part stay visible on the overlay, but you
  see no map beneath them. Core would need a free page size to lift this limit.
- **The map is very detailed.** The renderer leaves out objects once its budget for the page is spent, shortens
  some and drops some area patterns. The editor says the map area is incomplete. Courses are not affected. Hidden
  symbols stay silent.
- **The zoom is too high.** If the section you look at would need an image of more than 100 000 px on a side, the
  server refuses to draw it, the status bar says so and the overlay stays. Zoom out or move to a smaller section.
  The page itself limits the image to 6 000 px on a side, so you will meet this message only after a hand-made
  request.

The "Print preview" button (key P) shows the selected course the way freemapper-print draws it. The server hands the
course to the shared renderer, which paints the purple layers into the map image; the editor's own overlay is hidden.
Editing is off while the preview is on (the tree, the properties, undo and the keys are switched off), and a press on the map only pans. The button works once you have selected a
course. A test compares the editor's circles, legs, marked legs, crossing points and number boxes with the renderer's to 0.01 mm. The decisions are
in ADR 0046, 0056 and 0057.

### Controls

The toolbar has the tools "Select", "Place control", "Place crossing point" and "Special object". Every change is
saved at once, through the same operations as the command line and the AI assistant, so the same checks apply. If
the program refuses a change, for example a position outside the map, the file stays as it was and a message says
why.

![Control 33 selected in the editor: its properties on the right, a blue ring around its circle on the map.](images/editor-control-en.jpg)

*Control 33 selected. The properties show code, kind, position and the courses that use it, then the control description and the map objects within 3 mm. Map: Remo Madella, MOO Challenge Berlin 2025, see examples/rummelsburger-bucht/ATTRIBUTION.txt.*

- **Select.** With the "Select" tool, click a control in the map or in the tree. A click selects the control whose
  centre is nearest to the pointer, as long as the pointer is within the circle's radius plus the line width. The
  properties on the right show it.
- **Place.** Choose "Place control" and click on the map. The editor adds a control at that point.
- **Place a crossing point.** "Place crossing point" works the same way but adds a control of the kind "Crossing
  point". It takes the next free code, shares the numbering with the other controls and appears in the tree with
  "(Crossing point)". On the map it is drawn as two arcs without a circle. Its properties show code, kind and
  position, but no control description, since a crossing point has none. To add it to a course, use course mode
  like for any control.
- **Move.** Drag a circle, or type a new value into the fields X (mm) and Y (mm) in the properties. You may write
  a decimal comma or a decimal point, `12,5` or `12.5`. Anything else marks the field and shows a hint. While you
  drag, only the circle moves. Legs and numbers follow when you let go. Esc cancels the drag, and the control
  stays where it was.
- **Nudge.** With a control selected, the arrow keys move it by 0.1 mm, with Shift by 1 mm. The editor saves once
  when you release the key, so holding a key makes a single undo step. Without a selection, the arrow keys move the
  view.
- **Change the code.** Edit the "Code" field in the properties. The courses and accepted findings that name the
  control follow. The editor refuses a code that is empty, has white space inside or at its ends, or is longer than
  64 characters. A code that is longer than 3 characters, starts with 0 or reads as another number when the flag is
  turned upside down (6, 9, 68, 100) is accepted, and the status line warns. If another control has the code, the
  editor asks "Swap the codes?". "Swap" exchanges the codes of the two controls everywhere, in the courses and
  accepted findings too; in a score course each control takes the value its new code carries. On the command line
  the same is `freemapper-courseplan control code hall.courseplan.toml 31 K7`, with `--swap` for an exchange (see
  "Changing a code or a name on the command line" below).
- **Move a shared control for one course.** When you drag a control that more than one course visits, a dialog
  asks "Move the control for which courses?". "All courses" moves it as before. "Only in A" makes a new control with
  the next free code at the new place. It copies kind, description and number placement of the old one and replaces
  every visit in course A; the other courses keep the old control. The legs of A to and from the new control lose
  their bends, flagging and gaps. A score, team or relay course that visits the
  control refuses this. On the command line: `control move hall.courseplan.toml 31 --at 60,40 --course A`, with
  `--new-code` for the code of the new control.
- **Remove unused controls.** "Remove unused controls..." in the Event menu lists the controls that no course uses,
  crossing points included. "Remove" deletes them in one undo step. Start and finish stay, and a control in a score
  course counts as used. On the command line: `control prune hall.courseplan.toml`, and `--dry-run` only lists them.
- **Number the controls.** "Number controls..." in the Event menu gives the controls the codes 31, 32 and so on, in
  the order the individual courses visit them. Controls on no course follow, and crossing points keep their code.
  The dialog shows each change (`35 becomes 31`) before "Renumber" applies it, and a field sets the first code.
  Codes that read as another number when turned (6, 9, 68 ...) are skipped, unless you tick "Also use codes that
  read as another number when turned". A score, team or relay course that uses a control stops the numbering,
  because the code of a score control is its value. On the command line: `control renumber hall.courseplan.toml
  [--start N] [--keep-invertible] [--dry-run]`.
- **Delete.** Press Delete or Backspace while the focus is on the map or the tree, or use "Delete control" in the
  properties. In a field or on a button the keys do nothing. A control that no course visits is deleted at once;
  undo takes it back. If courses visit the control, a dialog lists them and asks. The focus is on "Cancel".
  "Delete" removes the control and takes it out of those courses. A stray Backspace on a selected, unused control
  therefore deletes it without a question; undo brings it back.

### Courses and categories

![The event tree and the properties of course A: name, length, start, finish, category, the stops with their buttons, and the control numbers.](images/editor-course-en.jpg)

*Course A selected. Left the tree with courses, categories, controls and special objects, right the properties of the course with the stops with "Move up", "Move down" and "Remove", the category box and the control numbers. Map: Remo Madella, MOO Challenge Berlin 2025, see examples/rummelsburger-bucht/ATTRIBUTION.txt.*

- **New course.** Choose "New course..." under "Courses" in the tree and type a name. The course gets the start and
  the finish of the event. If the event has not exactly one start and one finish, the editor says so and adds
  nothing. A name that is taken, empty or longer than 200 characters is refused in the dialog.
- **Rename a course.** Edit the "Name" field in the properties of the course. Special objects and accepted findings
  that name the course follow. On the command line use `freemapper-courseplan course rename hall.courseplan.toml A
  Long`.
- **Duplicate a course.** "Duplicate course" in the properties asks for a name and copies the course: controls,
  bends, flagging, gaps, climb, print scale, course data and number placements. The copy has no categories and no
  accepted findings. Special objects that belong to the course belong to the copy too. On the command line:
  `freemapper-courseplan course duplicate hall.courseplan.toml A A2`. Team and relay courses cannot be copied.
- **Course mode.** Select a course, then choose "Course mode". The controls the course does not visit appear in
  grey. A click on a control adds it before the finish. To insert a control inside the course, first click the leg
  where it belongs, then the control. The chosen leg turns thick and blue, and the status bar says which one it is.
  Esc drops the chosen leg; a second Esc leaves course mode. Course mode has no key.
- **Stops.** The properties of a course list its stops. The buttons "Move up", "Move down" and "Remove" change the
  order. With the focus on a row, Alt+Up and Alt+Down move the stop. Each change is one step for undo and saves the
  whole list at once. If a change sends a leg to another stop, that leg loses its bends and flagging. The status bar names
  those legs.
- **Course details.** Climb and planned print scale are fields in the properties; an empty field removes the value.
  The check boxes assign the course to categories.
- **Course data.** The section "Course data" in the same properties holds the secondary title, the length override,
  the load, "Hide from reports" and the first control number (see below). Each change is one step for undo.
- **Categories.** "New category..." adds one. Its properties hold the rule category and the expected starters; an
  empty field removes the value. "Delete category" removes it. The editor refuses this while a course still uses
  it, and says so above the map.
- **Event.** "Event settings" in the tree shows the discipline, which you cannot change here, the rule profile with
  its overlays, both as lists of the profiles the program knows, the date (`YYYY-MM-DD`), the organizer and the start
  window in minutes. An empty field removes the value.

### Course data

A course can carry five values that Purple Pen knows too:

| Value | Meaning | Allowed | `course set` |
|---|---|---|---|
| Secondary title | a second title line of the control description; a vertical bar starts a new line, at most four | 1 to 200 characters | `--secondary-title`, `--no-secondary-title` |
| Length override | the length you announce in place of the measured one | 1 to 200000 m | `--length`, `--no-length` |
| Load | the number of runners expected on the course | 0 to 100000 | `--load`, `--no-load` |
| Hide from reports | leaves the course out of reports | on or off | `--hide-from-reports`, `--show-in-reports` |
| First control number | the number the controls count up from | 1 to 9999, default 1 | `--first-number` |

```sh
freemapper-courseplan course set hall.courseplan.toml Short --secondary-title "Women|Long" --length 4100 --first-number 5
```

The assistant uses `set_course_details`. A score course takes the title, the load and "Hide from reports"; it refuses
a length override and a first control number.

- **Length.** With an override, `info` shows both, such as `4.1 km (measured 3.8 km)`. Lists, the editor, the IOF XML
  and the control description of the print use the override. `check` and `score` keep using the measured length, and
  the leg lengths in the IOF XML stay measured.
- **First control number.** With 5, the controls are numbered 5, 6, 7 on the map, in the editor and in the IOF XML.
  A crossing point has no number and uses none. `--after` and `--control` on the command line still count positions
  from 1.
- **Hide from reports.** The course is still checked, exported and printed. The reports leave it out (see "Reports on the
  courses"); `info` and the lists mark such a course.
- **Load.** A number for you and for Purple Pen. No rule of `check` uses it.

Print has one limit, see "Printing with freemapper-print".

### Legs and bends

A leg is the straight line from control to control until you bend it. Click it with the "Select" tool to choose it.

![A selected leg with three bends, drawn in blue with white dots, next to a dashed taped leg, and the properties of the selected leg.](images/editor-legs-en.jpg)

*A leg chosen with the "Select" tool. The leg from control 32 to control 33 has three bends (the white dots); the properties show their number. The dashed leg from control 34 to the finish is taped and has one bend. I set these bends only for the picture: legs are straight by default, and the course of the example has no bend. Map: Remo Madella, MOO Challenge Berlin 2025, see examples/rummelsburger-bucht/ATTRIBUTION.txt.*

- **Add a bend.** Drag the line of the chosen leg. A bend appears where you let go.
- **Move or delete a bend.** Drag a bend to move it. A click on a bend chooses it, and Delete removes it.
- **Flag a leg.** "Flagging" in the properties of the leg offers "None", "Whole leg", "Beginning (B)", "End (E)" and
  "Middle (M)". "Whole leg" makes it a taped leg. The other three flag a part and need a bend, which you pick under
  "Flagging at bend": the beginning runs from the start of the leg to that bend, the end from the bend to the end of
  the leg, and the middle is the point at the bend. The map shows a part as a wide, translucent dashed band with its
  letter, the middle as a diamond. A new or removed bend keeps the flagging at the same point; if you remove the
  flagged bend, the flagging goes with it, and the status bar says so.

Each gesture is one step for undo, and the course length in the properties changes with it. A leg that a change to
the stops sends to another stop loses its bends and flagging.

On the command line the same is `course leg`. Every call gives all bends of the leg, and bends count from 1:

```sh
freemapper-courseplan course leg hall.courseplan.toml Short --after 1 --bend 60,50 --bend 70,55 --flag beginning --flag-bend 1
freemapper-courseplan course leg hall.courseplan.toml Short --after 1 --bend 60,50 --bend 70,55 --no-flag
```

Without `--taped`, `--flag` and `--no-flag`, a whole-leg mark is cleared. A partial flagging stays if its bend is
still among the `--bend` points; otherwise it goes, and the command says so. The assistant uses `set_leg` with `flag`
and `flag_bend`, where `taped: false` removes a partial flagging too.

A partial flagging is kept in the `.ppen` and by `sync`. `check` does not count it as a marked route, the print and
its preview do not draw it, and the IOF XML does not carry it.

### Map exchange and map issue point

A map exchange is the place where runners change maps; a map issue point is the place where they get the map. Both
have a position, no number and no circle. The leg into a map exchange is taped, as in Purple Pen. A map exchange can
turn the map over (a flip, description 15.6), and it needs no map issue point.

A map issue point belongs to the start. A course has at most one, in one of two places:

- **Before the start**, as in Purple Pen. The leg from the point to the start is a marked route and does not count for
  the course length. Individual and score courses can have it.
- **Directly after the start**, between the start and the first control. Both legs count like any others. Only
  individual courses can have it.

A map exchange comes in two forms. It can be a point of its own, with the code `XCHG1`, `XCHG2` and so on, or it can
be a normal control that is also a map exchange. In the editor, choose a leg and press "Map exchange on this leg". The
leg from the start also has "Map issue point before the start" and "Map issue point after the start"; the panel of a
score course has the first. A new point can be dragged like any control. A chosen normal control has the box "Map
exchange here" and, once ticked, "The map is turned over". A chosen exchange point has the same flip box and "Remove
map exchange"; an issue point has "Remove map issue point".

On the command line, `--after N` counts the positions from 1 as on the map. `--from-start` names the leg from the start
for an exchange; for a map issue point, `--before-start` and `--after-start` name its place:

```sh
freemapper-courseplan course exchange hall.courseplan.toml Short --after 1 --at 70,55 --flip
freemapper-courseplan course exchange hall.courseplan.toml Short --after 2 --flip
freemapper-courseplan course exchange hall.courseplan.toml Short --after 2 --unmark
freemapper-courseplan course exchange hall.courseplan.toml Short --after 2 --remove
freemapper-courseplan course issue hall.courseplan.toml Short --before-start --at 45,60
freemapper-courseplan course issue hall.courseplan.toml Short --before-start --remove
freemapper-courseplan course issue hall.courseplan.toml Medium --after-start --at 45,60
```

With `--at` a new point is made. On a leg, the bends go to the side of the point they lie on; the gaps of that leg are
dropped, and the answer says so. A point before the start changes no leg of the course. Without `--at`, `course
exchange` marks the stop at `--after` as an exchange (a normal control) or sets its flip (an exchange point). `--remove`
deletes a point. An older project file can hold a map issue point further back in a course; it still loads, and `course
issue --after N --remove` removes it. A new one cannot be placed there. The assistant uses `set_map_exchange` and
`set_map_issue`.

IOF XML has no such stop, so the export leaves both out and keeps the length of the legs that count. The Purple Pen
export writes a map exchange always. It writes a map issue point before the start into every file, a new one included;
a point directly after the start goes only into a file that already has it, and any other export leaves it out with a
note. A point that comes from a Purple Pen file keeps its place in the leg (beginning, middle or end); courseplan has no
command that changes it. Importing a `.ppen` keeps the start of a course that begins with a map issue point.
The bends and gaps of the leg before the start come from Purple Pen; courseplan keeps them but has no command that
changes them. The decisions are in ADR 0129, ADR 0131 and ADR 0137.

### Forks and loops

A fork splits a course into branches that meet again at a join. A loop has a body that runners run any number of times
before they go on. Purple Pen stores both as a graph, and courseplan keeps that graph as a forked course (ADR 0138,
0139). `list courses` shows the variations of such a course, the different courses its forks give, and `list courses
--json` shows each fork and loop with its number and the controls of its branches (`forks`).

An individual course becomes a forked one with its first fork or loop. The bends, gaps, number placements and marks of
its stops are not kept, because a forked course does not hold them, and the command says so.

In the editor a forked course is drawn with a straight line along every edge of its graph, between the circles, the
start and the finish. There are no legs to select, no bends, gaps or control numbers, no course mode and no print
preview for it. The properties of the course show a Forks and loops panel with one entry per fork or loop and the
controls of each branch. Each branch has a field with its codes, separated by commas, and a Change button; each
entry has a Remove button. The form below adds a fork or a loop: pick the place (directly behind the start, or behind a
stop counted from 1 along the first branches), type the codes, and press Add fork or Add loop. For a fork, a semicolon
separates the branches, for example `32,33; 34`. The same form sits under the stop list of an individual course. Every
button runs the same operation as the command line and is one undo step; when the operation is refused, the page shows
its sentence and changes nothing (ADR 0140).

```sh
freemapper-courseplan course fork add hall.courseplan.toml Short --after 1 --branch 32 --branch 33,34
freemapper-courseplan course fork set hall.courseplan.toml Short --split 1 --branch 2 --controls 35
freemapper-courseplan course fork remove hall.courseplan.toml Short --split 1
freemapper-courseplan course loop add hall.courseplan.toml Short --after 2 --body 36,37
```

`--after N` counts the stops from 1 as on the map, crossing points included; `--from-start` puts the fork directly
behind the start. The branches of a fork meet again at the stop that follows. A loop runs its body before that stop.
`--branch` is given once per branch, at least twice, and a control may stand in several branches. `fork set` replaces
the controls of one branch (the bodies of a loop count from 1 as well), and `fork remove` removes a fork or a loop: a
fork keeps its first branch on the course, a loop keeps its exit. When the last one is gone the course is an individual
course again. The assistant uses `add_fork`, `add_loop`, `set_branch` and `remove_split`.

freemapper-core walks every graph the way Purple Pen's reader does before the change is kept. A shape that no Purple Pen
sample confirms is refused with the reason, for example a loop in front of the finish or a loop inside a loop body, and
so is a branch that holds a fork of its own when you try to replace it. Nothing changes then.

`export` writes the graph into a new file and into the linked file; onto the linked file the legs, circle gaps and stop
data of the controls that stay are kept, and an export without a change gives the file back. `sync` merges the graph as
one value: when only one side changed it, that side wins, and when both did you decide. `check` and the reports leave
forked courses out, and so do `print` and the IOF XML export, which name them in a note. No file written this way has
been opened in Purple Pen yet.

### Gaps in circles and legs

A gap leaves part of a circle or a leg undrawn. The overlay and the print preview draw the cut.

- **Circle.** Choose a control in a course. Handles sit at the ends of its gaps. "Add gap" in the properties makes a
  gap of 40 degrees on the side of the next stop. Drag a handle to move one end, and Esc during the drag cancels it.
  A click on a handle chooses it, and Delete removes that gap. The box "Same scale" is on at first and gives the
  change to every other course at the same print scale that visits the control, as Purple Pen shares circle gaps. The
  box is a setting of the editor and is not stored in the project. The finish has gaps in the same way.
- **Leg.** Choose a leg. "Add gap" makes a gap of 4 mm around its middle, and the handles on the line change it the
  same way.

Each drop is one step for undo. A control that a course visits twice shows and edits the gaps of its first visit;
the command line and the assistant address each visit. A gap on a leg is a distance, so after you move a control it
can reach beyond the shorter leg. The cut is clipped, and the stored value stays until you change it. Gaps that
Purple Pen computes while it draws, where one leg crosses another or circles touch, are not stored and not drawn here.
`check` and the automatic number placement treat circles and legs as whole.

### The Score panel

A score course has no running order, so the editor draws its controls, start and finish, and each mandatory link as a
dashed line between its two controls. Select the course in the tree to open the Score panel in the properties.

![The Gleisdreieck map with candidate controls as dashed blue circles with their values, and the Score panel on the right.](images/editor-score-candidates-en.jpg)

*A new score course "Score 32" with a limit of 32 minutes, after "Suggest controls". Each candidate is a dashed circle with its value. Start and finish lie at the top right. The panel on the right holds the buttons and the settings, scrolled to the three limits of the practical sprint (deepest dead end, start to finish, distance from the map edge) and the target bands. Map: Remo Madella, MOO Challenge Berlin 2025, see examples/gleisdreieck/ATTRIBUTION.txt.*

![A draft score course on the Gleisdreieck map with the draft controls and the length report of both runner profiles in the panel.](images/editor-score-draft-en.jpg)

*The result of "Draft course". The draft controls show their codes. The panel lists the length report: the good runner scores 92.3 percent of all points and the very good runner finishes after 97.8 percent of the limit, so the report says that both runners are inside the bands. Nothing is written until you choose "Apply draft". Map: Remo Madella, MOO Challenge Berlin 2025, see examples/gleisdreieck/ATTRIBUTION.txt.*

![The finished score course on the Gleisdreieck map with its controls as circles, the length report and the findings in the panel.](images/editor-score-applied-en.jpg)

*After "Apply draft" and "Check length". The course has 26 controls worth 65 points. The findings at the bottom are hints: column D of the description is empty for every control. Map: Remo Madella, MOO Challenge Berlin 2025, see examples/gleisdreieck/ATTRIBUTION.txt.*

- **Fields.** Time limit, penalty per minute (the box "Default penalty" goes back to the default) and the shared
  settings: highest value, the paces, the share of hard controls, the seed, the four distances (value 1 from, controls apart, reach from the start,
  high values apart) and the three limits of ADR 0085 to 0087 (deepest dead end, start to finish, distance from the map edge). The two bands (both ends of each) and the tolerance are fields too; the defaults show as placeholders, and the length report says "in the band", "near the target" or "missed".
  "New score course..." in the tree makes a course with a 45 minute limit; the event needs one start and one finish.
- **Suggest controls.** Shows ranked candidates as dashed circles with their value, and as a table. "Accept" adds
  one to the course, as two steps for undo. A candidate without a free code cannot be accepted.
- **Draft course.** Computes a draft for the time limit and shows its controls, links and the length report with
  both runner profiles. Nothing changes until you choose "Apply draft". It writes exactly the draft on the screen,
  without a new search, and replaces the controls and the links of this course, as one step for undo. A change of
  the time limit or of a setting discards the draft. "Check length" reports the course as it is.
- **While it runs.** A suggestion or draft takes seconds. The buttons stay disabled, the panel says that it is
  working, and the editor still notices changes to the file. Candidates and drafts are not saved. If another program
  changes the project meanwhile, they are discarded and the panel says so.
- **Links and rejected sites.** Two lists of the course's controls and "Add link" add a mandatory link; the
  program refuses the same control twice, a third link at one control and a ring, and the banner says why. Below the
  links, "Rejected sites" lists every site rejected by `reject_site`; "Take back" next to a site undoes it, like
  `score unreject`.
- Course mode and the print preview are for individual courses only.

### Control numbers

The number box of a control sits beside its circle. A dashed outline means the program placed it automatically and
the project stores no position for it yet.

![Course mode with course A: the control numbers beside their circles, the box 2 with a dashed outline.](images/editor-numbers-en.jpg)

*Course mode. The numbers sit beside their circles. The box 2 has a dashed outline, so the program placed it and the project stores no position for it. The boxes 1, 3 and 4 have a placed position. Map: Remo Madella, MOO Challenge Berlin 2025, see examples/rummelsburger-bucht/ATTRIBUTION.txt.*

- **Drag.** In course mode, drag a number box to another place. On release the editor turns the place into a
  direction and a gap from the circle and stores both for this course.
- **For all courses.** With "for all courses" ticked, the placement is stored on the control and applies to every
  course that uses it. A placement the course already has for itself comes before the one on the control. The box
  then snaps back, and the status bar says so.
- **Place numbers.** "Place numbers" places the numbers of the course automatically and leaves placed numbers alone.
  With "also replace placed numbers" everything is computed again, except the numbers set on the control for all
  courses.

One drag is one step for undo. A gap outside the rule range gets a warning sign at the number box (see "Findings").

### Control descriptions

Select a control. Its properties list the columns C to H, each folded and showing the current symbol. Open a column
to see its symbols as a grid of icons, each with its number and text in the language of the program. The map objects
within 3 mm of the control are listed below column D.

![The properties of a control with column D opened as a grid of symbols and 5.20 statue picked.](images/editor-description-en.jpg)

*Control 32 with column D open. Each symbol shows its number and name; 5.20 statue is picked. Column C stays folded and shows its current value. Map: Remo Madella, MOO Challenge Berlin 2025, see examples/rummelsburger-bucht/ATTRIBUTION.txt.*

- **Pick.** Click a symbol, or move with the arrow keys (Home and End jump to the first and last) and press Enter.
  Typing a number such as `1.3` jumps to it. The symbol in use is marked, and the focus stays on the pick.
- **What a column offers.** Column C has the symbols 0.1 to 0.5 for which of several similar features is meant, with
  the compass directions 0.1N to 0.2NW; the instruction rows are not offered there.
  Column D has 1.1 to 6.2, column E has the symbols of column D and 8.1 to 8.11, column F has 10.1,
  10.2 and 11.1 (the number symbols 9.1 to 9.4 are not offered, because the project file holds no value for them), column G has the 12.x symbols, and column H has 13.1 to 13.3.
- **Directions.** A symbol with a direction exists only with one: choose `12.1N`, `12.1NE` and so on, there is no
  plain `12.1`.
- **A symbol the column does not list.** If the control holds one (an old or hand-written one), it appears at the top
  as "current value" and stays until you pick something else.
- **No symbol.** The entry "No symbol" empties the column.
- **Undo.** Each pick, and each emptied column, is one step for undo.

The list comes from freemapper-core, so every symbol you can pick can also be written to a `.ppen` file (ADR 0051).

**Text of column F.** Below column F the properties have a text input, for example for a height or a measure. The text
is trimmed and has at most 200 characters, without line breaks or tabs; an empty field removes it. A crossing point has
none.

```sh
freemapper-courseplan control describe project.courseplan.toml 31 --f-text "2 m"
freemapper-courseplan control describe project.courseplan.toml 31 --clear-f-text
```

The assistant tool `describe_control` takes `f_text` for the same; an empty string clears it.

**Start and finish.** Select a start or a finish: its properties show the same description panel. A start takes all six
columns like a control. A finish takes only column C, with the symbols 16.3, 16.1 and 16.2 (IOF 2024 ids; Purple Pen writes them as 14.3, 14.1 and 14.2).

```sh
freemapper-courseplan special describe project.courseplan.toml S1 --d 1.1 --f-text "fence"
freemapper-courseplan special describe project.courseplan.toml F1 --c 16.3
freemapper-courseplan special describe project.courseplan.toml S1 --clear
```

The assistant tool is `describe_special`. A start or finish with a description is listed in `list specials`.

### Texts on the description sheet

A control, a start and a finish can carry three texts on the sheet. The own text takes the place of the symbols in the
row, for a hint that no symbol says. The line above and the line below are printed as lines of their own over and under
the row. Each text has 1 to 200 characters; `|` and a line break stay as typed. A visit of a control in a course can have
the two lines for that course only (the same control in another course keeps its lines), but no text of its own.

In the editor, select a control, a start or a finish and fill "Texts on the description sheet" in its properties, or, for
a control that is selected in a course, "Lines of this visit in the course". Apply sets all fields at once, and an empty
field clears its text. Each application is one step for undo.

```sh
freemapper-courseplan control text project.courseplan.toml 31 --text "Gate|post" --line-before "Mind the fence"
freemapper-courseplan special text-lines project.courseplan.toml S1 --line-after "Run to the hall"
freemapper-courseplan course text project.courseplan.toml A --after 2 --line-before "Take care"
freemapper-courseplan control text project.courseplan.toml 31 --clear
```

`course text` counts the visit from 1 as on the map, crossing points included. The assistant tools are `set_control_text`,
`set_special_text_lines` and `set_visit_text`; `list_controls`, `list_specials` and `list_courses` show the texts.

**Standard, language and symbol texts.** The event holds the description standard (2004 or 2018) and the language of
the descriptions. They decide in what a new Purple Pen file is written. A file that exists keeps its own unless you set
them. If you choose 2004, the symbols are mapped to the 2004 ids and the export names each one that 2004 does not have.
You can also give a symbol a text of its own in one language, with plural, gender and case where the language needs them,
and say whether the key of the sheet lists it. The symbol number must be one Purple Pen knows.

```sh
freemapper-courseplan event descriptions project.courseplan.toml --standard 2018 --language de
freemapper-courseplan event symbol-text project.courseplan.toml 6.2 --lang en --text "garden flamingo" --key
freemapper-courseplan event symbol-text project.courseplan.toml 6.2 --remove --lang en
```

The editor has the same fields under the event settings, in the block "Descriptions". The assistant tools are
`set_description_settings` and `set_symbol_text`; `event_info` shows them. These texts go to and from Purple Pen in
`export`, `import` and `sync`; the IOF XML does not carry them. The print preview of the editor does not draw them.

### Punch patterns and the punch card

Each normal control can carry a punch pattern, the dots of its punch in a square grid of 1 to 32 dots per side. The event
can carry a punch card, the layout of the card on which runners collect the punches: rows and columns (1 to 16) and the
direction in which the boxes are numbered. A value you never set stays empty, so Purple Pen keeps its default.

In the editor, select a control and use "Punch pattern" in its properties: choose the dots per row, click the dots, and
press Apply. "Remove pattern" clears it. The punch card is under the event settings. Each change is one step for undo.

```sh
freemapper-courseplan control punch project.courseplan.toml 31 --rows 0100010,0000000,0000000,0010100,0000000,0000000,0001000
freemapper-courseplan control punch project.courseplan.toml 31 --clear
freemapper-courseplan event punch-card project.courseplan.toml --rows 3 --columns 8 --left-to-right true
freemapper-courseplan event punch-card project.courseplan.toml --none
```

The rows are separated by commas, each of `0` and `1`, and there are as many rows as dots per row. A grid that is not
square or has another character is refused. `event punch-card` changes only the values you give. A card that a Purple Pen file already has stays in it when you
remove the card from the project. The assistant tools are
`set_punch_pattern` and `set_punch_card`; `list_controls` shows the pattern as `punch` and `event_info` the card as
`punch_card`.

Patterns and card go to and from Purple Pen in `export`, `import` and `sync`, each pattern and the card on their own, so a
pattern changed here and another changed in Purple Pen do not conflict. A project that was linked to a file before this
version takes over the file's patterns and card at its first `export` onto that file or `sync` and reports it; Purple Pen
writes a card of 3 rows and 8 columns into every file, and `sync` counts that card and no card as the same. `check` adds
a hint for each control on a course without a pattern, but only when another control has one. `print` does not draw
patterns or the card: freemapper-print does not, and gives no warning for it. The print preview of the editor does not
draw them either. The IOF XML does not carry them.

### Appearance

The appearance is how Purple Pen draws the courses and the description sheet: the size of the control circles and the
width of the lines (both as a ratio to the standard, 0.1 to 10), the centre dot, the outline of the numbers and the gap
Purple Pen cuts into legs by itself (0 to 20 mm), the size, weight and font of the numbers (Roboto or Arial), the scaling
of the symbol sizes (`none`, `relative_to_map` or `relative_to_15000`), how the purple meets the map (`off`, `blend`, or
`layer` below a map layer 0 to 1000), the purple as four numbers from 0 to 1, the colour of the description sheet and the OCAD
overprint colours. A value you never set stays empty, so Purple Pen keeps its default. A value out of range is refused and
nothing changes.

In the editor the block "Appearance" is under the event settings. "Use Purple Pen's purple" removes the purple, "Remove
appearance" clears all values. A field set to "Not set" takes a value back to not set when Apply is pressed; a purple with one to three of its four values is refused with a message in the form. Each change is one step for undo.

```sh
freemapper-courseplan event appearance project.courseplan.toml --circle-size 1.5 --number-font Arial --number-bold true
freemapper-courseplan event appearance project.courseplan.toml --blend layer --layer 3 --purple 0.1,0.9,0.2,0
freemapper-courseplan event appearance project.courseplan.toml --scale-sizes relative_to_map --leg-gap 4
freemapper-courseplan event appearance project.courseplan.toml --default-purple
freemapper-courseplan event appearance project.courseplan.toml --unset number_bold --unset blend
freemapper-courseplan event appearance project.courseplan.toml --reset
```

`event appearance` changes only the values you give; `--unset NAME` (tool parameter `unset`) takes single values back to not set. The assistant tool is `set_appearance`; `event_info` shows the block as
`appearance`. The scaling decides under which scale Purple Pen keeps the circle gaps, so `export` writes the circle gaps
and the number offsets in the scaling of the project.

The values go to and from Purple Pen in `export`, `import` and `sync`, each value on its own. A project that was linked to a
file before this version takes over the file's values at its first `export` onto that file or `sync` and reports it.
Purple Pen writes a few values into every file it saves (font Roboto, a leg gap of 3.5 mm, no scaling, no blend, a black
sheet, no OCAD overprint colours), and `sync` counts each of them and an absent value as the same. A value you remove from
the project stays in the Purple Pen file, because courseplan does not delete values there; set another value to change it.
Purple Pen applies the values. The print preview of the editor and freemapper-print do not draw them, and `print` gives no
warning for them. The IOF XML does not carry them.

### Special objects

![The Special object tool with the kind Out-of-bounds area, a drawn area on the map and its properties on the right.](images/editor-special-object-en.jpg)

*The "Special object" tool with the kind "Out-of-bounds area" and its id in the toolbar. The finished area (four points) is selected. The properties show id, kind, position and points, the fields to rotate and stretch, the courses it belongs to and the buttons for the layer order. Map: Remo Madella, MOO Challenge Berlin 2025, see examples/rummelsburger-bucht/ATTRIBUTION.txt.*

- **Draw.** Choose "Special object", pick a kind (start, finish, first aid post, water point, marked route,
  forbidden route, out-of-bounds area, dangerous area, boundary, line, white-out, text, registration mark, optional crossing point, temporary construction, image, rectangle, ellipse, descriptions box) and check the id in the toolbar. It is proposed as
  `<kind>-<n>` and you may change it. A start, finish, first aid post or water point is placed by one click. A line
  or an area is drawn by clicking its points and finished with Enter or a double click. Esc cancels, Delete takes
  back the last point, and a dashed preview with dots shows the drawing. An area and a white-out need three points, a
  marked route, a boundary and a line two. A forbidden route may have a single point, which is drawn as a cross. A text
  takes one click, which sets the top-left corner of the text box; its content (1 to 200 characters) and font height
  (1 to 50 mm, 3 by default) are fields in the properties panel and can be changed there later. A registration mark
  and an optional crossing point take one click. A temporary construction is drawn like an area (three points). An
  image, a descriptions box, a rectangle and an ellipse take two opposite corners; for an image you first pick the file
  in the toolbar ("Image file": PNG, JPEG, GIF or BMP, at most 6 MiB). An ellipse is inscribed in the box between its
  two corners. A rectangle and an ellipse have no fill. Each object is one step for undo.
- **Signs on the map.** M marked route, a cross forbidden route, OB out-of-bounds area, ! dangerous area, plus first
  aid, W water, B boundary, L line, WO white-out, T text, RM registration mark, OC optional crossing point, TC
  temporary construction, IMG image, RE rectangle, EL ellipse, DS descriptions box. An image shows its picture in its box, a construction is
  hatched and a descriptions box is a dashed frame with a D. A rectangle and an ellipse show only their outline. Only
  the outline takes clicks, so the inside stays free for whatever lies below.
- **Look of a text, line, rectangle or ellipse.** The properties of a text have a block "Look of the text" with font, bold, italic, box
  width and height ("No box" removes it) and colour (black, purple, lower purple; "As it is" keeps the current one).
  The block "Look of the line" has kind (single, double, dashed), colour, width, gap and dash. Gap applies to double
  and dashed lines, dash to dashed ones. A rectangle and an ellipse have the same block under the name "Look of the
  outline"; a rectangle also has a corner radius (0 to 50 mm, 0 is square). Each change is one step for undo. An object that has no look of its own is
  drawn and written with Purple Pen's default (a text in Arial, a line single, purple, 0.35 mm). An optional crossing
  point has fields for orientation and stretch, a descriptions box one for its columns.
- **Assign to courses.** In the properties of a selected object, tick the courses it belongs to. With none ticked it
  belongs to all courses. Start and finish have no course list.
- **Delete.** "Delete special object" or the Delete key removes the object; undo brings it back.
- **Move.** Drag a selected special object, a start or finish included. The drag starts after 3 pixels, Esc cancels
  it, and a click without movement changes nothing. Dropping it is one step for undo. If the result does not lie
  entirely on the map, the object stays where it was.
- **Rotate and stretch.** The properties of a selected object have "Rotate by" (degrees clockwise on the paper) and
  "Stretch" (a factor in x and y, with a lock for equal factors). Both work about the centre of the bounding box; the
  editor has no field for a pivot. The buttons are disabled for objects of one point (start, finish, first aid post,
  water point, text, registration mark, a forbidden route of one point). A text turns only its corner, and the
  lettering stays horizontal; a stretch scales the font height by the square root of the product of the factors and is
  refused if that leaves 1 to 50 mm. An image, a descriptions box, a rectangle and an ellipse do not turn. A stretch moves the two corners of a rectangle
  or an ellipse and leaves the line width and the corner radius as they are. A registration mark does not
  stretch, and a descriptions box that lies on one line stretches only with a vertical factor of 1. An optional
  crossing point turns by adding the angle to its orientation, and a stretch multiplies its stretch by the factor in
  x. The editor says when a kind refuses a change.

The same on the command line (all take `--json`; positions and lengths in map millimetres, y pointing down):

```sh
freemapper-courseplan special add project.courseplan.toml --kind boundary --id B1 --point 20,30 --point 80,35
freemapper-courseplan special add project.courseplan.toml --kind white-out --id W1 --point 10,10 --point 30,10 --point 20,25
freemapper-courseplan special add project.courseplan.toml --kind text --id T1 --at 40,50 --text "Hedge" --size-mm 4
freemapper-courseplan special text project.courseplan.toml T1 --text "Fence"
freemapper-courseplan special text-style project.courseplan.toml T1 --font Arial --bold true --color black
freemapper-courseplan special line-style project.courseplan.toml L1 --kind dashed --width-mm 0.6 --gap-mm 1 --dash-mm 2
freemapper-courseplan special add project.courseplan.toml --kind registration-mark --at 15,15
freemapper-courseplan special add project.courseplan.toml --kind optional-crossing --at 50,20 --orientation 30
freemapper-courseplan special add project.courseplan.toml --kind temporary-construction --point 10,10 --point 30,10 --point 20,25
freemapper-courseplan special add project.courseplan.toml --kind image --from 10,10 --to 40,30 --file plan.png
freemapper-courseplan special add project.courseplan.toml --kind descriptions --from 100,10 --to 130,60 --columns 8
freemapper-courseplan special add project.courseplan.toml --kind rectangle --id R1 --from 20,20 --to 60,45 --corner-radius 2
freemapper-courseplan special add project.courseplan.toml --kind ellipse --id E1 --from 70,20 --to 110,45
freemapper-courseplan special line-style project.courseplan.toml R1 --kind dashed --width-mm 0.6 --corner-radius 3
freemapper-courseplan special move project.courseplan.toml B1 --by 2,-1.5
freemapper-courseplan special order project.courseplan.toml B1 --front
freemapper-courseplan special rotate project.courseplan.toml B1 --degrees 15
freemapper-courseplan special stretch project.courseplan.toml B1 --factor-x 1.2 --factor-y 1
```

`rotate` and `stretch` work about the centre of the bounding box or about `--pivot X,Y`; an object of one point needs a
pivot. Both factors 1 is an error, because nothing would change. The assistant tools are `move_special`,
`rotate_special`, `stretch_special`, `set_special_text`, `set_text_style` and `set_line_appearance`; `add_special` also
knows `boundary`, `line`, `white_out`, `text`, `registration_mark`, `optional_crossing`, `temporary_construction`,
`image`, `rectangle`, `ellipse` and `descriptions`. Without an id the program takes the next free one of the kind
(`REGMARK1`, `OPTCROSS1`, `TEMPCON1`, `IMAGE1`, `RECT1`, `ELLIPSE1`, `DESCRIPTIONS1`). `set_line_appearance` and
`special line-style` work on a line, a rectangle and an ellipse; `corner_radius_mm` and `--corner-radius` set the corner
radius of a rectangle. `--color` is `black`, `purple`, `lower_purple` or `cmyk:C,M,Y,K` with four
numbers from 0 to 1. A box width needs a box height. A gap belongs to double and dashed lines only, a dash to dashed
lines only, and the program names the kind when you mix them up.

Special objects overlap, and the order in the list decides which lies on top, as in a Purple Pen file. `special order
ID --front` puts an object on top of all others, `--back` below all others, and `--to N` at position N counted from the
back (1 is the lowest); the assistant tool is `order_special`. A start or finish has no position of its own and is
refused. `list specials` shows the objects back to front. The `.ppen` export writes the order, and
`sync` merges a reordering from either side; when both sides reorder differently, the conflict is called
`special/order`. Purple Pen 4.0 has not been checked for whether it draws in file order.

In the editor, a click on a special object selects it, and Shift plus click adds another one or takes it out of the
selection. Dragging one of the selected objects moves all of them, Delete removes all of them, and Esc keeps only the
last one picked. Each of these is one undo step. A single object has the buttons "Bring to front" and "Send to back" in
its properties; with several selected they are off. Controls are selected one at a time.

An image comes only from a file. The command line (`--file`) and the assistant tool (`file`, an absolute path or one
starting with `~`) read it, check that it is a PNG, JPEG, GIF or BMP of at most 6 MiB and store it in the project
file. Lists and answers give its size and format, never its data. A temporary construction blocks nothing in a
score search and gets no check of its own.

The editor shows a white-out filled white. The print preview whitens the map below it too. The print through
freemapper-print is unchanged, because freemapper-print masks white-outs itself.

Moving or stretching a text moves its corner and, with a stretch, its box. A text you create or change reaches the
`.ppen` with the next export. A position may lie at most 100000 mm from the origin, and one object holds at most 200000 points.

### Findings

Half a second after each change the editor runs the same check as `check` and shows the result.

![The findings of course A in the properties: one warning and two hints about angles, then hints of the Event Audit, each with the button Accept, and markers on the map legs.](images/editor-findings-course-en.jpg)

*The findings of course A: one warning and two hints about angles. The course turns too sharply at control 34 (36 degrees, a warning) and at control 32 (46 degrees), and it runs almost straight on at control 31 (173 degrees). Below them come hints of the Event Audit, here the empty column D of each description. I moved controls 32 and 33 of the example course for this picture; the example course itself has no finding about angles. Each finding has "Accept...", and a marker sits on each leg it concerns. Map: Remo Madella, MOO Challenge Berlin 2025, see examples/rummelsburger-bucht/ATTRIBUTION.txt.*

![The findings drawer over the right side of the editor with the open findings and the rules that were not checked.](images/editor-findings-en.jpg)

*The findings drawer, opened by a click on the counts in the status bar. It lists the open findings of the whole event and, under "Not checked", the rules that did not run, each with its reason. Map: Remo Madella, MOO Challenge Berlin 2025, see examples/rummelsburger-bucht/ATTRIBUTION.txt.*

- The status bar counts errors, warnings and hints of the whole event. Each count has a pictogram (a square with a cross,
  an exclamation mark or an "i") as well as a colour. A click on the counts opens the drawer: all open findings, the accepted ones with their notes, and
  under "Not checked" the rules that did not run, with the reason.
- The panel on the right lists the findings of the selected control, leg or course. A click on a finding selects its
  place and fits the map to it.
- On the map a ring marks each control with a finding and a thick dashed line each leg. A warning sign at the number
  box means a gap outside the rule range. The signs differ by severity in shape too.
- "Accept..." asks for a note of up to 200 characters and stores the exception in the project file. The finding then
  moves to "Accepted" with its note, and "Remove acceptance" brings it back. Both are one step for undo.

### Export and import

Four entries of the Event menu belong here. The browser never names a file; the editor writes only the project's own linked
Purple Pen file.

![The open Event menu with the entries for IOF XML, Purple Pen, cleaning up and moving the event and Close editor.](images/editor-event-menu-en.jpg)

*The "Event" menu. Its entries export IOF XML, export to Purple Pen, import a Purple Pen file, sync with Purple Pen, remove unused controls, number the controls, move the event and close the editor.*

![The dialog Export to Purple Pen with the linked file and the buttons Write to the linked file, Download a new file and Cancel.](images/editor-export-dialog-en.jpg)

*The dialog "Export to Purple Pen". It names the linked file `rummelsburg-sprint.ppen` and offers "Write to the linked file" or "Download a new file". Map: Remo Madella, MOO Challenge Berlin 2025, see examples/rummelsburger-bucht/ATTRIBUTION.txt.*

- **Export IOF XML (download).** The browser saves the IOF XML of the individual and score courses, named after the project
  file. A dialog lists courses that were left out (team and relay courses) and says so when the map has no
  georeferencing.
- **Export to Purple Pen...** "Write to the linked file" updates the file `sources.ppen` names, by the rules of
  `export --ppen`: it patches what the project changed and stores new Purple Pen ids in the project. Without a link
  the button is off. The command `export --ppen FILE` creates a file and links it. "Download a new file" saves a new
  `.ppen`; nothing is stored in the project. A dialog lists the notes.
- **Import Purple Pen file...** You choose a `.ppen` from your computer. A project that already has controls,
  courses or special objects is refused unless you tick "Replace", which replaces all three. The import does not
  change the link `sources.ppen`: the editor never learns where the file lives. A dialog lists the notes. Files
  over 50 MiB are refused (ADR 0053).
- **Sync with Purple Pen...** Uses the file `sources.ppen` names, like `sync`. Close the event in Purple Pen first;
  a warning says so and can be silenced for the session. The panel lists the changes and the conflicts. Each
  conflict has "Keep courseplan" and "Take Purple Pen"; "All courseplan" and "All Purple Pen" sync at once with that
  side everywhere. "Sync" is on when no conflict is open (ADR 0054).

Writing to the linked file and importing clear the undo history, and so does a sync that wrote files, because they change more than one step. A sync that wrote nothing keeps it.

### Undo and redo

The toolbar buttons "Undo" and "Redo" and the keys Ctrl/Cmd+Z and Ctrl/Cmd+Shift+Z (or Ctrl+Y) walk through the
steps of this editor session. One placing, one drop, one field change, one delete and one series of nudges is a
step each. The status bar reports "Undone" or "Redone".

- The editor keeps the last 100 steps, as long as their file copies together stay under 64 MiB; the oldest steps go
  first. They are lost when you close the editor.
- Undo and redo act on the state you see. If a second browser tab shows an older state than the file, they refuse
  and the tab loads the current state; they never revert what the other tab did without you seeing it.
- Undo restores the file as it was before the step, comments and layout included. That also takes back whatever
  else the step changed in the file, for example the removal of a control from a course.
- If another program changed the file after your last step, undo and redo refuse. The status bar says "The project
  file changed outside the editor, so undo and redo are no longer possible. Nothing was changed." and the history
  is empty from then on. The editor notices this at your next undo or redo, not at the moment of the outside change.

### Shortcuts

Press `?` or the "Keyboard shortcuts" button for this list in the page. A key typed into a field is never taken as
a shortcut.

| Keys | Effect |
| --- | --- |
| Ctrl/Cmd+Z | Undo |
| Ctrl/Cmd+Shift+Z, Ctrl+Y | Redo |
| Delete, Backspace | Delete the selected control, bend or special object; while drawing, the last point |
| Esc | Cancel a drag or a drawing, drop the chosen leg, leave course mode or go back to the select tool |
| Alt+Up, Alt+Down | Move the focused stop of a course |
| Enter | Finish the line or area being drawn |
| V | Select tool |
| C | Place-control tool |
| S | Special-object tool |
| P | Turn the print preview on or off |
| Shift+P | Print the courses as PDF through freemapper-print |
| Arrow keys | Move the selected control by 0.1 mm (without a selection: move the view) |
| Shift+arrow keys | Move the selected control by 1 mm |
| `+`, `-` | Zoom in, zoom out (Ctrl or Cmd with these keys still zooms the browser) |
| `0` | Fit the map to the window |
| `?` | Show the list |

### Mouse and tree

- In the tree, the arrow keys, Home and End move between entries and Enter selects.
- With the mouse you move the view by dragging on empty space and zoom with the wheel.
- Tab moves from the tree to the map, to the properties and to the menu.

### Changing a code or a name on the command line

```sh
freemapper-courseplan control code hall.courseplan.toml 31 K7
freemapper-courseplan control code hall.courseplan.toml 31 32 --swap
freemapper-courseplan course rename hall.courseplan.toml A Long
```

`control code` gives control 31 the code K7. With `--swap` and a code that control 32 has, the two controls
exchange their codes. Without `--swap` the program refuses and the message names the option: `control 32 already
exists; pass swap to exchange the codes of the two controls`. `course rename` renames course A to Long. Courses,
special objects and accepted findings that name the control or course follow. A code or name that is taken, empty,
padded with spaces or too long is refused with a message, and the file stays as it was. A code with white space
inside is refused too. A code that is longer than 3 characters, starts with 0 or reads as another number when
turned is accepted, and the program prints a warning. The AI assistant has the tools `set_control_code` (with
`swap`) and `rename_course` for the same, and `move_control` (with `course`), `remove_unused_controls`,
`renumber_controls` and `duplicate_course` for the tools above.

### Changed outside the editor

If another program changes the project file, for example `freemapper-courseplan control move` in a terminal or the AI
assistant, the page reloads it after about two seconds and says so in the status bar. A tab in the background does
not ask again until you open it. If the map changes, the page reloads it. If the linked `.ppen` changes, the status
bar shows a note.

If you make a change in the page while the file is out of date, say between two polls, the editor refuses it. It
loads the current state, shows the banner "The project file changed outside the editor. The editor loaded the
current state; nothing was changed." at the bottom of the map and writes the same text in the status bar. Look at
what the other program did and make your change again if you still want it. "Dismiss" closes the banner.

If the project file does not load, for example because someone left it half edited, every change in the editor is
refused with the load error until the file is readable again.

### Commands that find the file changed

The editor is not the only program that saves the project file. Every command that changes it checks, right before
it saves, whether the file is still the one it read. If it is not, for example because the editor saved a move
while the command ran, the command writes nothing, prints

```
rummelsburg-sprint.courseplan.toml changed on disk after it was read, so nothing was written. Read the project again and repeat the change
```

and exits with code 1. Run the command again; it then reads the new state. The check counts any change in the file,
also a save from a text editor that changed nothing in the event. The AI assistant gets the same refusal (chapter 3). `sync` writes the `.ppen` before the project file. If the project file changes in between,
`sync` reports a partial write, and running it again finishes the job (chapter 9).

### Privacy and security

- The server listens on `127.0.0.1` only. Other computers on the network cannot reach it.
- The address contains a random access token (32 hex digits). Anyone who knows the full address can look at the event
  on your computer. Do not pass the address on.
- The token also shows in the process list while the program hands it to the browser. On a computer that several
  people share, another user can read it there. Start the editor with `--no-browser` on such a machine and open the
  address yourself, or work on your own computer.
- The page loads nothing from the network. The server reads only the project file, the map and the linked `.ppen`.
  It accepts no file names from the browser.
- The server also checks the origin and content type of requests that write, so a foreign web page in the same
  browser cannot trigger anything. The editor changes only the project file, and only through the operations of the
MCP tools. The address of an operation names no file.

The decisions behind this are in ADR 0042, 0045 and 0046.

## 8. Checking: reading findings, giving reasons for exceptions

`check` holds every individual and score course against the rules the event is meant to follow and tells you what stands
out. It changes nothing in the project file. You decide whether to change the course or to give a reason for the
finding as an intended exception.

```sh
freemapper-courseplan check hall.courseplan.toml
freemapper-courseplan check hall.courseplan.toml --all
```

`check` tests angles in both directions. It reports an acute angle as a hint below 90° and as a warning below
45°. If the course runs almost straight at a control, with an angle above 170° between the legs, it gives a hint
(`wkb2026.leg.straight_angle_hint`). The control then hardly changes the running direction, and there is no room
for the number behind the circle.

The program does not check team and relay courses yet. For each of them it reports once that it was not
checked. Score courses have rules of their own (see Score courses below).

### Reading a line

```text
course A:
  hint course A, leg 36–37: the legs at control 37 form an angle of 85°, at least 90° required (wkb2026.leg.acute_angle_hint, BL12 5. Bahnkonzeption)
```

From left to right the line holds:

- the severity, here "hint",
- the place, here the leg from control 36 to control 37 of course A. A leg is named by its ends, such as
  "leg start–31" or "leg 37–finish"; as places, start and finish read "start S1" and "finish F1",
- the text with the measured value and the limit,
- in brackets the id of the rule and the source the limit comes from.

You need the id to give a reason for an exception. The source tells you where to read the rule yourself. Within a
course the findings about the whole course come first, then those of its legs in running order. The output ends
with one summary, in the example "0 errors, 0 warnings, 1 hint; 0 accepted, 6 skipped".

### Severity and exit code

The rule profile sets how heavily a violation weighs for each rule. `check` itself treats the three levels
differently only in the exit code:

- Error: the profile treats the rule as binding. An open error sets exit code 1.
- Warning: the profile expects you to change the course or give a reason for the deviation.
- Hint: something stands out that you should look at, such as an angle just under the guideline.

The exit code tells a script how the run went. It is 0 when no error finding is open, 1 with at least one error or
when the check is refused (project file or map unreadable), and 2 for a wrong call such as an unknown option.
Warnings and hints do not change the exit code, and accepted findings do not count.

Some limits are not written in the rules like that; the program proposes them, for example that the halved control
distances also apply to schoolyard maps. Their source then reads "proposal of freemapper-courseplan", and `check
--all` shows the rule's note below the finding, which explains the proposal. The rule that the best running
route must not lead through an out-of-bounds area needs the route analysis, which the program does not have yet. It
shows in `check --all` among the rules that were not checked. A straight leg across an out-of-bounds area gets no
finding, because the leg is the straight line and not the running route.

`check` does test where the controls stand. A control inside an out-of-bounds area is an error. The rule is
`wkb2026.control.in_forbidden`, and on sprint and schoolyard maps `wkb2026.control.in_forbidden_sprint`. An area is a
special object of the kind out-of-bounds area that belongs to the course of the control or names no course, and on the
map any area with the symbol 520 or 709, on sprint and schoolyard maps also 714. A control exactly on the edge stands in
the area. The rule does not test the start, the finish, crossing points or controls that are on no course. If you
want the position anyway, accept the finding with a reason.

A start, finish, control or crossing point must also lie on the mapped area. Many maps are not rectangles: the
Rummelsburger Bucht is a diagonal strip, and the rest of the sheet is blank, although it lies inside the rectangle
around all map objects (which is what the warning `wkb2026.map.edge` measures against). A position in the blank part
is an error, rule `wkb2026.map.inside`. A position counts as mapped when a map object lies within 50 m of it (on a forest map, within 10 mm on the sheet, see Forest maps below). The sheet
frame and layout symbols such as the north lines pattern (601) do not count as objects. The message names the
position in map millimetres and the nearest object. A square between buildings with no object in it stays inside as
long as it is not much wider than 80 m; on a map with large empty areas, accept the finding with a reason or ask for a
larger value in the rule (ADR 0084).

A start, finish, control or crossing point must also keep at least 50 m from the edge of the mapped area, so that the
runner can always run on mapped ground (error, rule `wkb2026.map.margin`, ADR 0087). The edge is where no map object lies
within 50 m any more, the same limit as above (on a forest map the forest limit). The distance is measured on a raster of the mapped area and is right to
about 2 m. A position outside the mapped area gets only the error above. The setting is `map_margin_m` (0 to 200, 0
switches the rule off), changed with `score settings --map-margin`.

Two recommendations of the project owner, not rules of the WKB, apply to sprint and schoolyard maps. A control that
stands deep in a dead end gives the runner no route choice, only one long leg in and out. `check` warns when a control
lies more than 60 m deep in a dead end (rule `wkb2026.control.dead_end`, ADR 0085). The depth is the walk from the
control to where the path network offers a choice again; a large open area or courtyard is no dead end. The limit is
the setting `dead_end_max_m` (20 to 300, `score settings --dead-end-max`). Start and finish of a sprint usually lie
close together: `check` gives a hint when they are more than 400 m apart in a straight line (rule
`wkb2026.course.start_finish_distance`, ADR 0086, setting `start_finish_max_m`, 50 to 2000,
`score settings --start-finish-max`). A course made by hand may deviate from all three; `score suggest` and `score draft`
keep to them. `score draft` refuses a start and finish that are further apart or closer to the edge than the settings
allow, and says which setting to change.

### Forest maps

The program sets courses on forest maps made after ISOM 2017-2, at 1:5000 to 1:15000, with the same commands as on a
sprint map. `init` reads the name of the map's symbol set. A forest map in `ISOM 2017-2` is accepted. A forest map in
`ISOM2000`, in the first edition `ISOM2017` or in another set is refused, and the message names the set it found,
because the rule data uses ISOM 2017-2 symbol numbers that mean something else in ISOM 2000 (ADR 0092). Convert such a
map in OpenOrienteering Mapper first. Sprint and schoolyard maps work as before. The program takes the kind of the map
from `freemapper.toml` if that names one, else from the symbol set and the scale; an ISOM map at 1:4000 counts as a
sprint map.

On a forest map `check` uses the forest variants of the rules: at least 30 m between controls, similar features within
60 m (the groups are ISOM 2017-2 symbols, see the research file `docs/research/2026-11-14-isom-2017-2-symbols.md`) and
a control in an area with the symbol 520 or 709 as an error. A symbol that is hidden in the map file does not count as
map content, and the 709 symbol is hidden in Mapper's ISOM 2017-2 symbol set. The limit for the mapped area is a
distance on the sheet, 10 mm: 50 m at 1:5000, 100 m at 1:10000 and 150 m at 1:15000. `map.inside` and `map.margin` use
it; the setting `map_margin_m` keeps its 50 m.

Not everything is checked. The dead end rule and the distance between start and finish are recommendations for sprints;
`check --all` lists them as "not for forest maps". The Lkm rules of the overlay `nor-bb-2021` need the climb of the
course, which the program cannot work out without an elevation model; enter it with `course set --climb`, or the rule
stays skipped. The rule about the running route through out-of-bounds areas still waits for the route analysis.

`score suggest`, `score draft` and `score length` refuse a forest map, and so do the matching MCP tools and the Score
panel of the editor, where the three buttons stay but are disabled. The route search works on a raster of the map
symbols and knows neither elevation nor the speed through vegetation, so its times would mislead. You can still add a
score course, its controls and links by hand. `check` then tests codes, values and links, and lists the length bands as
not checked.

### Skipped rules

`check` counts the skipped rules in its summary, and `check --all` names each with its reason. Common reasons:

- At a training the program does not apply the length and difficulty rules of competitions.
- The rule applies only to another discipline, map kind or print scale.
- The rule needs the running route. `wkb2026.leg.through_forbidden` and `wkb2026.leg.through_forbidden_sprint`
  (the best route must not lead through an out-of-bounds area) wait for the route analysis, so they always show here.
- An overlay switched the rule off; the reason names it, such as "rule profile nor-bb-2021 switches the rule
  off".
- A value is missing. `event start-window hall.courseplan.toml 90` sets the start window (`--none` instead of the minutes removes it), `class set
  hall.courseplan.toml H21 --starters 40` the expected starters of a class, and `course set hall.courseplan.toml A
  --climb 120` the climb of a course.
- A class has no rule category, for example a name you chose yourself such as "Offen". `class set
  hall.courseplan.toml Offen --rule-category H21` gives it one. A rule category in no row of the table skips the
  course too.

A skipped rule has not checked anything. An empty result therefore does not mean that everything passes. Read the
list once before you rely on it.

### Score courses

`check` also tests score courses. It does not apply the rules for individual courses to them (angles, control
distances along legs); eight rules of its own read the control set, the limit and the links. All carry the id
prefix `wkb2026.score.`:

- `value_code` (error): the value of a control matches the value its code carries (chapter 3, Score courses).
- `code_ambiguity` (warning): two codes of the course look alike upside down or differ only by 6 and 9, such as 61
  and 91.
- `ring` and `order` (warnings): the controls do not stand in a ring round start and finish, and their order is not
  obvious, for example because they lie on the outer hull and the nearest-control tour is almost the shortest.
  Both look at courses from six controls on.
- `length_bands` (warning): on the cost surface of the map the good runner scores 87 to 93 percent of all points
  by default, and the very good runner takes every control and finishes after 95 to 100 percent of the limit. The
  bands are targets with a tolerance of 3 percentage points by default; only a miss beyond it is a finding, and a
  deviation within it only shows in the length report. Bands and tolerance are settings of the event. The rule searches routes and takes a few seconds on a large map. Without map
  objects, or if the search fails, it is skipped with the reason.
- `limit_penalty` (warning): the limit lies between 30 and 90 minutes, and a minute over costs at least as many
  points as the highest control value.
- `link` (error or warning): a link needs two different controls of the course and may appear once. A straight line
  across an out-of-bounds area or a forbidden route is a warning, and so is a link with no second route of similar
  length. The file has no flag for the second case; if it is intended, accept the hint with a note.
- `mix` (warning): the share of hard controls matches the setting `mix_hard_percent` within 15 points. It judges
  from five controls on.

Several of these limits are proposals of freemapper-courseplan, not values from a source; the source in the line
says which. A finding at a pair of controls is accepted with `--controls`, one about the whole course with
`--course`, as in the examples `examples/gleisdreieck/check.en.txt` and `examples/rummelsburger-bucht/check.en.txt`. Team and relay courses stay unchecked.

### Event audit

`check` also runs the checks of Purple Pen's Event Audit (ADR 0112). They apply to every discipline, map kind and print
scale, and their ids start with `wkb2026.audit.`:

- `repeated_control` (warning): an individual course visits a control twice in a row. A butterfly course comes back to
  its central control after other controls and gets no finding.
- `score_repeated_control` (warning): a score course lists a code more than once. The program's own edits refuse that,
  so it comes from a project file changed by hand.
- `reversed_leg` (hint): one individual course runs from control a to control b, and another one from b to a. Legs from
  the start and to the finish do not count. Two legs of one course that run against each other are the business of
  `wkb2026.leg.opposing`. For this rule and `repeated_control` a leg runs from control to control, so a crossing point
  between two controls changes nothing.
- `unused_control` (hint): a control or crossing point is on no course. Courses of every kind count.
- `empty_box` (hint): a control on a course has nothing in column D, or nothing in column E although column F says
  crossing (10.1) or junction (10.2) or column G says between (12.14). Crossing points are left out.
- `missing_climb` (hint): an individual course has no climb. `course set --climb` enters it.
- `missing_punch` (hint): a control on a course has no punch pattern while another control has one. A project without
  any pattern gets no such hint. `control punch` sets the pattern.
- `closeness` (hint): two controls with the same symbol in column D are 100.5 m apart or less on the ground. Crossing
  points are left out. The distance rules of the WKB (`wkb2026.distance.*`) apply besides it.

### Giving a reason for an exception

Some findings are intended. You accept them with the id of the rule, the place and a note:

```sh
# two controls that stand close together on purpose
freemapper-courseplan finding accept hall.courseplan.toml wkb2026.distance.min_half --controls 31,32 --note "The controls are on two sides of the same building and belong to different courses."

# a leg
freemapper-courseplan finding accept hall.courseplan.toml wkb2026.leg.acute_angle --leg A:3 --note "The sharp angle is intended, the course turns at this control."

# a control and the start
freemapper-courseplan finding accept hall.courseplan.toml wkb2026.distance.min_half --controls 31,S1 --note "The start is close to the first control on purpose, so the training begins with a short run-in."
```

`--controls` takes control codes and the id of a start or finish, and `--course COURSE` a finding about a whole
course. `--leg COURSE:N` names the leg that leaves position N of the course. Positions count the controls of the
course from 1, crossing points included, and 0 is the start. So N is not the control number on the map: on course
A with controls 31 to 37, `--leg A:6` is the leg 36–37. A finding at two legs gets `--leg` twice, such as
`--leg A:2 --leg A:5`. A finding of the whole event needs no place. If you give a place where the rule never
reports anything, the program refuses it and names the places the rule reports at. Accepting the same finding
again replaces the old note with the new one.

The note is stored in the project file, for a leg together with its ends. `check` no longer lists accepted findings
but counts them in the summary. With `--all` they appear under "accepted", with your note. That way next year's
course setter can see why the course is the way it is.

When you change a course, an exception can lose its finding: the control was removed, the course deleted, or the
leg now runs between other controls. In the last case `check` reports the finding at the new leg again, because
the old note was about the old leg. `check --all` lists such exceptions under "not matched", the summary counts
them, and they do not change the exit code.

To see a finding again, or to drop an exception that is not matched, take it back with the rule and the place:

```sh
freemapper-courseplan finding remove hall.courseplan.toml wkb2026.distance.min_half --controls 31,32
freemapper-courseplan finding remove hall.courseplan.toml wkb2026.leg.acute_angle --leg A:3
```

`finding remove --leg` first removes the exception for the leg as it runs now. If there is none, it removes the
exceptions at that position whose leg has changed since. If the id of a rule changes, for example in a new program
version, `check` reports its findings again.

### Choosing the rule profile and overlays

An event has one base profile and any number of overlays on it. The program ships two: `wkb-2026` (German
competition rules 2026) and `nor-bb-2021`, an overlay with the course recommendations of Berlin and Brandenburg.
One command sets both:

```sh
freemapper-courseplan event profile hall.courseplan.toml wkb-2026 --overlay nor-bb-2021
```

For several overlays, repeat `--overlay`; they apply in the order given. The program loads the profiles first and
refuses an unknown name with the list of available profiles. `info` shows the profile. In every finding of
`check`, the rule id starts with its profile (`wkb2026`, `norbb2021`). How a profile file is built and how to add
one is described in `crates/freemapper-courseplan/rules/README.en.md`.

### Date and organizer

`event set` stores the date of the event and its organizer in the project file:

```sh
freemapper-courseplan event set hall.courseplan.toml --date 2026-11-14 --organizer "OLV Example"
freemapper-courseplan event set hall.courseplan.toml --no-organizer
```

The date is `YYYY-MM-DD`, without a time of day. The organizer is a text that is not empty. Give at least one of
`--date`, `--organizer`, `--no-date` and `--no-organizer`; `--date` together with `--no-date` is a usage error, and so
are the two organizer options. `info` shows both. The IOF XML export writes them as `Event/StartTime/Date` and
`Event/Organiser/Name` and leaves out a field that is not set (see "Handing on" below). freemapper-print takes
them for the title block. Purple Pen has no field for either, so the Purple Pen export, import and `sync` do not
touch them. The decision is ADR 0090.

### Moving the whole event

When the map is redrawn, shifted or turned in Mapper, the courses have to follow. `event transform` changes every
position at once: controls, start and finish, special objects, bends, the print area of each course and the rejected
sites of a score search.

```sh
freemapper-courseplan event transform hall.courseplan.toml --move 12,-4.5
freemapper-courseplan event transform hall.courseplan.toml --rotate 90 --pivot 150,100
freemapper-courseplan event transform hall.courseplan.toml --scale 1.02 --dry-run
```

`--move DX,DY` is in map millimetres, y pointing down. `--scale` takes one factor from 0.01 to 100. `--rotate` takes
degrees from -360 to 360, clockwise on the paper. Each position is scaled about the pivot, rotated about it and then
moved. Without `--pivot` the pivot is the centre of all controls and special objects. Give at least one of the first
three. `--dry-run` prints the box the event would span and writes nothing.

A rotation turns circle gaps and the direction of the control numbers with it. A scale changes the leg gaps and the
size of texts; circle gaps and the distance of a number from its circle are measured on the printed sheet and stay.
The print area of a course becomes the box around its four moved corners, so a rotation can make it larger.

The program refuses the whole change, and writes nothing, when one position would lie outside the map, when a text
would get a size outside 1 to 50 mm, or when you rotate an event that holds an image, a descriptions box, a rectangle or an ellipse (all are
axis-aligned boxes). Scale in smaller steps or resize the text first. The editor has the same function as "Move
event..." in the Event menu: it shows the box before you apply it, and one undo takes the move back. The assistant
tool is `transform_event`. The decision is ADR 0127.

### Changing the map file

`event set-map` points the event at another map of the same scale, for example after the map was saved under a new
name or redrawn:

```sh
freemapper-courseplan event set-map hall.courseplan.toml hall-2027.omap
```

Nothing else changes: courses, classes, accepted findings and the link to a Purple Pen file stay. The program refuses
a map of another scale, a map that does not hold every control and every point of a special object (the message
names the first one) and a forest map that is not in ISOM 2017-2. If the new map is shifted against the old one, run `event transform` first; it works while the moved positions still lie on the old map.
The editor has no entry for it. The assistant tool is `set_event_map`, which takes the new map as an absolute path or
one starting with `~`. The decision is ADR 0128.

### With the AI assistant

The assistant has seven tools for this. `check` returns the findings and the counts; with `all: true` it also returns accepted and unmatched exceptions and skipped
rules, as `check --all` does. `accept_finding` and `remove_accepted_finding` match `finding accept` and `finding remove`,
`set_rule_profile` matches `event profile`, `set_start_window` and `set_class` match `event start-window` and
`class set`, and `set_event_details` matches `event set`, `transform_event` matches `event transform` and `set_event_map` matches `event set-map`. Ask it, for example, to check the courses, explain each finding in one sentence and ask you before it
accepts one. You write the note or dictate it. The assistant should not invent one.

### Reports on the courses

Four reports give you the figures for all courses at once. They change nothing:

```sh
freemapper-courseplan report courses hall.courseplan.toml
freemapper-courseplan report cross-reference hall.courseplan.toml
freemapper-courseplan report leg-lengths hall.courseplan.toml
freemapper-courseplan report load hall.courseplan.toml
```

- `courses` is the course summary with one line per course: kind, number of control visits (crossing points not counted), length, climb, load and
  classes. The length is the announced one (the length override when set). A score course has none.
- `cross-reference` has one line per control and one column per course. A cell holds the control numbers at which the
  course visits the control, for example `1, 3`. In the column of a score course, `x` means that the course lists the
  control.
- `leg-lengths` lists the measured legs of each individual course, from the start leg to the finish leg, and below that
  the shortest, longest and mean leg per course.
- `load` adds up the load of all courses that visit a control or run a leg, and counts the courses without a load
  beside it. A leg has a direction: from 31 to 32 and from 32 to 31 are two legs.

In the leg lengths and the leg load a crossing point does not split a leg: the leg goes from the start or a control
through the crossing point to the next control or the finish. The load of a score course is an upper bound, because a
runner need not visit every control. Courses you hid from reports (`course set --hide-from-reports`) are left out of
all four, and so are team and relay courses.

Text output gives lengths in kilometres. With `--json` each report prints the answer of the MCP tool of the same
name (`report_courses`, `report_cross_reference`, `report_leg_lengths`, `report_load`) with lengths in whole metres.
In the cross-reference of that answer, `[0]` is what the table prints as `x`.

In the editor, the "Reports" button in the toolbar opens a window with the tabs "Courses", "Cross-reference", "Leg
lengths" and "Load", one table each (the load has one for the controls and one for the legs). A tab loads its report when you open it, so it shows the saved project. Lengths
are in metres there. "Close" or Esc closes the window.

## 9. Exchanging with Purple Pen

The way in is `import`; the way back is `export --ppen` (below). `sync` brings changes made in Purple Pen back (below). `import` takes over a Purple Pen event (`.ppen`) drawn for the same map. The map
must be an OOM file at the same scale as the event.

```sh
freemapper-courseplan init map.omap --ppen event.ppen
freemapper-courseplan import project.courseplan.toml --ppen event.ppen
```

`init --ppen` creates a new project from the event. `init --ppen event.ppen --print` goes on to print: it runs `print` (see below) right after the start and lists the PDFs, with `--print-bin FILE` and `--open` as in `print`. An event without an individual or score course is no failure; `init` says there is nothing to print yet. `import` fills an existing project. If the project already has
controls, courses or special objects, `import` stops. With `--replace` it swaps them for the content of the
event; classes and accepted findings stay. The project then stores the path of the `.ppen` relative to the project
file.

What arrives: controls with code, position and description (renumbered to the 2024 standard, with the text of column F), the descriptions of start and finish, individual courses
with bends, marked routes and partial flagging, the course data (secondary title, length, load, "hide from reports", first control number), the number positions, out-of-bounds areas, dangerous areas, forbidden routes, first
aid and water points, boundaries, lines, white-outs and texts. Purple Pen counts the y axis upward; the import flips it. If the controls then do not lie on
the map, the import stops. A special object with a point outside the map is left out and noted.

A course with forks and loops arrives as a forked course (ADR 0138): the project keeps its graph, `list courses` shows
its variations (`Course 1: 37`) and the editor and the reports leave it out. The graph can be changed with `course
fork` and `course loop` (see "Forks and loops" in chapter 4). An `export` and a `sync` write it back to the file; `print`
leaves such a course out and names it in a note.

What does not arrive is listed as notes on the terminal after the import: alternative controls
and a course with forks or loops of a shape the reader does not know,
and score courses. All gaps in circles and legs arrive.
Course data outside the limits of the table under "Course data" is left out and noted, and so is a partial flagging
on a leg whose point is no bend. Registration marks, optional crossing points, temporary constructions, images, rectangles, ellipses and
descriptions boxes arrive as special objects. A piece with fewer than two locations arrives as a note, and so does an image whose data is not in the format the file names. A temporary
construction or white-out with several rings becomes one object per ring. A text keeps its top-left corner, font
height, typeface, bold, italic, box and colour; a line keeps its kind, colour, width, gap and dash. A map exchange arrives as a stop of the course, with the flip, and a map issue point before or directly after the start. Courses with equal names get a number. The distance of a number from its circle is
only approximate, the direction is exact. A symbol with no counterpart in the 2024 standard, such as the radio
control, is missing from the description and named in the note.

The AI assistant has the tool `import_ppen` for this, with `project`, `path` and `replace`. The decisions behind
it are in ADR 0034.

### Export to Purple Pen

```sh
freemapper-courseplan export project.courseplan.toml --ppen event.ppen
freemapper-courseplan export project.courseplan.toml --ppen event.ppen --new
```

The export writes the individual and score courses as a Purple Pen event. If the file exists, the export changes it in place.
What the project does not know stays.
Course data and partial flagging are written. A course that is new to the file takes the partial flagging of a leg it
shares with another course, because Purple Pen keeps one version of a leg. Circle gaps and leg gaps are written. Map exchanges are written as stops; a map issue point before the start is
always written, one after the start only into a file that has it already. The gaps that Purple Pen computes itself, where one leg crosses another or circles
touch, are not stored, and Purple Pen draws them again. Only lines that differ are rewritten. With `--new` the file is written from scratch and
the old one is lost. If there is no file, the export creates it, with descriptions in the standard and language of the
project (2018 and the language of the program when the project sets none). An existing event keeps its standard unless
the project sets one.

The export writes boundaries, lines, white-outs, texts, registration marks, optional crossing points, temporary
constructions, images, rectangles, ellipses and descriptions boxes. A line, rectangle, ellipse or text you create without a look gets Purple Pen's default; one
with a look gets it. A part that did not change keeps its bytes, an image included. A new text has no box yet, so the
export estimates one from its text and size and says so in a note: Purple Pen may fit the box again. If you remove a
text in the project, it disappears from the file.

**Texts of the description sheet.** A project linked before release 0.31.0 holds no sheet texts, so the first `export`
onto the linked file and the first `sync` leave the texts of the file alone and take them into the project with a
note for each. The project key `sources.ppen_extras = 1` records it. From then on a text you clear is removed from the
file. Purple Pen's punch patterns and punch card stay as they are.

**Projects linked by an older version.** A project that was linked to its `.ppen` before the project file could hold
course data, partial flagging, gaps, column F texts or descriptions of start and finish has empty values where the
file has some. The first `export` onto the linked file
and the first `sync` take the file's values into the project and name each in a note. The project key
`sources.ppen_course_data` records this, for gaps and descriptions as well; from then on an empty value means you
removed it.

Gaps are older than that key. A project without a single gap takes the file's. A project that has a gap of its own
keeps only its own, and notes name the gaps of the file that the write removes.

Release 0.20.0 could delete gaps here: for a project linked by 0.19.0 or earlier, its `export` and `sync` wrote the
`.ppen` without them. If that happened, put an earlier copy of the `.ppen` back and run `export` or `sync` again. If
you removed every gap of a project in 0.20.0 and have not written the file since, the gaps come back once with a note;
remove them again.

Column F texts and the descriptions of start and finish are older than the key too (release 0.19.0 added them). A
project that holds none of them takes the file's. A project that holds one keeps only its own, and notes name what the
write removes from the file.

Releases 0.19.0 and 0.20.0 could delete them: for a project linked by 0.18.1 or earlier, their `export` and `sync`
wrote the `.ppen` without them. An earlier copy of the `.ppen` brings them back, as for gaps. If you removed all of
them in 0.19.0 or 0.20.0 and have not written the file since, they come back once with a note; remove them again.

Three cases still need care:

- An export onto an existing `.ppen` that is not the linked one replaces its course data, flagging and gaps with the
  project's, empty ones included. The same holds for column F texts and the descriptions of start and finish.
- If you change `sources.ppen` by hand, the key stays, and empty values count as removed for the new file. Use
  `import` or `export` to link a file.
- A course that the import skips, for example one without a finish, keeps its legs in the file. If you change the
  bends or flagging of a leg it shares, the export refuses.

The export never deletes. If a control, course or special object is in the file but not in the project, it stays
there and the program reports it as kept. The project cannot tell whether it was deleted here or added in Purple
Pen. `sync` (below) decides that, using the base copy.

The Purple Pen ids decide which object is which. If the file is the project's linked file (`sources.ppen`), the export
sends the stored ids and stores new ones in the project. That also holds when the export creates the file or replaces it
with `--new` and the project has no linked file yet; it then records the file. If the project already has another linked
file, that link stays. For any other target the export writes nothing back into the project. Without a link it pairs
starts, finishes and crossing points by code, else by order when the counts are equal (all or nothing per kind).

The program names on the terminal what it writes differently or not at all:

- `sync` reads a score course back: controls added, removed or reordered in Purple Pen, and a course added or deleted there, reach the project. Time limit, penalty and mandatory links are not in a `.ppen`, so they stay as the project has them; a course that comes from Purple Pen gets a time limit of 45 minutes, and you set the real one with `score course set`. Points are not merged: the code carries the value.
- Team and relay courses are left out, each with its kind. A score course is written with its controls and their values as points; its time limit, penalty and mandatory links stay in the project, and a note says so.
- A symbol with no counterpart in Purple Pen is missing from the description.
- A partial flagging stays with its bend when you move bends. If the flagged bend is gone, the flagging goes with it.
- Courses at one scale that give a control different circle gaps, or courses that give one leg different gaps, stop
  the export: Purple Pen draws one version, so the message names the control or the leg. Give the courses the same
  gaps, for example with `course gap` (it shares circle gaps by default) and the same call for each course's leg.
- A changed event title does not reach an existing file.
- If Purple Pen flags a leg by itself that the project does not mark, a note says so.

The project file, the map and the `--iof-xml` target of the same call are not allowed as targets. The program reads a
base file only up to a fixed size limit; a broken or foreign file gives an error message. If the file does not fit the
map, the export writes nothing.

**Opened in Purple Pen 4.0.** An export of an earlier example (Lübeck old town) opened there without an error, and its
content looked right (checked by the author, 2026-11-10); the writer is the same. The current example,
[`rummelsburg-sprint.ppen`](../../examples/rummelsburger-bucht/rummelsburg-sprint.ppen), has not been opened in Purple
Pen yet. The file also reads back through the reader of freemapper-course, and exporting a file that was read gives the same bytes.

The AI assistant has the tool `export_ppen` for this, with `project`, `path` and `new`; the path must end in `.ppen`.
The writer lives in `freemapper-course` (freemapper-core); the decisions are in ADR 0035.

### Syncing with Purple Pen

```sh
freemapper-courseplan sync project.courseplan.toml --dry-run
freemapper-courseplan sync project.courseplan.toml
```

`sync` merges the project with its linked `.ppen` in both directions. The project must be linked first, through
`export --ppen FILE` or `import --ppen FILE`; without a link, `sync` stops and says so. Run it whenever you switch
between the two programs.

> **Warning: close the event in Purple Pen before you run `sync`, and reopen it afterwards.** Purple Pen keeps the
> event in memory. If it is still open when `sync` writes the `.ppen`, its next save drops everything `sync` added.
> The following `sync` then sees those objects as deleted in Purple Pen and deletes them from the project, without a
> conflict. When unsure, run `--dry-run` first; it writes nothing.

**The base copy.** `sync` compares three versions of every field: the file as the last sync left it, the file now and
the project now. It keeps the first one beside the project file as `X.courseplan.ppen-base` (for `event.courseplan.toml`
that is `event.courseplan.ppen-base`). Its extension is not `.ppen`, so nobody opens it in Purple Pen by mistake.
Commit it to git together with the project file. `sync` removes the `absolute-path` attribute of the map from the copy,
because it holds the path of your home folder, and the merge does not compare it. The project file gets a `[sync]`
table with the link and a hash of the base copy.

**First sync.** There is no base copy yet. `sync` says so, deletes nothing and treats every difference as a conflict.
It writes the base copy at the end. The same happens if the base copy is missing, belongs to another file or does
not match its hash; the note names the reason.

**Dry run.** `--dry-run` lists what the sync would change in each direction and which conflicts are open. It writes
nothing, not even decisions.

**What gets merged.** Each field on its own: a control's code, kind, position, each description column and the text of column F; a course's
name, controls, climb, print scale and the position of each number; the secondary title, length override, load, "hide from reports" and first control number; the bends and flagging of a leg; the circle gaps of each stop and the gaps of each leg; the shape of a
special object. A field changed on one side goes to the other. If both sides made the same change, it counts once.
If you moved control 34 in the project and someone moved 31 in Purple Pen, both moves land. A deletion is a change
too: deleted on one side and untouched on the other is deleted on both. If two people insert different controls into a
course at different places, both land.

**Conflicts.** A field that both sides changed differently is a conflict, and so is deleting an object on one side
while the other edited it. A course that Purple Pen deletes while the project has classes on it is a conflict as
well, because the classes would go with it. `sync` prints each conflict with its key and three values. Here control 34
was moved to the right in the project and to the left in Purple Pen:

```text
Sync with out.ppen.
Changes to Purple Pen: 0
Changes into the project: 0
Changed the same way on both sides: 0
control/34/position differs.
Base: -1.200, -12.400 mm
Project: -1.000, -12.400 mm
Purple Pen: -1.400, -12.400 mm
1 conflict is still open. Nothing was synced. Pick a side for all of them with --take ours or --take theirs, or for one conflict with --take KEY=ours or --take KEY=theirs.
```

While a conflict is open, `sync` writes nothing, not even the changes without conflict, and exits with 1. You settle
it with `--take`:

- `--take ours` keeps the project's value for every open conflict, `--take theirs` takes the Purple Pen file's.
  Nothing is stored; it holds for this call only.
- `--take control/34/position=theirs` decides one conflict and can be repeated. If other conflicts stay open, the
  decision is stored in the project file under `[[sync.decisions]]`, together with a fingerprint of both values. It
  holds while they stay as they are; if either changes, `sync` ignores the decision and says so. A completed sync
  clears all stored decisions.

The keys have the form `control/34/position`, `control/32/column/g`, `control/35` (the whole control),
`course/A/stops`, `course/A/number/31`, `leg/31-32` or `special/WATER1`. Run `sync --dry-run` to see the ones that are open.

**What is written.** When no conflict is open, `sync` writes in this order: the `.ppen`, the project file, the base
copy. Just before the first write it reads the `.ppen` again. If Purple Pen saved in the meantime, nothing is
written and you run `sync` again. If a crash or a full disk stops it in between, the next `sync` finishes the job:
changes that both sides already have are no conflicts, and a base copy that the project file shows as outdated is
repaired. A control stays in the `.ppen` when a course in it still visits the control, even if the project deleted it;
a note says so.

**What stays only in courseplan.** Classes, expected starters, accepted findings, print areas, team and relay
courses, the time limit, penalty and links of score courses, marked routes in special objects and forbidden routes with several points never reach Purple Pen, and
`sync` never touches them. A note names each team and relay course, for example `note: not written to Purple
Pen: left out T: team courses are not exported to Purple Pen`. The reverse also holds: what the import skips, such as
alternative controls, stays in the `.ppen` as it is. A renamed control or course in Purple Pen is carried
along into accepted findings, legs and the course lists of special objects. If Purple Pen leaves a number position
automatic or resets it to automatic, that stays automatic in the project. If one side removes a leg while the other
bends it, the removal wins and a note says so.

**Refusals.** `sync` refuses, and writes nothing, if the `.ppen` comes from a Purple Pen version it does not know,
if the linked file does not exist, or if the writer could not match an object of the file to the merged project. The
last case can occur when you swap two control codes and rename a course in one sync; do it in two steps.

The AI assistant has two tools. `sync_ppen` takes `project`, `dry_run` and `take` (`ours` or `theirs` for the whole
call) and returns `written`, `conflicts`, `changes` and `notes`. `resolve_sync_conflict` takes `project`, `key` and
`take`, stores one decision and returns what is still open; when nothing is left, `sync_ppen` finishes the job. With
`sync --json` the command prints the same fields. The decisions behind all this are in ADR 0040.

## 10. Handing on: IOF XML for OE

`export` passes the courses to scoring software that reads IOF XML 3.0:

```sh
freemapper-courseplan export rummelsburg-sprint.courseplan.toml --iof-xml course-data.xml
```

The program writes all individual and score courses of the event to the file: controls with map position, the control
order of each course, leg lengths, climb, the position of the control numbers and the assignment of courses to
classes. It replaces an existing file only once the new one is completely written. Without `--iof-xml`, `export`
does nothing and exits with code 2.

Things to know:

- The event title goes into `Event/Name`. A date that was set with `event set` is written as `Event/StartTime/Date`
  and an organizer as `Event/Organiser/Name`, in the order the schema demands. Without them the file has neither
  element.
- Team and relay courses are not written. The program names each skipped course with its kind.
- A score course is written with the value of each control in `CourseControl/Score`. The schema has no element for the time limit, the penalty per started minute or the mandatory links, so the course carries them in an `Extensions` element in the namespace `https://github.com/HenryJobst/freemapper-courseplan/ns/score/1` (`ScoreCourse` with `timeLimitMin`, `penaltyPerMin` and one `Link` per pair). The penalty is the resolved one, the default included. Programs that do not know the namespace ignore it. The rule that the faster runner wins on equal points is not part of the file; it stands on the evaluation sheet (see Score courses).
- If the target is the project file or the map, `export` stops with an error and leaves both untouched.
- If the map is georeferenced, start, controls and finish carry latitude and longitude with six decimals. Without
  georeferencing, or with a coordinate system the program does not support, the file has map positions only, and
  `export` says so. OE, OCAD and Condes have not been tested with these positions.
- Taped legs and partial flagging are missing for now. The map extent is written as 0/0 mm.
- `Length` is the length override if the course has one. The secondary title, the load and "hide from reports" are not
  part of the file.
- The time `createTime` is UTC and carries the marker `Z`. It does not affect the courses.
- The example [`course-data.xml`](../../examples/rummelsburger-bucht/course-data.xml) validates against the IOF schema,
  and a test reads the export back through the IOF reader of freemapper-course (freemapper-print's). An import into
  OE, Purple Pen or Condes has not been tested, because nobody on the project has OE. If you import the file there,
  please report what arrives.
- Purple Pen, OCAD and Condes write the y axis upward, against the standard. This export follows the schema (y
  downward). If a program shows the controls mirrored, tell us which one.

The AI assistant has the tool `export_iof_xml` for this, with `project` and `path`; the path must end in `.xml`.
The decisions behind it are in ADR 0033.

### Printing with freemapper-print

courseplan hands the printing to [freemapper-print](https://github.com/HenryJobst/freemapper-print), version 0.15.0 or
newer, which you install next to it (it stays optional). One command does what you would otherwise do by hand:

```sh
freemapper-courseplan print rummelsburg-sprint.courseplan.toml
```

courseplan writes the courses as a Purple Pen file to `rummelsburg-sprint.print/event.ppen`, lets freemapper-print make
its project file `freemapper-print.toml` there (only the first time) and then lets it write the PDFs to
`rummelsburg-sprint.print/out/`, one per course, named after the course. The text of freemapper-print comes through
unchanged, then courseplan lists the PDFs of this run. The exit code is 0 when freemapper-print exits with 0, also when
it left notes, and 1 otherwise.

- `--course NAME` prints one course. `--open` opens the folder with the PDFs.
- The layout (sheet size A6 to A2, print scale, passe-partout, description box) lives in `freemapper-print.toml`. It is
  yours and freemapper-print's: courseplan never overwrites it, and a second run keeps your changes. Edit it by hand,
  with `freemapper-print edit` or with the button "Edit layout" in the editor.
- When the file has no layout for a print scale of your courses, courseplan warns. `--reset-layout --yes` moves the file
  to `freemapper-print.toml.old` and lets freemapper-print make a new one.
- `check` also reports a course whose print scale the layout file has no sheet for (group "print", the field `print` in `--json` and in the MCP tool), once `print` has made the file. It is a note, not a finding: it changes no count and no exit code (ADR 0123).
- `print` also warns when your freemapper-print is older than a feature your courses use needs: first control number from 0.19.0, score points and partly flagged legs from 0.20.0. Update freemapper-print; courseplan never installs it (ADR 0124).
- `print` warns when a start, finish or control lies outside the map, for example after the map was trimmed, and names the codes; the PDFs are made anyway. Team and relay courses are not printed; the output names them. A score course goes to freemapper-print as it is; the value of a control appears on the sheet only in a freemapper-print version that draws it. freemapper-print skips courses with forks or
  loops, which courseplan does not build.
- Print at 100 percent with "fit to page" off, or the scale is wrong.
- A first control number other than 1 needs freemapper-print 0.19.0 or newer to number the controls on the map.
  The control description box counts from 1 in every freemapper-print version so far, 0.19.0 included, so map and
  box differ. Check the sheet before you print the run.
- freemapper-print draws a partial flagging from version 0.20.0; an older one leaves it out.

courseplan looks for freemapper-print in this order: `--print-bin FILE`, the environment variable `FREEMAPPER_PRINT`,
`print_path` in the table `[print]` of `settings.toml` (key `path`), the folder of the courseplan program, the `PATH`.
It never looks in the folder of the map or of the project, and a path you name must be absolute. Without a usable
freemapper-print the command says where to get it and exits with 1.

The Purple Pen file makes freemapper-print draw one layout per print scale and a box for the control descriptions in the
corner of the map. That is why the command uses it and not IOF XML, which would give one layout at the map scale without a
box and without marked legs.

In the editor the buttons "Print" and "Edit layout" do the same (key Shift+P prints). "Print" works on the selected
course, or on all courses when none is selected; the dialog shows the PDFs and the text of freemapper-print as plain
text. "Edit layout" starts the layout editor of freemapper-print and opens it in a new tab; it ends when you close the
courseplan editor. Both buttons stay off, with the reason as their tooltip, while freemapper-print is missing or too old.
They are off while the print preview is on. The preview is courseplan's own drawing and does not know the print layout;
the PDFs follow `freemapper-print.toml`.

The command has been run against freemapper-print 0.15.0 with the example `rummelsburg-sprint`: one PDF at 1:4000, a second run kept the edited layout file, and `--reset-layout --yes` moved it to `.old`. The AI assistant has the tool `print_courses` (`project`, optional `course`, `open`, `reset_layout` with `yes`). It has no `--print-bin`: it uses the freemapper-print you have set up, so it cannot be made to run another program. The decisions are in ADR 0104.
