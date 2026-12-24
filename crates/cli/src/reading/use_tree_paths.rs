// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use syn::Ident;
use syn::UseTree;

const SELF: &str = "self";

// Every path one use tree names, from a prefix: a group gives one each, a
// rename its original, a glob and a "self" the module they stand in.
pub struct UseTreePaths {
    prefix: Vec<String>,
}

impl UseTreePaths {
    pub fn new(prefix: Vec<String>) -> Self {
        Self { prefix }
    }

    pub fn expanded(&self, tree: &UseTree) -> Vec<Vec<String>> {
        match tree {
            UseTree::Path(path) => Self::new(self.extended(&path.ident)).expanded(&path.tree),
            UseTree::Name(name) if name.ident == SELF => vec![self.prefix.clone()],
            UseTree::Name(name) => vec![self.extended(&name.ident)],
            UseTree::Rename(rename) => vec![self.extended(&rename.ident)],
            UseTree::Glob(_) => vec![self.prefix.clone()],
            UseTree::Group(group) => group
                .items
                .iter()
                .flat_map(|item| self.expanded(item))
                .collect(),
        }
    }

    fn extended(&self, ident: &Ident) -> Vec<String> {
        self.prefix
            .iter()
            .cloned()
            .chain([ident.to_string()])
            .collect()
    }
}
