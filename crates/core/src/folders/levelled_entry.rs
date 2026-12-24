// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::string::String;

// A folder's entry with its level: 0 for what nothing in the folder depends on,
// each entry one below the deepest entry depending on it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LevelledEntry {
    pub name: String,
    pub own: bool,
    pub level: usize,
}
