// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust::graph::dependency::Dependency;
use mudball4rust::graph::dependency_graph::DependencyGraph;
use mudball4rust::graph::dependency_kind::DependencyKind;
use mudball4rust::graph::strong_components::StrongComponents;

fn graph(nodes: usize, links: &[(usize, usize)]) -> DependencyGraph {
    DependencyGraph {
        nodes: (0..nodes).map(|node| format!("{node}.rs")).collect(),
        weights: vec![1; nodes],
        dependencies: links
            .iter()
            .map(|link| Dependency {
                from: link.0,
                to: link.1,
                kind: DependencyKind::Import,
            })
            .collect(),
    }
}

#[test]
fn components_of_a_loop_of_three_name_all_three() {
    // Arrange
    let looped = graph(4, &[(0, 1), (1, 2), (2, 0), (2, 3)]);

    // Act
    let components = StrongComponents::new(&looped).components();

    // Assert
    assert_eq!(components, vec![vec![0, 1, 2], vec![3]]);
}

#[test]
fn components_of_a_tree_are_single_nodes() {
    // Arrange
    let tree = graph(3, &[(0, 1), (0, 2)]);

    // Act
    let components = StrongComponents::new(&tree).components();

    // Assert
    assert_eq!(components, vec![vec![0], vec![1], vec![2]]);
}

#[test]
fn loops_of_a_graph_leave_out_the_nodes_outside_every_loop() {
    // Arrange
    let looped = graph(5, &[(0, 1), (1, 0), (2, 3), (3, 2), (3, 4)]);

    // Act
    let loops = StrongComponents::new(&looped).loops();

    // Assert
    assert_eq!(loops, vec![vec![0, 1], vec![2, 3]]);
}
