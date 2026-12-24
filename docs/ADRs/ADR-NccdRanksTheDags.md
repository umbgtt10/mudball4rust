# ADR-NccdRanksTheDags

## Status

- **Status:** Accepted (the owner, 2026-12-24)
- **Date:** 2026-12-23

## Context

The owner's notes ask that the dependency graph be measured, so that its shape can be tracked across commits as the
grip/braintax ratio is; the owner then asked for a strict DAG first and a metric to rank DAGs. The candidates: NCCD
(Lakos), propagation cost (MacCormack, Rusnak and Baldwin), depth, edge counts, and Martin's instability,
abstractness and distance.

## Decision

NCCD ranks the DAGs: each crate over its files, each workspace over its crates with dev-dependencies folded in, each
gated as a ratchet against its recorded figure -- a change may lower it, never raise it. Each folder's NCCD over its
entries, propagation cost and Martin's metrics are reported, not gated.

**Amended 2026-12-24** by [ADR-AFileCountsAsItsFunctions](ADR-AFileCountsAsItsFunctions.md) (the owner: "M10 yes."):
the figure gated is weighted by functions, each file and each crate counting as its functions, since the figure over
files fell by two thirds when a restructuring merged files with no coupling removed; the figure over files is
reported.

## Forcing constraints / Evidence

- **It orders DAGs as a reader would.** Of seven nodes: seven independent 0.41, one composing six 0.76, a balanced
  binary tree 1.00, three tops each using four bottoms 1.12, a chain 1.65.
- **It counts reach, not lines:** the chain with every shortcut scores the chain's 1.65, with 21 edges to its 6.
- **It is monotone:** removing a dependency never raises it, adding one never lowers it, so a ratchet on it means
  something.
- **It is size-aware:** against a balanced binary tree of as many nodes, so crates and workspaces of any size rank on
  one scale. Measured: the platform's crates at or below 1.1, protocol A's node crate 2.96; the workspaces' crate graphs
  0.69, 2.54 and 2.57.
- **It needs a DAG:** in a loop every member reaches every other, so the strict DAG comes first.

## Rejected alternatives

- **Propagation cost:** reach over the square of the size, so two modules score 0.75 and small graphs rank worst.
- **Depth:** a chain and a broad tree of one depth rank alike.
- **Edge counts:** rank the chain with shortcuts far below the chain, though nothing more depends on anything.
- **Martin's distance as a gate:** it describes a crate's place, not a graph's shape, and refuses record crates for
  being what they should be.
- **An absolute ceiling on any figure:** a number with no ground.
