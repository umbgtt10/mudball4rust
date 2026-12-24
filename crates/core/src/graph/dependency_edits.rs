// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::graph::dependency::Dependency;
use crate::graph::dependency_graph::DependencyGraph;
use crate::graph::dependency_kind::DependencyKind;
use crate::graph::edit_failure::EditFailure;
use crate::graph::node_index::NodeIndex;
use alloc::string::String;

// A graph with a dependency added or taken away. A dependency added takes the
// kind of the graph's first dependency, an import if it has none.
pub struct DependencyEdits {
    graph: DependencyGraph,
}

impl DependencyEdits {
    pub fn new(graph: DependencyGraph) -> Self {
        Self { graph }
    }

    pub fn linked(self, from: &str, to: &str) -> Result<DependencyGraph, EditFailure> {
        let index = NodeIndex::new(&self.graph);
        let (source, target) = (index.position(from)?, index.position(to)?);
        let kind = self
            .graph
            .dependencies
            .first()
            .map_or(DependencyKind::Import, |dependency| dependency.kind);
        let mut graph = self.graph;
        graph.dependencies.push(Dependency {
            from: source,
            to: target,
            kind,
        });
        Ok(graph)
    }

    pub fn without(self, from: &str, to: &str) -> Result<DependencyGraph, EditFailure> {
        let index = NodeIndex::new(&self.graph);
        let (source, target) = (index.position(from)?, index.position(to)?);
        let mut graph = self.graph;
        let before = graph.dependencies.len();
        graph
            .dependencies
            .retain(|dependency| !(dependency.from == source && dependency.to == target));
        match graph.dependencies.len() == before {
            true => Err(EditFailure::UnknownDependency {
                from: String::from(from),
                to: String::from(to),
            }),
            false => Ok(graph),
        }
    }
}
