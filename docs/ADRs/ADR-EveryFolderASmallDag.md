# ADR-EveryFolderASmallDag

## Status

- **Status:** Accepted (the owner, 2026-12-24)
- **Date:** 2026-12-23

## Context

The owner asked for dependencies forced by the folder structure -- an outer file may reference files on its own level
or inside its subfolders, never the other way round -- and then for a rule that matches the folder structure, fosters
highly intuitive DAGs and is consistent with the family's other rules. The family lays a crate out by role: the
contracts in `traits/`, the data model beside them, each implementation in an area of its own, and a component's
pieces in a folder under the file that composes them.

## Decision

Each import between two files of a crate is judged at the lowest folder holding both, between the two entries of that
folder -- one of its own files or one of its subfolders -- that contain them. At that folder, its own files may import
its subfolders; a subfolder never imports the folder's own files; and entries of one kind import each other one way
only. `lib.rs` and `mod.rs` are not judged. The same rule judges each dependency between a workspace's crates --
normal, build or dev -- at the lowest folder holding both crates' folders. The gate refuses every offence beyond a
recorded baseline.

## Forcing constraints / Evidence

- **Judged by the file's own folder, the direction refuses the family's layout.** Measured over the platform and two
  protocol workspaces: 40%, 32% and 30% of their imports reach above the importing file's folder, and with `traits/`
  importable from anywhere still 30%, 30% and 27%. Most are by design: every implementation's import of its trait, and
  a component's pieces borrowing the record of its parts one folder up.
- **Judged at the lowest common folder, it refuses what the family's rules already forbid.** 6%, 16% and 6% of the
  imports, and 2, 27 and 20 folders whose entries loop. The platform's two loops are `traits/` importing records from
  an implementation area -- the trait-first, data-model-second rule broken.
- **No loop at any folder means no loop between files**, so the rule replaces a cycle ban rather than adding a second
  rule beside it.
- **It needs no declaration:** the folder tree is the declaration.
- **Between crates it finds what per-crate rules miss:** over the three workspaces' manifests, one folder loop in
  protocol B -- a bookkeeper on an adapter, adapters on a bookkeeper -- which Cargo and the boundary gate both accept.

## Rejected alternatives

- **The direction judged by the importing file's own folder,** against a baseline: a third of each workspace's imports
  as a baseline, and a layout the family's rules mandate refused for good.
- **Only imports across into a neighbouring subtree refused,** a ratchet on their count: 14 to 23% still refused, and
  loops between files of one folder pass.
- **A module cycle ban alone:** a crate free of loops can still import every which way across its folders.
- **Declared layers, as `layered-crate`:** a second statement of what the folders already say, kept in step by hand.
