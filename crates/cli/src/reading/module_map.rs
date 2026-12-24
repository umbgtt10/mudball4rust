// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use std::collections::BTreeMap;

const MODULE_FILE: &str = "mod";
const ROOTS: [&str; 2] = ["lib", "main"];
const SEPARATOR: char = '/';
const SUFFIX: &str = ".rs";

// The files of a crate's source by the module each declares. The crate root
// and every mod.rs register modules and are not nodes of the graph: an import
// is the longest prefix of its path that is a module file, and one ending at
// a mod.rs targets no node.
pub struct ModuleMap {
    modules: BTreeMap<Vec<String>, String>,
}

impl ModuleMap {
    pub fn new(files: &[String]) -> Self {
        Self {
            modules: files
                .iter()
                .map(|file| (Self::module(file), file.clone()))
                .collect(),
        }
    }

    pub fn file_of(&self, path: &[String]) -> Option<String> {
        (1..=path.len())
            .rev()
            .find_map(|length| self.modules.get(&path[..length]))
            .filter(|file| Self::node(file))
            .cloned()
    }

    pub fn module_of(&self, file: &str) -> Vec<String> {
        Self::module(file)
    }

    pub fn nodes(&self) -> Vec<String> {
        let mut nodes: Vec<String> = self
            .modules
            .values()
            .filter(|file| Self::node(file))
            .cloned()
            .collect();
        nodes.sort();
        nodes
    }

    fn module(file: &str) -> Vec<String> {
        let stem = file.strip_suffix(SUFFIX).unwrap_or(file);
        let segments: Vec<String> = stem.split(SEPARATOR).map(String::from).collect();
        match segments.as_slice() {
            [only] if ROOTS.contains(&only.as_str()) => Vec::new(),
            [folders @ .., last] if last == MODULE_FILE => folders.to_vec(),
            _ => segments,
        }
    }

    fn node(file: &str) -> bool {
        let module = Self::module(file);
        let declared = file.strip_suffix(SUFFIX).unwrap_or(file);
        !module.is_empty() && module.join("/") == declared
    }
}
