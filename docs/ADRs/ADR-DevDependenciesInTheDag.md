# ADR-DevDependenciesInTheDag

## Status

- **Status:** Accepted (the owner, 2026-12-24)
- **Date:** 2026-12-23

## Context

Cargo refuses a loop between crates through normal or build dependencies, but a dev-dependency can close one: a
crate's tests may depend on a crate that depends on it. The owner's notes ask that circular dependencies be forbidden
at every level where Rust lets them in, and the owner, asked whether dev loops should be allowed: fold them in -- a
strict DAG first, then a metric to rank DAGs.

## Decision

Dev-dependencies are judged like every other dependency, at both scales of the folder rule. A loop through one is
refused like any other, against the baseline; no list allows one. The principle that breaks them: test support sits
below what it tests -- a crate's tests depend only on crates that do not depend on it.

## Forcing constraints / Evidence

- **A dev loop does not break the build, which is all that argued for it.** With tests in `tests/`, each test target
  is a crate of its own, so the compiler sees a chain, and no test links a second copy of its own crate.
- **It breaks what a crate's tests are for.** Measured: 1, 14 and 2 dev edges close a loop in the platform and the two
  protocol workspaces; 1, 9 and 1 crates have tests that build crates depending on them. Protocol A's kernel crate
  needs 2 of the workspace's crates, and its tests build 13 more, 10 of them built on the kernel: a change above it
  breaks or recompiles its suite.
- **It hides a crate that depends on everything:** protocol A's fixtures crate depends on 11 crates, while the
  kernel's tests take builders and doubles from it that need little beyond the types crate.
- **It blocks the splits the folder rule predicts:** a crate whose tests need crates that need it cannot be lifted out
  on its own.
- **It inflates the ranking:** folded in, the loops roughly double a workspace's crate-level NCCD (protocol A, 2.54 to
  4.81), which section 10 of the design needs on a DAG.

## Rejected alternatives

- **Loops allowed by a declared list** (this ADR's first draft): keeps the costs above, by name, for good.
- **Dev loops reported only:** a new loop passes unnoticed, and the folder rule cannot judge dev-dependencies at all.
- **Every dev loop refused with no baseline,** as `cargo-ensure-no-cyclic-deps` does: right in the end, red today, and
  red until the last of 17 edges is gone.
