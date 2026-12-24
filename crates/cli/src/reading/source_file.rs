// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::failures::run_failure::RunFailure;
use crate::reading::file_uses::FileUses;
use crate::reading::ident_collector::IdentCollector;
use crate::reading::item_counter::ItemCounter;
use crate::reading::item_counts::ItemCounts;
use crate::reading::module_map::ModuleMap;
use crate::reading::named_import::NamedImport;
use crate::reading::use_paths::UsePaths;
use syn::File;
use syn::parse_file;

// One file of a crate, parsed: its imports of its own crate and its counts.
pub struct SourceFile {
    syntax: File,
}

impl SourceFile {
    pub fn parse(path: &str, text: &str) -> Result<Self, RunFailure> {
        parse_file(text)
            .map(|syntax| Self { syntax })
            .map_err(|error| RunFailure::Unparsable {
                path: String::from(path),
                reason: error.to_string(),
            })
    }

    pub fn count(&self) -> ItemCounts {
        ItemCounter::default().counts(&self.syntax)
    }

    pub fn read(&self, module: &[String]) -> Vec<Vec<String>> {
        UsePaths::new(module.to_vec()).paths(&self.syntax)
    }

    pub fn uses(&self, module: &[String], map: &ModuleMap) -> FileUses {
        let collected = IdentCollector::default().uses(&self.syntax);
        let imports = self
            .read(module)
            .iter()
            .filter_map(|path| {
                Some(NamedImport {
                    name: path.last()?.clone(),
                    node: map.file_of(path)?,
                })
            })
            .collect();
        FileUses {
            imports,
            ..collected
        }
    }
}
