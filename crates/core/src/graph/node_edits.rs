// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::graph::dependency::Dependency;
use crate::graph::dependency_graph::DependencyGraph;
use crate::graph::edit_failure::EditFailure;
use crate::graph::node_index::NodeIndex;
use alloc::string::String;
use alloc::vec::Vec;

// A graph with one of its nodes added, merged into another, moved or weighed.
// A merge sums the two weights and keeps one copy of each dependency, dropping
// the ones the two nodes had between them.
pub struct NodeEdits {
    graph: DependencyGraph,
}

impl NodeEdits {
    pub fn new(graph: DependencyGraph) -> Self {
        Self { graph }
    }

    pub fn added(self, node: &str, weight: u64) -> Result<DependencyGraph, EditFailure> {
        NodeIndex::new(&self.graph).absent(node)?;
        let mut graph = self.graph;
        graph.nodes.push(String::from(node));
        graph.weights.push(weight);
        Ok(graph)
    }

    pub fn merged(self, kept: &str, gone: &str) -> Result<DependencyGraph, EditFailure> {
        let index = NodeIndex::new(&self.graph);
        let (keeper, leaver) = (index.position(kept)?, index.position(gone)?);
        let renumber = |node: usize| {
            let node = if node == leaver { keeper } else { node };
            if node > leaver { node - 1 } else { node }
        };
        let mut dependencies: Vec<Dependency> = self
            .graph
            .dependencies
            .iter()
            .map(|dependency| Dependency {
                from: renumber(dependency.from),
                to: renumber(dependency.to),
                kind: dependency.kind,
            })
            .filter(|dependency| dependency.from != dependency.to)
            .collect();
        dependencies.sort();
        dependencies.dedup();
        let mut nodes = self.graph.nodes;
        let mut weights = self.graph.weights;
        let gone_weight = weights.remove(leaver);
        nodes.remove(leaver);
        weights[renumber(keeper)] += gone_weight;
        Ok(DependencyGraph {
            nodes,
            weights,
            dependencies,
        })
    }

    pub fn moved(self, node: &str, path: &str) -> Result<DependencyGraph, EditFailure> {
        let index = NodeIndex::new(&self.graph);
        let position = index.position(node)?;
        index.absent(path)?;
        let mut graph = self.graph;
        graph.nodes[position] = String::from(path);
        Ok(graph)
    }

    pub fn weighed(self, node: &str, weight: u64) -> Result<DependencyGraph, EditFailure> {
        let position = NodeIndex::new(&self.graph).position(node)?;
        let mut graph = self.graph;
        graph.weights[position] = weight;
        Ok(graph)
    }
}
