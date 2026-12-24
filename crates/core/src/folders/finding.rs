// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::folders::offence::Offence;
use alloc::string::String;

// An offence with where it was found: a crate's name for its files, the
// workspace's for its crates.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Finding {
    pub scope: String,
    pub offence: Offence,
}
