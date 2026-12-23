# mudball4rust

A cargo subcommand that keeps a Rust workspace from turning into a **big ball of
mud**: modules that all reach one another, so that a change anywhere can reach
everywhere. Cargo refuses a cycle between crates' normal dependencies, but the
compiler never refuses one between the modules of a crate, and a dev-dependency
lets crates loop as well.

It will refuse every cycle between the modules of a crate beyond a recorded
baseline, naming the imports that close each one so it can be broken without a
search; report the loops between crates that run through dev-dependencies; and
measure how entangled each crate's module graph is -- how much of the crate each
module reaches, against a balanced tree of the same size -- held to a ratchet, so
that a change may untangle a crate but not tangle it further.

**In development.** This release reserves the names: `cargo-mudball4rust`, the
subcommand, and `mudball4rust-core`, the library it will be built from. Neither
checks anything yet, and the subcommand fails on purpose, so no gate can take it
for a pass.

The name is Brian Foote and Joseph Yoder's *Big Ball of Mud* (1997).

## Licence

MIT -- see [`LICENSE`](LICENSE).
