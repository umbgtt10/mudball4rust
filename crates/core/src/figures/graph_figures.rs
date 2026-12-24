// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::figures::balanced_tree::BalancedTree;
use crate::graph::dependency_graph::DependencyGraph;
use crate::shares::node_shares::NodeShares;

// The figures of one graph: CCD, the sum of how many nodes each node reaches,
// itself included; NCCD, that over a balanced tree's; propagation cost, that
// over the square of the size; and the same weighted by functions, each node
// counting as its weight (section 10, M10).
pub struct GraphFigures<'a> {
    graph: &'a DependencyGraph,
}

impl<'a> GraphFigures<'a> {
    pub fn new(graph: &'a DependencyGraph) -> Self {
        Self { graph }
    }

    pub fn ccd(&self) -> u64 {
        NodeShares::new(self.graph)
            .shares()
            .iter()
            .map(|share| share.reaches as u64)
            .sum()
    }

    pub fn nccd(&self) -> f64 {
        Self::normalised(self.ccd(), self.graph.nodes.len() as u64)
    }

    pub fn propagation_cost(&self) -> f64 {
        let size = self.graph.nodes.len() as f64;
        match self.graph.nodes.is_empty() {
            true => 0.0,
            false => self.ccd() as f64 / (size * size),
        }
    }

    pub fn weighted_ccd(&self) -> u64 {
        NodeShares::new(self.graph)
            .shares()
            .iter()
            .map(|share| share.pairs)
            .sum()
    }

    pub fn weighted_nccd(&self) -> f64 {
        Self::normalised(self.weighted_ccd(), self.graph.weights.iter().sum())
    }

    fn normalised(ccd: u64, size: u64) -> f64 {
        match size {
            0 => 0.0,
            _ => ccd as f64 / BalancedTree::new(size).ccd(),
        }
    }
}
