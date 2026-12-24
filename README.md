# mudball4rust

A cargo subcommand that keeps a Rust workspace from turning into a **big ball of
mud**: modules that all reach one another, so that a change anywhere can reach
everywhere. Cargo refuses a cycle between crates' normal dependencies, but the
compiler never refuses one between the modules of a crate, and a dev-dependency
lets crates loop as well.

It will hold every dependency -- between the files of a crate and between a
workspace's crates, dev-dependencies included -- to one strict DAG that follows
the folder tree: each is judged at the lowest folder holding both ends, a
subfolder never depends on its parent folder's own files, and no folder's
entries depend on each other in a loop, so every folder reads as a small DAG and
no cycle can form anywhere. It will rank the DAGs by how much of the design each
part depends on (NCCD, normalised against a balanced tree of the same size),
held to a ratchet, so that a change may untangle a crate or a workspace but not
tangle it further. Each offence beyond a recorded baseline is refused, with the
imports or dependencies that make it named. Every figure comes with its
breakdown -- each file's, each loop's and each import's share -- and a proposed
move can be scored before it is made, so that a coding agent knows what makes
the score and what would lower it.

The design is [`docs/DESIGN.md`](docs/DESIGN.md), proposed on 2026-12-23, with
its decisions in [`docs/ADRs/`](docs/ADRs/README.md).

**In development.** This release reserves the names: `cargo-mudball4rust`, the
subcommand, and `mudball4rust-core`, the library it will be built from. Neither
checks anything yet, and the subcommand fails on purpose, so no gate can take it
for a pass.

The name is Brian Foote and Joseph Yoder's *Big Ball of Mud* (1997).

## Licence

MIT -- see [`LICENSE`](LICENSE).
