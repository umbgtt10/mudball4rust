// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

// A file of the workspace: the crate holding it and its path in its graph.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileName {
    pub member: usize,
    pub node: String,
}
