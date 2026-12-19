# 0135: Punch patterns and the punch card

Status: Accepted, 2026-12-19 *(Claude's call, from group B3 of the plan `2026-12-16-m3-p4-core-release`; the scope is *(user, spec)*)*.

## Context

Purple Pen keeps a punch pattern per control (the dots of its punch, a square grid) and a punch card per event (rows, columns and the direction of numbering). courseplan kept neither. A sync or an export onto a linked file would have deleted them, and ADR 0134 left them in the file untouched by passing the file's pattern in every entry. freemapper-core 0.47.1 reads and writes both as `PpenExtras`. freemapper-print does not draw them and does not plan to.

## Decision

- **Model.** `Control.punch` is an optional `Punch`, stored as rows of `0` and `1` (`punch = ["0100010", ...]`), square, 1 to 32 rows (the limit of core). `Event.punch_card` is an optional `PunchCard` with `rows` and `columns` (1 to 16) and `left_to_right` and `top_to_bottom` as booleans. Each value is optional, and an absent value stays absent in the file, so Purple Pen keeps its default. Only a normal control takes a pattern. `FORMAT_VERSION` stays 1.
- **Edit, CLI, MCP, editor.** `set_punch_pattern` and `set_punch_card` (84 tools in all); CLI `control punch CODE --rows ... | --clear` and `event punch-card [--rows N] [--columns N] [--left-to-right B] [--top-to-bottom B] | --none`. `event punch-card` changes only the values given. The editor has a dot grid in the properties of a control and a form under the event settings. A pattern stays with its control through `control code` (also with `--swap`), `renumber_controls` and a split by `move_control`, which copies it like the description. The editor files rise from 360 to 370 KiB and the page rule from 380 to 392 KiB.
- **Export.** `ppen_export/extras.rs` passes the pattern in the entry of each normal control and the card in the event extras. The entry is the whole truth for its control, so a level that the project does not hold gives the file's own values back in the entry, and a start or finish gets no entry then. A value that is absent in the project keeps what the file has, as core defines it, so a card that the project drops stays in the file.
- **Take-over, level 2.** `sources.ppen_extras` is read as bits: 1 is the texts of ADR 0134, 2 is punch patterns and the card. The plan names them levels 1 and 2 and would have 3 stand for appearance in B4; as bits, B4 takes 4. The reason is that a file without texts must not claim the texts: a text that Purple Pen adds later has to be taken over before a write can delete it, and a file with a card (every file Purple Pen saves has one) would otherwise raise the marker to 2 and with it the texts. A project without bit 2 takes over what the file has and the project lacks, value by value, with the note `SheetTextAdopted` ("punch pattern", "punch card"), and sets the bit when the file or the project holds a pattern or a card. Below the bit an export passes no pattern entries and no card. The file's values are never deleted before the take-over. From the bit on, a cleared pattern is removed from the file.
- **Sync.** New fields `control/<code>/punch` (the rows as one text) and `event/punch-card` (the whole card as one value). Each merges alone. Purple Pen's default card (3 rows, 8 columns, left to right, top to bottom off) and no card count as the same, so a project without a card does not see a change when Purple Pen saves its defaults.
- **Check.** The hint `wkb2026.audit.missing_punch` (key `missing_punch_pattern`, source `PPA`, Event Audit) names each normal control on a course without a pattern, but only when another control has one, so a project that does not use patterns gets no finding. ADR 0112 left "missing punch pattern" out because the model had none.
- **Print.** freemapper-print draws neither the patterns nor the card. `print` writes them into `event.ppen` and gives no warning. The print preview of the editor does not draw them.

## Consequences

- A project linked before this release keeps the file's patterns and card on the next export or sync and reports them. An earlier copy of the `.ppen` is not needed.
- Existing tests that built a project from an import now carry the file's card, and the marker of a project that holds a card has bit 2.
- The IOF XML carries none of this.
- Purple Pen has opened no file written from a project pattern. The tests use the patterns of its own sample event (`sampleevent8.ppen`), which the project reads and writes back unchanged.

Source: plan `docs/superpowers/plans/2026-12-16-m3-p4-core-release.md`, tasks B3.1 and B3.2; ADR 0112, 0134; freemapper-core ADR 0060; Purple Pen `EventDB.cs`.
