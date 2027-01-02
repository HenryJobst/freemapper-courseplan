# freemapper-courseplan

[Website](https://freemapper.de/) · [Deutsche Version](README.de.md) · [User manual](docs/manual/en.md) · [Glossary](docs/glossary.md) · [Changes](CHANGELOG.md)


<!-- badges:start -->
[![Version](https://img.shields.io/github/v/release/HenryJobst/freemapper-courseplan?label=version)](https://github.com/HenryJobst/freemapper-courseplan/releases/latest) [![Downloads](https://img.shields.io/endpoint?url=https://raw.githubusercontent.com/HenryJobst/freemapper-courseplan/badges/downloads.en.json)](https://github.com/HenryJobst/freemapper-courseplan/releases/latest) [![Commits](https://img.shields.io/github/commit-activity/t/HenryJobst/freemapper-courseplan?label=Commits)](https://github.com/HenryJobst/freemapper-courseplan/commits/main) [![CI](https://img.shields.io/github/actions/workflow/status/HenryJobst/freemapper-courseplan/ci.yml?branch=main&label=CI)](https://github.com/HenryJobst/freemapper-courseplan/actions/workflows/ci.yml)

[![Tests](https://img.shields.io/badge/Tests-2492-blue)](docs/tests.json) [![Rust LoC](https://img.shields.io/badge/Rust_LoC-120k%2B-blue)](crates) [![Test budget](https://img.shields.io/badge/Test_budget-15_min-blue)](docs/tests.json) [![Line coverage](https://img.shields.io/badge/Coverage-94.8%25-brightgreen)](docs/coverage.json) [![Hygiene](https://img.shields.io/badge/Hygiene-19-brightgreen)](scripts/check.sh)

[![MSRV](https://img.shields.io/badge/MSRV-1.88-blue)](Cargo.toml) [![ADRs](https://img.shields.io/badge/ADRs-140-blue)](docs/adr/README.md) [![License](https://img.shields.io/badge/License-AGPL--3.0--or--later-blue)](LICENSE)
<!-- badges:end -->

<!-- claude-cost:start -->
[![AI effort (Claude API): $925](https://img.shields.io/badge/AI%20effort%20%28Claude%20API%29-%24925-8A2BE2)](docs/ai-cost/history.csv)
<!-- claude-cost:end -->

[![Support via GitHub Sponsors or Ko-fi](https://img.shields.io/badge/Support-GitHub%20Sponsors%20%C2%B7%20Ko--fi-EA4AAA?logo=githubsponsors&logoColor=white)](https://github.com/HenryJobst/freemapper#support-the-project) [![freemapper on Instagram](https://img.shields.io/badge/Instagram-%40freemapper-E4405F?logo=instagram&logoColor=white)](https://www.instagram.com/freemapper/) [![freemapper on Facebook](https://img.shields.io/badge/Facebook-freemapper-0866FF?logo=facebook&logoColor=white)](https://www.facebook.com/profile.php?id=61598306338862)

<p align="center"><a href="examples/README.md"><img src="docs/manual/images/editor-overview-en.jpg" alt="The freemapper-courseplan editor with a course on the map Rummelsburger Bucht" width="760"></a><br><sub>The editor with a sprint course on the map "Rummelsburger Bucht" by Remo Madella (MOO Challenge Berlin 2025). Click to open the <a href="examples/README.md">examples</a>.</sub></p>

freemapper-courseplan is the course-setting program of the freemapper suite. You set courses by hand in an
editor in the browser, on the finished map from OpenOrienteering Mapper (OOM). The program checks them against
the competition rules and hands them on to result software and to printing:

- [freemapper](https://github.com/HenryJobst/freemapper) produces the starter map,
- the mapper draws in OOM, in the terrain also on an Android tablet: the app
  [freemapper-transfer](https://github.com/HenryJobst/freemapper-transfer) takes the map there and back
  (only for OOM; the OCAD file from freemapper is edited on mobile devices with the OCAD App),
- freemapper-courseplan sets the courses,
- [freemapper-print](https://github.com/HenryJobst/freemapper-print) prints the map sheets.

Code that several of these programs need lives in a shared library:
[freemapper-core](https://github.com/HenryJobst/freemapper-core). It is a set of small Rust crates, for example
`freemapper-text` for the program texts, `freemapper-omap` for reading the map, `freemapper-course` for reading
Purple Pen files and `freemapper-web` for the editor's local server. The programs use them in a fixed version
(courseplan: 0.39.0) instead of copying the code. The number placement and the description symbol tables come from
there, so courseplan and freemapper-print place numbers the same way.

Planned for the first version:

- controls with code and control description, individual courses with bends, marked routes and forbidden
  areas;
- control number positions set once per control and changeable per course, with automatic placement behind the
  circle, away from point and line symbols of the map, at 0.5 to 5 mm from the circle (checked by `check`);
- checks against the German competition rules (WKB) 2026 with overlays for regional recommendations, such as
  control distances, acute and almost straight angles and enough different first controls for a compact start
  list, each with its source and with exceptions you can give reasons for (`check`, usable now);
- exchange with Purple Pen (`.ppen`) in both directions, so you can use both programs side by side (import and
  export and sync are usable now: `import`, `export --ppen` and `sync`; Purple Pen 4.0 opens the export);
- export to IOF XML 3.0 for result software, for example OE (`export`, usable now; the import into OE is not tested yet);
- score courses with point values carried by the control code, a time limit, a penalty and mandatory links, with
  suggested control sites, a draft that reaches the length bands within a tolerance, checks and export (`score`, usable now);
- sprint and schoolyard maps and forest maps in ISOM 2017-2 (by hand and with `check`; no suggestions or drafts for score courses on forest maps, ADR 0092);
- use through the editor in the browser (`edit`, usable now: controls, courses, categories, bends, numbers and
  special objects and control descriptions, findings of the check, export, import and sync with Purple Pen, with undo and
  redo and a print preview; on the real map),
  the command line or an AI assistant (MCP).

After that come a route analysis, team orienteering with mandatory and free controls, relays,
tours for the people who put out the controls, and AI support that judges courses and makes proposals.

The program needs no OCAD and runs on macOS, Linux and Windows.

## Example

A sprint course with four controls on the map "Rummelsburger Bucht", set with the command line only, with straight
legs and a first aid post, start and finish in the park. Also a 32-minute score course (26 controls, 63 points) on the map "Gleisdreieck".
Both maps are by Remo Madella (MOO Challenge Berlin 2025); he released them on 2026-11-12 for use within the
freemapper suite, not under an open licence. Commands, project files and output are in
[`examples/rummelsburger-bucht`](examples/rummelsburger-bucht/) and [`examples/gleisdreieck`](examples/gleisdreieck/);
[`examples/README.md`](examples/README.md) lists all examples. The program does not reach 45 minutes, the usual
size for adults, on either map; on Gleisdreieck it reaches 32, with the good runner near the target.

```text
$ freemapper-courseplan info rummelsburg-sprint.courseplan.toml
title: Sprint training Rummelsburger Bucht
map kind: sprint
controls: 4, crossing points: 0
course A: 4 controls, 0.9 km, climb – m
```

## Installing

Ready-made programs for Windows, macOS and Linux are on the
[releases page](https://github.com/HenryJobst/freemapper-courseplan/releases). Download the archive, unpack it and
start `freemapper-courseplan` in a terminal or register it with your AI assistant (user manual, chapter 3). An
assistant that can run commands (Claude Code, Codex) can also do the download itself and call the program directly; tell it
"Read AGENTS.md from github.com/HenryJobst/freemapper-courseplan and set up freemapper-courseplan." The file
[`AGENTS.md`](AGENTS.md) is in every archive.

### Updates

A release build tells you at most once a day, with one line, when a newer version exists (after `info` and in the editor).
`freemapper-courseplan update` then replaces the program in place, after asking. Every release is signed, the program
checks the signature before it installs anything, and `update --rollback` brings back the version before. The same path
stays, so the registration with your assistant keeps working; restart the MCP server afterwards. The program asks only
the GitHub release servers and sends nothing but a fixed User-Agent with its name, version and repository. A build from
source never updates itself. Details: user manual, chapter 2.

## Status

The current version is [v0.37.0](https://github.com/HenryJobst/freemapper-courseplan/releases/tag/v0.37.0) of
25 December 2026 (see the [changes](CHANGELOG.md) for what is new).

freemapper-courseplan is in early development. On a sprint or schoolyard map (`.omap`) you can already set whole
individual courses. `freemapper-courseplan init <map>` creates the project file. With `control`, `special`,
`class` and `course` you add controls, start, finish, classes and courses, set bends and have the control numbers
placed. `freemapper-courseplan info <project>` shows what the project holds, including the length of each course; `list` and `map` report the details and the map, and every command that has an MCP tool takes `--json` and gives the same answer (ADR 0115). `report` gives a course summary, a control cross-reference, leg lengths and the load of controls and legs ([manual](docs/manual/en.md#reports-on-the-courses)). `course duplicate` copies a course, `control prune` removes the controls no course uses, `control renumber` numbers the controls in the order of the courses, `control move --course` moves a shared control for one course only, and `control code --swap` exchanges the codes of two controls (ADR 0114).
An AI assistant can do the same for you through the MCP server `freemapper-courseplan mcp`; chapter 3 of the
[user manual](docs/manual/en.md#3-with-an-ai-assistant) explains how to set it up, and [`AGENTS.md`](AGENTS.md) tells the assistant
how to install and use the program itself. The project file is TOML, and
you can edit it by hand too. `import`, `export --ppen` and `sync` exchange events with Purple Pen. Forks and loops (relays, butterflies) can be set and edited with `course fork` and `course loop`, from the command line, the assistant and the editor, which draws them as lines between the stops (ADR 0139, 0140). The program cannot edit team courses yet, nor a relay with assigned teams. It does not draw the print sheets itself: `print` lets the installed [freemapper-print](https://github.com/HenryJobst/freemapper-print) (0.15.0 and later, stays optional) write one PDF per course, from the command, the AI assistant and the editor ([manual](docs/manual/en.md#printing-with-freemapper-print), ADR 0104). It does not read forest maps in symbol sets other than ISOM 2017-2.

A score course has controls with points, a time limit and a penalty per minute over it, and optionally mandatory
links that the runner has to run directly after each other. The code carries the value: control 43 is worth 3
points. `course add --kind score` makes the course, and `score controls`, `score value`, `score link`, `score
settings` and `score course set` edit it. `score suggest` ranks control sites on the map by route choice,
`score draft` picks controls, values and codes so that a good runner scores about 90 percent of the points and a
very good runner just reaches all of them within the limit, and `score length` re-measures a course after you
changed it. `score reject` keeps a site you do not want out of every later suggestion and draft. The draft writes nothing until you add `--apply`. Ten rules of `check` read score courses (value and
code, alike codes, ring and obvious order, length bands, limit and penalty, links, mix of hard controls, gaps between controls), the editor
has a Score panel, and `export --csv` and `export --sheet` write the control list and the evaluation sheet. Routes
come from a raster of the map symbols without elevation, and the runner profiles are a first version, so treat the
length bands (targets with a tolerance, both settable) as a good starting point and check the result on the map. The AI assistant has the tools `score_suggest`,
`score_draft`, `score_length` and the tools for editing. Chapter 3 of the
[user manual](docs/manual/en.md#score-courses) explains it, the [Gleisdreieck example](examples/gleisdreieck/) holds a finished 32-minute course, and the
decisions are in ADR 0060 to 0070 and 0082 to 0090. Generated courses keep three limits you can set: no control deep in a dead end, start and
finish close together, and a margin from the edge of the mapped area; `check` reports the same limits for any course.

`freemapper-courseplan check <project>` checks the individual and score courses against a rule profile, each finding with
severity, place, rule and source. The built-in profile is `wkb-2026` (competition rules 2026) and the overlay
`nor-bb-2021` (course recommendations for Berlin and Brandenburg); `freemapper-courseplan event profile <project>
wkb-2026 --overlay nor-bb-2021` selects them. `finding accept <project> <rule> --note TEXT` records an intended
exception with its reason, `finding remove` takes it back, and `check --all` also lists the accepted findings, the
exceptions that match no finding any more and the skipped rules. `event start-window` and `class set` add the start
window, rule categories and expected starters that some checks need. `event transform` moves, scales and rotates every position of an event at once, and `event set-map` swaps the map file at the same scale. `course exchange` and `course issue` put a map exchange or a map issue point into a course. `special order` sets which special object lies on top, and the editor selects several special objects with Shift plus click. Chapter 8 of the
[user manual](docs/manual/en.md#8-checking-reading-findings-giving-reasons-for-exceptions) explains it, and the AI
assistant has the tools `check`, `accept_finding`, `remove_accepted_finding`, `set_rule_profile`,
`set_start_window` and `set_class` for it. The program does not check team or relay courses yet. The route analysis is
missing, so the rule that the best route must not lead through an out-of-bounds area stays unchecked; a straight leg
across such an area gets no finding (ADR 0080). A control inside an out-of-bounds area is an error (ADR 0081).

`freemapper-courseplan export <project> --iof-xml <file>` writes the individual and score courses as IOF XML 3.0 for result
software; the AI assistant has the tool `export_iof_xml`. Date and organizer, which `event set <project> --date YYYY-MM-DD --organizer TEXT` stores, go in as `Event/StartTime/Date` and `Event/Organiser/Name` (ADR 0090). The output validates against the IOF schema and reads
back through the IOF reader of freemapper-course (freemapper-print's); a finished example is
[`course-data.xml`](examples/rummelsburger-bucht/course-data.xml). An import into OE, Purple Pen or Condes has not been
tested, because nobody on the project has OE. Reports from people with OE are welcome. If the map is georeferenced, the start, controls and finish also carry
latitude and longitude (ADR 0039). Taped legs are not written yet, and team and relay courses are skipped. A score course carries its time limit, penalty and links in an extension element of its own. Chapter 10 of the
[user manual](docs/manual/en.md#10-handing-on-iof-xml-for-oe) has the details.

`freemapper-courseplan init <map> --ppen <file>` and `freemapper-courseplan import <project> --ppen <file>`
take over controls, descriptions, courses, bends, marked routes and partial flagging, course data such as secondary title, length override and first control number, gaps in circles and legs, number positions, punch patterns, the punch card, the appearance (circle size, purple, scaling) and special objects (texts with font and colour, lines with kind and width, registration marks, optional crossing points, temporary constructions, images and descriptions boxes; ADR 0116) from a Purple Pen event
drawn for the same map; the AI assistant has the tool `import_ppen`. What the model cannot hold, such as alternative controls, the program names in a note. `import` replaces a project that already has content only with
`--replace`; classes and accepted findings stay. Chapter 9 of the
[user manual](docs/manual/en.md#9-exchanging-with-purple-pen) explains it.

`freemapper-courseplan export <project> --ppen <file>` writes the individual and score courses as a Purple Pen event (time limit, penalty and links of score courses stay in the project, and a note says so); the AI
assistant has the tool `export_ppen`. It changes an existing file in place and leaves alone what the project does not
know, such as print areas and relay settings; with `--new` it writes the file from scratch. It never deletes anything and
reports what is in the file but not in the project. The writer is `freemapper-course` in freemapper-core. The example
[`rummelsburg-sprint.ppen`](examples/rummelsburger-bucht/rummelsburg-sprint.ppen) is such an export. **This file has
not been opened in Purple Pen yet.** An export of an earlier example (Lübeck old town) opened in Purple Pen 4.0 without
an error, and its content looked right (checked by the author, 2026-11-10); the writer is the same.

`freemapper-courseplan sync <project>` merges the project with its linked `.ppen` in both directions. It compares the
file as the last sync left it (the base copy `X.courseplan.ppen-base`, to be committed to git), the file now and the
project now, field by field. A change on one side goes to the other. If both sides changed the same field differently,
`sync` lists both values and writes nothing until you pick a side with `--take ours`, `--take theirs` or
`--take KEY=SIDE`; `--dry-run` only reports. Classes, accepted findings, team and relay courses and the time limit, penalty and links of score courses stay in the
project. The AI assistant has the tools `sync_ppen` and `resolve_sync_conflict`. The editor has a conflict panel for it (Event
menu). See chapter 9 of the [user manual](docs/manual/en.md#9-exchanging-with-purple-pen) and ADR 0040.

Started without a command in a terminal, `freemapper-courseplan` opens a start page in the browser with the projects opened lately and a folder browser for maps and projects, as freemapper does for its area page (ADR 0106). `freemapper-courseplan edit <project>` starts the editor and shows the event in the browser: on the left the tree of
courses, categories, controls and special objects, in the centre the selected course with circles, legs and numbers, on
the right the properties. You place, move and delete controls, build courses and categories, bend and flag legs wholly or in part, enter course data, drag
or place control numbers, pick the description symbols of columns C to H and draw, move, rotate and stretch special objects, and set the font and colour of a text and the kind and width of a line, with the mouse or the
keyboard; Ctrl+Z and Ctrl+Shift+Z undo and redo steps. Every change is saved at once through the same operations as the
command line and the AI assistant. You see outside changes in the browser after about two seconds; if the file changed
under the editor, it refuses your change and loads the new state. The findings of the check appear in the panel, on the map and in the status bar, and you can accept a finding with a
note. The "Reports" button shows the four course reports as tables. The Event menu exports IOF XML and Purple Pen files, imports a Purple Pen file and syncs with the linked one; close
the event in Purple Pen before you sync. The map is the real one, drawn as SVG by the renderer that freemapper-print
uses too (freemapper-render). A map larger than one A3 sheet at map scale is clipped to its middle part, and the
status bar says so. The "Print preview" button shows the selected course the way freemapper-print draws it, read-only and without the overlay (ADR 0057). "Print" and "Edit layout" call freemapper-print itself (ADR 0104). The server listens on `127.0.0.1` only and needs an
access token in the address. See chapter 4 of the [user manual](docs/manual/en.md#4-the-editor) and ADR 0042,
0043, 0047, 0048, 0049, 0051, 0052, 0053, 0054 and 0056.

The repository also holds the [design](docs/superpowers/specs/2026-11-08-freemapper-courseplan-design.md), the
[glossary](docs/glossary.md), the [architecture decisions](docs/adr/README.md) and a
[collection of course-setting rules](docs/research/2026-11-08-bahnlegung-kriterien.md) (German).

## Building from source (for developers)

```sh
git clone https://github.com/HenryJobst/freemapper-courseplan
cd freemapper-courseplan
cargo build --release
```

`rust-toolchain.toml` fixes the Rust version; `rustup` installs it on the first build. Before each commit,
[lefthook](https://github.com/evilmartians/lefthook) checks formatting and clippy (`lefthook install`).

Whoever changes freemapper-core and this program together checks freemapper-core out next to freemapper-courseplan
and uses a local `[patch]` during development. The details are in the README of
[freemapper-core](https://github.com/HenryJobst/freemapper-core).

## Licence

freemapper-courseplan is licensed [AGPL-3.0-or-later](LICENSE), like freemapper and freemapper-print (ADR 0093).
