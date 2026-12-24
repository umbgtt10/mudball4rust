// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::folders::levelled_entry::LevelledEntry;
use alloc::string::String;
use alloc::vec::Vec;

// A folder's entries in levels, its own entries first within a level.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FolderLevel {
    pub folder: String,
    pub entries: Vec<LevelledEntry>,
}
