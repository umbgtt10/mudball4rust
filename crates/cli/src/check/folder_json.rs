// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust::figures::folder_figures::FolderFigures;
use mudball4rust::folders::folder_entries::FolderEntries;
use mudball4rust::folders::folder_levels::FolderLevels;
use mudball4rust::folders::scale::Scale;
use mudball4rust::graph::dependency_graph::DependencyGraph;
use serde_json::Value;
use serde_json::json;

// Each folder of a crate as JSON: its figure over its entries and its
// entries in levels, own files first.
pub struct FolderJson<'a> {
    files: &'a DependencyGraph,
}

impl<'a> FolderJson<'a> {
    pub fn new(files: &'a DependencyGraph) -> Self {
        Self { files }
    }

    pub fn value(&self) -> Value {
        let graphs = FolderEntries::new(self.files, Scale::Files).graphs();
        let figures = FolderFigures::new(&graphs).figures();
        let levels = FolderLevels::new(&graphs).levels();
        Value::Array(
            figures
                .iter()
                .zip(&levels)
                .map(|(figure, level)| {
                    json!({
                        "folder": figure.folder,
                        "nccd": figure.nccd,
                        "levels": level.entries.iter().map(|entry| json!({
                            "entry": entry.name,
                            "own": entry.own,
                            "level": entry.level,
                        })).collect::<Vec<Value>>(),
                    })
                })
                .collect(),
        )
    }
}
