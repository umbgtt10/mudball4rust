// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::string::String;

// The weighted NCCD of one scope -- a crate by its name, or the workspace.
#[derive(Clone, Debug, PartialEq)]
pub struct RecordedFigure {
    pub scope: String,
    pub nccd: f64,
}
