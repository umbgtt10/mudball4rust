// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::graph::dependency_graph::DependencyGraph;
use alloc::vec;
use alloc::vec::Vec;

// What each node of a graph reaches, itself included, with every dependency or
// with one left out.
pub struct Reach<'a> {
    graph: &'a DependencyGraph,
}

impl<'a> Reach<'a> {
    pub fn new(graph: &'a DependencyGraph) -> Self {
        Self { graph }
    }

    pub fn from(&self, node: usize) -> Vec<bool> {
        self.walk(node, None)
    }

    pub fn from_without(&self, node: usize, skipped: usize) -> Vec<bool> {
        self.walk(node, Some(skipped))
    }

    pub fn of_every_node(&self) -> Vec<Vec<bool>> {
        (0..self.graph.nodes.len())
            .map(|node| self.from(node))
            .collect()
    }

    fn walk(&self, node: usize, skipped: Option<usize>) -> Vec<bool> {
        let mut reached = vec![false; self.graph.nodes.len()];
        let mut pending = vec![node];
        while let Some(current) = pending.pop() {
            if reached[current] {
                continue;
            }
            reached[current] = true;
            let next = self
                .graph
                .dependencies
                .iter()
                .enumerate()
                .filter(|(index, dependency)| dependency.from == current && Some(*index) != skipped)
                .map(|(_, dependency)| dependency.to);
            pending.extend(next);
        }
        reached
    }
}
