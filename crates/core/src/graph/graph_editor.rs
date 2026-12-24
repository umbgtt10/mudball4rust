// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::graph::dependency_edits::DependencyEdits;
use crate::graph::dependency_graph::DependencyGraph;
use crate::graph::edit_failure::EditFailure;
use crate::graph::graph_edit::GraphEdit;
use crate::graph::node_edits::NodeEdits;

// A graph with edits applied in order, the graph it starts from untouched.
pub struct GraphEditor<'a> {
    graph: &'a DependencyGraph,
}

impl<'a> GraphEditor<'a> {
    pub fn new(graph: &'a DependencyGraph) -> Self {
        Self { graph }
    }

    pub fn applied(&self, edits: &[GraphEdit]) -> Result<DependencyGraph, EditFailure> {
        edits.iter().try_fold(self.graph.clone(), Self::apply)
    }

    fn apply(graph: DependencyGraph, edit: &GraphEdit) -> Result<DependencyGraph, EditFailure> {
        match edit {
            GraphEdit::Without { from, to } => DependencyEdits::new(graph).without(from, to),
            GraphEdit::Link { from, to } => DependencyEdits::new(graph).linked(from, to),
            GraphEdit::Move { node, path } => NodeEdits::new(graph).moved(node, path),
            GraphEdit::Merge { kept, gone } => NodeEdits::new(graph).merged(kept, gone),
            GraphEdit::Add { node, weight } => NodeEdits::new(graph).added(node, *weight),
            GraphEdit::Weigh { node, weight } => NodeEdits::new(graph).weighed(node, *weight),
        }
    }
}
