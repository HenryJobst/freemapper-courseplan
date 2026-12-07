# 0006. Dependencies at least two weeks old

Date: 2026-11-08
Status: Accepted

## Context

freemapper and freemapper-print only use crate versions that are at least two weeks old. The suite shares
tooling and many crates.

## Decision

Every dependency version must be at least two weeks old. Where a newer release is younger, the project pins the
older version exactly, in `Cargo.toml` or in `Cargo.lock`. The first `Cargo.lock` comes from freemapper-print, so
shared crates start at versions already checked there.

Amendment 2026-11-09: the suite's own crates (freemapper-core) are exempt. This app may pin a core release on
the day it appears (core ADR 0004).

Amendment 2026-12-07: a release that fixes a RustSec advisory may be taken on the day it appears (ADR 0110).

## Consequences

- Every lock file change needs a check against this rule.
- Cost if wrong: fixes from the newest releases arrive up to two weeks later.

Source: freemapper-print ADR 0006; freemapper ADR 0012.
