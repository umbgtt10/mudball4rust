// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

// One node's part of a graph's figures: how many nodes it reaches and is
// reached by, itself included, its weight, and its pairs -- its weight times
// the weight of everything it reaches -- which add up to the weighted CCD.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NodeShare {
    pub node: usize,
    pub reaches: usize,
    pub reached_by: usize,
    pub weight: u64,
    pub pairs: u64,
}
