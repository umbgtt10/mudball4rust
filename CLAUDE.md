# mudball4rust

## Meaning

`mudball4rust` is a `cargo` subcommand that keeps a Rust workspace from turning
into a **big ball of mud**. It holds every dependency -- between the files of a
crate and between a workspace's crates, dev-dependencies included -- to one
strict DAG that follows the folder tree: each is judged at the lowest folder
holding both ends, a subfolder never depends on its parent's own files, and no
folder's entries depend on each other in a loop. It ranks the DAGs by NCCD,
each crate's and the workspace's held to a ratchet.

The repository is a workspace. `crates/core/` publishes as
`mudball4rust-core`, library `mudball4rust`: the graph, the projection, the
components, the figures, the baseline -- `no_std`, safe, free of every
technology. `crates/cli/` publishes as `cargo-mudball4rust`: the command line,
`cargo metadata`, the syn reader and the reports. `validation/` runs the built
subcommand over `fixture/`, a workspace of its own holding one case each;
`xtask/` runs the gates.

`docs/DESIGN.md` is the design, proposed on 2026-12-23 and settled on
2026-12-24 -- decisions M1 to M10 -- and `docs/PLAN.md` the slices that build
it, each with its tests; `docs/ADRs/` holds the decisions and what forced them,
and `docs/OPEN_POINTS.md` what is still open -- nothing since M11 closed on
2026-12-25, founded as octopus4rust. Read them before changing anything.

## Boundary Rule

This repository is **SELF-CONTAINED**.

The LLM **SHALL NOT cross its boundaries without asking**.

That means:
- do not inspect, edit, or rely on files outside `mudball4rust/` unless the
  user explicitly asks
- do not pull assumptions from sibling repositories or crates
- do not propose cross-repository changes by default

Running the tool over another workspace reads it and never writes to it.

## Quality Gates

Every change passes both stages:

`just stage1` -- formatting, clippy over every target, the tests; cargo
built-ins only.
`just stage2` -- `cargo xtask stage2`, on serge4rust: stern4rust, grout4rust
and shuck4rust over every package, cargo-shear, cargo-octopus4rust -- no struct
refused at its defaults, so no baseline file -- cargo-mudball4rust -- the
installed release, held to the folder tree as one DAG against
`mudball4rust-baseline.json`, which holds no offence, only the figures -- a
boundary gate holding the core to `no_std`, `forbid(unsafe_code)` and no dependency, dry4rust against
`dry4rust-baseline.json`, crap4rust and every tier of coverage over the two
published crates, twin4rust, iceberg4rust, and cargo-deny last.

CI runs the same two commands on Linux, Windows and macOS. Every commit message
carries the two published crates' grip and braintax, written in by
`.githooks/commit-msg`: `just hooks`, once a clone.

## Strict Rules

### Test preservation

**NEVER remove a test without explicitly asking the user first.**

### Assertion integrity

**NEVER relax a test assertion without explicitly asking the user first.**

### Test first

Every change starts with a test seen failing for the reason expected.

### No ignored tests, no regression files

No `#[ignore]`. `*.proptest-regressions` files are never committed.

### What only the owner does

Merging into `main`, publishing, tagging, re-recording a baseline, changing an
ADR, adding a dependency to `core`, reserving a crate name.

## User coding standards

- one object per file; a record -- public fields and derives, no behaviour --
  is a file of its own and has no test of its own
- do not use fully qualified paths; use `use` imports instead
- no re-export modules: every `use` names the module that defines the item
- integration tests only, under each crate's `tests/`, or `validation/tests/`
  when the subject is the whole tool
- no unnecessary comments in code
- no `&mut` input parameters; prefer return values (`&mut self` is allowed in
  traits and impl blocks)
- all dependencies injected through the single constructor, as traits where a
  test needs a fake
- only use `pub mod` in `mod.rs` and `lib.rs`
- one test file per source file, named `<source file name>_tests.rs`
- in `all_tests.rs`, reference test files one by one without `#[path = ...]`
- AAA (`Arrange`, `Act`, `Assert`) in tests, blank lines between the sections;
  `// Arrange & Act` or `// Act & Assert` where two merge
- the header of `docs/header.txt` on every Rust source file
- **test naming**: `<method>_<description>_<outcome>` where `<method>` is the
  function called in the Act section
