// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::figures::martin::Martin;
use crate::figures::type_count::TypeCount;
use crate::graph::dependency_graph::DependencyGraph;
use alloc::collections::BTreeSet;
use alloc::vec::Vec;

// Martin's figures of each node of a graph of crates, each crate counted once
// however many dependencies name it; a crate with no coupling and no type
// scores zero on both, so one from the main sequence.
pub struct MartinFigures<'a> {
    graph: &'a DependencyGraph,
    counts: &'a [TypeCount],
}

impl<'a> MartinFigures<'a> {
    pub fn new(graph: &'a DependencyGraph, counts: &'a [TypeCount]) -> Self {
        Self { graph, counts }
    }

    pub fn figures(&self) -> Vec<Martin> {
        (0..self.graph.nodes.len())
            .map(|node| {
                let coupled = |near: &dyn Fn(usize, usize) -> Option<usize>| {
                    self.graph
                        .dependencies
                        .iter()
                        .filter(|dependency| dependency.from != dependency.to)
                        .filter_map(|dependency| near(dependency.from, dependency.to))
                        .collect::<BTreeSet<usize>>()
                        .len() as u64
                };
                let efferent = coupled(&|from, to| (from == node).then_some(to));
                let afferent = coupled(&|from, to| (to == node).then_some(from));
                let count = self.counts[node];
                let instability = Self::ratio(efferent, afferent + efferent);
                let abstractness = Self::ratio(count.traits, count.traits + count.types);
                Martin {
                    instability,
                    abstractness,
                    distance: (abstractness + instability - 1.0).abs(),
                }
            })
            .collect()
    }

    fn ratio(part: u64, whole: u64) -> f64 {
        match whole {
            0 => 0.0,
            _ => part as f64 / whole as f64,
        }
    }
}
