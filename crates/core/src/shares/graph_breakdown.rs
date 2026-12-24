// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::graph::dependency_graph::DependencyGraph;
use crate::graph::strong_components::StrongComponents;
use crate::shares::breakdown::Breakdown;
use crate::shares::link_share::LinkShare;
use crate::shares::link_shares::LinkShares;
use crate::shares::loop_share::LoopShare;
use crate::shares::node_shares::NodeShares;
use alloc::vec::Vec;

// A graph's breakdown: what each node and each dependency carries, and each
// loop with the dependencies closing it, ranked by the pairs each alone
// carries, the lower index first among equals.
pub struct GraphBreakdown<'a> {
    graph: &'a DependencyGraph,
}

impl<'a> GraphBreakdown<'a> {
    pub fn new(graph: &'a DependencyGraph) -> Self {
        Self { graph }
    }

    pub fn breakdown(&self) -> Breakdown {
        let links = LinkShares::new(self.graph).shares();
        let loops = StrongComponents::new(self.graph)
            .loops()
            .into_iter()
            .map(|members| {
                let mut closing: Vec<LinkShare> = links
                    .iter()
                    .filter(|share| {
                        let link = &self.graph.dependencies[share.dependency];
                        link.from != link.to
                            && members.contains(&link.from)
                            && members.contains(&link.to)
                    })
                    .copied()
                    .collect();
                closing.sort_by(|left, right| {
                    right
                        .pairs
                        .cmp(&left.pairs)
                        .then(left.dependency.cmp(&right.dependency))
                });
                LoopShare { members, closing }
            })
            .collect();
        Breakdown {
            nodes: NodeShares::new(self.graph).shares(),
            links,
            loops,
        }
    }
}
