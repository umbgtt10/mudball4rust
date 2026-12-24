// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

// A name a file imports and the file of its crate that defines it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NamedImport {
    pub name: String,
    pub node: String,
}
