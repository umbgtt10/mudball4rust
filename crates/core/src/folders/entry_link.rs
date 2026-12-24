// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

// A dependency projected onto a folder: from one entry to another, by their
// indices among the folder's entries, with the dependency's index in the graph
// and whether the folder rule refuses it -- a subfolder on the folder's own
// entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EntryLink {
    pub from: usize,
    pub to: usize,
    pub dependency: usize,
    pub refused: bool,
}
