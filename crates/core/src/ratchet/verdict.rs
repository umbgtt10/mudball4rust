// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::folders::finding::Finding;
use crate::ratchet::figure_change::FigureChange;
use crate::ratchet::recorded_figure::RecordedFigure;
use alloc::vec::Vec;

// A run against its baseline. The run fails on what is new, what grew and
// what rose; what went stale, what fell and what has no record are reported.
#[derive(Clone, Debug, PartialEq)]
pub struct Verdict {
    pub new: Vec<Finding>,
    pub grown: Vec<Finding>,
    pub stale: Vec<Finding>,
    pub raised: Vec<FigureChange>,
    pub lowered: Vec<FigureChange>,
    pub unrecorded: Vec<RecordedFigure>,
}
