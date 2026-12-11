# 0113. Course reports

Date: 2026-12-11
Status: Accepted

## Context

The reports are the course summary, the control cross-reference, the leg lengths and the control and leg load
*(user, spec)*. The three rules below are *(Claude's call)*.

## Decision

- A crossing point does not split a leg in the leg length and leg load reports. The leg runs from the start or a
  control through the crossing point to the next control or the finish, because a setter measures from control to
  control.
- A score course counts its load for each of its controls. No runner has to visit all of them, so a load that
  includes a score course is an upper bound.
- Report lengths are whole metres. The length in the course summary is the length override when one is set. The
  text tables of the command line show the same values in kilometres.

## Consequences

A kilometre value in a report table can differ by 0.001 km from `list courses`, which does not round to metres
first.
