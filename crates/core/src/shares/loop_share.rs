// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::shares::link_share::LinkShare;
use alloc::vec::Vec;

// One loop of a graph: its members, and the dependencies between them, the
// one whose removal loses most pairs first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoopShare {
    pub members: Vec<usize>,
    pub closing: Vec<LinkShare>,
}
