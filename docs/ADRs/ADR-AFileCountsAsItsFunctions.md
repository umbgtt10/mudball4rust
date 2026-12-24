# ADR-AFileCountsAsItsFunctions

## Status

- **Status:** Accepted
- **Date:** 2026-12-24

## Context

NCCD over a crate's files counts each file as one node, so merging files lowers it whatever the coupling. Protocol A's
restructuring of 2026-12-24 moved the pieces that shared one mutable record into that record's owner, one file each,
with no behaviour change; ADR-NccdRanksTheDags would gate that figure as a ratchet, and an agent held to it would learn
that merging pays.

## Decision

The gated figure is NCCD weighted by functions: each function a node, the functions of one file taken to reach one
another and everything their file reaches; at the workspace's scale each crate counts as its functions alike. CCD is
the sum over files of the file's functions times the functions it reaches, over the CCD of a balanced binary tree of as
many functions. The figure over files and the folder-aware figure are reported, not gated. This amends
ADR-NccdRanksTheDags on which figure is gated (the owner, 2026-12-24: "M10 yes.").

## Forcing constraints / Evidence

- **Merging fooled the figure over files.** Read from the two commits: node 3.31 to 0.99, its largest file 579 to 2,724
  lines and its loops 16 files to 2; consensus 2.61 to 1.45, its largest file 614 to 2,554 lines. Weighted by
  functions: node 13.91 to 13.54, consensus 16.28 to 17.05 -- the coupling did not go, and the weighted figure says so.
- **Merging never lowers the weighted figure:** after a merge every function reaches at least what it reached before.
- **A real split lowers it:** two halves of a file that share nothing stop reaching each other.
- **Folders cannot game it:** it is computed over files and crates, not folders; the folder-aware figure falls to 0.58
  for a chain of 64 files nested 64 deep.
- **It keeps NCCD's properties:** monotone in the imports, size-aware against the balanced tree, ranking DAGs only.

## Rejected alternatives

- **The figure over files gated alone,** as first proposed: it rewards merging.
- **A cap on a file's size,** with the figure over files: a second rule in another tool to hold the first one honest,
  and a number with no ground.
- **Functions resolved one by one,** each method's real reach: the graph inside a file, which is the seams' question
  (the design's M11), and a tool of its own.
- **Lines as the weight:** they count formatting and comments; functions count what can be called.
