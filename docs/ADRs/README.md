# Architecture decision records

Each decision, what forced it, and what it costs. The design ([`../DESIGN.md`](../DESIGN.md)) says how the pieces fit;
these say why each is the way it is.

| ADR | status | decides |
|---|---|---|
| [ADR-EveryFolderASmallDag](ADR-EveryFolderASmallDag.md) | Proposed | every dependency judged at the lowest folder holding both ends: subfolders never import their parent's files, no loop among a folder's entries, files and crates alike |
| [ADR-DevDependenciesInTheDag](ADR-DevDependenciesInTheDag.md) | Proposed | dev-dependencies judged like every other: every loop refused, test support below what it tests |
| [ADR-NccdRanksTheDags](ADR-NccdRanksTheDags.md) | Proposed, amended | NCCD ranks the DAGs, per crate and per workspace, gated as a ratchet -- weighted by functions since ADR-AFileCountsAsItsFunctions |
| [ADR-SyntaxNotAnIndex](ADR-SyntaxNotAnIndex.md) | Proposed | the graph read from the `use` lines with syn, not from rust-analyzer's index |
| [ADR-TheScoreExplainsItself](ADR-TheScoreExplainsItself.md) | Accepted | every figure with its breakdown per file, loop, import and folder, and a move scored before it is made |
| [ADR-AFileCountsAsItsFunctions](ADR-AFileCountsAsItsFunctions.md) | Accepted | the gated figure weighted by functions, so that merging files never lowers it |
