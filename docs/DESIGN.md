# mudball4rust -- design

- **Status:** Proposed. Section 3 is the owner's; decisions M1 to M8 (section 15) are open for the owner.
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
folders can be free of loops and still be readable only whole. mudball4rust holds every dependency -- between files,
between crates, dev-dependencies included -- to one strict DAG that follows the folder tree, and ranks DAGs by how much
of the design each part depends on.

## 2. Why nothing else catches it

- **The compiler:** the first and third rows above are legal Rust.
- **The family's gates:** each workspace's boundary gate judges crates against layers -- which crate may depend on
  which -- and stern4rust, grout4rust and shuck4rust judge files and items, dry4rust duplication. None reads the import
  graph inside a crate, and none judges a dev-dependency's direction.
- **The tools that exist** (from the owner's notes):

| tool | what it does | why it is not enough here |
|---|---|---|
| cargo-modules | `dependencies --acyclic` fails on a crate's module loop and draws it | loads rust-analyzer once per crate, 41 times in the largest workspace measured; loops only |
| crawk | finds module loops and explains each edge by the references behind it | loops only; no gate, no baseline |
| cargo-ensure-no-cyclic-deps | refuses crate loops, dev-dependencies included | crates only; no baseline to burn down, so it fails today's workspaces and stays red |
| cargo-cycles | loops between crates and between modules | a ban with no baseline; no direction, no ranking |
| layered-crate | modules checked against layers declared in a `Layerfile.toml` | a second declaration of what the folders already say |

None judges direction from the folder tree, none holds a baseline as a ratchet, none ranks one DAG against another.

## 3. Settled by the owner

- **2026-12-22, the notes this design starts from:** forbid circular dependencies at every level where Rust lets them
  in, and measure the dependency graph, so that its shape can be tracked across commits as the grip/braintax ratio
  is. The trigger: a circular dependency found in the code by chance, which no gate in the suite had caught.
- **2026-12-23, the name:** mudball4rust. `cargo-mudball4rust` and `mudball4rust-core` reserved at 0.0.1.
- **2026-12-23, the direction:** dependencies forced by the folder structure -- an outer file may reference files on
  its own level or inside its subfolders, never the other way round.
- **2026-12-23, the requirement:** a solution that matches the folder structure, fosters highly intuitive DAGs and is
  consistent with the family's other rules. Sections 4 to 8 are the proposal answering it.
- **2026-12-23, dev-dependencies:** folded in -- a strict DAG first, then a metric to rank DAGs. Sections 9 and 10.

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

## 5. The same rule between crates

One scale up, each dependency between two members of a workspace -- normal, build or dev -- is judged at the lowest
folder holding both crates' folders, between that folder's entries. No folder's entries depend on each other in a loop
-- `protocol/adapters/` and `protocol/bookkeepers/` may not depend on each other both ways, even where no two crates
loop -- and a crate nested inside another crate's folder never depends on the enclosing crate.

The boundary gates stay: they declare what folders cannot say -- that bookkeepers never depend on each other at all,
that no crate carries a protocol's name, which layers are `no_std`. The folder rule adds the direction the folders
imply, with nothing to declare.

## 6. Why this form

- **A deep file takes its folders' place.** The direction as first stated judges a file by the folder it sits in, so
  `node/recovery/admission.rs` importing `traits/storage.rs` reaches up. Judged at the lowest common folder, it is
  `node/` importing its sibling `traits/`. That is what makes the owner's direction fit the family's `traits/` layout
  instead of refusing it.
- **The forms measured and not taken** (section 11). Judged by the file's own folder, the direction refuses 30 to 40%
  of today's imports, most of them by design: every implementation's import of its trait, and a component's pieces
  borrowing the record of its parts one folder up. Refusing only the imports that reach across into a neighbouring
  folder's subtree still refuses 14 to 23%, and lets loops through.

## 7. What it gives

- **Every folder reads as a short list of layers** (section 4): the folder tree is the picture of the design.
- **It is the cycle ban.** If no folder's entries loop, no files can: a loop of files has a lowest folder holding them
  all, its files lie in two or more of that folder's entries, and walking the loop walks between those entries -- a
  loop at that folder. The same holds for crates. One rule, not a cycle ban beside a direction rule.
- **It predicts crate splits.** A subfolder never imports its parent's files, and its siblings import it one way only,
  so any subfolder can be lifted into a crate of its own -- its tests with it -- and the crate graph stays a DAG.
- **It needs no configuration.** The folder tree is the declaration; no layer file to keep in step beside it.
- **It is the boundary gate's principle, at every scale.** Across a workspace, folders are layers and a crate depends
  only downwards; inside a crate, the same.

## 8. How it fits the family's rules

- **The contract in `traits/`, the data model beside it, the implementation in an area of its own** -- trait first,
  data model second, implementation third. Under the rule this is literally a DAG: implementation, then `traits/`,
  then the data model. The platform workspace's two folder loops today are exactly this rule broken: `traits/` files
  importing failure and outcome records from `harness/`, the data model living inside the implementation area.
- **One object per file:** files are the graph's nodes.
- **Registries of `pub mod` only, and no re-export modules:** no facade is needed. Every import names the file that
  defines the item and is judged by where that file sits.
- **Every dependency injected through the single constructor:** the file that constructs and injects sits above the
  parts it injects.
- **Integration tests only, under `tests/`:** a crate's tests are part of what the crate depends on, so they join its
  place in the DAG (section 9).
- **Its place in the gates:** right after stern4rust, whose fixes are renames and moves, beside dry4rust.

## 9. Dev-dependencies folded in

A dev-dependency is a dependency: a crate's tests are part of the crate, and what they build is what the crate needs
to be shown correct. So dev-dependencies are judged like any other, at both scales, and **a loop through one is refused
like any other loop**, against the baseline. There is no list of allowed loops.

**Why a dev loop looks harmless, and is not.** Where tests live in `tests/`, the compiler sees no loop: a test target
is a crate of its own, so a library, a fixtures crate built on it and the library's test crate form a chain, and the
famous danger -- a unit test inside `src/` linking a second copy of its own crate, "expected `Block`, found `Block`"
-- cannot arise. That shows only that the build works. Measured, what the loops cost:

| | platform | protocol A | protocol B |
|---|---|---|---|
| dev edges closing a loop | 1 | 14 | 2 |
| crates whose tests build crates that depend on them | 1 of 26 | 9 of 41 | 1 of 32 |

- **A crate's tests stop testing that crate.** Protocol A's kernel crate needs 2 of the workspace's crates; its tests
  build 13 more, 10 of them built on the kernel itself. A change above the kernel can break or recompile the kernel's
  suite, and a red kernel test may not be the kernel's fault.
- **The loops hide a crate that depends on everything.** Protocol A's shared fixtures crate depends on 11 crates,
  while what the kernel's tests take from it -- message builders, certificates, a scripted signature scheme -- needs
  little beyond the types crate. Seven of the 14 closing edges are the fixtures crate's.
- **Low-layer tests lean on high-layer implementations:** the kernel's tests on an infrastructure adapter's real quorum
  tally and log buffer; protocol B's node tests on two crates built on the node.
- **A crate cannot be lifted out on its own:** its tests need crates that need it.
- **Folded in, the loops loop the folders:** the crate graph's folders loop once in the platform and three times in
  protocol A, and its NCCD (section 10) roughly doubles.

**The principle that breaks them: test support sits below what it tests.** A crate's tests depend only on crates that
do not depend on it:

- **A fixtures crate split by what it builds:** builders of the types crate's values beside the types crate, doubles
  of a port beside the port, each piece just below the crates whose tests use it.
- **A low crate's test needing a real implementation from above** takes a double, or moves up to the crate where that
  composition really happens.
- **A contract suite depends only on the traits it checks.** The platform's one loop: its contract crate depends on
  the codec whose tests run the contract.
- **A scenario a deployment's tests borrow** moves into the scenarios' crate.

## 10. Ranking DAGs: NCCD

Once the graph is a strict DAG, one figure ranks one DAG against another: the **normalised cumulative component
dependency** (John Lakos, *Large-Scale C++ Software Design*, 1996).

- **CCD** is the sum, over a graph's nodes, of how many nodes each reaches, itself included: how much of the design
  each part depends on, added up.
- **NCCD** divides it by the CCD of a balanced binary tree of as many nodes, `(n + 1) log2(n + 1) - n`: 1.0 is a
  balanced tree, below 1.0 flatter, above 1.0 deeper and more entangled.

How it orders DAGs of seven nodes:

| DAG | edges | NCCD |
|---|---|---|
| seven independent nodes | 0 | 0.41 |
| one composing six | 6 | 0.76 |
| a balanced binary tree | 6 | 1.00 |
| three tops each using all four bottoms | 12 | 1.12 |
| a chain of seven | 6 | 1.65 |
| the chain with every shortcut | 21 | 1.65 |

What makes it the ranking:

- **It measures what depends on what, not how many lines say so.** The chain and the chain with every shortcut rank
  alike: the shortcuts add no reach.
- **It is monotone.** Removing a dependency never raises it, adding one never lowers it; so any decoupling shows, any
  added reach shows, and a ratchet on it means something.
- **It is size-aware,** against the balanced tree, so crates of different sizes and workspaces of different sizes
  rank on one scale.
- **It ranks DAGs only.** In a loop every member reaches every other, which inflates it; that is why the strict DAG
  comes first.

**Measured** (loops still in, so these fall as the baselines burn down):

| graph | platform | protocol A | protocol B |
|---|---|---|---|
| a workspace's crates, normal and build dependencies | 0.69 | 2.54 | 2.57 |
| the same, dev-dependencies folded in | 1.79 | 4.81 | 2.94 |
| a crate's files: the most entangled crate | 1.1 or less | 2.96 | -- |

Protocol A's node crate scored 3.56 before its last restructuring, 2.96 after; its in-memory deployment 2.29, its
recovery 1.85.

**Where it is computed:** each crate over its files, each workspace over its crates with dev-dependencies folded in,
and each folder over its entries -- the last to show where reach concentrates, reported, not gated.

**What it is not, and the others:**

- **Propagation cost** (MacCormack, Rusnak and Baldwin), the same reach over the square of the size: reported, not
  ranked by -- the square punishes small graphs (two modules score 0.75).
- **Depth** alone misses width, and **edge counts** count the shortcuts NCCD rightly ignores.
- **Martin's instability, abstractness and distance** describe a crate's place, not a graph's shape; reported per
  crate. Under one object per file a file is a trait or not, so at file level they degenerate.

## 11. Measured

By a probe reading each crate's `use crate::`, `super::` and `self::` lines -- an approximation of section 12 -- and
each workspace's manifests, over the family's platform workspace and its two protocol workspaces (2026-12-22 and
2026-12-23):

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

Between crates:

| | platform | protocol A | protocol B |
|---|---|---|---|
| crates | 26 | 41 | 32 |
| dependencies between them, normal and build / with dev | 45 / 65 | 224 / 310 | 95 / 112 |
| **section 5: folders whose entries loop, normal and build** | **0** | **0** | **1** |
| **section 5: the same, dev-dependencies folded in** | **1** | **3** | **1** |

Protocol B's one loop on normal dependencies is a real inconsistency: in `protocol/`, a bookkeeper depends on an
infrastructure adapter, while two signing adapters depend on a bookkeeper whose port they implement. Cargo accepts it,
and so does the workspace's boundary gate, whose rules are declared per crate rather than per folder.

Most of the offences inside crates are files to move:

- **A component's shared parts.** In protocol A's node crate, the pieces under one folder import the record of the
  component's parts, its effect types and its facts from the component's own files, about 55 imports. Those files
  move into a subfolder below the pieces.
- **A deployment's cluster.** Scenario helpers in subfolders import their deployment's cluster from the crate's root;
  the cluster moves into a folder of its own.
- **The platform's data model.** The records `traits/` uses move out of `harness/` into a folder below `traits/`.

A few are real loops, each a small redesign with no behaviour change: two pieces of one component that call each
other (protocol A's largest module loop, 14 modules, 24 before its last restructuring); a state type and its log
records; a validation and its validators; protocol B's message routers. Between crates, the 17 dev edges of section 9,
protocol A's fixtures crate the largest piece.

## 12. How the graph is read

- **syn over each member's `src/`, not rust-analyzer** ([ADR-SyntaxNotAnIndex](ADRs/ADR-SyntaxNotAnIndex.md)). The
  family's code makes the `use` lines the whole graph: stern4rust refuses re-export modules and fully qualified paths,
  so every reference to another module of the crate is a `use crate::`, `super::` or `self::` line naming the
  defining module. A glob import still names its module.
- **An import's target** is the longest prefix of its path that is a module file; the item named inside is not needed.
- **Every `cfg` counts:** the graph is the union of every configuration, so a feature cannot hide a loop.
- **Not read as files:** `tests/` (crates of their own: their dependencies count at the crate scale, and twin4rust's
  gate mirrors their files), generated sources (path patterns, as dry4rust's `--exclude`), `build.rs`.
- **The members and their dependencies** -- normal, build and dev -- from `cargo metadata`.

## 13. Configuration, baseline, report

- **`mudball4rust.toml`** beside the workspace's manifest: the excluded paths; nothing else.
- **`mudball4rust-baseline.json`**: the offences accepted when the gate arrived -- each refused import by its two
  files, each folder loop by its folder and entries, each refused dependency between crates by its two crates and its
  kind -- and the NCCD of each crate and of the workspace. A run fails on an offence the baseline does not hold, a loop
  that grows, or an NCCD above its figure. An offence gone is reported stale, and dropped when the baseline is
  re-recorded -- at the owner's word, as every baseline in the family.
- **Exit codes**, as the family's: 0 nothing beyond the baseline, 2 offences found, 1 could not run.
- **Report**, text and JSON: each offence with the imports or dependencies that make it, and the move that breaks it
  (the shared part placed below both); each folder's levels and NCCD; each crate's and the workspace's NCCD,
  propagation cost and Martin's figures.

## 14. Architecture

The family's shape: a technology-free core and a shell.

- **`mudball4rust-core`** (library `mudball4rust`), `no_std`, no dependencies, `#![forbid(unsafe_code)]`: the graph,
  each dependency's projection onto its folder, strongly connected components (Tarjan), the levels, NCCD and the other
  figures, the baseline and its comparison, the report's model. Plain data in, verdicts out; the same code judges files
  and crates.
- **`cargo-mudball4rust`** (library `mudball4rust_cli`), the shell: the command line; the members from `cargo
  metadata`; the syn reader; configuration (TOML), baseline (JSON), the text and JSON reports; its gates through
  serge4rust.
- **`validation/`** runs the built subcommand over `fixture/`: a small workspace with one case each -- a clean tree, a
  subfolder importing its parent's file, a loop between two files, a loop between two folders with no loop between
  files, a loop behind a `cfg`, a glob import, a dev loop between two crates, two crate folders depending on each other
  with no crate loop.

## 15. Decisions for the owner

- **M1. Section 4's rule inside crates, gated against a baseline**
  ([ADR-EveryFolderASmallDag](ADRs/ADR-EveryFolderASmallDag.md)). Recommended. The alternatives: the direction as
  first stated, against a baseline (30 to 40% of today's imports); the rule reported, not gated.
- **M2. Dev-dependencies folded in: every loop refused against the baseline, test support below what it tests**
  ([ADR-DevDependenciesInTheDag](ADRs/ADR-DevDependenciesInTheDag.md)). Recommended. The alternatives: loops allowed by
  a declared list; dev loops reported only.
- **M3. NCCD ranks the DAGs** -- each crate over its files, each workspace over its crates with dev-dependencies folded
  in -- gated as a ratchet; each folder's NCCD, propagation cost and Martin's metrics reported
  ([ADR-NccdRanksTheDags](ADRs/ADR-NccdRanksTheDags.md)). Recommended.
- **M4. syn, not rust-analyzer** ([ADR-SyntaxNotAnIndex](ADRs/ADR-SyntaxNotAnIndex.md)). Recommended.
- **M5. Where it runs:** stage 2, right after stern4rust and beside dry4rust, in each workspace through serge4rust.
  Recommended.
- **M6. How the workspaces take it:** the platform workspace brought to zero first (32 imports, 2 folder loops, 1 dev
  edge), so its baseline starts empty; the protocol workspaces baselined, then burned down in batches of their own with
  no behaviour change -- protocol A's largest loop and its fixtures crate first. Recommended.
- **M7. Section 5's rule between a workspace's crates,** every kind of dependency, against the same baseline.
  Recommended.
- **M8. The NCCDs written into each commit message** beside grip and braintax, by each workspace's commit-msg hook,
  as the owner's notes ask -- after 0.1.0. Recommended.

## 16. How it is built

Slices, each gated on its own; a plan with each slice's tests follows the owner's decisions.

0. The gates (serge4rust), the hooks and CI; the fixture's skeleton.
1. The core: the graph, the projection, the components, the levels -- over hand-built graphs.
2. The figures: NCCD, propagation cost, Martin's metrics.
3. The shell: `cargo metadata` and the syn reader, files and crates -- validated over the fixture.
4. Configuration; the baseline, the reports, the exit codes. Release 0.1.0.
5. The workspaces take it (M6), then the commit-message line (M8).

## 17. Not in the first release

- **Declared direction rules beyond the folder tree** -- grout4rust's, where the family's design rules live.
- **A drawing of each folder's DAG** (Graphviz or Mermaid).
- **A restructuring ranked before it is made:** NCCD of a proposed move, from a graph edited by hand.
- **Declared rules between crates:** the boundary gates hold them.
