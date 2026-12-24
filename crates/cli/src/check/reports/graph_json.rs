// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust::figures::graph_figures::GraphFigures;
use mudball4rust::graph::dependency_graph::DependencyGraph;
use mudball4rust::shares::graph_breakdown::GraphBreakdown;
use mudball4rust::shares::link_share::LinkShare;
use serde_json::Value;
use serde_json::json;

// One graph's figures and breakdown as JSON, every node and dependency named
// by its path so two runs compare (section 13).
pub struct GraphJson<'a> {
    graph: &'a DependencyGraph,
}

impl<'a> GraphJson<'a> {
    pub fn new(graph: &'a DependencyGraph) -> Self {
        Self { graph }
    }

    pub fn value(&self) -> Value {
        let figures = GraphFigures::new(self.graph);
        let breakdown = GraphBreakdown::new(self.graph).breakdown();
        let path = |node: usize| self.graph.nodes[node].clone();
        let link = |share: &LinkShare| {
            let dependency = &self.graph.dependencies[share.dependency];
            json!({ "from": path(dependency.from), "to": path(dependency.to), "pairs": share.pairs })
        };
        json!({
            "nccd": figures.nccd(),
            "weighted_nccd": figures.weighted_nccd(),
            "propagation_cost": figures.propagation_cost(),
            "weighted_ccd": figures.weighted_ccd(),
            "nodes": breakdown.nodes.iter().map(|share| json!({
                "path": path(share.node),
                "functions": share.weight,
                "reaches": share.reaches,
                "reached_by": share.reached_by,
                "pairs": share.pairs,
            })).collect::<Vec<Value>>(),
            "links": breakdown.links.iter().map(link).collect::<Vec<Value>>(),
            "loops": breakdown.loops.iter().map(|share| json!({
                "members": share.members.iter().map(|member| path(*member)).collect::<Vec<String>>(),
                "closing": share.closing.iter().map(link).collect::<Vec<Value>>(),
            })).collect::<Vec<Value>>(),
        })
    }
}
