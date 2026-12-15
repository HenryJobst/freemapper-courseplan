# M2: seamless suite with freemapper-print and freemapper: design

Status: proposed, 2026-12-15. H1 agreed with freemapper-print *(agreed with freemapper-print)*. Roadmap:
`docs/superpowers/plans/2026-11-30-purple-pen-parity-roadmap.md` (M2, section H).

## Intent

The user wants the three programs to behave as one suite *(user, 2026-11-30)*: from a freemapper project to printed
PDFs in one session, with no manual file hand-over, no loss, and one combined check. M2 also settles H1 (shared
model) before M3 to M6 build on it.

## Goals, non-goals

Goals: H1 decided as an ADR; H3 as a measured loss audit with every gap assigned to an owner; H2, H4, H5, H6, H8 and
I2 as listed in the roadmap. Non-goals: a second layout engine in courseplan (ADR 0104); print reading courseplan's
project file; drawing code in core for the new special kinds (print and core own it).

## Approaches considered for H1

1. **New shared model crate** for courseplan and print. Rejected: `freemapper_course::CourseEvent<P>` in core is
   already that model. Print reads it, courseplan writes it through core's `.ppen` writer. A second crate would
   duplicate it and need a migration of both sides for no new capability.
2. **Print reads courseplan's project file** (`*.courseplan.toml`). Rejected: it ties print to courseplan's file
   format, and print says no *(agreed with freemapper-print)*.
3. **`CourseEvent` stays the contract, the `.ppen` stays the carrier, a loss audit proves it.** Chosen *(Claude's
   call, agreed with freemapper-print)*. Since M1 and core 0.42 the `.ppen` holds everything the model holds for
   individual courses, so the file detour costs nothing in content. Contracts stay `.ppen`, IOF XML and
   `freemapper.toml` (ADR 0050 of print).

## Parts

- **P1, H1 ADR and the H3 loss audit.** One ADR records approach 3. A test builds a project that sets every
  field of `CourseEvent` (controls, courses, legs, gaps, flag parts, stops, number offsets, course data, specials of
  all kinds, descriptions) and follows it model -> `.ppen` -> core reader. It names each field that does not arrive.
  A second table in the ADR lists what print does with each field (drawn, not drawn). Every gap gets an owner:
  courseplan, core or print. Fixes in courseplan are part of M2; fixes in core or print are requests to those
  sessions.
- **P2, H2 one step from freemapper.** A freemapper project (`.omap` and `freemapper.toml`) becomes an event with
  its print project in one command and one MCP call, using the existing `init` and `print` pieces.
- **P3, H4 changes flow back.** A map change in freemapper that makes a control fall off the map is reported with
  the control codes; a moved control reaches the editor preview and the next print run.
- **P4, H5 one check.** `check` reports map, courses and the print layout (scale of the layout against the course's
  print scale) in one report with sources. It does not parse print's layout beyond the fields ADR 0104 already
  reads.
- **P5, H6 matching versions.** courseplan reads the versions of freemapper-print and the core version it was
  built with and says when they do not fit (print 0.15.0 or newer is the floor today). No auto-install.
- **P6, H8 and I2.** The three AGENTS.md describe one workflow; an operation-registry test keeps CLI, MCP and
  editor in step (extends `parity_tests.rs`).

## Order of print wishes (open, the user decides)

Known print gaps: the description box counts from 1 (first control number); `flag_part` is not drawn; score courses
are not printed; forks print only as chosen variants. Print's own estimate, not a decision: first control number,
then `flag_part`, then score. M2 only records them in the audit and passes the wishes on; the order is the user's.

## Constraints

Print's command line and exit codes stay as they are (`init`, `export`, `edit --no-browser`, `--version`); only
additive JSON fields. Changes to `CourseEvent` go through core and its owner. courseplan keeps printing optional
(ADR 0104).

## Left to the builder

Names of the audit tests and the report format of P3 and P4; which of the P2 steps reuse existing code.
