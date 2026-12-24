// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::folders::finding::Finding;
use crate::ratchet::recorded_figure::RecordedFigure;
use alloc::vec::Vec;

// What was accepted when the gate arrived: the offences, and the figure of
// each crate and of the workspace (section 13).
#[derive(Clone, Debug, PartialEq)]
pub struct Baseline {
    pub findings: Vec<Finding>,
    pub figures: Vec<RecordedFigure>,
}
