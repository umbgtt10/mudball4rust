// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::string::String;

// One scope's figure, as recorded and as measured now.
#[derive(Clone, Debug, PartialEq)]
pub struct FigureChange {
    pub scope: String,
    pub recorded: f64,
    pub current: f64,
}
