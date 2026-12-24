// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::reading::function_use::FunctionUse;
use crate::reading::named_import::NamedImport;
use std::collections::BTreeSet;

// What a file's parts mention, for splitting it: each function's names, the
// names everywhere else but its imports, the items and fields it defines, and
// each name it imports with the file that defines it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileUses {
    pub functions: Vec<FunctionUse>,
    pub others: BTreeSet<String>,
    pub items: BTreeSet<String>,
    pub fields: BTreeSet<String>,
    pub imports: Vec<NamedImport>,
}
