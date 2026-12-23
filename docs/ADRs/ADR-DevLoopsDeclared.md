# ADR-DevLoopsDeclared

## Status

- **Status:** Proposed
- **Date:** 2026-12-23

## Context

Cargo refuses a loop between crates through normal or build dependencies, but a dev-dependency can close one: a
crate's tests may depend on a crate that depends on it. The owner's notes ask that circular dependencies be forbidden
at every level where Rust lets them in, dev-dependencies included.

## Decision

A loop between a workspace's crates through dev-dependencies is refused unless `mudball4rust.toml` declares it, by its
crates and a reason.

## Forcing constraints / Evidence

- **Every loop measured is deliberate.** The platform workspace: its contract crate and the in-memory adapters, the
  contracts checking the adapters and the adapters' tests running the contracts. Protocol A: an 18-crate group closed
  by 34 dev edges, through a shared fixtures crate, a contracts crate and a signing adapter, and a deployment with its
  scenarios' crate. Protocol B: a group of four.
- **They are harmless where tests live in `tests/`.** An integration test links its crate's library once; a dev loop's
  danger -- a unit test inside `src/` linking a second copy of its own crate -- cannot arise.
- **An undeclared loop is still worth refusing:** a production crate's tests reaching into a deployment is a loop
  nobody chose.

## Rejected alternatives

- **Every dev loop refused,** as `cargo-ensure-no-cyclic-deps` does: it refuses the family's fixtures and contracts on
  the first run.
- **Dev loops reported only:** a new, accidental loop passes unnoticed.
