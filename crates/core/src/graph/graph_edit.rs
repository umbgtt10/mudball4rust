// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::string::String;

// One change to a graph, its nodes named by their paths: a dependency removed,
// a node moved to another path, one node merged into another, a node added, a
// dependency added, a node's weight set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GraphEdit {
    Without { from: String, to: String },
    Move { node: String, path: String },
    Merge { kept: String, gone: String },
    Add { node: String, weight: u64 },
    Link { from: String, to: String },
    Weigh { node: String, weight: u64 },
}
