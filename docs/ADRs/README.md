# Architecture decision records

Each decision, what forced it, and what it costs. The design ([`../DESIGN.md`](../DESIGN.md)) says how the pieces fit;
these say why each is the way it is.

| ADR | status | decides |
|---|---|---|
| [ADR-EveryFolderASmallDag](ADR-EveryFolderASmallDag.md) | Proposed | an import judged at the lowest folder holding both files: subfolders never import their parent's files, no loop among a folder's entries |
| [ADR-DevLoopsDeclared](ADR-DevLoopsDeclared.md) | Proposed | a loop between crates through dev-dependencies refused unless declared |
| [ADR-EntanglementAsARatchet](ADR-EntanglementAsARatchet.md) | Proposed | each crate's NCCD gated as a ratchet; propagation cost and Martin's metrics reported |
| [ADR-SyntaxNotAnIndex](ADR-SyntaxNotAnIndex.md) | Proposed | the graph read from the `use` lines with syn, not from rust-analyzer's index |
