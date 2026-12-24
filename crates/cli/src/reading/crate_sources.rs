// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::failures::run_failure::RunFailure;
use crate::reading::crate_read::CrateRead;
use crate::reading::module_map::ModuleMap;
use crate::reading::source_file::SourceFile;
use crate::reading::source_text::SourceText;
use mudball4rust::figures::type_count::TypeCount;
use mudball4rust::graph::dependency::Dependency;
use mudball4rust::graph::dependency_graph::DependencyGraph;
use mudball4rust::graph::dependency_kind::DependencyKind;
use std::collections::BTreeSet;

// One crate's source read into its graph: a node per file that is not the
// crate root or a mod.rs, weighed by its functions and at least one; an
// import for each other file it imports, once; the traits and types of every
// file. A file that does not parse fails the read, named from the folder.
pub struct CrateSources {
    folder: String,
    files: Vec<SourceText>,
}

impl CrateSources {
    pub fn new(folder: String, files: Vec<SourceText>) -> Self {
        Self { folder, files }
    }

    pub fn read(&self) -> Result<CrateRead, RunFailure> {
        let paths: Vec<String> = self.files.iter().map(|file| file.path.clone()).collect();
        let map = ModuleMap::new(&paths);
        let nodes = map.nodes();
        let parsed = self
            .files
            .iter()
            .map(|file| SourceFile::parse(&self.shown(&file.path), &file.text))
            .collect::<Result<Vec<SourceFile>, RunFailure>>()?;
        let position = |file: &str| nodes.iter().position(|node| node == file);
        let mut weights = vec![1; nodes.len()];
        let mut imports = BTreeSet::new();
        let mut counts = TypeCount {
            traits: 0,
            types: 0,
        };
        for (text, source) in self.files.iter().zip(&parsed) {
            let counted = source.count();
            counts.traits += counted.traits;
            counts.types += counted.types;
            if let Some(from) = position(&text.path) {
                weights[from] = counted.functions.max(1);
                imports.extend(
                    source
                        .read(&map.module_of(&text.path))
                        .iter()
                        .filter_map(|import| map.file_of(import))
                        .filter_map(|file| position(&file))
                        .filter(|to| *to != from)
                        .map(|to| (from, to)),
                );
            }
        }
        Ok(CrateRead {
            graph: DependencyGraph {
                nodes,
                weights,
                dependencies: imports
                    .into_iter()
                    .map(|(from, to)| Dependency {
                        from,
                        to,
                        kind: DependencyKind::Import,
                    })
                    .collect(),
            },
            counts,
        })
    }

    fn shown(&self, path: &str) -> String {
        match self.folder.is_empty() {
            true => String::from(path),
            false => format!("{}/{path}", self.folder),
        }
    }
}
