// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust::figures::graph_figures::GraphFigures;
use mudball4rust::figures::type_count::TypeCount;
use mudball4rust::graph::dependency::Dependency;
use mudball4rust::graph::dependency_graph::DependencyGraph;
use mudball4rust::graph::dependency_kind::DependencyKind;
use mudball4rust_cli::check::measures::workspace_measure::WorkspaceMeasure;
use mudball4rust_cli::workspace::workspace_read::WorkspaceRead;

fn graph(nodes: &[&str], weights: &[u64], dependencies: &[(usize, usize)]) -> DependencyGraph {
    DependencyGraph {
        nodes: nodes.iter().map(|node| String::from(*node)).collect(),
        weights: weights.to_vec(),
        dependencies: dependencies
            .iter()
            .map(|(from, to)| Dependency {
                from: *from,
                to: *to,
                kind: DependencyKind::Normal,
            })
            .collect(),
    }
}

#[test]
fn figures_of_a_workspace_give_each_crate_s_weighted_nccd_then_the_workspace_s() {
    // Arrange
    let files = graph(&["a.rs", "b.rs"], &[2, 3], &[(0, 1)]);
    let crates = graph(&["one", "two"], &[5, 1], &[(0, 1)]);
    let workspace = WorkspaceRead {
        root: String::from("/w"),
        names: vec![String::from("one"), String::from("two")],
        sources: vec![String::from("one/src"), String::from("two/src")],
        crates: crates.clone(),
        counts: vec![
            TypeCount {
                traits: 0,
                types: 0
            };
            2
        ],
        files: vec![files.clone(), graph(&["c.rs"], &[1], &[])],
    };

    // Act
    let figures = WorkspaceMeasure::new(&workspace).figures();

    // Assert
    let scored: Vec<(&str, f64)> = figures
        .iter()
        .map(|figure| (figure.scope.as_str(), figure.nccd))
        .collect();
    assert_eq!(
        scored,
        vec![
            ("one", GraphFigures::new(&files).weighted_nccd()),
            ("two", 1.0),
            ("workspace", GraphFigures::new(&crates).weighted_nccd()),
        ]
    );
}
