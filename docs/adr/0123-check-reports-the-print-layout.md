# 0123: `check` reports the print layout

Status: Accepted, 2026-12-15 *(Claude's call)*. Follows the M2 design (P4) and ADR 0104.

## Context and decision

`print` already warns when freemapper-print's `freemapper-print.toml` has no layout for a print scale that a course uses (ADR 0104), but only while it prints. A person or an assistant who runs `check` before printing does not learn of it. `check` now reads the same file, with the same read-only look (`layout::scale_mismatch`, only the `print_scale` of the `[[layouts]]` entries), and adds a section "print" with one note per printable course, individual or score, whose scale the layout lacks. A note has the course, the scale, the text (it names `print --reset-layout --yes`) and the source `freemapper-courseplan ADR 0104`.

- The notes stand beside the findings: in the CLI as the group "print:" before the summary line, in the MCP tool `check` and `check --json` as the array `print`. They are not counted in `summary` and never change the exit code, because the layout belongs to freemapper-print and the person, and a missing sheet does not make a course wrong.
- No layout file yet (print never ran) gives no note: there is nothing to compare. A file in a shape that `scale_mismatch` does not know gives none either.
- Not decided here: rule ids and acceptance for these notes. They are not findings of a rule profile; if people want to accept them, that is a later ADR.

## Consequences

One `check` now covers the map, the courses and the print layout. The answer of the MCP tool `check` only gains the field `print`.
