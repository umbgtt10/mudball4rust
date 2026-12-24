// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::folders::entry_graph::EntryGraph;
use crate::folders::folder_level::FolderLevel;
use crate::folders::levelled_entry::LevelledEntry;
use crate::graph::dependency::Dependency;
use crate::graph::dependency_graph::DependencyGraph;
use crate::graph::dependency_kind::DependencyKind;
use crate::graph::strong_components::StrongComponents;
use alloc::vec;
use alloc::vec::Vec;

// Each folder's entries in levels over the dependencies the rule allows: the
// members of a loop share a level, and each entry sits one below the deepest
// entry depending on it.
pub struct FolderLevels<'a> {
    graphs: &'a [EntryGraph],
}

impl<'a> FolderLevels<'a> {
    pub fn new(graphs: &'a [EntryGraph]) -> Self {
        Self { graphs }
    }

    pub fn levels(&self) -> Vec<FolderLevel> {
        self.graphs.iter().map(Self::level).collect()
    }

    fn level(folder: &EntryGraph) -> FolderLevel {
        let entries = DependencyGraph {
            nodes: folder
                .entries
                .iter()
                .map(|entry| entry.name.clone())
                .collect(),
            weights: vec![1; folder.entries.len()],
            dependencies: folder
                .links
                .iter()
                .filter(|link| !link.refused)
                .map(|link| Dependency {
                    from: link.from,
                    to: link.to,
                    kind: DependencyKind::Import,
                })
                .collect(),
        };
        let components = StrongComponents::new(&entries).components();
        let mut component_of = vec![0; entries.nodes.len()];
        for (index, members) in components.iter().enumerate() {
            for member in members {
                component_of[*member] = index;
            }
        }
        let mut depth = vec![0; components.len()];
        for _ in 0..components.len() {
            for dependency in &entries.dependencies {
                let (from, to) = (component_of[dependency.from], component_of[dependency.to]);
                if from != to && depth[to] < depth[from] + 1 {
                    depth[to] = depth[from] + 1;
                }
            }
        }
        let mut levelled: Vec<LevelledEntry> = folder
            .entries
            .iter()
            .enumerate()
            .map(|(index, entry)| LevelledEntry {
                name: entry.name.clone(),
                own: entry.own,
                level: depth[component_of[index]],
            })
            .collect();
        levelled.sort_by(|left, right| {
            (left.level, !left.own, &left.name).cmp(&(right.level, !right.own, &right.name))
        });
        FolderLevel {
            folder: folder.folder.clone(),
            entries: levelled,
        }
    }
}
