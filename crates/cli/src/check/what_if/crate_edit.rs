// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust::graph::graph_edit::GraphEdit;

// A move as the edits of one crate's graph of files.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CrateEdit {
    pub member: usize,
    pub edits: Vec<GraphEdit>,
}
