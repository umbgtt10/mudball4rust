// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust::graph::dependency_kind::DependencyKind;

// One dependency a member declares, by the package it names and its kind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MemberDependency {
    pub name: String,
    pub kind: DependencyKind,
}
