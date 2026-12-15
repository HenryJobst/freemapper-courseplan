# 0124: `print` names what an old freemapper-print cannot draw

Status: Accepted, 2026-12-15 *(Claude's call)*. Follows the M2 design (P5) and ADR 0104.

## Context and decision

courseplan accepts every freemapper-print from 0.15.0 (ADR 0104), but newer courseplan features reach the sheet only in newer print versions: a first control number other than 1 (0.19.0), the points of a score course and the part of a partly flagged leg (0.20.0, with core 0.46.0). With an older print the PDFs come out without them and nobody is told.

freemapper-print does not report the core version it was built with; `--version` gives its own version only. So courseplan keeps a short table in `print/mod.rs`, feature to first print version, and `print` adds one warning per feature that the printed courses use and the installed print does not draw: it names the print version found and the one needed. The PDFs are still made. The table grows with each print release that adds a feature; the design's wish to read the core version cannot be met until print reports it, and then it is a field to add, not a redesign.

- No automatic install or update of print (design, P5 constraint); the warning says the version, the person updates.
- The floor of 0.15.0 stays; the warning is about features, not about printing at all.

## Consequences

`print`, `print_courses` and the editor's print answer carry the warnings. Tests pin the first-number case and that a fitting print gives none.
