// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::shares::link_share::LinkShare;
use crate::shares::loop_share::LoopShare;
use crate::shares::node_share::NodeShare;
use alloc::vec::Vec;

// What a graph's figures are made of: each node's share, each dependency's,
// and each loop with the dependencies closing it (section 13, M9).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Breakdown {
    pub nodes: Vec<NodeShare>,
    pub links: Vec<LinkShare>,
    pub loops: Vec<LoopShare>,
}
