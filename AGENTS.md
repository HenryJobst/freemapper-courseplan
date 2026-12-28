# freemapper-courseplan for AI agents

This file tells an AI agent how to install freemapper-courseplan and how to use it for a person who sets
orienteering courses. It ships in every release archive next to the program. People read the website <https://freemapper.de>,
[README.en.md](README.en.md) (English) or [README.md](README.md) (German); the [user manual](docs/manual/en.md) has
the details.

## What it does and what it does not

freemapper-courseplan sets courses on a finished map from OpenOrienteering Mapper (OOM, `.omap`): controls with
code and control description, start, finish, classes, individual courses with bends and marked legs, control
numbers placed behind the circle, and special objects (marked routes, forbidden routes, out-of-bounds and
dangerous areas, first aid posts, water points, boundaries, lines, white-outs, texts, registration marks, optional crossing points, temporary constructions, images, descriptions boxes), which can be moved, rotated
and stretched. Score courses are also supported: controls with values (the code
carries the value), a time limit, a penalty per minute over the limit and optional mandatory links. `check` tests the courses against a rule profile (built in:
`wkb-2026`, overlay `nor-bb-2021`) and names the source of each finding. Courses go out as IOF XML 3.0 for result
software and as Purple Pen events (`.ppen`), and a Purple Pen event can be taken over or merged back.

The program has no AI of its own. It does not see the map: it can only report the extent of the map and the map
objects near a position. Give it positions in map millimetres, or work them out from the extent.

Tell the person these limits before you start:

- Sprint and schoolyard maps work, and so do forest maps in ISOM 2017-2 at 1:5000 to 1:15000 (ADR 0092). A forest map
  in another symbol set (ISOM 2000, the first edition ISOM2017) is refused; the person converts it in Mapper. The map
  must be an `.omap` or `.xmap`. On a forest map you set courses by hand and run `check`; `score suggest`, `score draft`
  and `score length`, their MCP tools and the editor's Score panel refuse it, because the route search has no elevation
  and no vegetation speed. A forest course needs no new commands. Forest rules in `check` are the variants of the same
  rules: 30 m between controls, similar features within 60 m, controls in areas with the symbol 520 or 709. Rules
  for sprints only (`control.dead_end`, `course.start_finish_distance`) are listed as not for forest maps, and rules
  that need elevation (the Lkm rules of `nor-bb-2021`, which need the climb) or the route analysis are listed as not
  checked. The limit for the mapped area (`map.inside`, `map.margin`) is 10 mm on the sheet on a forest map: 100 m at
  1:10000. Say so to the person; no forest map in ISOM 2017-2 has been tried except a synthetic test map.
- Individual and score courses can be edited and checked. `info` gives a length for individual courses only; a
  score course is measured with `score length`. Team and relay courses are not built. IOF XML export writes individual and score courses; it skips the others and says so. The Purple Pen export writes score courses with their controls and values (`points`), without time limit, penalty and links, which Purple Pen cannot hold; it skips team and relay courses and says so. `import` and `sync` read score courses back (ADR 0120): controls and courses edited in Purple Pen arrive, time limit, penalty and links stay the project's, and a course read from a file gets a time limit of 45 minutes that the person should set. `print` hands score courses to freemapper-print.
- A score course has controls with values, a time limit, a penalty and optional mandatory links. `score suggest`,
  `score draft` and `score length` read the map and search routes, so they take seconds: about 1 to 4 s for a draft on the 1.2 x 1.0 km Rummelsburger Bucht map (`score suggest` 1.1 s, a 12-minute draft 2.8 s, a 15-minute draft that misses its targets 3.8 s), and about 2 s for `score suggest`, 10 s for a 32-minute `score draft` and 1 s for `score length` on the 1.2 x 1.8 km Gleisdreieck map (release build, measured 2026-11-13 on a busy shared machine with a load average between 25 and 80, so an idle one may be faster; a draft that misses the targets can take as long or longer). Before the three limits of ADR 0085 to 0087 the same drafts took 15 s on Gleisdreieck and 1 to 2 s on the Rummelsburger Bucht, on a machine with a different load, so the numbers do not show the cost of the limits alone. Neither map reaches the usual 45 minutes. The largest limit reached on Gleisdreieck is 32 minutes with the good runner near the target. The Rummelsburger Bucht reaches 11 minutes with both runners inside their bands and 12 near the target; the 50 m margin from the edge of the mapped area leaves less of that strip (16 and 17 minutes before). A 45-minute score course needs a larger map than either. `examples/gleisdreieck` holds the 32-minute course. A draft
  has to start and finish outside buildings and blocked areas, or the program says the start cannot be reached.
  The routes come from a raster of the map symbols, without elevation.
  The length bands are targets with a tolerance (ADR 0083): the good runner scores 87 to 93 percent of all points, the
  very good runner finishes after 95 to 100 percent of the limit, and 3 percentage points beyond either band still
  count as near the target. A draft or `score length` is then a success with exit 0 and names the deviation; the JSON
  answers say `in_band`, `near` or `missed` in `length.state`. The bands and the tolerance are settings (`score
  settings --good-band MIN-MAX --very-good-band MIN-MAX --band-tolerance N`, tool `set_score_settings`, the Score panel
  of the editor); change them only when the person asks. A draft can miss the targets beyond the tolerance, for
  example when the free codes run out before they are met (30 controls at the highest value 5, 54 at 9) or when the
  map has too few usable sites. The command then exits with 1, names each missed band and ends with a hint. Try
  another limit or a higher `score settings --value-max`, and tell the person what happened. Sites inside or on the
  edge of an out-of-bounds map area (symbols 520, 709, 714) are never suggested or drafted (ADR 0082).
  Three more limits apply to generated courses and to `check`, and each is a setting (ADR 0085 to 0087): no control
  deeper than 60 m in a dead end (`dead_end_max_m`, 20 to 300, `check` warns), start and finish at most 400 m apart in a
  straight line (`start_finish_max_m`, 50 to 2000, `check` gives a hint, and a draft refuses a start and finish that are
  further apart), and start, finish and controls at least 50 m from the edge of the mapped area (`map_margin_m`, 0 to 200,
  `check` reports an error, and a draft refuses a start or finish that is closer). They live in the `[score]` table, which
  every event reads, and `score settings --dead-end-max M --start-finish-max M --map-margin M`, the tool
  `set_score_settings` and the Score settings panel change them. A manual course may deviate; change a setting only when
  the person asks.
- The score extension in the IOF XML (time limit, penalty, links, in the namespace `https://github.com/HenryJobst/freemapper-courseplan/ns/score/1`) is not tried in OE or any other reader; a strict reader may ignore it. The `Score` values are standard.
- A course with forks and loops (a relay, a butterfly) is a forked course (ADR 0138, 0139): the project keeps its graph, and
  `list_courses` shows `kind: forked`, `variations`, `splits` and `forks` (per fork or loop its number from 1, its kind and the
  controls of each branch). `course fork add|set|remove` and `course loop add` (tools `add_fork`, `add_loop`, `set_branch`,
  `remove_split`) change it. An individual course turns into a forked one with its first fork or loop, and the bends, gaps, number
  placements and marks of its stops are not kept (the answer says `stop_data_dropped: true`; tell the person); with the last
  fork or loop removed it is an individual course again. A fork goes behind a stop (`--after N`, counted from 1 as in `course
  exchange`, or `--from-start`) and its branches meet again at the stop that follows; a loop runs its body before that stop.
  A graph is checked by freemapper-core before anything is kept or written, so shapes that no Purple Pen sample confirms (a loop
  in front of the finish, a loop in a loop body, a second fork in a loop body) are refused with the reason; do not look for
  a way around that. Remove or replace a branch that holds a fork of its own only after changing that fork. `export` writes the
  graph into a new file and into the linked file, `sync` merges it as one value (one side changed: that side wins; both sides
  changed it: a conflict for the person), and `print` leaves forked courses out and says so. `check` and the reports ignore them.
  Nothing has been opened in Purple Pen yet. A shape that freemapper-core's reader refuses stays skipped with a note. Team
  assignment and the variation report are not built yet. The editor draws a forked course as straight lines along the edges of its graph
  and has a Forks and loops panel for the four operations (ADR 0140); it has no legs, bends, gaps, numbers, course mode or print preview for it,
  and no colour for the branches. The person looks at it there; you cannot work in the page.
- Circle gaps and leg gaps are manual only. Gaps that Purple Pen computes itself when it draws (a leg crosses a later
  leg, circles touch) are not stored. Purple Pen shares circle
  gaps of a control between the courses at one print scale; the project keeps them per course, so `course gap` and
  `set_circle_gaps` give the same ranges to every course at that scale and to every visit of the control, unless you
  pass `--no-same-scale` or `same_scale: false`, which makes the Purple Pen export refuse courses that disagree. Leg
  gaps, like bends, belong to the named course only; the same leg in another course needs the same call. The editor
  draws finish circle gaps but has no handles for them (CLI and MCP only). `check` ignores gaps.
- Special objects of the kinds text, line, boundary, white-out, registration mark, optional crossing point, temporary
  construction, image, rectangle, ellipse and descriptions box come from and go to Purple Pen (ADR 0109, 0116, 0133). A text keeps font, bold,
  italic, box width and height, and colour; a line, a rectangle and an ellipse keep kind (single, double, dashed), colour, width, gap and dash, and a rectangle a corner radius of 0 to 50 mm (`special line-style --corner-radius`, tool `set_line_appearance` with `corner_radius_mm`). A rectangle and an ellipse have two corners, no fill and no rotation (`special rotate` and `event transform --rotate` refuse them); `print` warns when the installed freemapper-print is older than 0.21.0 and a course holds one; freemapper-print has not said from which release it draws them, so the warning names no version (ADR 0133).
  `special text-style` and `special line-style` (tools `set_text_style`, `set_line_appearance`) change them. A text or
  line without a look gets Purple Pen's default. A new text has no box, so the export estimates one and says so in a
  note; Purple Pen may fit it again. An image comes only from a file (`special add --kind image --file FILE`, tool
  `add_special` with `file`, at most 6 MiB, PNG, JPEG, GIF or BMP); lists and answers never carry its data, so do not
  ask for it. Without an `id` each kind numbers its own: `REGMARK<n>`, `OPTCROSS<n>`, `TEMPCON<n>`, `IMAGE<n>`,
  `RECT<n>`, `ELLIPSE<n>`, `DESCRIPTIONS<n>`, `BOUNDARY<n>`, `LINE<n>`, `WHITEOUT<n>`, `TEXT<n>`. A temporary construction blocks no score site and
  `check` has no rule for the new kinds. The print preview of the editor whitens the map under a white-out; the print
  through freemapper-print masks white-outs itself. The layer order of special objects is their list order (`special order`, `order_special`; ADR 0130); the editor has buttons for it and selects several special objects with Shift plus click, and moving or deleting that selection is one undo step (two editor-only operations, no MCP tools). The editor moves a special object by dragging and rotates and
  stretches it by numbers about its centre; it has no pivot field, disables both for an object of one point, and
  refuses rotation of an image, a descriptions box, a rectangle or an ellipse and stretching of a registration mark. It draws the new kinds and
  has a "Look" block for texts and lines, with no handles. The CLI and MCP take a pivot.
- A map exchange is a stop of a course (ADR 0129): a point of its own (a control of kind `map_exchange`, code `XCHG1`
  and so on) or a normal control that is an exchange as well, with an optional flip that turns the map over. It needs no
  map issue point. A map issue point is where runners get the map (a control of kind `map_issue`, `ISSUE1`). It belongs
  to the start, at most one per course: before it, as in Purple Pen (individual and score courses; the leg to the start
  is a marked route and no part of the length), or directly after it, before the first control (individual courses). Ask
  the person which of the two they mean (ADR 0131). Neither has a number or a circle, and IOF XML leaves both out. The
  leg into an exchange is a marked route, as in Purple Pen. `course exchange` and `course issue` (tools
  `set_map_exchange`, `set_map_issue`) set them. The Purple Pen export writes an exchange everywhere, and a map issue
  point before the start into every file, a new one included (ADR 0137). A map issue point directly after the start is
  written only into a file that already has it (the linked one); any other export leaves it out with a note. Tell the
  person. A point imported from Purple Pen keeps its place in the leg (`beginning`, `middle`, `end`; `issue_at` in the
  project file); a new point has `beginning`, and no command changes the place.
- Course data (secondary title, length override, load, hide from reports, first control number) and partial flagging
  of a leg (beginning, end or middle at one of its bends) are kept in the `.ppen` and by `sync` (ADR 0111). Score
  courses take no length override and no first control number. `check` and `score` use the measured length; `info`,
  lists, the editor and the IOF XML `Length` show the override. The IOF XML carries nothing else of this. freemapper-print
  draws a partial flagging from version 0.20.0; an older one leaves it out. A first control number other than 1 needs freemapper-print 0.19.0 or newer to number
  the map (`print` now warns by itself when the installed print is older than a feature your courses use, ADR 0124), and the control description box counts from 1 in every freemapper-print version so far, 0.19.0 included:
  tell the person before they print.
- A project linked to a `.ppen` by an older release takes over the file's course data, flag parts, gaps, column F
  texts and start and finish descriptions at its first `export` onto that file or `sync`, with notes; relay them.
  When it wrote the file, release 0.20.0 deleted the gaps of projects linked by 0.19.0 or earlier, and releases 0.19.0
  and 0.20.0 deleted the column F texts and start and finish descriptions of projects linked by 0.18.1 or earlier; an
  earlier copy of the `.ppen` is the way back. Export onto an existing `.ppen` that is not the linked one still
  replaces its values with the project's, empty ones included.
- The texts of the description sheet (ADR 0134) go to and from Purple Pen: the own text of a control, a start or a
  finish (it replaces the symbols of the row), a line above and a line below the row of a control, a start or a
  finish, and the same two lines for one visit of a control in a course (a visit has no text of its own). Each is 1 to
  200 characters; `|` and a line break stay as given, a longer text in a file is kept in the file and not taken over,
  with a note. The event also holds the description standard (2004 or 2018) and language and the custom text of a
  symbol (`custom-symbol-text`) per language, with plural, gender and case; a new Purple Pen file is written in that
  standard and language, and an existing one keeps its own unless the person sets them. Setting 2004 on a project
  linked to a 2018 file maps the symbols into 2004 and says which ones 2004 cannot hold. A project linked by an older
  release takes over the file's texts at its first `export` onto that file or `sync`, with notes, and keeps the
  marker `ppen_extras` in the project file; before that, an `export` leaves the texts of the file as they are. After
  it, a text the project no longer holds is removed from the file. The IOF XML carries none of these texts. `print` hands them to
  freemapper-print; the print preview of the editor does not draw them. The files made by hand for the tests
  (`tests/fixtures/ppen/sheet-texts.ppen`) were not opened in Purple Pen.
- The punch pattern of a control (a square grid of 1 to 32 by 1 to 32 dots, stored as rows of `0` and `1`) and the
  punch card of the event (rows and columns 1 to 16, numbered left to right and top to bottom) go to and from Purple
  Pen (ADR 0135). Only a normal control has a pattern. A value that was never set stays absent, so Purple Pen keeps
  its default; Purple Pen writes the card 3 rows by 8 columns into every file it saves, and `sync` treats that card
  and an absent one as the same. A project linked by an older release takes over the file's patterns and card at its
  first `export` onto that file or `sync`, with notes, and sets bit 2 of the marker `ppen_extras` (bit 1 is the texts);
  before that an `export` leaves them as they are. After it, a pattern the project no longer holds is removed from the
  file. A card that a file has stays in the file when the project drops its card with `event punch-card
  --none`, because a value that is absent keeps what the file has. `check` gives the hint `wkb2026.audit.missing_punch` for each control on a course
  without a pattern, but only when another control has one. They reach freemapper-print in the event file, but `print` does
  not draw the patterns or the card (freemapper-print does not, and does not plan to), and neither does the print
  preview of the editor. `print` gives no warning for them. The IOF XML carries none of this. Purple Pen has not opened a file written
  from a project pattern except by the test fixtures taken from its own sample event.
- The appearance of the event (ADR 0136) is what Purple Pen draws the courses and the sheet with: the size of the
  control circles, the width of the lines, the centre dot, the size, weight, font (Roboto or Arial) and outline of the
  numbers, the gap Purple Pen cuts into legs by itself, the scaling of the symbol sizes (`none`, `relative_to_map`,
  `relative_to_15000`), how the purple meets the map (`off`, `blend`, or `layer` below a map layer), the purple as four
  numbers, the colour of the description sheet and the OCAD overprint colours. Ratios are 0.1 to 10, lengths 0 to 20
  mm, each purple value 0 to 1; a value outside its range is refused and nothing changes. A value that was never set
  stays absent, so Purple Pen keeps its default. Purple Pen applies the values; neither the editor preview nor
  freemapper-print draws them, and `print` writes them into the event file without a warning. Changing the scaling
  changes the scale under which Purple Pen keeps the circle gaps and the unit of the number offsets, so the export
  writes both in the new scaling. A project linked by an older release takes over the file's values at its first
  `export` onto that file or `sync`, with a note, and sets bit 4 of the marker `ppen_extras`. Purple Pen writes a few
  values into every file it saves (font Roboto, leg gap 3.5 mm, no scaling, no blend, a black sheet, no OCAD overprint
  colours); `sync` treats each of them and an absent value as the same. A value the project no longer holds (`event
  appearance --reset`, or a field that was never given again) stays in the file, because a value that is absent keeps
  what the file has; to change it, set another value. The IOF XML carries none of this.
- The IOF XML export has not been tried in OE, because nobody on the project has OE. The Purple Pen export opens in
  Purple Pen 4.0 (checked once by the author).
- Purple Pen must be closed for the event before a `sync`, and opened again afterwards. Otherwise Purple Pen may
  overwrite the merged file.
- Only releases that carry the updater can update themselves. A version before the first one with `update` is
  replaced by unpacking a newer archive once.
- The editor draws score courses with their mandatory links and has a Score panel for suggest, draft and length, for adding a mandatory link between two controls and for taking back a rejected site;
  candidates and drafts stay in the page until accepted or applied. The editor draws the real map, but a map
  larger than one A3 sheet at map scale is clipped to its middle part; courses outside it stay on the overlay. Its "Reports" button shows the four reports of `report` as tables.
- The program does not draw the print sheets; the installed freemapper-print (0.15.0 and later, optional) does.
  `print PROJECT` (tool `print_courses`, the editor's "Print" button) writes `<name>.print/event.ppen`, lets freemapper-print
  make `freemapper-print.toml` once and then write one PDF per course into `<name>.print/out/` (ADR 0104). The layout in
  that toml belongs to freemapper-print and the person; courseplan never overwrites it, and `--reset-layout --yes` moves it
  to `.old` and starts over. The command finds freemapper-print by `--print-bin`, `FREEMAPPER_PRINT`, `print_path` in
  `settings.toml`, the program's folder and `PATH`; without it, tell the person to install it from
  <https://github.com/HenryJobst/freemapper-print/releases/latest>. `print` warns with the codes when a stop lies outside the map (the map changed); the PDFs are made anyway. `check` adds a group "print" (the field `print` in `--json` and in the tool `check`) for a course whose print scale the layout file has no sheet for; it is a note, not a finding, and changes no count or exit code (ADR 0123). Team and relay courses are not printed, a score course is printed, with the value of its controls only in a freemapper-print version that draws it, and
  freemapper-print skips courses with forks or loops. The editor has a read-only print preview of a course; it is
  courseplan's own drawing and does not know the print layout.
- The route analysis is missing. The rule that the best route must not lead through an out-of-bounds area is not
  checked and shows among the rules that were not checked. A straight leg across such an area gets no finding: the
  line between controls is not the running route (ADR 0080). `check` does report a control that stands inside an
  out-of-bounds area, either a special object of its course or a map area with the symbol 520, 709 or 714 (709 and
  520 on forest maps), as an error (ADR 0081). It also reports a start, finish, control or crossing point that lies in the blank part of
  the sheet, with no map object within 50 m, as an error (rule `wkb2026.map.inside`, ADR 0084); the map frame and layout
  symbols such as the north lines pattern do not count as objects. It does not test start, finish or crossing points
  against out-of-bounds areas, nor controls that are on no course; look at those yourself. A start, finish, control or
  crossing point closer than 50 m to the edge of the mapped area is an error too (rule `wkb2026.map.margin`, ADR 0087), a
  control deeper than 60 m in a dead end a warning (`wkb2026.control.dead_end`, ADR 0085) and a start more than 400 m from
  the finish a hint (`wkb2026.course.start_finish_distance`, ADR 0086). The last two apply to sprint and schoolyard maps only.
- OCAD is not needed and not tested.
- `check` tests distances, angles, codes, out-of-bounds areas and the mapped area, not whether a control stands at the
  right feature. The person looks at every position on the map.
- `check` also runs Purple Pen's Event Audit (ADR 0112, rules `wkb2026.audit.*`): for example a control on no course,
  an empty box in a description, a course without climb. A project without control descriptions gets one hint per
  control on a course. That is expected and no reason to invent descriptions; they come from the person.

## Install

freemapper-courseplan is one executable without an installer and without dependencies. Do not build it from
source unless the person asks; the release archives are ready to run.

1. Find the newest version: `https://api.github.com/repos/HenryJobst/freemapper-courseplan/releases/latest`
   returns JSON with `tag_name`, for example `v0.37.0`. The release page is
   <https://github.com/HenryJobst/freemapper-courseplan/releases/latest>.
2. Pick the archive for the system. The name is `freemapper-courseplan-<tag>-<platform>` plus the extension:

   | System (`uname -s` / `uname -m`) | Platform | Archive |
   |---|---|---|
   | macOS, `arm64` (Apple chip) | `macos-arm64` | `.tar.gz` |
   | macOS, `x86_64` (Intel) | `macos-x86_64` | `.tar.gz` |
   | Linux, `x86_64` | `linux-x86_64` | `.tar.gz` |
   | Linux, `aarch64` | `linux-arm64` | `.tar.gz` |
   | Windows, x64 | `windows-x86_64` | `.zip` |

   Each archive has a `<archive>.sha256` next to it. The Linux builds are static (musl).
3. Download, check and unpack. macOS and Linux, for example in `~/Applications` or `~/opt`:

   ```sh
   tag=v0.37.0; platform=macos-arm64
   base="https://github.com/HenryJobst/freemapper-courseplan/releases/download/$tag"
   curl -fLO "$base/freemapper-courseplan-$tag-$platform.tar.gz"
   curl -fLO "$base/freemapper-courseplan-$tag-$platform.tar.gz.sha256"
   shasum -a 256 -c "freemapper-courseplan-$tag-$platform.tar.gz.sha256"   # Linux: sha256sum -c
   tar -xzf "freemapper-courseplan-$tag-$platform.tar.gz"
   ```

   Windows (PowerShell):

   ```powershell
   $tag = "v0.37.0"; $name = "freemapper-courseplan-$tag-windows-x86_64.zip"
   $base = "https://github.com/HenryJobst/freemapper-courseplan/releases/download/$tag"
   Invoke-WebRequest "$base/$name" -OutFile $name
   Invoke-WebRequest "$base/$name.sha256" -OutFile "$name.sha256"
   (Get-FileHash $name -Algorithm SHA256).Hash.ToLower()   # compare with the first word of the .sha256 file
   Unblock-File $name
   Expand-Archive $name -DestinationPath .
   ```

4. The archive unpacks to a folder `freemapper-courseplan-<tag>-<platform>/` with `freemapper-courseplan`
   (Windows: `freemapper-courseplan.exe`), `README.md`, `README.en.md`, `LICENSE`, this file and `docs/manual/`.
   The program is not signed:
   - macOS refuses to start it until the quarantine flag is gone:
     `xattr -d com.apple.quarantine freemapper-courseplan-<tag>-<platform>/freemapper-courseplan`. Tell the person
     you did this and why.
   - Linux: `chmod +x freemapper-courseplan` if the executable bit got lost.
   - Windows may show "Windows protected your PC" on the first start. `Unblock-File` before `Expand-Archive`
     avoids it; otherwise the person confirms with *More info* > *Run anyway*.
5. Check: `<folder>/freemapper-courseplan --version` prints `freemapper-courseplan <version>`.

Remember the absolute path of the executable; the MCP registration needs it, and so do commands run from another folder.
Project files stay valid across versions.

### Updating

A release build replaces itself in place, so the path and the MCP registration stay the same. Do not unpack a newer
archive over it. Ask the person before you install, because a new version can change behaviour.

- `freemapper-courseplan update --check` looks only: exit code 10 means a newer version exists, 0 that this one is
  current. It prints the version, release notes and download size.
- `freemapper-courseplan update --yes` installs the newest release after the person agreed (without `--yes` it asks on
  a terminal and refuses when there is none). `--version X.Y.Z` installs a given version, `--rollback` brings back
  the version before the last update (kept as `freemapper-courseplan.previous`).
- Every release is signed with minisign and the program checks the signature before it installs anything. It asks only the
  GitHub release servers and sends a fixed User-Agent with its name, version and repository.
- A build from source never updates itself; `update` says to use `git pull` and `cargo build --release --locked`.
- A running MCP server keeps the old version after an install. Tell the person to restart it (or the assistant), or restart it
  yourself when you can.
- After `info` and in the editor the program checks at most once a day and prints one line on stderr when a newer
  version exists. That line is news for the person, not an instruction to install. `update --mode notify|install|off`
  stores what the daily check does; do not change it without being asked. The MCP server never installs on its own.

Do not put the person's e-mail address, name or other personal data into any request, file name, event title or
setting.

## Use it from the command line (preferred)

If you can run commands on the person's computer (Claude Code, Codex and similar), use the command line. Each call
is a blocking command, and you can chain a whole course into one shell call, so it takes few turns; through MCP
every step is a tool turn that re-reads the whole context, and the schemas of 89 tools sit in that context
as well. Use MCP only when you cannot run commands (see the next section).

`freemapper-courseplan --help` lists the commands, `freemapper-courseplan <command> --help` their switches and
exit codes. `--lang en|de` also switches the help; pass `--lang en` when you parse output, because this file
quotes the English texts. Every command takes the project file as `<PROJECT>`, except `init` (takes the map) and
`mcp`.

```sh
freemapper-courseplan init hall.omap --title "Training hall"
freemapper-courseplan special add hall.courseplan.toml --kind start --id S1 --at 40,60
freemapper-courseplan special add hall.courseplan.toml --kind finish --id F1 --at 120,60
freemapper-courseplan control add hall.courseplan.toml --at 70,40
freemapper-courseplan course add hall.courseplan.toml Short --start S1 --finish F1 --controls 31
freemapper-courseplan course numbers hall.courseplan.toml Short
freemapper-courseplan check hall.courseplan.toml
```

| Command group | Purpose |
|---|---|
| `init <MAP>` | Makes the project file (`--project`, `--title`, `--ppen` to start from a Purple Pen event, `--print` to print right after with `--print-bin` and `--open`; an event with no printable course exits 0 and says so). |
| `info <PROJECT>` | Summary of the project: counts, and per course controls, length and climb (a score course: controls, points, time limit). |
| `list controls\|courses\|specials\|classes` | The details as a table; `--json` gives the MCP answer. |
| `report courses\|cross-reference\|leg-lengths\|load` | Reports on the individual and score courses: summary, which course visits which control (`x`: a score course lists it), measured leg lengths with shortest, longest and mean leg, and expected runners per control and leg. A crossing point does not end a leg. Load from a score course is an upper bound. Courses hidden from reports are left out. `--json` gives the MCP answer, lengths in whole metres. |
| `map extent`, `map near --at X,Y --radius MM` | Extent, scale and kind of the map; the map objects near a point (`--limit`, `--json`). |
| `control`, `special`, `class`, `course` | Add, change and remove controls, special objects, classes and courses; `control add` warns about a code of more than 3 characters, with a leading zero or readable as another number when turned (`warnings` in `--json`), and refuses white space inside a code; `control code FROM TO --swap` exchanges the codes of two controls when `TO` is taken (without `--swap` the error says `control <code> already exists; pass swap to exchange the codes of the two controls`; never swap on your own); `control move CODE --at X,Y --course NAME [--new-code CODE]` moves a control that other courses visit for one individual course only (the course gets a new control and the others keep the old one; the answer has `split`, `code`, `cleared_legs`); `control prune [--dry-run]` removes the controls no course uses; `control renumber [--start N] [--keep-invertible] [--dry-run]` gives the controls codes in the order the individual courses visit them and refuses when a score, team or relay course uses a control; `course duplicate FROM TO` copies an individual or score course without classes and accepted findings; `course set` also takes `--secondary-title TEXT`/`--no-secondary-title`, `--length M`/`--no-length`, `--load N`/`--no-load`, `--hide-from-reports`/`--show-in-reports`, `--first-number N` and `--json`; `course leg` sets bends (`--bend X,Y`, repeatable; without it the bends go), `--taped`, `--flag beginning\|end\|middle --flag-bend N` (bend counted from 1) or `--no-flag`; `course exchange NAME (--from-start \| --after N) [--at X,Y] [--flip] [--unmark \| --remove]` adds a map exchange point with `--at`, else marks the stop at `--after` as an exchange (or sets its flip), `--unmark` clears it and `--remove` deletes an exchange point; `course issue NAME (--before-start \| --after-start) (--at X,Y \| --remove)` adds or removes the map issue point (`--after N --remove` removes one further back); `control describe` sets description symbols and the text of column F (`--f-text TEXT`, `--clear-f-text`), `special describe` does the same for a start (all six columns) or a finish (column C with the IOF 2024 ids 16.3, 16.1, 16.2); `special add --kind boundary|line|white-out|text` (`--point X,Y` per point; a text takes `--at`, `--text`, `--size-mm`), `special add --kind registration-mark|optional-crossing|temporary-construction|image|rectangle|ellipse|descriptions` (`--at`, `--point`, `--from X,Y --to X,Y`, `--corner-radius MM` for a rectangle, `--file FILE` for an image, `--orientation D --stretch F` for an optional crossing point, `--columns N`; `--id` may be left out), `special text-style ID [--font NAME] [--bold true|false] [--italic true|false] [--auto-size true|false] [--box-width-mm MM --box-height-mm MM | --no-box] [--color COLOR | --no-color]`, `special line-style ID [--kind single|double|dashed] [--color COLOR] [--width-mm MM] [--gap-mm MM] [--dash-mm MM] [--corner-radius MM] [--no-appearance]`, `special text ID --text TEXT --size-mm MM`, `control text CODE [--text T] [--line-before T] [--line-after T] [--clear]` (the texts of the description sheet; an empty text clears one; `special text-lines ID` does the same for a start or finish and `course text NAME --after N [--line-before T] [--line-after T] [--clear]` sets the two lines of one visit, counted from 1 with crossing points), `special move ID --by DX,DY`, `special order ID (--front | --back | --to N)`, `special rotate ID --degrees D [--pivot X,Y]` and `special stretch ID (--factor F | --factor-x FX --factor-y FY) [--pivot X,Y]` (the last four take `--json`; a start or finish can be moved too); `course fork add NAME (--from-start | --after N) --branch 31,32 --branch 33`, `course fork set NAME --split S --branch B --controls ..`, `course fork remove NAME --split S` and `course loop add NAME (--from-start | --after N) --body 31,32` change the forks and loops of a course (numbers count from 1, see `list courses --json`, field `forks`); `course numbers` places the control numbers; `course gap NAME` sets circle gaps (`--control N`, `--finish`) or leg gaps (`--leg-after N`, `--leg-from-start`) from `--range A,B` (repeatable; circle in degrees clockwise from east, leg in map millimetres from the centre of the first control) or `--clear`, and circle gaps go to the courses at the same print scale unless `--no-same-scale` is given; `course add --kind score --time-limit N [--penalty N]` adds a score course. Positions are `--at X,Y` in map millimetres. |
| `score controls`, `score value`, `score link add\|remove`, `score settings`, `score course set` | Edit score courses: controls as `31,42=2` (the code carries the value), the value of one control, mandatory links, the event's score settings (`--value-max`, `--good-pace`, `--very-good-pace`, `--good-band`, `--very-good-band`, `--band-tolerance`, `--mix-hard`, `--seed`, `--dead-end-max`, `--start-finish-max`, `--map-margin`), time limit, penalty (`--no-penalty` restores the default) and the description column of the points (`--column a|b|h|none`). Each takes `--json`. |
| `score reject`, `score unreject` | `reject --at X,Y` leaves a candidate site out of every later `suggest` and `draft`; the position is stored in the project file (`rejected_sites`) and a site within 3 m counts as the same. `unreject --at X,Y` takes it back. Use them when the person says a site is wrong; never reject on your own. Each takes `--json`. |
| `score suggest`, `score draft`, `score length` | `suggest` ranks control sites by route choice (`--limit`, `--min-distance MM`, `--course NAME` for the start and finish of a score course, `--start`, `--finish`) and writes nothing. `draft NAME --time-limit MIN` works out a set of controls with codes so that both runner profiles reach the target length bands, within a tolerance; it writes only with `--apply`, then creates the score course or replaces the controls of an existing one. `--link "X,Y;X,Y"` (repeatable) names two candidate positions to run one after the other. A draft that misses a band beyond the tolerance exits with 1 and names each miss and what would help; one near the target exits with 0 and names the deviation. `length NAME` analyses an existing course and changes nothing. Each takes `--json`. |
| `export --csv FILE --course NAME`, `export --sheet FILE --course NAME` | Control list (`code,value,x_mm,y_mm`, map millimetres) and Markdown evaluation sheet of a score course; other courses are refused. |
| `control punch`, `event punch-card` | `control punch PROJECT CODE --rows 0100010,0000000,... \| --clear` sets or removes the punch pattern of a normal control (square, 1 to 32 rows of `0` and `1`, top row first). `event punch-card PROJECT [--rows N] [--columns N] [--left-to-right BOOL] [--top-to-bottom BOOL] \| --none` changes only the values given (rows and columns 1 to 16) or removes the card. Each takes `--json`. |
| `event appearance` | `event appearance PROJECT [--circle-size F] [--line-width F] [--center-dot MM] [--number-size F] [--number-bold BOOL] [--number-font Roboto\|Arial] [--number-outline MM] [--leg-gap MM] [--scale-sizes none\|relative_to_map\|relative_to_15000] [--blend off\|blend\|layer [--layer N]] [--purple C,M,Y,K \| --default-purple] [--descriptions-purple BOOL] [--ocad-overprint BOOL] \| --reset` changes only the values given, or removes the appearance. Each takes `--json`. |
| `event descriptions`, `event symbol-text` | `event descriptions PROJECT [--standard 2004\|2018] [--language CODE] [--no-standard] [--no-language]` sets what a new Purple Pen file is written in; `event symbol-text PROJECT SYMBOL --lang CODE --text TEXT [--plural] [--gender W] [--case W] [--modified-case W] [--key\|--no-key]` adds or replaces the custom text of a symbol (an unknown symbol number is refused), `--key` alone only changes whether the key of the sheet lists it, `--remove [--lang CODE]` removes one language or all. Each takes `--json`. |
| `event profile`, `event start-window` | Rule profile with overlays, and the start window (`--none` removes it). |
| `event set-map` | Points the event at another `.omap` or `.xmap`: `event set-map PROJECT MAP`, `--json`. Refused, with the file unchanged, when the new map has another scale (the person redraws it in Mapper) or when a control or a point of a special object lies outside it; the answer names the first one. The `.ppen` link keeps its path. A forest map must be ISOM 2017-2 as at `init` (ADR 0128). |
| `event transform` | Moves, scales and rotates every position of the event at once: `--move DX,DY`, `--scale F`, `--rotate DEG`, `--pivot X,Y` (default the centre of all controls and special objects), `--dry-run` reports the new extent and writes nothing, `--json`. Order: scale, rotate, move. Circle gaps and the direction of number placements turn with the rotation, leg gaps and text sizes follow the scale. Refused, with nothing written, when a point would leave the map, when a text would leave 1 to 50 mm, or when a rotation meets an image or a descriptions box (ADR 0127). |
| `event set` | The date (`--date YYYY-MM-DD`) and the organizer (`--organizer TEXT`) of the event; `--no-date` and `--no-organizer` remove them. At least one option. `info` shows both; the IOF XML export writes them as `Event/StartTime/Date` and `Event/Organiser/Name` (only when set). Purple Pen has no field for them. |
| `check` | Tests the courses; `--all` adds accepted findings, unmatched acceptances and skipped rules (the MCP tool `check` takes `all: true` for the same). `--json` prints the MCP answer and the exit code stays 1 on an error finding. |
| `finding accept`, `finding remove` | Record or take back an intended exception (`--note` is required). |
| `print` | PDFs through the installed freemapper-print: `print PROJECT [--course NAME] [--print-bin FILE] [--open] [--reset-layout --yes]`. Exit 0 when print exits 0, else 1. |
| `export`, `import`, `sync` | IOF XML and Purple Pen. `sync --dry-run` shows the merge first; `--json` prints the result as JSON. |
| `update` | Checks for a newer release and installs it (`--check`, `--yes`, `--version X.Y.Z`, `--rollback`, `--mode notify\|install\|off`); see Updating above. Exit code 10 with `--check` means an update exists. |
| `edit` | Editor for the person (see below). |
| `start` | Start page for the person: recent projects and a folder browser; a map gets its project file. The same happens when the program is started without a command on a console (stdin and stdout are terminals); a script gets the usage message. `--no-browser`, `--port N`. Do not start it for the person unless asked; it blocks like `edit` (ADR 0106). |

The commands follow the tool names of the MCP section: `add_control` is `control add`, `set_leg` is `course leg`,
and so on. The rules at the end of the MCP section apply here too: ask before `export` replaces a file (also
`export --ppen --new`) or `import --replace` swaps content, and let the person decide `sync` conflicts.

Reading commands, so you do not have to open the project file: `list controls|courses|specials|classes` print
tables (positions in map millimetres, descriptions and number placements only with `--json`), `map extent` prints
the extent of the map content, the scale and the map kind, and `map near --at X,Y --radius MM [--limit N]` lists
the map objects near a point, nearest first. Use them to find usable positions. With `--json` each prints exactly
what the MCP tool of the same name returns (`list_controls`, `map_features_near`, ...), including `"ok": true`.

Every command except `edit`, `start` and `mcp` takes `--json` and prints exactly the answer of its MCP tool (ADR 0115). That holds for the
reading commands, the edit commands (`control`, `special`, `class`, `course`, `finding`, `event`, `score`), `info`, `check`, `init`, `export`,
`import`, `print`, `sync` and `update --check`. Two limits: `export --json` takes one target per call (several give a usage error, exit 2), and `update --check --json` prints `{ok, message, update_available}`, where `message` is the text of `check_update`. Without `all`, the `check` answer leaves `accepted`, `unmatched` and `skipped` empty, while the counts in `summary` describe the full report. `update --mode`, `--rollback` and `--version` are CLI only on purpose: the MCP server never installs.
Use `--json` when you parse output. `--help` of each command lists its exit codes.

Output and exit codes: results and progress go to stdout. On failure the program prints one line `error: <message>`
to stderr (with `--lang de`: `Fehler: …`) and exits with code 1; a usage error exits with code 2. `check` exits
with 1 when a finding has the severity error; accepted findings do not count. `sync` exits with 1 while conflicts
stay open or when it was refused. `score draft` exits with 1 when a band is missed beyond the tolerance. `print` exits with 1 when
freemapper-print was not found or failed. `update --check` exits with 10 when a newer version exists. A refused change exits with 1 and leaves
the project file as it was. Everything else exits with 0 on success.

`edit <PROJECT>` starts the editor in the browser on `127.0.0.1` (`--port`, `--no-browser`), prints its address
with an access token on one line and blocks until Ctrl+C or "Close editor" in the page. A person has to look at
the page; you cannot work in it. If you start it for the person, run it in the background (or with
`--no-browser` and pass on the address) and stop it when they are done; a foreground call would sit there until
your command timeout. No other command is a long-running one (the score commands take seconds), so no timeout needs changing.

Workflow:

1. Ask for the map (`.omap`) and what the courses are for. `init <map>` with its path.
2. `info`, `map extent` and `map near`. Positions are map millimetres; ask the person for them, or take them from
   the map, or from a Purple Pen event.
3. `special add` for the start and the finish, `control add` for each control, `course add`, then
   `course numbers`. `info` again reads the length. Add `class add` and `class set` where the checks need a rule
   category or expected starters, and `event start-window` for the start capacity check.
4. `check`. Relay the findings with their source. Fix what is wrong; a finding the person wants as it is gets
   `finding accept --note` with their reason. Never invent a reason.
5. `export --iof-xml` or `export --ppen`, or exchange with Purple Pen through `import` and `sync`.
6. Tell the person to open the editor (`edit <project>`) to look at the result.

For a score course: `special add` for start and finish outside buildings, `score settings` if the paces differ,
`score suggest` to see the sites, then `score draft NAME --time-limit MIN` without `--apply` to read the draft,
and with `--apply` to write it. `score length NAME` checks a course the person changed by hand. `check` tests the
result.

## Use it through MCP

For assistants that cannot run commands (Claude Desktop, for example). `freemapper-courseplan mcp` is an MCP server on stdin/stdout. Register it once with the absolute path:

```sh
claude mcp add freemapper-courseplan -- /absolute/path/to/freemapper-courseplan mcp          # Claude Code
```

```toml
# Codex: ~/.codex/config.toml
[mcp_servers.freemapper-courseplan]
command = "/absolute/path/to/freemapper-courseplan"
args = ["mcp"]
```

```json
{ "mcpServers": { "freemapper-courseplan": { "command": "/absolute/path/to/freemapper-courseplan", "args": ["mcp"] } } }
```

Optional: `--lang de|en` before or after `mcp` sets the language of the texts the tools return (default:
`FREEMAPPER_LANG`, then the system language, then English). Tool and field names stay English.

### Tools

Every tool except `init_event`, `check_update` and `install_update` takes `project`, the project file of the event (`*.courseplan.toml`), as an
absolute path or one starting with `~`. The table lists the other parameters; `?` marks an optional one. A
position `Point` is an object `{x, y}` in map millimetres at map scale, y pointing down. A `Code` is a string or a
whole number.

| Tool | Parameters besides `project` | What it does |
|---|---|---|
| `init_event` | `map`, `project?`, `title?`, `ppen?`, `print?`, `open?` | Makes a project file from an OOM map (here `project` is where to write it), from a Purple Pen event when `ppen` is given, and prints it through freemapper-print with `print: true`. The answer then has `print`, the answer of `print_courses`, or `null` for an event without a printable course. |
| `event_info` | none | Summary: title, date, organizer, map, extent, counts, and per course controls, length, climb. |
| `list_controls` | none | Controls with code, kind, position, description, number placement. |
| `list_courses` | none | Courses with start, finish, controls, classes, climb, print scale, length in km (a forked course: `variations`, `splits` and `forks`, the numbered forks and loops with the controls of their branches). A map issue point before the start is in `map_issue` (`code`, `bends`, `gaps`). |
| `list_specials` | none | Special objects with geometry, courses and, for a text or line, its look. An image gives its size and format, never its data. |
| `list_classes` | none | Classes with rule category and expected starters. |
| `report_courses` | none | One row per individual and score course: `name`, `score`, `controls` (visits, crossing points not counted), `length_m` (the length override when one is set; null for a score course), `climb_m`, `load`, `classes`. All four report tools leave out courses hidden from reports. |
| `report_cross_reference` | none | `courses` and one row per control with `code` and `visits`, one list per course: the control numbers, empty when the course does not visit it. `[0]` means that a score course lists the control (it has no order); never show it as a number. |
| `report_leg_lengths` | none | Per individual course the legs (`from`, `to`, `length_m`) with `min_m`, `max_m`, `mean_m`. A crossing point does not end a leg. |
| `report_load` | none | Per control and per directed leg: `courses`, `load` (sum of their loads) and `courses_without_load`. A score course counts at each of its controls, so that load is an upper bound. |
| `map_extent` | none | Smallest and largest corner of the map objects, scale, map kind. |
| `map_features_near` | `x`, `y`, `radius_mm`, `limit?` | Map objects near a position, nearest first (default 20, at most 200). |
| `add_control` | `at`, `code?`, `crossing_point?` | Adds a control; without `code` the lowest free one from 31. A code with white space inside is refused. The answer has `code` and `warnings`, a list of `{code, rule}` with the rule `too_long` (more than 3 characters), `leading_zero` or `invertible` (reads as another number when turned: 6, 9, 68, 100; 69 and 88 do not). Pass the warnings on. |
| `move_control` | `code`, `at`, `course?`, `new_code?` | Moves a control for every course. With `course` (an individual course that visits it) only that course goes to `at`: when other courses visit the control too, a new control (`new_code` or the next free code) copies kind, description and number placement and replaces every visit in that course. A score, team or relay course that visits the control refuses `course`. The answer has `code` (the new one after a split), `split`, `cleared_legs` and `dropped_acceptances`. |
| `remove_unused_controls` | `dry_run?` | Removes every control, crossing points included, that no course of any kind uses; start and finish stay. Answers `dry_run` and `removed` (codes). |
| `renumber_controls` | `start?`, `keep_invertible?`, `dry_run?` | Gives the controls codes from `start` (default 31) in the order the individual courses first visit them; crossing points keep their code, codes that read as another number when turned are skipped unless `keep_invertible`. Refused when a score, team or relay course uses a control. Answers `dry_run` and `changes`, a list of `{from, to}`. Use `dry_run` first and ask the person before you apply it. |
| `set_control_code` | `from`, `to`, `swap?` | Changes a code; courses and accepted findings follow. A score control takes the value its new code carries. A taken code is refused unless `swap` is true; then the two controls exchange their codes everywhere and the answer has `swapped_with`. Answers `from`, `code` and `warnings` as `add_control` does. |
| `remove_control` | `code` | Removes a control and its visits. |
| `describe_control` | `code`, `c?` to `h?`, `f_text?`, `clear?` | Sets description symbols of columns C to H as IOF symbol ids, and the text of column F (`f_text`, at most 200 characters; an empty string clears it; not on a crossing point). |
| `describe_special` | `id`, `c?` to `h?`, `f_text?`, `clear?` | Sets the description of a start (all six columns) or a finish (column C with the IOF 2024 ids 16.3, 16.1 or 16.2 only). |
| `set_control_number` | `code`, `direction?`, `gap_mm?`, `clear?` | Central number placement: `direction` and `gap_mm` together, or `clear`. |
| `add_special` | `kind`, `id?`, `at?`, `points?`, `from?`, `to?`, `file?`, `orientation_deg?`, `stretch?`, `columns?`, `courses?`, `text?`, `size_mm?` | `kind`: `start`, `finish`, `marked_route`, `out_of_bounds`, `forbidden_route`, `dangerous_area`, `first_aid`, `water`, `boundary`, `line`, `white_out`, `text`, `registration_mark`, `optional_crossing`, `temporary_construction`, `image`, `rectangle`, `ellipse`, `descriptions`. Single points (a text, a registration mark and an optional crossing point included) take `at`, the others `points`; an image, a descriptions box, a rectangle and an ellipse take the corners `from` and `to`; a rectangle takes `corner_radius_mm` (0 to 50). A text needs `text` (1 to 200 characters) and takes `size_mm` (1 to 50, default 3); an image needs `file`, an absolute path or one starting with ~ that ends in an image extension (at most 6 MiB); an optional crossing point takes `orientation_deg` and `stretch`; a descriptions box takes `columns`. Without `id` the next free one of the kind is taken. |
| `set_text_style` | `id`, `font?`, `bold?`, `italic?`, `auto_size?`, `box_width_mm?`, `box_height_mm?`, `no_box?`, `color?`, `no_color?` | Look of a text special object; fields left out stay. `color` is `black`, `purple`, `lower_purple` or `cmyk:C,M,Y,K`. |
| `set_line_appearance` | `id`, `kind?`, `color?`, `width_mm?`, `gap_mm?`, `dash_mm?`, `corner_radius_mm?`, `no_appearance?` | Look of a line, rectangle or ellipse special object (`corner_radius_mm` for a rectangle only): `kind` is `single`, `double` or `dashed`. |
| `set_control_text` | `code`, `text?`, `line_before?`, `line_after?`, `clear?` | Sets or clears the own text of a control on the description sheet and the lines above and below its row; an empty string clears one text, `clear` all three; give at least one. Answers `code`, `text`, `line_before`, `line_after`. `list_controls` shows them as `texts`. |
| `set_special_text_lines` | `id`, `text?`, `line_before?`, `line_after?`, `clear?` | The same for a start or a finish (`list_specials` shows `texts`). Other special objects are refused. |
| `set_visit_text` | `name`, `after`, `line_before?`, `line_after?`, `clear?` | The two lines of one visit of a control in an individual course; `after` counts from 1 with crossing points. The own text belongs to the control. `list_courses` shows the visits that have lines as `visit_texts`. |
| `set_punch_pattern` | `code`, `rows?`, `clear?` | Sets the punch pattern of a normal control from `rows` (a list of strings of `0` and `1`, square, at most 32) or removes it with `clear`; give one of the two. Answers `code`, `size`, `rows` (both null after a removal). `list_controls` shows the pattern as `punch`. |
| `set_punch_card` | `rows?`, `columns?`, `left_to_right?`, `top_to_bottom?`, `none?` | Changes only the given values of the punch card of the event (rows and columns 1 to 16), or removes the card with `none`. Answers the four values, null where absent. `event_info` shows the card as `punch_card`. |
| `set_appearance` | `circle_size_ratio?`, `line_width_ratio?`, `center_dot_mm?`, `number_size_ratio?`, `number_bold?`, `number_font?`, `number_outline_mm?`, `auto_leg_gap_mm?`, `scale_sizes?`, `blend?`, `layer?`, `purple_cmyk?`, `default_purple?`, `descriptions_purple?`, `ocad_overprint?`, `reset?` | Changes only the given values of the appearance of the event, or removes it with `reset`. Ratios 0.1 to 10, lengths 0 to 20 mm, `purple_cmyk` four numbers 0 to 1, `number_font` Roboto or Arial, `scale_sizes` `none`, `relative_to_map` or `relative_to_15000`, `blend` `off`, `blend` or `layer` (with `layer`, the map layer). `default_purple` removes the colour. Answers every value, null where absent (`blend` and `layer` as given). `event_info` shows it as `appearance`. |
| `set_description_settings` | `standard?`, `language?`, `no_standard?`, `no_language?` | The description standard (`2004` or `2018`) and language of the event; a new Purple Pen file is written in them. `event_info` shows `descriptions`. |
| `set_symbol_text` | `symbol`, `lang?`, `text?`, `plural?`, `gender?`, `case?`, `modified_case?`, `show_key?`, `remove?` | Adds or replaces the custom description text of a symbol in one language (with `lang` and `text`), sets `show_key`, or removes (`remove`: with `lang` every form of that language, with `lang` and `plural`, `gender`, `case` or `modified_case` only the text of exactly that form, without `lang` all texts of the symbol; the editor removes one form at a time). An unknown symbol number is refused. |
| `set_special_text` | `id`, `text?`, `size_mm?` | Changes the text or the font height of a text special object; give at least one. The `.ppen` export writes it. |
| `move_special` | `id`, `dx`, `dy` | Moves a special object, a start or finish included, by `dx`, `dy` in map millimetres (y down). A result off the map is refused and changes nothing. |
| `order_special` | `id`, `front?`, `back?`, `to?` | Moves a special object in the layer order, which is the list order and decides what lies on top (Purple Pen draws in file order). Give exactly one of `front` (true), `back` (true) or `to` (position from the back, from 1); a start or finish has no layer and is refused. Answers `id`, `position`, `count`. The `.ppen` export and `sync` carry the order; the editor has buttons for it. |
| `rotate_special` | `id`, `degrees`, `pivot?` | Rotates clockwise on the paper, -360 to 360, about `pivot` or the centre of the bounding box. An object of one point needs a pivot. A text turns its corner only. |
| `stretch_special` | `id`, `factor?`, `factor_x?`, `factor_y?`, `pivot?` | Stretches by one factor or by `factor_x` and `factor_y` (0.01 to 100, not both 1) about `pivot` or the centre. A text's font height scales by the square root of `factor_x * factor_y`. |
| `remove_special` | `id` | Removes a special object. |
| `set_special_courses` | `id`, `courses?`, `all?` | Courses a special object belongs to; not for start and finish. |
| `add_class` | `name`, `rule_category?`, `expected_starters?` | Adds a class. |
| `set_class` | `name`, `rule_category?`, `no_rule_category?`, `expected_starters?`, `no_expected_starters?` | Changes a class. |
| `remove_class` | `name` | Removes a class. |
| `add_course` | `name`, `start`, `finish`, `controls?`, `classes?`, `climb_m?`, `print_scale?` | Adds an individual course; `start` and `finish` are ids of special objects. |
| `remove_course` | `name` | Removes a course. |
| `rename_course` | `from`, `to` | Renames a course. |
| `duplicate_course` | `from`, `to` | Copies an individual or score course under a new name, with controls, bends, flagging, gaps, climb, print scale, course data and number placements. No classes, no accepted findings. Special objects that list the source list the copy. Team and relay courses are refused. Answers `from` and `name`. |
| `set_course_controls` | `name`, `codes` | Replaces the controls in running order. |
| `set_leg` | `name`, `from_start?`, `after?`, `bends?`, `taped?`, `flag?`, `flag_bend?` | Bends and flagging of one leg: give `from_start` or `after`. Without `bends` the leg loses its bends. `taped` flags the whole leg; `flag` (`beginning`, `end`, `middle`) with `flag_bend` (from 1) flags a part, not together with `taped: true`. With neither, a whole-leg mark is cleared and a partial flagging stays if its bend point is among the new bends; `taped: false` removes it. The answer has `taped`, `flag`, `flag_bend` and `flag_removed`. |
| `set_circle_gaps` | `name`, `control?`, `finish?`, `gaps`, `same_scale?` | Circle gaps of the control at a position (counted from 1 as on the map, crossing points included; a crossing point takes none) or of the finish (`finish: true`). `gaps` is a list of `{start, end}` in degrees, clockwise from east; an empty list clears. `same_scale` (default true) gives the ranges to every other individual course at the same print scale that visits the control or ends at the finish; every visit of the control in the named course always gets them. `same_scale: false` changes only the named course. |
| `set_map_exchange` | `name`, `from_start?`, `after?`, `at?`, `flip?`, `unmark?`, `remove?` | Adds a map exchange point with `at` (a control `XCHG<n>` on the leg from the start or after the position `after`), else marks the stop at `after` (counted from 1, crossing points included) as an exchange, or sets its `flip`. `unmark` clears the mark, `remove` deletes an exchange point and joins its legs. Answers `action` (`added`, `marked`, `unmarked`, `removed`), `code`, `flip`, `gaps_dropped`. |
| `set_map_issue` | `name`, `before_start?`, `after_start?`, `after?`, `at?`, `remove?` | Adds (`at`) or removes (`remove`) the map issue point of a course, before the start or directly after it; give exactly one of `before_start`, `after_start` and `after`. A new point is a control `ISSUE<n>`. A course takes one. `after` (from 1) only removes a point further back that an older project file holds. Answers `place`, `action`, `code` and, after the start, `gaps_dropped`. |
| `add_fork` | `name`, `from_start?`, `after?`, `branches` | Adds a fork behind the start (`from_start`) or behind a stop (`after`, counted from 1, crossing points included); its branches meet again at the next stop. `branches` is a list of lists of codes, at least two of at least one control. An individual course becomes a forked one and loses the data of its stops. Answers `kind`, `variations`, `splits`, `stop_data_dropped`. A graph core refuses changes nothing. |
| `add_loop` | `name`, `from_start?`, `after?`, `body` | Adds a loop whose body runs any number of times before the stop that follows. Answers as `add_fork`. |
| `set_branch` | `name`, `split`, `branch`, `controls` | Replaces the controls of one branch of a fork or one body of a loop; `split` and `branch` count from 1 as `list_courses` (`forks`) shows. A branch that holds another fork or loop is refused. Answers as `add_fork`. |
| `remove_split` | `name`, `split` | Removes a fork or loop (a fork keeps its first branch, a loop its exit). The course is an individual one again when none is left. Answers as `add_fork`. |
| `set_leg_gaps` | `name`, `from_start?`, `after?`, `gaps` | Gaps of one leg: give `from_start` or `after`. `gaps` is a list of `{from, to}` in map millimetres along the leg from the centre of its first control; an empty list clears. |
| `set_course_details` | `name`, `classes?`, `climb_m?`, `no_climb?`, `print_scale?`, `no_print_scale?`, `secondary_title?`, `no_secondary_title?`, `length_override_m?`, `no_length_override?`, `load?`, `no_load?`, `hide_from_reports?`, `first_control_number?` | Changes classes, climb, print scale and course data; works on score courses too, except length override and first control number. The title has at most 200 characters, `\|` separates up to four lines; length 1 to 200000 m, load 0 to 100000, first number 1 to 9999. |
| `add_score_course` | `name`, `start`, `finish`, `time_limit_min`, `penalty_per_min?` | Adds a score course without controls. Without `penalty_per_min` the course stores none and the penalty defaults to the highest control value of the course, at least `value_max`; answers give `penalty_is_default`. |
| `set_score_controls` | `name`, `controls` | Replaces the controls: a list of `{code, value?}`. Without `value` the code gives it (second digit of a two-digit code, last digit of a longer one); a different value is refused. |
| `set_control_value` | `name`, `code`, `value` | Accepts only the value the code carries (repairs a drifted file); to change a value, change the code. |
| `add_score_link`, `remove_score_link` | `name`, `a`, `b` | Mandatory link between two controls of a score course, either direction. A runner who skips it is disqualified. At most two links per control, no ring. |
| `set_score_settings` | `value_max?`, `good_pace_s_per_km?`, `very_good_pace_s_per_km?`, `good_band_percent?`, `very_good_band_percent?`, `band_tolerance_percent?`, `mix_hard_percent?`, `seed?`, `dead_end_max_m?`, `start_finish_max_m?`, `map_margin_m?`, … | Event-wide score settings (no `name`, takes `project` only). The bands are `[low, high]` percent (the good runner scores that share of all points, the very good runner finishes after that share of the limit), the tolerance is 0 to 10 percentage points beyond a band that still count as near the target (default 3). |
| `set_score_course_details` | `name`, `time_limit_min?`, `penalty_per_min?`, `no_penalty?`, `score_column?` | Time limit, penalty and points column (`a`, `b`, `h`, `none`; default `a`) of a score course; `no_penalty` goes back to the default penalty. |
| `reject_site`, `unreject_site` | `at` | Reject a candidate site of `score_suggest` so that it and `score_draft` leave it out, or take the rejection back. A site within 3 m of a rejected one counts as the same. Answers `at`, `added` or `removed`, and `rejected_sites`. Only on the person's word. |
| `score_suggest` | `limit?`, `min_distance_mm?`, `start?`, `finish?` | Control site candidates, best route choice first: position, `symbol_code`, `route_choice`, `difficulty`, `effort_s`, suggested `value`, and a free `code` that carries that value (`null` when no free code is left; only the best-ranked candidates get one, so the code space is not overrun). Writes nothing. Takes seconds. |
| `score_draft` | `name`, `time_limit_min`, `start?`, `finish?`, `links?`, `apply?` | Draft of a score course: controls with code, value and position, and the length report. `links` is a list of `{a: {x, y}, b: {x, y}}`, each end a position from `score_suggest`. Writes only with `apply: true`. `length.state` is `in_band`, `near` (within the tolerance, a success) or `missed`. A draft that misses a band beyond the tolerance is an error result with one sentence per miss and the hint. |
| `score_length` | `name` | Round trips of both runner profiles on an existing score course, with the bands, `length.state` and each deviation. Reports only. |
| `place_numbers` | `name`, `overwrite?` | Places the control numbers automatically; call again after changing legs. |
| `set_course_number` | `name`, `after`, `direction?`, `gap_mm?`, `clear?` | Number placement of one control in one course. |
| `check` | `all?` | Tests the individual and score courses against the rule profile. Without `all: true` the answer leaves out `accepted`, `unmatched` and the skipped rules (the counts stay); pass `all: true` when you need them. |
| `accept_finding` | `rule`, `note`, `controls?`, `legs?`, `course?` | Records an intended exception with its reason. `legs` holds `{course, after}` objects. |
| `remove_accepted_finding` | `rule`, `controls?`, `legs?`, `course?` | Takes an exception back. |
| `set_rule_profile` | `base`, `overlays?` | Sets the rule profile and overlays. |
| `set_event_details` | `date?`, `organizer?`, `no_date?`, `no_organizer?` | Date as `YYYY-MM-DD` and organizer text of the event; give at least one, and never `date` with `no_date` or `organizer` with `no_organizer`. `event_info` returns both. |
| `set_start_window` | `minutes?`, `no_start_window?` | Start window in minutes, or removes it. |
| `set_event_map` | `map` | Points the event at another map file (absolute path or one starting with `~`) of the same scale; refused when the scale differs or a control or special object lies outside it. Answers `map`, the stored path. Ask the person first. |
| `transform_event` | `dx?`, `dy?`, `scale?`, `rotate_deg?`, `pivot?`, `dry_run?` | Moves, scales and rotates every position of the event: controls, special objects, bends, print areas, rejected sites. Scale about the pivot, rotate about it, then move; the pivot is the centre of all controls and special objects unless given. Refused when any result leaves the map. `dry_run` only reports. Answers `dry_run`, `controls`, `specials` and `extent` (`min`, `max`). Ask the person before you transform. |
| `print_courses` | `course?`, `open?`, `reset_layout?`, `yes?` | Prints the courses as PDF through the installed freemapper-print (0.15.0 or newer). Returns `pdfs`, `exit`, `notes`, `skipped`, `warnings`; an exit of print other than 0 is an error result that names the PDFs written before. Replaces only PDFs of the same names in `<name>.print/out/`. `reset_layout` with `yes` moves the layout file aside, only on the person's word. There is no `print_bin`: the tool uses the program the person set up, so an assistant cannot make it run another program. |
| `export_iof_xml` | `path` | Writes IOF XML 3.0 CourseData (`.xml`). |
| `export_score_csv`, `export_score_sheet` | `course`, `path` | CSV (`.csv`) or evaluation sheet (`.md`) of a score course. |
| `export_ppen` | `path`, `new?` | Writes or patches a Purple Pen event (`.ppen`) and links the project to it. |
| `import_ppen` | `path`, `replace?` | Takes over controls, courses and special objects from a `.ppen`. |
| `sync_ppen` | `dry_run?`, `take?` | Merges the project with its linked `.ppen`; `take` is `ours` or `theirs`. |
| `resolve_sync_conflict` | `key`, `take` | Stores the answer to one open conflict; `take` is `ours` or `theirs`. |
| `check_update` | none | Whether a newer release exists, with version, date, notes link and size. Installs nothing. Takes no `project`. |
| `install_update` | `confirm` | Installs the newest release over the running program. Only with `confirm: true`, and only after the person agreed. Takes no `project`. |

### Workflow

1. Ask for the map (`.omap`) and what the courses are for. `init_event` with its absolute path.
2. `event_info`, then `map_extent`. Work out positions from the extent, or ask the person for them. Use
   `map_features_near` to see what lies at a position.
3. `add_special` for the start and the finish, `add_control` for each control, `add_course`, then `place_numbers`.
   `event_info` again reads the length. Add `add_class` and `set_class` where the checks need a rule category or
   expected starters, and `set_start_window` for the start capacity check.
4. `check`. Relay the findings with their source. Fix what is wrong; a finding the person wants as it is gets
   `accept_finding` with their reason in `note`. Never invent a reason.
5. Export with `export_iof_xml` or `export_ppen`, or exchange with Purple Pen through `import_ppen` and
   `sync_ppen`.
6. Tell the person to open the editor (`freemapper-courseplan edit <project>`) to look at the result.

For a score course: `score_suggest`, then `score_draft` without `apply` to read the draft and with `apply: true` to
write it; `score_length` checks an existing course. Each takes seconds.

Rules:

- Paths are absolute or start with `~`. Relative paths are refused.
- Each call saves its change. A refused change leaves the file as it was. If the project file changed after the
  call read it (the person moved a control in the editor), nothing is written; read the project again and repeat.
- Positions are in map millimetres at map scale. Controls must lie on the map.
- Before `sync_ppen` ask the person to close the event in Purple Pen. If it reports conflicts, show both values
  and let the person choose; `take` settles all of them at once and the person should decide that.
- `export_iof_xml` replaces an existing file, and `export_ppen` with `new: true` does too. Ask before you pass
  either on a file that exists. `import_ppen` with `replace: true` swaps controls, courses and special objects;
  ask first.
- The first tool result of a session can end with a note that a newer release exists. Pass it on to the person and ask
  before you call `install_update`. The server never installs by itself. After an install, the server still runs the old
  version: tell the person to restart it, which the answer of `install_update` also says.
- Errors come back as one sentence meant for the person. Relay it; do not retry the same call unchanged.

## What lands on disk

- `<name>.courseplan.toml` next to the map (or at `--project`): the project file, plain TOML, saved atomically.
  The person may commit it to git.
- After a sync, the base copy next to the project file, for example `event.courseplan.ppen-base`: commit it
  together with the project file.
- Files you export: the `.xml` for result software and the `.ppen` for Purple Pen. A score course also exports as a CSV control list and a Markdown evaluation sheet.
- The `.omap` and `freemapper.toml` stay untouched; courseplan only reads them.
- `settings.toml` (the update mode, only after `update --mode`) and `update-check.json` (the time of the last check) in
  the folder `freemapper-courseplan` of the system's configuration folder; `FREEMAPPER_COURSEPLAN_CONFIG_DIR` moves it.
- After an update, `freemapper-courseplan.previous` next to the program, until the next update replaces it.

## What to tell the person

- Look at every control position on the map yourself. `check` does not know the terrain.
- Findings come with a source (document and section of the rules). Accepted findings carry the person's reason;
  `check --all` lists them.
- The IOF XML is not tested in OE. Ask the person to report problems.
- Open the editor (`edit`) to look at the courses on the map. After a change from outside, the editor shows the
  new state after about two seconds.

## Troubleshooting

Texts as the English catalog has them:

- `This forest map uses the symbol set <name>, but only ISOM 2017-2 is supported for forest maps (ADR 0092).`
  (`init`): the map is ISOM 2000, the first edition ISOM2017 or another set. Nothing to fix on your side; tell the
  person to convert the map in Mapper (Mapper ships `ISOM2000-ISOM 2017-2.crt` and `ISOM2017-ISOM 2017-2.crt`). The same
  message appears when a `freemapper.toml` says `map_kind = "forest"` for a map of another symbol set.
- `Score suggest, draft and length do not work on forest maps: ...` (`score suggest|draft|length`, the MCP tools, the
  editor): do not retry. Set the score course by hand (`score controls`, `score link add`); `check` then lists its
  length bands as not checked.
- `<path> is a relative path; use an absolute path or one starting with ~` (MCP): pass an absolute path.
- `<path> changed on disk after it was read, so nothing was written. Read the project again and repeat the change`
  (the CLI edit commands and MCP say the same): read the project again and repeat.
- `point (x, y) is outside the map, which spans (…) to (…)`: use positions inside the span.
- `control <code> already exists`: choose another code.
- `control <code> already exists; pass swap to exchange the codes of the two controls` (`control code`, `set_control_code`): the new code belongs to another control. Swap only when the person wants the two controls to trade codes (`--swap`, `swap: true`); otherwise pick another code.
- `the control code "<code>" must not contain white space or control characters`: pick a code without spaces.
- `course <name> does not visit control <code>` (`control move --course`, `move_control` with `course`): the course has no visit of that control.
- `course <name> is not an individual course; only individual and score courses can be edited yet`: the program
  cannot handle team or relay courses.
- `course <name> is a score course; this change works on individual courses only`: legs, bends, control numbers and
  `course controls` belong to individual courses. Use the score commands for a score course.
- `control <code> carries the value <n> in its code, not <m>; change the code instead`: a score control's value is
  the one its code carries. Pick another code (second digit is the value), or drop the value.
- `the start at (x, y) cannot be reached: it lies in a blocked area` (the finish reads alike): `score suggest`,
  `score draft` and `score length` need a start and finish outside buildings and blocked areas. Add a new start or
  finish with `special add` at a free position (`map near` shows what lies there); do not move the person's own.
- `The good runner scores 100 percent of all points ...` or `The very good runner ...` (`score draft`, exit 1): the
  draft misses a length band beyond the tolerance and names the miss. The last line gives a hint, such as a shorter limit, too few
  suitable sites on the map, or free codes that run out (raise the highest value or free codes). Try another limit and tell the person which band was missed; never present such a draft as a
  success. A draft near the target is a success; say that it is near and by how much.
- `<path> has no link to a Purple Pen file. Link it first with export --ppen FILE or import --ppen FILE`: link
  the project before `sync`.
- `<path> changed while the sync ran, probably because Purple Pen saved it. Nothing was written. Run sync again`:
  ask the person to close the event in Purple Pen, then run `sync` again.
- `the Purple Pen event is drawn for 1:<n> and the map is 1:<m>; export the courses for the map's scale`: the
  `.ppen` belongs to another scale.
- `only <n> of <m> controls lie on the map; the event belongs to another map`: the `.ppen` was drawn for another
  map.
- `<path> already exists; choose another project file or remove it` (`init`): pick another `--project`.
- macOS "cannot be opened" or "killed": remove the quarantine flag (install step 4).
- `cannot write to the program folder <path>, and freemapper-courseplan does not ask for administrator rights` (`update`):
  the program sits where the person cannot write. Unpack the new archive by hand or move the program to a writable
  folder; do not use `sudo`.
- `the release could not be verified (...)` (`update`): nothing was installed. Tell the person; do not install the release
  some other way.
- `another update or rollback is running in the program folder`: wait and try again.

## The freemapper suite

courseplan reads the `.omap` and the `freemapper.toml` that freemapper writes (look in the map folder for the
title). Each program has its own AGENTS.md:

- [freemapper](https://github.com/HenryJobst/freemapper/blob/main/AGENTS.md): the starter map from official
  geodata and OpenStreetMap.
- [freemapper-transfer](https://github.com/HenryJobst/freemapper-transfer/blob/main/AGENTS.md): an Android app that takes
  the map to a tablet for drawing in the terrain and brings the changes back, with `freemapper share` on the computer.
- [freemapper-print](https://github.com/HenryJobst/freemapper-print/blob/main/AGENTS.md): the print sheets (PDF).

One workflow from nothing to sheets, the same for a person at a terminal and for an assistant:

1. **Map.** freemapper makes the starter map (`.omap`). Its AGENTS.md says how. courseplan needs only that file.
2. **Event.** `freemapper-courseplan init MAP --title "..."` (MCP: `init_event`). With a Purple Pen event give
   `--ppen FILE`. Add `--print` to print right away (MCP: `print: true`); an event with no individual or score
   course then answers that there is nothing to print yet.
3. **Courses.** `special`, `control`, `course`, `class` (or `score ...` for score courses). Nothing here needs the
   editor; the editor (`edit`) is the third way to the same operations and the person's way to look.
4. **Check.** `check`. It tests map and courses and, once `print` has made the layout file, names a course whose
   print scale the layout lacks (ADR 0123). Relay each finding with its source.
5. **Print.** `print PROJECT` (MCP: `print_courses`) lets freemapper-print write one PDF per course. It warns when
   a stop lies outside the map (ADR 0122) and when the installed freemapper-print is too old for a feature of your
   courses (ADR 0124). The layout file belongs to freemapper-print and the person.
6. **Exchange.** `export` for result software and Purple Pen, `import` and `sync` back.

Every step exists as a command with `--json` and as an MCP tool of the same answer; the tables above are kept in
step with the code by tests (`parity_tests.rs`).

## Working on the freemapper-courseplan code

This section is for coding agents in a clone of the repository, not for using the program.

- Build and check: `cargo build --release --locked`, `cargo fmt --all --check`,
  `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --locked`. The toolchain is
  pinned in `rust-toolchain.toml`. `scripts/e2e.sh` runs the browser tests of the editor (`tests/e2e/`, needs a freemapper-print in
  `FREEMAPPER_PRINT`; ADR 0105).
- The housekeeping gates: `scripts/check.sh` runs licence line, spelling, links, history, dependencies, action
  pins, ADR index and changelog pair; `scripts/check.sh doc coverage msrv` builds the workspace and checks
  rustdoc, line coverage and the MSRV. `scripts/check.sh sbom` compares `docs/sbom.cdx.json` (`sbom --fix`
  rewrites it); `complexity`, `hack` and `mutants` (diff against `github/main`) have their own CI jobs. `architecture` fails when
  the model, library and CLI crates depend on each other against the layer order. CI runs the
  same commands (ADR 0098, 0099, 0100, 0101, 0102). `tests` compares `docs/tests.json` with the declared `#[test]`s (`tests --fix` rewrites it) and CI holds the timed Linux test run to its `budget`.
- Read `CLAUDE.md`, the [design](docs/superpowers/specs/2026-11-08-freemapper-courseplan-design.md),
  [`docs/glossary.md`](docs/glossary.md) and [`docs/adr/`](docs/adr/README.md) before changing code. Source
  code and technical docs are English; user docs are German and English. German text says "Bundesland" for a state.
- Program texts live in Fluent files under `crates/freemapper-courseplan/i18n/<language>/courseplan.ftl`;
  English is the reference and a new message gets every language in the same commit.
- Every change gets an entry in `CHANGELOG.md` and `CHANGELOG.en.md`.
- Shared code comes from [freemapper-core](https://github.com/HenryJobst/freemapper-core), pinned by tag.
