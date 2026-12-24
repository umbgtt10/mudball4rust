// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::graph::dependency::Dependency;
use alloc::string::String;
use alloc::vec::Vec;

// A graph of files or crates: each node a path whose segments are joined by
// `/`, each with its weight -- its functions -- and the dependencies between
// them.
#[derive(Clone, Debug, PartialEq)]
pub struct DependencyGraph {
    pub nodes: Vec<String>,
    pub weights: Vec<u64>,
    pub dependencies: Vec<Dependency>,
}
