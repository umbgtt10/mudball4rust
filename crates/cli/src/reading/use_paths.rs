// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::reading::use_tree_paths::UseTreePaths;
use syn::File;
use syn::ItemMod;
use syn::ItemUse;
use syn::visit::Visit;
use syn::visit::visit_item_mod;

const CRATE: &str = "crate";
const SELF: &str = "self";
const SUPER: &str = "super";

// Every import of a file that names its own crate, as a path from the crate's
// root: `crate::` as written, `self::` and `super::` from the module the line
// sits in, the file's module or an inline module inside it. Every line counts,
// whatever `cfg` it sits under, inside a function or not; an import of another
// crate, or one climbing above the root, names nothing.
pub struct UsePaths {
    module: Vec<String>,
    inline: Vec<String>,
    paths: Vec<Vec<String>>,
}

impl UsePaths {
    pub fn new(module: Vec<String>) -> Self {
        Self {
            module,
            inline: Vec::new(),
            paths: Vec::new(),
        }
    }

    pub fn paths(self, file: &File) -> Vec<Vec<String>> {
        let mut visitor = self;
        visitor.visit_file(file);
        visitor.paths
    }

    fn resolved(&self, path: &[String]) -> Option<Vec<String>> {
        let here: Vec<String> = self.module.iter().chain(&self.inline).cloned().collect();
        let supers = path.iter().take_while(|segment| *segment == SUPER).count();
        let (base, rest) = match path.first().map(String::as_str) {
            Some(CRATE) => (Vec::new(), &path[1..]),
            Some(SELF) => (here, &path[1..]),
            Some(SUPER) if supers <= here.len() => {
                (here[..here.len() - supers].to_vec(), &path[supers..])
            }
            _ => return None,
        };
        Some(base.into_iter().chain(rest.iter().cloned()).collect())
    }
}

impl<'ast> Visit<'ast> for UsePaths {
    fn visit_item_mod(&mut self, item: &'ast ItemMod) {
        self.inline.push(item.ident.to_string());
        visit_item_mod(self, item);
        self.inline.pop();
    }

    fn visit_item_use(&mut self, item: &'ast ItemUse) {
        let named = UseTreePaths::new(Vec::new()).expanded(&item.tree);
        let resolved: Vec<Vec<String>> = named
            .iter()
            .filter_map(|path| self.resolved(path))
            .collect();
        self.paths.extend(resolved);
    }
}
