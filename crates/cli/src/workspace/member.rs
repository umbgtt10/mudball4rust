// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::workspace::member_dependency::MemberDependency;

// One member of a workspace: its package's name, its folder and its source
// folder below the workspace's root, the source folder absent for a member
// with no library and no binary, and the dependencies it declares.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Member {
    pub name: String,
    pub folder: String,
    pub source: Option<String>,
    pub dependencies: Vec<MemberDependency>,
}
