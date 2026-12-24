// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::folders::entry::Entry;
use crate::folders::entry_link::EntryLink;
use alloc::string::String;
use alloc::vec::Vec;

// One folder's entries, sorted, and the dependencies judged at it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EntryGraph {
    pub folder: String,
    pub entries: Vec<Entry>,
    pub links: Vec<EntryLink>,
}
