// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::string::String;

// Why an edit could not be applied to a graph.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EditFailure {
    UnknownNode { node: String },
    UnknownDependency { from: String, to: String },
    NodeExists { node: String },
}
