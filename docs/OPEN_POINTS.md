# Open points

What this repository still means to decide or build, and what waits on someone or on a condition. The design is
[`DESIGN.md`](DESIGN.md), the slices that build it [`PLAN.md`](PLAN.md), and the decisions and what forced them
[`ADRs/`](ADRs/README.md).

Nothing is open: M11, the last point, closed on 2026-12-25.

## Closed

### The seams inside a file -- M11 (closed 2026-12-25)

**Founded as octopus4rust, at the owner's word (2026-12-25):** crates.io `cargo-octopus4rust`, the repository
`octopus4rust`, gated in stage 2 through serge4rust 0.3.7, between cargo-shear and mudball4rust. It took the probe's
lesson below rather than counting components. It reads a struct holding injected collaborators -- its arms -- and,
path by path, which arms each method writes and which it only reads; it refuses a struct whose methods write two arms
on one path too often (its crossings) or tangle them too much (its knot, the arms each method writes beyond the
first), at a threshold or above its baseline. Each refusal comes with moves scored by the knot they leave -- hand an arm
out to the parts that only read it, move a pass-through onto its arm, name a reaction for a pair written together,
split along groups of arms rarely written together, narrow a hand-off -- and `cargo octopus4rust what-if` scores any
move before it is made. mudball4rust still points at the file, by its share of its crate's weighted figure;
octopus4rust says what the file's owner coordinates, and how to unwind it.

The point as it stood when it was moved here from the design's section 15 on 2026-12-24, at the owner's word:

**The proposal.** A tool of its own that reads each file's methods, fields and calls as a graph, reads apart from
writes, and offers its dense groups as the candidates for a split, with its own baseline and gate. mudball4rust points
at the file, by its share of its crate's weighted figure; the seams tool says where it can be cut. It answers another
question -- does this file hold one thing? -- over another graph, with another verdict, a split rather than a refused
import, so it is not folded into mudball4rust (the design's section 10,
[ADR-AFileCountsAsItsFunctions](ADRs/ADR-AFileCountsAsItsFunctions.md)).

**What the first probe found.** Over protocol A's hub after its restructuring -- 117 functions over nine fields, one
per sub-protocol's door -- the connected components that LCOM4 counts find no seam: one component of 114 and three
alone; one of 104 with the ten widest functions set aside. 60 functions call consensus, 30 of them changing it and 7
only reading it. The hub is one thing, the crossing of the sub-protocols, and the family's rules (no stored `&mut`, no
`&mut` parameter) keep every function that changes consensus with consensus's owner. mudball4rust's what-if agrees:
splitting the hub by its discovery functions, or by its membership ones, lowers no figure and adds a loop between the
hub and the part. So a seams tool useful on such a file must do more than count components:

- **groups dense inside and sparse between** (community detection), not only groups sharing nothing;
- **reads apart from writes:** a function that only reads its owner's state can leave as a function over a shared
  borrow returning values, which the family's rules admit; one that writes cannot;
- **the interleaved writers shown, not split:** where reads and writes interleave, the split is a redesign the tool
  can point at but not make.

**Before it is founded.** A probe over the family's largest owners -- protocol A's hub, its consensus and its recovery
host, and protocol B's protocol -- showing that the dense groups and the read-only functions make sense to a reader of
each file. If they do, the tool is founded with the same skeleton, gates and rules as mudball4rust.

**The owner's:** whether to found it after the probe, its name and its repository -- answered on 2026-12-25 above.
