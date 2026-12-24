// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::workspace::member::Member;
use std::path::PathBuf;

// A workspace's root and its members, in cargo's order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkspaceLayout {
    pub root: PathBuf,
    pub members: Vec<Member>,
}
