# 0136: The appearance of an event

Status: Accepted, 2026-12-19 *(Claude's call, from group B4 of the plan `2026-12-16-m3-p4-core-release`; the scope is *(user, spec)*)*.

## Context

Purple Pen stores how it draws an event in the event file: the size of the control circles, the width of the lines, the centre dot, the look of the control numbers, the gap it cuts into legs by itself, the scaling of the symbol sizes, how the purple meets the map, the purple itself, the colour of the description sheet and the OCAD overprint colours. courseplan kept none of it. A write onto a linked file kept the file's values only as long as nothing else was exported. freemapper-core 0.47.1 reads and writes these values as `Appearance` in the event extras. freemapper-print does not draw them.

## Decision

- **Model.** `Event.appearance` is an optional `Appearance` with 13 optional fields (`circle_size_ratio`, `line_width_ratio`, `center_dot_mm`, `number_size_ratio`, `number_bold`, `number_font`, `number_outline_mm`, `auto_leg_gap_mm`, `scale_sizes`, `blend`, `purple_cmyk`, `descriptions_purple`, `ocad_overprint`). Ratios lie in 0.1 to 10, lengths in 0 to 20 mm, each purple value in 0 to 1, the font is Roboto or Arial. `scale_sizes` is `none`, `relative_to_map` or `relative_to_15000`; `blend` is `off`, `blend` or `layer` with a map layer. A value out of range is refused and nothing changes (the map layer of `layer` lies in 0 to 1000, as in the editor form); `unset` takes single values back to not set; a file value out of range is dropped on import with a note. A value never set stays absent. `FORMAT_VERSION` stays 1.
- **Edit, CLI, MCP, editor.** The tool `set_appearance` (85 tools in all) and `event appearance` with the same fields, `--default-purple` to remove the purple and `--reset` to remove the appearance. Only the values given change. The answer holds all values, `null` where absent. `event_info` shows the block as `appearance` when there is one. The editor has a form under the event settings with a Reset button. The page rule rises from 392 to 396 KiB.
- **Export.** `ppen_export/extras.rs` writes the values into the event extras. A value that is absent in the project keeps what the file has, as core defines it. This also means that a value the project removes (with `--reset`, or a field it never gave again) stays in the file. courseplan does not delete values from a Purple Pen file; to change one, set another value.
- **Scaling.** Core writes `scale-sizes-circle-gaps` with the scaling and keys the circle gaps by it, and the number offsets are ratios of the scaled size. The export therefore takes the scaling of the project, else the one of the file, writes circle gaps and number offsets in it, and does not reuse the offsets of the base file when the scaling differs (`Frame.rescaled`). Core refuses the write when a course that is only in the file has gaps and the scaling changes; the error is passed on.
- **Take-over, level 4.** `sources.ppen_extras` is read as bits: 1 texts (ADR 0134), 2 punch patterns and card (ADR 0135), 4 appearance. A project without bit 4 takes over what the file has and the project lacks, value by value, with the note `SheetTextAdopted` ("appearance"), and sets the bit with `|=` so the other bits stay. Below the bit an export writes no appearance. The description standard and language are written either way.
- **Sync.** Fields `event/appearance/<field>`, each merging alone, so a circle size changed here and a purple changed in Purple Pen do not conflict. Purple Pen writes a few values into every file it saves: font Roboto, a leg gap of 3.5 mm, no scaling, no blend, a black sheet and no OCAD overprint. These count as the same as an absent value, but only where the file holds the default: a project that sets a default on purpose overwrites the file's other value.
- **Print.** Purple Pen applies the values. Neither freemapper-print nor the print preview of the editor draws them. `print` writes them into `event.ppen` and gives no warning.

## Consequences

- A project linked before this release keeps the file's appearance on the next export or sync and reports it.
- Tests that build a project from an import now carry the file's appearance.
- The IOF XML carries none of this.
- Purple Pen has not opened a file written from a project appearance. The fixture `tests/fixtures/ppen/appearance.ppen` was made by hand from a Purple Pen sample.

Source: plan `docs/superpowers/plans/2026-12-16-m3-p4-core-release.md`, tasks B4.1 and B4.2; ADR 0112, 0134, 0135; freemapper-core ADR 0060; Purple Pen `EventDB.cs`.
