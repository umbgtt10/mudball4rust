# mudball4rust

A cargo subcommand that keeps a Rust workspace from turning into a **big ball of
mud**: modules that all reach one another, so that a change anywhere can reach
everywhere. Cargo refuses a cycle between crates' normal dependencies, but the
compiler never refuses one between the modules of a crate, and a dev-dependency
lets crates loop as well.

It will judge every import between the files of a crate at the lowest folder
holding both: a subfolder never imports its parent folder's own files, and no
folder's entries import each other in a loop -- so every folder reads as a
small DAG, and no cycle between modules can form. It will refuse a loop between
crates through dev-dependencies unless it is declared, and measure how
entangled each crate's module graph is -- how much of the crate each module
reaches, against a balanced tree of the same size -- held to a ratchet, so that
a change may untangle a crate but not tangle it further. Each offence beyond a
recorded baseline is refused, with the imports that make it named.

The design is [`docs/DESIGN.md`](docs/DESIGN.md), proposed on 2026-12-23, with
its decisions in [`docs/ADRs/`](docs/ADRs/README.md).

**In development.** This release reserves the names: `cargo-mudball4rust`, the
subcommand, and `mudball4rust-core`, the library it will be built from. Neither
checks anything yet, and the subcommand fails on purpose, so no gate can take it
for a pass.

The name is Brian Foote and Joseph Yoder's *Big Ball of Mud* (1997).

## Licence

MIT -- see [`LICENSE`](LICENSE).
