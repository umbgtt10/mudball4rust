// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::figures::folder_figure::FolderFigure;
use crate::figures::graph_figures::GraphFigures;
use crate::folders::entry_graph::EntryGraph;
use crate::graph::dependency::Dependency;
use crate::graph::dependency_graph::DependencyGraph;
use crate::graph::dependency_kind::DependencyKind;
use alloc::vec;
use alloc::vec::Vec;

// Each folder's NCCD over its entries, each entry one node whatever it holds,
// reported beside the gated figure, never gated itself (section 10).
pub struct FolderFigures<'a> {
    graphs: &'a [EntryGraph],
}

impl<'a> FolderFigures<'a> {
    pub fn new(graphs: &'a [EntryGraph]) -> Self {
        Self { graphs }
    }

    pub fn figures(&self) -> Vec<FolderFigure> {
        self.graphs
            .iter()
            .map(|folder| {
                let graph = DependencyGraph {
                    nodes: folder
                        .entries
                        .iter()
                        .map(|entry| entry.name.clone())
                        .collect(),
                    weights: vec![1; folder.entries.len()],
                    dependencies: folder
                        .links
                        .iter()
                        .map(|link| Dependency {
                            from: link.from,
                            to: link.to,
                            kind: DependencyKind::Import,
                        })
                        .collect(),
                };
                FolderFigure {
                    folder: folder.folder.clone(),
                    nccd: GraphFigures::new(&graph).nccd(),
                }
            })
            .collect()
    }
}
