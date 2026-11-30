# 0107: Text of column F and descriptions of start and finish

Status: Accepted, 2026-11-30 *(Claude's call, from the parity roadmap items A1 and A2)*.

## Context

A Purple Pen event holds two things the project file dropped. A control description can carry a text in column F, and a
start or a finish can carry a description of its own. The import named both as "not kept", and the export restored the
column F text of a changed control from the base file, so the text survived only by accident. Anyone who set courses in
Purple Pen first lost this data when they moved to courseplan, and anyone who typed it in Purple Pen could not change
it from the command line, an assistant or the editor.

freemapper-core reads and writes both since v0.29.1. Its writer limits a finish to column C with the three symbols
14.3, 14.1 and 14.2, as Purple Pen's directive line does.

## Decision

- `ControlDescription` gets `f_text`. The text is trimmed, an empty text means none, and it has at most 200
  characters and no control characters. A crossing point and a finish take no text.
- `SpecialObject::Start` and `SpecialObject::Finish` get a `description`. It has a serde default and is left out of the
  project file while it is empty. A start takes all six columns like a normal control. A finish takes column C with the
  IOF 2024 symbols 16.3, 16.1 and 16.2 only (Purple Pen writes them as 14.3, 14.1 and 14.2).
- One library function checks both cases (`describe_special` shares its checks with `describe_control`), so the rules are
  the same on every surface.
- Surfaces: the CLI has `control describe --f-text TEXT` and `--clear-f-text`, and `special describe`. The MCP tool
  `describe_control` takes `f_text` (an empty string clears it), and the new tool `describe_special` takes the columns
  and the text. The tool count goes from 56 to 57. The editor has a text input for column F and a description panel for
  a start or a finish; a finish shows column C with its three symbols.
- Sync merges the text as the field `ControlField::ColumnText` (conflict key `control/<code>/column-text`). A start or
  finish merges per column under `special/<id>/column/<c>` and its text under `special/<id>/column-text`.
- The import keeps both. The notes ColumnFText and StartFinishDescription are gone. The export writes both and no
  longer restores the column F text from the base file.

## Consequences

- An event round-trips through Purple Pen with these two data kinds intact, and each can be set from the CLI, MCP and
  the editor.
- Project files written by this version carry `f_text` and `description` keys that older versions do not know. Files
  from older versions load unchanged, since both fields default to empty.
- The start and finish columns in Purple Pen 4 are written as its source does, but no real file with a described
  start has been checked yet.
- Text before and after a description (A1 in the roadmap, the second half) is not part of this decision.
