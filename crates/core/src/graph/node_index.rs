// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::graph::dependency_graph::DependencyGraph;
use crate::graph::edit_failure::EditFailure;
use alloc::string::String;

// Where a node sits in a graph, by its path, for the edits that name nodes.
pub struct NodeIndex<'a> {
    graph: &'a DependencyGraph,
}

impl<'a> NodeIndex<'a> {
    pub fn new(graph: &'a DependencyGraph) -> Self {
        Self { graph }
    }

    pub fn absent(&self, node: &str) -> Result<(), EditFailure> {
        match self.graph.nodes.iter().any(|candidate| candidate == node) {
            true => Err(EditFailure::NodeExists {
                node: String::from(node),
            }),
            false => Ok(()),
        }
    }

    pub fn position(&self, node: &str) -> Result<usize, EditFailure> {
        self.graph
            .nodes
            .iter()
            .position(|candidate| candidate == node)
            .ok_or_else(|| EditFailure::UnknownNode {
                node: String::from(node),
            })
    }
}
