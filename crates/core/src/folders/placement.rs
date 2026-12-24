// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::folders::entry::Entry;
use alloc::string::String;

// Where a dependency is judged: the lowest folder holding both ends, and the
// entry of that folder holding each.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Placement {
    pub folder: String,
    pub from: Entry,
    pub to: Entry,
}
