# mudball4rust

A cargo subcommand that keeps a Rust workspace from turning into a **big ball of
mud**: modules that all reach one another, so that a change anywhere can reach
everywhere. Cargo refuses a cycle between crates' normal dependencies, but the
compiler never refuses one between the modules of a crate, and a dev-dependency
lets crates loop as well.

It holds every dependency -- between the files of a crate and between a
workspace's crates, dev-dependencies included -- to one strict DAG that follows
the folder tree: each is judged at the lowest folder holding both ends, a
subfolder never depends on its parent folder's own files, and no folder's
entries depend on each other in a loop, so every folder reads as a small DAG and
no cycle can form anywhere. It ranks the DAGs by how much of the design each
part depends on (NCCD, normalised against a balanced tree of the same size, each
file counted as its functions), held to a ratchet, so that a change may untangle
a crate or a workspace but not tangle it further. Each offence beyond a recorded
baseline is refused, with the imports or dependencies that make it named. Every
figure comes with its breakdown -- each file's, each loop's and each import's
share -- and a proposed move can be scored before it is made, so that a coding
agent knows what makes the score and what would lower it.

The design is [`docs/DESIGN.md`](docs/DESIGN.md), with its decisions in
[`docs/ADRs/`](docs/ADRs/README.md) and what is still open in
[`docs/OPEN_POINTS.md`](docs/OPEN_POINTS.md).

## Install

```sh
cargo install cargo-mudball4rust
```

## Use

```sh
cargo mudball4rust [--manifest-path <Cargo.toml>] [--json] [--write-baseline]
```

It reads the workspace through `cargo metadata` and every crate's sources with
syn, and never changes a file of it but the baseline, and that only when asked.
Each offence is printed with the imports or dependencies that make it, then a
summary of what is new, grown or risen against the baseline and what is held,
stale or fallen. `--json` prints the whole report instead: the offences, each
crate's figures and their breakdown, and the verdict.

- **`mudball4rust-baseline.json`**, beside the manifest, records the offences
  and figures a workspace already has. `--write-baseline` records the present
  ones. A run fails on an offence the baseline does not hold, a loop grown
  beyond its recorded members, or a figure risen above its record; one gone is
  reported stale, one fallen is reported, so that the baseline can be
  re-recorded lower.
- **`mudball4rust.toml`**, beside the manifest, may exclude paths below the
  workspace root -- generated code, say: `exclude = ["/generated/"]` leaves out
  every member and file whose path contains it. Any other key is refused.

### Scoring a move before it is made

```sh
cargo mudball4rust what-if <edit>...
```

Each edit names files as `<crate>:<path below its sources>`, applied in order:
`--without <file> <file>` drops an import, `--move <file> <folder>` moves a file
(`.` for the crate's root), `--merge <file> <file>` merges the second into the
first, and `--split <file> <function>...` takes the named functions into
`<file>_split.rs`. It reports the offences the moves remove and add and the
figures that fall or rise, and changes no file.

### Exit codes

| code | meaning |
|---|---|
| 0 | no offence beyond the baseline; a what-if that adds none and raises no figure |
| 2 | an offence beyond the baseline; a what-if that adds one or raises a figure |
| 1 | it could not judge: a manifest, a source, the configuration or the baseline it cannot read |

The name is Brian Foote and Joseph Yoder's *Big Ball of Mud* (1997).

## Licence

MIT -- see [`LICENSE`](LICENSE).
