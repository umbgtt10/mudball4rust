// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::graph::dependency_graph::DependencyGraph;
use crate::graph::reach::Reach;
use alloc::vec;
use alloc::vec::Vec;

// The strongly connected components of a graph: each loop with every member
// named, each node outside a loop a component of its own; the members of each
// in index order, the components by their first member.
pub struct StrongComponents<'a> {
    graph: &'a DependencyGraph,
}

impl<'a> StrongComponents<'a> {
    pub fn new(graph: &'a DependencyGraph) -> Self {
        Self { graph }
    }

    pub fn components(&self) -> Vec<Vec<usize>> {
        let reached = Reach::new(self.graph).of_every_node();
        let mut placed = vec![false; self.graph.nodes.len()];
        let mut components = Vec::new();
        for node in 0..self.graph.nodes.len() {
            if placed[node] {
                continue;
            }
            let members: Vec<usize> = (0..self.graph.nodes.len())
                .filter(|other| reached[node][*other] && reached[*other][node])
                .collect();
            for member in &members {
                placed[*member] = true;
            }
            components.push(members);
        }
        components
    }

    pub fn loops(&self) -> Vec<Vec<usize>> {
        self.components()
            .into_iter()
            .filter(|members| members.len() > 1)
            .collect()
    }
}
