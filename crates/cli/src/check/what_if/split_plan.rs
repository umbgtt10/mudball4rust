// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::failures::run_failure::RunFailure;
use crate::reading::file_uses::FileUses;
use crate::reading::function_use::FunctionUse;
use mudball4rust::graph::dependency_graph::DependencyGraph;
use mudball4rust::graph::graph_edit::GraphEdit;
use std::collections::BTreeSet;

const PART: &str = "_split";
const SUFFIX: &str = ".rs";

// A file split by named functions, as the edits of its crate's graph: the
// functions go to a part beside it with the imports only they use, and the
// part and the file depend on each other where one mentions what the other
// keeps. Imports into the file stay on it.
pub struct SplitPlan<'a> {
    graph: &'a DependencyGraph,
    node: &'a str,
    uses: &'a FileUses,
    functions: &'a [String],
}

impl<'a> SplitPlan<'a> {
    pub fn new(
        graph: &'a DependencyGraph,
        node: &'a str,
        uses: &'a FileUses,
        functions: &'a [String],
    ) -> Self {
        Self {
            graph,
            node,
            uses,
            functions,
        }
    }

    pub fn edits(&self) -> Result<Vec<GraphEdit>, RunFailure> {
        if let Some(missing) = self.functions.iter().find(|function| {
            !self
                .uses
                .functions
                .iter()
                .any(|known| known.name == **function)
        }) {
            return Err(RunFailure::Edit {
                reason: format!("{} has no function named {missing}", self.node),
            });
        }
        let part = format!(
            "{}{PART}{SUFFIX}",
            self.node.strip_suffix(SUFFIX).unwrap_or(self.node)
        );
        let (moved, kept): (Vec<&FunctionUse>, Vec<&FunctionUse>) = self
            .uses
            .functions
            .iter()
            .partition(|function| self.functions.contains(&function.name));
        let weight = self
            .graph
            .nodes
            .iter()
            .zip(&self.graph.weights)
            .find(|(node, _)| *node == self.node)
            .map_or(1, |(_, weight)| *weight);
        let count = moved.len() as u64;
        let sizes = [
            GraphEdit::Add {
                node: part.clone(),
                weight: count.max(1),
            },
            GraphEdit::Weigh {
                node: String::from(self.node),
                weight: weight.saturating_sub(count).max(1),
            },
        ];
        Ok(sizes
            .into_iter()
            .chain(self.imports(&part, &moved, &kept))
            .chain(self.links(&part, &moved, &kept))
            .collect())
    }

    fn idents<'u>(functions: &[&'u FunctionUse]) -> BTreeSet<&'u String> {
        functions
            .iter()
            .flat_map(|function| function.idents.iter())
            .collect()
    }

    fn imports(&self, part: &str, moved: &[&FunctionUse], kept: &[&FunctionUse]) -> Vec<GraphEdit> {
        let split = Self::idents(moved);
        let rest: BTreeSet<&String> = Self::idents(kept)
            .into_iter()
            .chain(&self.uses.others)
            .collect();
        let targets: Vec<(&String, bool, bool)> = self
            .graph
            .dependencies
            .iter()
            .filter(|dependency| self.graph.nodes[dependency.from] == self.node)
            .map(|dependency| {
                let target = &self.graph.nodes[dependency.to];
                let names: Vec<&String> = self
                    .uses
                    .imports
                    .iter()
                    .filter(|import| import.node == *target)
                    .map(|import| &import.name)
                    .collect();
                let used = |by: &BTreeSet<&String>| names.iter().any(|name| by.contains(name));
                (target, used(&split), used(&rest))
            })
            .collect();
        let linked = targets
            .iter()
            .filter(|(_, split, _)| *split)
            .map(|(target, _, _)| GraphEdit::Link {
                from: String::from(part),
                to: (*target).clone(),
            });
        let dropped = targets
            .iter()
            .filter(|(_, split, rest)| *split && !*rest)
            .map(|(target, _, _)| GraphEdit::Without {
                from: String::from(self.node),
                to: (*target).clone(),
            });
        linked.chain(dropped).collect()
    }

    fn links(&self, part: &str, moved: &[&FunctionUse], kept: &[&FunctionUse]) -> Vec<GraphEdit> {
        let split = Self::idents(moved);
        let rest_functions = Self::idents(kept);
        let kept_names: BTreeSet<&String> = kept
            .iter()
            .map(|function| &function.name)
            .chain(&self.uses.items)
            .chain(
                self.uses
                    .fields
                    .iter()
                    .filter(|field| rest_functions.contains(field)),
            )
            .collect();
        let moved_names: BTreeSet<&String> = moved.iter().map(|function| &function.name).collect();
        let part_needs_file = split.iter().any(|name| kept_names.contains(name));
        let file_needs_part = rest_functions
            .iter()
            .chain(self.uses.others.iter().collect::<Vec<&String>>().iter())
            .any(|name| moved_names.contains(name));
        [
            (part_needs_file, part, self.node),
            (file_needs_part, self.node, part),
        ]
        .into_iter()
        .filter(|(needed, _, _)| *needed)
        .map(|(_, from, to)| GraphEdit::Link {
            from: String::from(from),
            to: String::from(to),
        })
        .collect()
    }
}
