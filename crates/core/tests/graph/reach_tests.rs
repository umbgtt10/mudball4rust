// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust::graph::dependency::Dependency;
use mudball4rust::graph::dependency_graph::DependencyGraph;
use mudball4rust::graph::dependency_kind::DependencyKind;
use mudball4rust::graph::reach::Reach;

fn chain_of_three() -> DependencyGraph {
    DependencyGraph {
        nodes: vec![
            String::from("a.rs"),
            String::from("b.rs"),
            String::from("c.rs"),
        ],
        weights: vec![1, 1, 1],
        dependencies: vec![import(0, 1), import(1, 2)],
    }
}

fn import(from: usize, to: usize) -> Dependency {
    Dependency {
        from,
        to,
        kind: DependencyKind::Import,
    }
}

#[test]
fn from_the_head_of_a_chain_reaches_every_node() {
    // Arrange
    let graph = chain_of_three();

    // Act
    let reached = Reach::new(&graph).from(0);

    // Assert
    assert_eq!(reached, vec![true, true, true]);
}

#[test]
fn from_the_tail_of_a_chain_reaches_itself_alone() {
    // Arrange
    let graph = chain_of_three();

    // Act
    let reached = Reach::new(&graph).from(2);

    // Assert
    assert_eq!(reached, vec![false, false, true]);
}

#[test]
fn from_without_the_chain_s_first_link_reaches_the_head_alone() {
    // Arrange
    let graph = chain_of_three();

    // Act
    let reached = Reach::new(&graph).from_without(0, 0);

    // Assert
    assert_eq!(reached, vec![true, false, false]);
}

#[test]
fn of_every_node_of_a_loop_reaches_both_from_each() {
    // Arrange
    let graph = DependencyGraph {
        nodes: vec![String::from("a.rs"), String::from("b.rs")],
        weights: vec![1, 1],
        dependencies: vec![import(0, 1), import(1, 0)],
    };

    // Act
    let reached = Reach::new(&graph).of_every_node();

    // Assert
    assert_eq!(reached, vec![vec![true, true], vec![true, true]]);
}
