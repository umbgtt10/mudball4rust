// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

// One figure before and after a move, weighted by functions and over files.
#[derive(Clone, Debug, PartialEq)]
pub struct FigureMove {
    pub scope: String,
    pub before: f64,
    pub after: f64,
    pub files_before: f64,
    pub files_after: f64,
}
