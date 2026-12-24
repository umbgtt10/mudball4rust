# ADR-SyntaxNotAnIndex

## Status

- **Status:** Accepted (the owner, 2026-12-24)
- **Date:** 2026-12-23

## Context

A module graph can be read from a semantic index (rust-analyzer, as `cargo-modules` does) or from the syntax of each
file's `use` lines (syn). An index resolves every path; syntax sees only what the file writes.

## Decision

The graph is read with syn from each member's `src/`: every `use crate::`, `super::` and `self::` line is an edge to
the longest prefix of its path that is a module file, under every `cfg`.

## Forcing constraints / Evidence

- **The family's rules make the `use` lines the whole graph.** stern4rust refuses re-export modules, so a path names
  the module that defines its item, and refuses fully qualified paths, so no reference to another module bypasses a
  `use`. A glob import still names its module.
- **An index costs a rust-analyzer load per crate:** 41 loads for the largest workspace measured, in gates the owner
  already finds slow. syn reads a workspace in seconds.
- **The union of every `cfg`** is what a gate should judge: a feature must not hide a loop, and syntax sees every arm.

## Rejected alternatives

- **rust-analyzer's index:** right in a code base that re-exports, which the family's does not; slow everywhere.
- **Plain text matching:** misses grouped and nested `use` trees, which syn parses.
