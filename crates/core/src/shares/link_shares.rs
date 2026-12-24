// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::graph::dependency_graph::DependencyGraph;
use crate::graph::reach::Reach;
use crate::shares::link_share::LinkShare;
use crate::shares::node_shares::NodeShares;
use alloc::vec::Vec;

// Each dependency's share of a graph's weighted CCD, in the graph's order:
// only the nodes reaching its source can lose reach when it goes, so only
// they are walked again without it.
pub struct LinkShares<'a> {
    graph: &'a DependencyGraph,
}

impl<'a> LinkShares<'a> {
    pub fn new(graph: &'a DependencyGraph) -> Self {
        Self { graph }
    }

    pub fn shares(&self) -> Vec<LinkShare> {
        let reach = Reach::new(self.graph);
        let reached = reach.of_every_node();
        let weights = NodeShares::new(self.graph);
        let weight = &self.graph.weights;
        self.graph
            .dependencies
            .iter()
            .enumerate()
            .map(|(dependency, link)| LinkShare {
                dependency,
                pairs: (0..self.graph.nodes.len())
                    .filter(|node| reached[*node][link.from])
                    .map(|node| {
                        let without = reach.from_without(node, dependency);
                        weight[node]
                            * (weights.reached_weight(&reached[node])
                                - weights.reached_weight(&without))
                    })
                    .sum(),
            })
            .collect()
    }
}
