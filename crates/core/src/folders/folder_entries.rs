// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::folders::entry::Entry;
use crate::folders::entry_graph::EntryGraph;
use crate::folders::entry_link::EntryLink;
use crate::folders::folder_projection::FolderProjection;
use crate::folders::placement::Placement;
use crate::folders::scale::Scale;
use crate::graph::dependency_graph::DependencyGraph;
use alloc::collections::BTreeMap;
use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec::Vec;

// Every folder of a graph with its entries and the dependencies judged at it,
// the folders sorted by path. At the crate scale a crate's own folder counts
// only where another crate lies inside it.
pub struct FolderEntries<'a> {
    graph: &'a DependencyGraph,
    projection: FolderProjection,
    scale: Scale,
}

impl<'a> FolderEntries<'a> {
    pub fn new(graph: &'a DependencyGraph, scale: Scale) -> Self {
        Self {
            graph,
            projection: FolderProjection::new(scale),
            scale,
        }
    }

    pub fn graphs(&self) -> Vec<EntryGraph> {
        let placements = self.placements();
        self.entries()
            .into_iter()
            .map(|(folder, entries)| Self::graph(folder, entries, &placements))
            .collect()
    }

    fn entries(&self) -> BTreeMap<String, BTreeSet<Entry>> {
        let held = self.graph.nodes.iter().flat_map(|node| {
            let folders = self.projection.folders_of(node);
            let kept = match self.scale {
                Scale::Files => folders.len(),
                Scale::Crates => folders.len() - 1,
            };
            folders
                .into_iter()
                .take(kept)
                .map(move |folder| (self.projection.entry(node, &folder), folder))
        });
        let entries = held.fold(BTreeMap::new(), Self::held);
        match self.scale {
            Scale::Files => entries,
            Scale::Crates => self.with_own_crates(entries),
        }
    }

    fn graph(
        folder: String,
        entries: BTreeSet<Entry>,
        placements: &[(usize, Placement)],
    ) -> EntryGraph {
        let entries: Vec<Entry> = entries.into_iter().collect();
        let position = |wanted: &Entry| entries.iter().position(|entry| entry == wanted);
        let links = placements
            .iter()
            .filter(|(_, placement)| placement.folder == folder)
            .filter_map(|(dependency, placement)| {
                position(&placement.from)
                    .zip(position(&placement.to))
                    .map(|(from, to)| EntryLink {
                        from,
                        to,
                        dependency: *dependency,
                        refused: !placement.from.own && placement.to.own,
                    })
            })
            .collect();
        EntryGraph {
            folder,
            entries,
            links,
        }
    }

    fn held(
        entries: BTreeMap<String, BTreeSet<Entry>>,
        (entry, folder): (Entry, String),
    ) -> BTreeMap<String, BTreeSet<Entry>> {
        let mut entries = entries;
        entries.entry(folder).or_default().insert(entry);
        entries
    }

    fn placements(&self) -> Vec<(usize, Placement)> {
        self.graph
            .dependencies
            .iter()
            .enumerate()
            .filter(|(_, dependency)| dependency.from != dependency.to)
            .map(|(index, dependency)| {
                (
                    index,
                    self.projection.placement(
                        &self.graph.nodes[dependency.from],
                        &self.graph.nodes[dependency.to],
                    ),
                )
            })
            .collect()
    }

    fn with_own_crates(
        &self,
        entries: BTreeMap<String, BTreeSet<Entry>>,
    ) -> BTreeMap<String, BTreeSet<Entry>> {
        let own = self
            .graph
            .nodes
            .iter()
            .filter(|node| entries.contains_key(node.as_str()))
            .map(|node| (self.projection.entry(node, node), node.clone()))
            .collect::<Vec<_>>();
        own.into_iter().fold(entries, Self::held)
    }
}
