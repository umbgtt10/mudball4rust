// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::folders::entry_graph::EntryGraph;
use crate::folders::folder_entries::FolderEntries;
use crate::folders::link::Link;
use crate::folders::offence::Offence;
use crate::folders::scale::Scale;
use crate::graph::dependency::Dependency;
use crate::graph::dependency_graph::DependencyGraph;
use crate::graph::dependency_kind::DependencyKind;
use crate::graph::strong_components::StrongComponents;
use alloc::string::String;
use alloc::vec::Vec;

// The folder rule over a graph: every dependency judged at the lowest folder
// holding both ends -- an own entry may depend on a subfolder, a subfolder
// never on the folder's own entry, and no folder's entries in a loop. The
// offences sorted.
pub struct FolderRule<'a> {
    graph: &'a DependencyGraph,
    scale: Scale,
}

impl<'a> FolderRule<'a> {
    pub fn new(graph: &'a DependencyGraph, scale: Scale) -> Self {
        Self { graph, scale }
    }

    pub fn offences(&self) -> Vec<Offence> {
        let mut offences: Vec<Offence> = FolderEntries::new(self.graph, self.scale)
            .graphs()
            .iter()
            .flat_map(|folder| self.refused(folder).into_iter().chain(self.loops(folder)))
            .collect();
        offences.sort();
        offences
    }

    fn link(&self, index: usize) -> Link {
        let dependency = self.graph.dependencies[index];
        Link {
            from: self.graph.nodes[dependency.from].clone(),
            to: self.graph.nodes[dependency.to].clone(),
            kind: dependency.kind,
        }
    }

    fn loops(&self, folder: &EntryGraph) -> Vec<Offence> {
        let allowed: Vec<_> = folder.links.iter().filter(|link| !link.refused).collect();
        let entries = DependencyGraph {
            nodes: folder
                .entries
                .iter()
                .map(|entry| entry.name.clone())
                .collect(),
            weights: folder.entries.iter().map(|_| 1).collect(),
            dependencies: allowed
                .iter()
                .map(|link| Dependency {
                    from: link.from,
                    to: link.to,
                    kind: DependencyKind::Import,
                })
                .collect(),
        };
        StrongComponents::new(&entries)
            .loops()
            .into_iter()
            .map(|members| {
                let mut links: Vec<Link> = allowed
                    .iter()
                    .filter(|link| members.contains(&link.from) && members.contains(&link.to))
                    .map(|link| self.link(link.dependency))
                    .collect();
                links.sort();
                let mut names: Vec<String> = members
                    .iter()
                    .map(|member| entries.nodes[*member].clone())
                    .collect();
                names.sort();
                Offence::FolderLoop {
                    folder: folder.folder.clone(),
                    entries: names,
                    links,
                }
            })
            .collect()
    }

    fn refused(&self, folder: &EntryGraph) -> Vec<Offence> {
        folder
            .links
            .iter()
            .filter(|link| link.refused)
            .map(|link| {
                let link = self.link(link.dependency);
                let folder = folder.folder.clone();
                match self.scale {
                    Scale::Files => Offence::ParentImport { folder, link },
                    Scale::Crates => Offence::EnclosingCrate { folder, link },
                }
            })
            .collect()
    }
}
