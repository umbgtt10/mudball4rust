// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::check::what_if::figure_move::FigureMove;
use mudball4rust::folders::finding::Finding;

// What a move would do: every figure before and after it, and the offences it
// removes and adds.
#[derive(Clone, Debug, PartialEq)]
pub struct WhatIfResult {
    pub figures: Vec<FigureMove>,
    pub removed: Vec<Finding>,
    pub added: Vec<Finding>,
}
