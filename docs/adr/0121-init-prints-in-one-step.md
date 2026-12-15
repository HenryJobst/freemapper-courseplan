# 0121: `init` prints in one step

Status: Accepted, 2026-12-15 *(Claude's call)*. Follows ADR 0104 (print through freemapper-print) and the M2 design (P2).

## Context and decision

A person who starts from a map and a Purple Pen event ran `init --ppen`, then `print`. The M2 design asks for one command and one MCP call.

- `init` takes `--print`, `--print-bin FILE` and `--open`. After the project is written it runs the print of ADR 0104. `init_event` takes `ppen`, `print` and `open` and adds `print` to its answer: the answer of `print_courses`.
- An event with no individual or score course is not an error. The project stays, the CLI prints that there is nothing to print yet and exits 0, and `print` is `null` in JSON and in MCP.
- Everything else is as in `print`: no freemapper-print found, an exit of print other than 0 and a refused layout give exit 1 and an error result, and the project is written either way.
- `init_event` now runs as a blocking tool, because printing takes seconds.

## Consequences

Print's command line is unchanged. A project that `init` wrote and `print` then refused is not rolled back; the person fixes the cause and runs `print`.
