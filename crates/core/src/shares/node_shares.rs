// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::graph::dependency_graph::DependencyGraph;
use crate::graph::reach::Reach;
use crate::shares::node_share::NodeShare;
use alloc::vec::Vec;

// Each node's share of a graph's figures, in the graph's order.
pub struct NodeShares<'a> {
    graph: &'a DependencyGraph,
}

impl<'a> NodeShares<'a> {
    pub fn new(graph: &'a DependencyGraph) -> Self {
        Self { graph }
    }

    pub fn reached_weight(&self, reach: &[bool]) -> u64 {
        reach
            .iter()
            .zip(&self.graph.weights)
            .filter(|(hit, _)| **hit)
            .map(|(_, weight)| weight)
            .sum()
    }

    pub fn shares(&self) -> Vec<NodeShare> {
        let reached = Reach::new(self.graph).of_every_node();
        let size = self.graph.nodes.len();
        (0..size)
            .map(|node| {
                let reach = &reached[node];
                NodeShare {
                    node,
                    reaches: reach.iter().filter(|hit| **hit).count(),
                    reached_by: (0..size).filter(|other| reached[*other][node]).count(),
                    weight: self.graph.weights[node],
                    pairs: self.graph.weights[node] * self.reached_weight(reach),
                }
            })
            .collect()
    }
}
