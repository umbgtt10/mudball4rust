// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust::figures::type_count::TypeCount;
use mudball4rust::graph::dependency_graph::DependencyGraph;

// What one crate's source gives: its files' graph, each file weighed by its
// functions, and the traits and types it declares.
#[derive(Clone, Debug, PartialEq)]
pub struct CrateRead {
    pub graph: DependencyGraph,
    pub counts: TypeCount,
}
