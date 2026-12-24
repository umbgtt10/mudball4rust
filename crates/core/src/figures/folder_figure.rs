// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::string::String;

// The NCCD of one folder over its entries: where in a crate reach gathers.
#[derive(Clone, Debug, PartialEq)]
pub struct FolderFigure {
    pub folder: String,
    pub nccd: f64,
}
