# 0134: Texts of the description sheet and the description settings

Status: Accepted, 2026-12-19 *(Claude's call, from group B2 of the plan `2026-12-16-m3-p4-core-release`; the scope is *(user, spec)*)*.

## Context

Purple Pen lets a person write on the description sheet beyond the symbols. A control has its own text, which takes the place of the symbols in its row, and a line above and a line below the row. A visit of a control in a course has the two lines for that course. The event has a description standard (2004 or 2018), a language, and custom texts for symbols in several languages, with plural, gender and case. courseplan kept none of this, so a sync or an export onto a linked file would have deleted what a person had written in Purple Pen. freemapper-core 0.47.1 reads and writes all of it as `PpenExtras` (core ADR 0060): a control's entry is the whole truth for that control, a control without an entry keeps what the file has.

## Decision

- **Model.** `Control`, `Start` and `Finish` get `sheet` (`SheetText`: `text`, `before`, `after`). `CourseControl` gets `sheet_before` and `sheet_after`. `Event.descriptions` holds `DescriptionSettings` (`standard`, `language`, `symbols`, each `CustomSymbolText` with its `SymbolTextEntry` list). All of it is skipped in the file when empty. A text has 1 to 200 characters; Purple Pen allows 10 000, and a longer one in a file stays in the file and is not taken over (note `SheetTextDropped`). `FORMAT_VERSION` stays 1.
- **Edit, CLI, MCP, editor.** Five tools (82 in all): `set_control_text`, `set_special_text_lines`, `set_visit_text`, `set_description_settings`, `set_symbol_text`; CLI `control text`, `special text-lines`, `course text`, `event descriptions`, `event symbol-text`. An empty string clears one text, `clear` all of them. The parameters are `text`, `line_before` and `line_after`, since `after` already names a position in a course. The editor has a block in the properties of a control, a start and a finish, one for the visit, and a "Descriptions" block under the event settings. A symbol number must exist in the 2004 or the 2018 symbol set.
- **Export.** `ppen_export/extras.rs` builds the `PpenExtras` for the writer: an entry for every control, start and finish that is not a map issue point, and for every visit of an individual course. An entry carries over what the project cannot hold: the punch pattern of the base control and a text longer than 200 characters. A new file is written in the standard and language of the project, 2018 and the language of the call when it sets none. In a patch the standard of the project, when set, decides how the columns are mapped; a symbol the standard lacks is named in a note, as before.
- **The standard alone does not count as a text.** `standard` and `language` are `None` to say "the file's". A project that holds only those, or nothing, therefore never deletes anything, and they are always passed when set.
- **Take-over, level 1.** `Sources.ppen_extras` is 0 by default and skipped when 0. At level 0 a linked project passes no entries, so the texts of the file stay. The first `export` onto the linked file and the first `sync` call `adopt_texts`: where the project holds a text, its own wins; where it holds none, the file's fills the gap, with the note `SheetTextAdopted`. The level is raised to 1 when the file or the project holds any text. From level 1 on, an entry is the whole truth, so a text the project no longer holds is removed from the file. A file without texts leaves the level at 0, as does `import`, which sets the level itself (1 when the imported file holds texts). An export onto a file that is not the linked one always passes entries, because that file has no claim on the project's values, as for the other course data. `sync` raises the level on the project it works with before it builds the three views, so that the project's side of the comparison carries the same entries.
- **Sync.** New fields: `control/<code>/sheet/text`, `.../before`, `.../after`, the same under `special/<id>/sheet/` for a start or finish, `course/<name>/sheet/<code>/before` and `.../after` per visit (`#n` for the nth visit of a code), `event/description-standard`, `event/description-language` and `event/symbol-text/<symbol>`. Each merges alone, so a line changed here and another changed in Purple Pen do not conflict.
- **Editor size limits.** The editor's own files rise from 350 to 360 KiB and the page rule from 372 to 380 KiB; the new block and `sheet.js` come to about 13 KiB.

## Consequences

- A project linked before this release keeps the texts of its file on the next export or sync and reports them. An earlier copy of the `.ppen` is not needed.
- Purple Pen's punch patterns and punch card stay in the file; ADR 0135 takes them over as bit 2 of the marker.
- The test fixture `ppen/sheet-texts.ppen` is made by hand from `lincoln-park.ppen` and the Purple Pen source. Purple Pen has not opened it.
- The IOF XML carries none of the texts. The print preview of the editor draws none of them; freemapper-print reads them from the `.ppen`.
- A 2004 file takes only the symbols 2004 has; the others are named in the export notes and left empty.

Source: plan `docs/superpowers/plans/2026-12-16-m3-p4-core-release.md`, tasks B2.1 to B2.3; freemapper-core ADR 0060; Purple Pen `EventDB.cs`.
