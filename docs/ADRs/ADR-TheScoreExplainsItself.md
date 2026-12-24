# ADR-TheScoreExplainsItself

## Status

- **Status:** Accepted
- **Date:** 2026-12-24

## Context

NCCD ranks one DAG against another as a single number: it says how entangled a crate or a workspace is, not where the
entanglement comes from nor what would lower it. The owner asked whether a coding agent could design a new DAG from
the score, and whether, beside the overall score, a structure holding the score of each component would tell an agent
what leads to it; and accepted both: "Yes. Absolutely. [Protocol A] is big enough to justify the creation of such a
tool."

## Decision

Every figure comes with its breakdown, in the text and the JSON reports, each file's path and each crate's name its
stable id: per file, what it reaches, what reaches it, its functions and its share of the CCD; per loop, the imports
that close it, ranked by the reachable pairs each alone carries; per import, the pairs lost if it went, and the imports
carrying none of their own; per folder, its entries' DAG and figure; against the baseline, what is new, grew or went.
`cargo mudball4rust what-if` scores a proposed move -- an import removed, a file moved, two files merged, a file split
-- over the graph edited in memory, before any file is touched.

## Forcing constraints / Evidence

- **The score decomposes exactly.** CCD is the sum over the nodes of what each reaches, and equally of what reaches
  each, so the per-file shares add up to the total and nothing in the score is unexplained.
- **A number alone gives no direction.** Read on protocol A's node crate (74 files, 115 imports): the import carrying
  most, 40 reachable pairs or 10% of the CCD, runs from the protocol's observer trait to the diagnostics observer, and
  35 of the 115 imports carry no pair of their own. Neither is visible in the figure 0.99.
- **The judgment stays outside the tool.** That import is legitimate -- a trait has to name the record it delivers --
  so the breakdown points and the agent decides; the what-if checks the decision before it is made.
- **A move scored after it is made costs a build and a revert.** Over the graph in memory it costs a traversal.

## Rejected alternatives

- **The figure alone:** an agent would search by trial, editing and re-running, with no idea which share to attack.
- **Moves proposed by the tool:** which dependency is legitimate is a judgment about meaning, which the graph does not
  hold; the tool would propose merges and deletions the family's other gates then refuse.
- **Shares per import only:** an import's pairs do not add up to the total, since a pair reached by two paths is
  carried by neither alone; the per-file shares do.
