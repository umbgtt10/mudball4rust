// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::graph::dependency_graph::DependencyGraph;
use alloc::vec;
use alloc::vec::Vec;

// What each node reaches, itself included, following its dependencies; also
// with one dependency left out, for the pairs that dependency alone carries.
pub struct Reach<'a> {
    graph: &'a DependencyGraph,
    leaving: Vec<Vec<usize>>,
}

impl<'a> Reach<'a> {
    pub fn new(graph: &'a DependencyGraph) -> Self {
        let leaving = graph.dependencies.iter().enumerate().fold(
            vec![Vec::new(); graph.nodes.len()],
            |leaving: Vec<Vec<usize>>, (index, dependency)| {
                let mut leaving = leaving;
                leaving[dependency.from].push(index);
                leaving
            },
        );
        Self { graph, leaving }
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
            let next = self.leaving[current]
                .iter()
                .filter(|index| Some(**index) != skipped)
                .map(|index| self.graph.dependencies[*index].to);
            pending.extend(next);
        }
        reached
    }
}
