// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

// One dependency's part of a graph's weighted CCD: the pairs lost were it to
// go, none where another path gives the same reach.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LinkShare {
    pub dependency: usize,
    pub pairs: u64,
}
