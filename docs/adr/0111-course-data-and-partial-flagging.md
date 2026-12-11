# 0111. Course data and partial flagging of legs

Date: 2026-12-11
Status: Accepted

## Context

A Purple Pen event holds five values per course that the project had no place for: a secondary title, a course
length that replaces the computed one, a load (expected number of runners), "hide from reports" and the number of
the first control. A leg can also be flagged in part. The import dropped most of this, and the editor, the CLI and
the MCP server could not set it. freemapper-core models all of it since v0.37.0 (its ADR 0050); the project pins
v0.39.0 (ADR 0110).

## Decision

The scope (secondary title, length override, load, hide from reports, first control number, flagging of the
beginning or the end of a leg) is *(user, spec)*. Everything else below is *(Claude's call)*.

### Model

- `Course` gets `secondary_title`, `length_override_m`, `load`, `hide_from_reports` and `first_control_number`.
  The defaults are not written, so an existing project file saves unchanged and the format number stays. A program
  without these keys refuses a file that has them.
- Limits: the secondary title is 1 to 200 characters after trimming, without control characters, with at most four
  lines separated by `|`; a blank one means none. The length override is 1 to 200000 m, rounded to 0.1 m by an
  edit; an import keeps the file's value. The load is 0 to 100000. The first control number is 1 to 9999.
- A score course takes the title, the load and "hide from reports". It refuses a length override and a first
  control number, because it shows codes and `score length` measures it.
- `taped` stays and means the whole leg (core's `marked_route`). A second optional field, `flag_part` on a course
  control and `start_flag_part` on the course, holds a partial flagging: `kind` (`beginning`, `end` or `middle`)
  and `bend`, the index from 0 into the bends of that leg. Core's `flag_part` has the same three kinds
  (`beginning-part`, `end-part`, `map-issue-middle` in the file) and a point, which is `bends[bend]`. Both fields
  at once are refused. The spec's enum would have replaced `taped` in about 60 places and needed a migration; the
  second field is lossless without one. The operations take one value, `Flagging { None, All, Part }`.
- `middle` is not in the spec. Core has it, and a lossless round trip needs it.
- A flagged beginning or end needs a bend. Purple Pen's format cannot hold one on a straight leg.
- The part names its bend by index so that it follows a bend that is dragged. A stored point would be stale after
  the first drag.

### What the values change

- `check` and `score` keep using the measured length, because the rules test the course as it is set.
  `info`, `list courses`, `event_info`, the editor and the `Length` of the IOF XML show the reported length: the
  override if set, else the measured one. Leg lengths stay measured. `check` gets no new rule.
- Control numbers count from the first control number, wherever the program shows or places them. Position
  arguments (`--after`, `--control`) still count from 1 as running positions.
- "Hide from reports" changes nothing in `check`, the exports or printing. Lists and `info` show it, and the
  reports planned in roadmap slice S5 will leave such a course out.
- The load feeds no check.
- A partial flagging reaches the `.ppen`, `sync`, the lists and the editor drawing. `check` does not treat it as a
  marked route, and the IOF XML does not carry it.

### Editing

- No new tool; the count stays 63. `course set` and `set_course_details` take the five values. `course leg` has
  `--flag`, `--flag-bend` and `--no-flag`; `set_leg` has `flag` and `flag_bend`. Bends are counted from 1 there.
- A CLI or MCP call that gives bends but neither `taped` nor `flag` clears a whole-leg mark, as before. A partial
  flagging stays if its bend point is still among the new bends, and its index follows the point. Otherwise it is
  removed, and the answer says so. `taped: false` states the flagging and removes a part.
- The editor remaps the index when a bend is inserted or removed, and removing the flagged bend removes the part.
  It draws a part as a wide, translucent dashed band with the letter B, E or M, so that colour is not the only
  difference from a taped leg.
- A change to the controls of a course that sends a leg to another stop clears its flagging together with its
  bends and gaps.
- The MCP parameter `first_control_number` is a signed integer, so that a negative number gets the same sentence
  as other numbers out of range.

### Purple Pen

- The import takes all values over. A value outside the limits is left out with a note (`CourseValueDropped`). A
  flag point that is no bend of its leg, or a part on a leg that the import joins across a map exchange, is left
  out with a note (`FlagPartDropped`), because "beginning" and "end" would mean something else on the joined leg.
- The export writes a value when the project differs from what the import makes of the base file; otherwise the
  base bytes stay. For a changed flagging the point is taken from the base leg's own bend, since the project's
  coordinates are rounded and the writer drops a point that is no bend.
- A course that is new to the file takes the flag part of a leg it shares with another course, because Purple Pen
  keeps one leg per pair of controls. For the linked file the project keeps the part too, and a note says so.
- `sync` merges each of the five values as its own field (`course/<name>/secondary_title` and so on). The flag
  part belongs to the `leg` field. Lengths compare in the single precision a `.ppen` holds. If Purple Pen sets a
  value outside the limits, the project's value goes and a note says so.

### Projects linked before these values existed

Such a project holds the default where its `.ppen` has a value. Writing it would delete the value. Gaps (ADR 0108)
have the same problem, and release 0.20.0 does delete them: a project linked by 0.19.0 or earlier holds no gaps,
and 0.20.0 writes that into the file.

- The project key `sources.ppen_course_data` says that the project holds what the linked file has. It is written
  only once the linked file has course data, a flag part or a gap, and by an import of such a file. With it, a
  missing value is the user's removal.
- Without it, `export` onto the linked file and `sync` first take over each course value and flag part the file
  has where the project holds the default, and name each in a note. `sync` reads them from the base copy, or from
  the linked file if there is none.
- Gaps are older than the key, so a missing gap can also be a removal made in 0.20.0. A project that holds no gap
  in any individual course takes the file's gaps. A project that holds one keeps its own, and notes name the gaps
  of the file that the write removes. A sync without a base copy reports no such note, because the difference is a
  conflict there.
- The text of column F and the descriptions of start and finish are older than the key too. The project has held
  them since 0.19.0, so releases 0.19.0 and 0.20.0 delete them from the file of a project linked by 0.18.1 or
  earlier. The same rule applies as for gaps, judged apart from the gaps: a project with no column F text and no
  start or finish description takes the file's; one that has any keeps its own, and notes name what the write
  removes. These values count for the key, so that a user can remove an F text afterwards.
  A finish with only the symbol 14.3 does not count: the writer gives every finish without a description that
  symbol, so each file has it and no project can lose it.
- The key is not renamed although it covers gaps and descriptions too.

Alternative rejected: taking the file's values every time a project value is empty. Nobody could then remove a
value.

## Consequences

- A project whose gaps the user removed in 0.20.0 without writing the file gets them back once, with a note.
  Removing them again then reaches the file. A project that already lost them through 0.20.0 cannot recover them
  from the file; an earlier copy of the `.ppen` can.
- A project from 0.19.0 or earlier to which one gap was added in 0.20.0, without writing the file, still loses the
  file's other gaps at the next write, now with a note.
- Export onto an existing file that is not the linked one writes the project's defaults over that file's values.
  A `sources.ppen` changed by hand keeps the key, so the new file's values count as removed.
- A course that the import skips, for example one without a finish, keeps its legs in the file. Changing the
  bends or flagging of a leg it shares makes the export refuse.
- A new course on a control or leg whose gaps were just taken over is refused until it gets the same gaps, as in
  any project with gaps.
- A project whose column F texts and start and finish descriptions were all removed in 0.19.0 or 0.20.0 without
  writing the file gets them back once, with a note. One that already wrote the file without them needs an earlier
  copy of the `.ppen`.
- Anything removed after the update but before the first export or `sync` is taken over once more, with a note.
- A project linked by 0.18.1 or earlier to which one text or description was added in 0.19.0 or 0.20.0, without
  writing the file, still loses the file's others at the next write, now with a note.
- Print: freemapper-print 0.19.0 or newer numbers the controls on the map from the first control number. Its
  control description box counts from 1 in every version so far, 0.19.0 included, so map and box differ for a first
  number other than 1.
  No version draws a partial flagging. Both need changes outside courseplan.
- The IOF XML carries none of the values except the reported length.
- The fixture `tests/fixtures/ppen/course-data.ppen` is hand-built by freemapper-core from Purple Pen's source. No
  file written by Purple Pen 4 with these values has been checked.

Source: `docs/superpowers/plans/2026-12-05-m1-s4-course-data.md`, spec
`docs/superpowers/specs/2026-11-30-m1-lossless-roundtrip-design.md`, freemapper-core ADR 0050.
