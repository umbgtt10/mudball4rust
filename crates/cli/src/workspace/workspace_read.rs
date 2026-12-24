// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust::figures::type_count::TypeCount;
use mudball4rust::graph::dependency_graph::DependencyGraph;

// A workspace read: its crates' graph, each crate a node by its folder and
// weighed by its functions; each crate's name, its traits and types, and its
// files' graph, in the same order.
#[derive(Clone, Debug, PartialEq)]
pub struct WorkspaceRead {
    pub root: String,
    pub names: Vec<String>,
    pub sources: Vec<String>,
    pub crates: DependencyGraph,
    pub counts: Vec<TypeCount>,
    pub files: Vec<DependencyGraph>,
}
