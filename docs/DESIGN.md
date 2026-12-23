# mudball4rust -- design

- **Status:** Proposed. Section 3 is the owner's; decisions M1 to M7 (section 14) are open for the owner.
- **Date:** 2026-12-23

## 1. What it guards against

A **big ball of mud** (Brian Foote and Joseph Yoder, 1997): a code base whose modules all reach one another, so that a
change anywhere can reach everywhere. Rust lets it in at two places the compiler never refuses:

| level | does Rust allow a loop? | notes |
|---|---|---|
| the modules of one crate | yes, freely | `use` runs in any direction and nothing complains |
| crates, normal and build dependencies | no | Cargo refuses the build |
| crates, dev-dependencies | yes | a crate's tests may depend on a crate that depends on it |

A loop is the extreme. The shape short of it matters as much: a crate whose files import every which way across its
folders can be free of loops and still be readable only whole. mudball4rust judges both, from the folder tree the code
already has.

## 2. Why nothing else catches it

- **The compiler:** the first and third rows above are legal Rust.
- **The family's gates:** each workspace's boundary gate judges crates against layers -- which crate may depend on
  which -- and stern4rust, grout4rust and shuck4rust judge files and items, dry4rust duplication. None reads the import
  graph inside a crate.
- **The tools that exist** (from the owner's notes):

| tool | what it does | why it is not enough here |
|---|---|---|
| cargo-modules | `dependencies --acyclic` fails on a crate's module loop and draws it | loads rust-analyzer once per crate, 41 times in the largest workspace measured; loops only |
| crawk | finds module loops and explains each edge by the references behind it | loops only; no gate, no baseline |
| cargo-ensure-no-cyclic-deps | refuses crate loops, dev-dependencies included | fails at once on the family's deliberate dev loops (section 9) |
| cargo-cycles | loops between crates and between modules | a ban with no baseline to burn down |
| layered-crate | modules checked against layers declared in a `Layerfile.toml` | a second declaration of what the folders already say |

None judges direction from the folder tree, none holds a baseline as a ratchet, none reports the family's way.

## 3. Settled by the owner

- **2026-12-22, the notes this design starts from:** forbid circular dependencies at every level where Rust lets them
  in, and measure the dependency graph, so that its shape can be tracked across commits as the grip/braintax ratio
  is. The trigger: a circular dependency found in the code by chance, which no gate in the suite had caught.
- **2026-12-23, the name:** mudball4rust. `cargo-mudball4rust` and `mudball4rust-core` reserved at 0.0.1.
- **2026-12-23, the direction:** dependencies forced by the folder structure -- an outer file may reference files on
  its own level or inside its subfolders, never the other way round.
- **2026-12-23, the requirement:** a solution that matches the folder structure, fosters highly intuitive DAGs and is
  consistent with the family's other rules. Sections 4 to 7 are the proposal answering it.

## 4. The rule: every folder is a small DAG

Each import between two files of a crate's `src/` is judged at the **lowest folder holding both**, between the two
**entries** of that folder -- one of its own files, or one of its subfolders -- that contain them. At that folder:

1. **Its own files may import its subfolders.** The outer composes the inner.
2. **A subfolder never imports the folder's own files.** The inner never reaches out.
3. **Entries of one kind import each other one way only.** Files with files, subfolders with subfolders, never in a
   loop.

`lib.rs` and `mod.rs` register modules and are not judged; a `mod` line is not an import.

```text
src/
  lib.rs
  model/            the data model, below the contracts
  traits/           the contracts: import model/
  store/            an implementation: imports traits/ and model/
  node/
    node.rs         composes: imports dispatching/ and recovery/
    recovery/       may import dispatching/ and parts/, never node.rs
    dispatching/    may import parts/, never recovery/ once recovery/ imports it
    parts/          what recovery/ and dispatching/ share, below both
```

`node/recovery/admission.rs` importing `traits/storage.rs` is judged at `src/`, as `node/` importing `traits/`: two
subfolders, allowed while `traits/` imports nothing of `node/`. Importing `node/node.rs` is judged at `node/`, as
`recovery/` importing a file of its parent: refused.

Each folder is reported as its entries in levels, its own files first:

```text
node/
  0  node.rs
  1  recovery/
  2  dispatching/
  3  parts/
```

## 5. Why this form

- **A deep file takes its folders' place.** The direction as first stated judges a file by the folder it sits in, so
  `node/recovery/admission.rs` importing `traits/storage.rs` reaches up. Judged at the lowest common folder, it is
  `node/` importing its sibling `traits/`. That is what makes the owner's direction fit the family's `traits/` layout
  instead of refusing it.
- **The forms measured and not taken** (section 8). Judged by the file's own folder, the direction refuses 30 to 40%
  of today's imports, most of them by design: every implementation's import of its trait, and a component's pieces
  borrowing the record of its parts one folder up. Refusing only the imports that reach across into a neighbouring
  folder's subtree still refuses 14 to 23%, and lets loops through.

## 6. What it gives

- **Every folder reads as a short list of layers** (section 4): the folder tree is the picture of the design.
- **It is the cycle ban.** If no folder's entries loop, no files can: a loop of files has a lowest folder holding them
  all, its files lie in two or more of that folder's entries, and walking the loop walks between those entries -- a
  loop at that folder. One rule, not a cycle ban beside a direction rule.
- **It predicts crate splits.** A subfolder never imports its parent's files, and its siblings import it one way only,
  so any subfolder can be lifted into a crate of its own and the crate graph stays free of loops.
- **It needs no configuration.** The folder tree is the declaration; no layer file to keep in step beside it.
- **It is the boundary gate's principle, one scale down.** Across a workspace, folders are layers and a crate depends
  only downwards; inside a crate, the same.

## 7. How it fits the family's rules

- **The contract in `traits/`, the data model beside it, the implementation in an area of its own** -- trait first,
  data model second, implementation third. Under the rule this is literally a DAG: implementation, then `traits/`,
  then the data model. The platform workspace's two folder loops today are exactly this rule broken: `traits/` files
  importing failure and outcome records from `harness/`, the data model living inside the implementation area.
- **One object per file:** files are the graph's nodes.
- **Registries of `pub mod` only, and no re-export modules:** no facade is needed. Every import names the file that
  defines the item and is judged by where that file sits.
- **Every dependency injected through the single constructor:** the file that constructs and injects sits above the
  parts it injects.
- **Its place in the gates:** right after stern4rust, whose fixes are renames and moves, beside dry4rust.

## 8. Measured

By a probe reading each crate's `use crate::`, `super::` and `self::` lines -- an approximation of section 11 -- over
the family's platform workspace and its two protocol workspaces (2026-12-22 and 2026-12-23):

| | platform | protocol A | protocol B |
|---|---|---|---|
| modules | 448 | 1,338 | 863 |
| module loops | 0 | 13 | 11 |
| modules caught in one | 0 | 51 | 33 |
| imports between files | 532 | 2,096 | 1,245 |

What each form refuses of those imports:

| form | platform | protocol A | protocol B |
|---|---|---|---|
| a file never imports above its own folder (the direction as first stated) | 40% | 32% | 30% |
| the same, with `traits/` importable from anywhere | 30% | 30% | 27% |
| only imports reaching across into a neighbouring subtree refused | 23% | 14% | 21% |
| **section 4: a subfolder importing its parent's own files** | **6%** | **16%** | **6%** |
| **section 4: folders whose entries loop** | **2** | **27** | **20** |

Most of section 4's offences are files to move:

- **A component's shared parts.** In protocol A's node crate, the pieces under one folder import the record of the
  component's parts, its effect types and its facts from the component's own files, about 55 imports. Those files
  move into a subfolder below the pieces.
- **A deployment's cluster.** Scenario helpers in subfolders import their deployment's cluster from the crate's root;
  the cluster moves into a folder of its own.
- **The platform's data model.** The records `traits/` uses move out of `harness/` into a folder below `traits/`.

A few are real loops, each a small redesign with no behaviour change: two pieces of one component that call each
other (protocol A's largest module loop, 14 modules, 24 before its last restructuring); a state type and its log
records; a validation and its validators; protocol B's message routers.

## 9. Loops between crates

Cargo refuses a loop through normal or build dependencies; only a dev-dependency can close one. Measured:

- **the platform:** one group, its contract crate and the in-memory adapters -- the contracts check the adapters, and
  the adapters' tests run the contracts;
- **protocol A:** an 18-crate group closed by 34 dev edges -- a shared fixtures crate depending on the crates whose
  tests use it, a contracts crate, a signing adapter -- and a 2-crate one, a deployment and its scenarios' crate;
- **protocol B:** a group of four.

Every one is deliberate, and harmless where tests live in `tests/`: an integration test links its crate's library
once, so the danger of a dev loop -- a unit test inside `src/` linking a second copy of its own crate, "expected
`Block`, found `Block`" -- cannot arise.

So **a loop through dev-dependencies is refused unless declared**, in `mudball4rust.toml`, each loop by its crates and
a reason. The owner's "at every level" holds: a new loop fails -- a production crate's tests reaching into a
deployment, say -- while the fixtures and contracts loops are allowed by name. The direction between crates stays the
boundary gates'.

## 9a. The same rule between crates

The folder rule applies one scale up, to a workspace's crates: each normal or build dependency between two members is
judged at the lowest folder holding both crates' folders, between that folder's entries. No folder's entries depend
on each other in a loop -- `protocol/adapters/` and `protocol/bookkeepers/` may not depend on each other both ways,
even where no two crates loop -- and a crate nested inside another crate's folder never depends on the enclosing
crate. Dev-dependencies are not judged here: they go through section 9's declared loops, or the deliberate ones would
loop every workspace's folders.

Measured over the three workspaces' manifests (2026-12-23):

| | platform | protocol A | protocol B |
|---|---|---|---|
| crates | 26 | 41 | 32 |
| normal and build dependencies between them | 45 | 224 | 95 |
| folders whose entries loop, normal and build only | 0 | 0 | 1 |
| the same, dev-dependencies included | 1 | 3 | 1 |

Protocol B's one loop is a real inconsistency: in `protocol/`, a bookkeeper depends on an infrastructure adapter,
while two signing adapters depend on a bookkeeper whose port they implement. Cargo accepts it, and so does the
workspace's boundary gate, whose rules are declared per crate rather than per folder. The fix is a burn-down's:
the adapter the bookkeeper uses moves to a folder of its own below both, or what the bookkeeper takes from it moves.

The boundary gates stay: they declare what folders cannot say -- that bookkeepers never depend on each other at all,
that no crate carries a protocol's name, which layers are `no_std`. The folder rule adds the direction the folders
imply, with nothing to declare.

## 10. Measuring the graph

- **NCCD per crate, held to a ratchet.** The normalised cumulative component dependency (Lakos): over the crate's
  modules, the sum of how many modules each reaches, divided by the same sum for a balanced binary tree of the
  crate's size. It is size-aware and separates what matters: the platform's crates at or below 1.1; protocol A's node
  crate 2.96 (3.56 before its last restructuring), its in-memory deployment 2.29, its recovery 1.85. Gated as a
  ratchet against the recorded figure, as dry4rust's and stingy4rust's baselines work -- a change may lower it, never
  raise it -- rather than against an absolute threshold nobody knows how to set.
- **Propagation cost** (MacCormack, Rusnak and Baldwin): the same reach over the square of the crate's size. Reported,
  not gated: the square punishes small crates (a 2-module crate scores 0.75).
- **Martin's metrics per crate** -- instability, abstractness, distance from the main sequence: reported, not gated.
  Under one object per file a file is a trait or not, so at file level they degenerate; per crate, distance flags the
  types crates as stable and concrete, which is right for a crate of records.

These are the figures the owner's notes ask to track across commits.

## 11. How the graph is read

- **syn over each member's `src/`, not rust-analyzer** ([ADR-SyntaxNotAnIndex](ADRs/ADR-SyntaxNotAnIndex.md)). The
  family's code makes the `use` lines the whole graph: stern4rust refuses re-export modules and fully qualified paths,
  so every reference to another module of the crate is a `use crate::`, `super::` or `self::` line naming the
  defining module. A glob import still names its module.
- **An import's target** is the longest prefix of its path that is a module file; the item named inside is not needed.
- **Every `cfg` counts:** the graph is the union of every configuration, so a feature cannot hide a loop.
- **Not read:** `tests/` (crates of their own, mirrored by twin4rust's gate), generated sources (path patterns, as
  dry4rust's `--exclude`), `build.rs`.
- **The members and their dependencies**, dev-dependencies included, from `cargo metadata`.

## 12. Configuration, baseline, report

- **`mudball4rust.toml`** beside the workspace's manifest: the declared dev loops (section 9) and the excluded paths;
  nothing else.
- **`mudball4rust-baseline.json`**: the offences accepted when the gate arrived -- each refused import by its two
  files, each folder loop by its folder and entries -- and each crate's NCCD. A run fails on an offence the baseline
  does not hold, a loop that grows, or an NCCD above its figure. An offence gone is reported stale, and dropped when
  the baseline is re-recorded -- at the owner's word, as every baseline in the family.
- **Exit codes**, as the family's: 0 nothing beyond the baseline, 2 offences found, 1 could not run.
- **Report**, text and JSON: each offence with the imports that make it, by file and line, and the move that breaks it
  (the shared part placed below both); each folder's levels; each crate's NCCD, propagation cost and Martin's figures;
  the dev loops, declared or not.

## 13. Architecture

The family's shape: a technology-free core and a shell.

- **`mudball4rust-core`** (library `mudball4rust`), `no_std`, no dependencies, `#![forbid(unsafe_code)]`: the graph,
  each import's projection onto its folder, strongly connected components (Tarjan), the levels, NCCD and the other
  figures, the baseline and its comparison, the report's model. Plain data in, verdicts out.
- **`cargo-mudball4rust`** (library `mudball4rust_cli`), the shell: the command line; the members from `cargo
  metadata`; the syn reader; configuration (TOML), baseline (JSON), the text and JSON reports; its gates through
  serge4rust.
- **`validation/`** runs the built subcommand over `fixture/`: a small workspace with one case each -- a clean tree, a
  subfolder importing its parent's file, a loop between two files, a loop between two folders with no loop between
  files, a loop behind a `cfg`, a glob import, a declared and an undeclared dev loop.

## 14. Decisions for the owner

- **M1. Section 4's rule, gated against a baseline**
  ([ADR-EveryFolderASmallDag](ADRs/ADR-EveryFolderASmallDag.md)). Recommended. The alternatives: the direction as
  first stated, against a baseline (30 to 40% of today's imports); the rule reported, not gated.
- **M2. A dev loop refused unless declared** ([ADR-DevLoopsDeclared](ADRs/ADR-DevLoopsDeclared.md)). Recommended. The
  alternative: dev loops reported only.
- **M3. NCCD per crate as a ratchet; propagation cost and Martin's metrics reported**
  ([ADR-EntanglementAsARatchet](ADRs/ADR-EntanglementAsARatchet.md)). Recommended.
- **M4. syn, not rust-analyzer** ([ADR-SyntaxNotAnIndex](ADRs/ADR-SyntaxNotAnIndex.md)). Recommended.
- **M5. Where it runs:** stage 2, right after stern4rust and beside dry4rust, in each workspace through serge4rust.
  Recommended.
- **M6. How the workspaces take it:** the platform workspace brought to zero first (32 imports, 2 loops), so its
  baseline starts empty; the protocol workspaces baselined, then burned down in batches of their own with no behaviour
  change, protocol A's largest loop first. Recommended.

- **M7. The folder rule between a workspace's crates too** (section 9a), on normal and build dependencies, against the
  same baseline. Recommended.

## 15. How it is built

Slices, each gated on its own; a plan with each slice's tests follows the owner's decisions.

0. The gates (serge4rust), the hooks and CI; the fixture's skeleton.
1. The core: the graph, the projection, the components, the levels -- over hand-built graphs.
2. The figures: NCCD, propagation cost, Martin's metrics.
3. The shell: `cargo metadata` and the syn reader -- validated over the fixture.
4. Dev loops and configuration; the baseline, the reports, the exit codes. Release 0.1.0.
5. The workspaces take it (M6).

## 16. Not in the first release

- **Declared direction rules beyond the folder tree** -- grout4rust's, where the family's design rules live.
- **A line in each commit message** beside grip and braintax.
- **A drawing of each folder's DAG** (Graphviz or Mermaid).
- **Declared rules between crates:** the boundary gates hold them.
