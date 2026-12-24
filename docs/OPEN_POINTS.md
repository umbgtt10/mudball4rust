# Open points

What this repository still means to decide or build, and what waits on someone or on a condition. The design is
[`DESIGN.md`](DESIGN.md), the slices that build it [`PLAN.md`](PLAN.md), and the decisions and what forced them
[`ADRs/`](ADRs/README.md).

## 1. The seams inside a file -- M11

**Moved here from the design's section 15 on 2026-12-24, at the owner's word.** Decisions M1 to M10 are settled; M11
is the one still open.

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

**The owner's:** whether to found it after the probe, its name and its repository.

## 2. A crate's figure does not compare across crates of very different sizes

The gated figure counts a file as its functions (M10), so a crate that is mostly one cohesive struct ranks high: a
single file of 18 functions is 18 nodes all reaching each other. Over the platform workspace at zero offences, the four
highest crate figures (5.0, 4.8, 4.6, 4.2) come from crates whose largest file is one object over a few fields -- the
LCOM4 probe of section 1 finds, in each, one component holding every function but one or two (files of 557, 278, 177
and 163 lines). Splitting such a struct to lower its figure would make the design worse.

The gate is unaffected: it refuses a crate's figure rising against its own baseline, never a figure for its size. The
report is not: its ranking of crates by figure reads as a list of what to split, and over crates this different in
size it is not one.

**Proposed.** The report says beside the ranking, in the text and the JSON, that figures ratchet per crate and do not
compare across crates, and shows each crate's files and functions beside its figure, so a high figure from one large
cohesive file is told apart from one spread over many. Telling a cohesive file from a hub is the seams tool's question
(section 1), not this one's.

**The owner's:** whether to build it, and whether into 0.1.x or with the next minor.
