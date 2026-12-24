// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust::graph::dependency::Dependency;
use mudball4rust::graph::dependency_graph::DependencyGraph;
use mudball4rust::graph::dependency_kind::DependencyKind;
use mudball4rust::graph::edit_failure::EditFailure;
use mudball4rust::graph::node_index::NodeIndex;

fn import(from: usize, to: usize) -> Dependency {
    Dependency {
        from,
        to,
        kind: DependencyKind::Import,
    }
}

fn three_files() -> DependencyGraph {
    DependencyGraph {
        nodes: vec![
            String::from("a.rs"),
            String::from("b.rs"),
            String::from("c.rs"),
        ],
        weights: vec![1, 2, 3],
        dependencies: vec![import(0, 1), import(1, 2), import(0, 2)],
    }
}

#[test]
fn absent_of_a_new_path_is_ok() {
    // Arrange
    let graph = three_files();

    // Act
    let absent = NodeIndex::new(&graph).absent("d.rs");

    // Assert
    assert_eq!(absent, Ok(()));
}

#[test]
fn absent_of_a_node_there_fails_naming_it() {
    // Arrange
    let graph = three_files();

    // Act
    let failure = NodeIndex::new(&graph).absent("b.rs");

    // Assert
    assert_eq!(
        failure,
        Err(EditFailure::NodeExists {
            node: String::from("b.rs")
        })
    );
}

#[test]
fn position_of_a_node_is_its_index() {
    // Arrange
    let graph = three_files();

    // Act
    let position = NodeIndex::new(&graph).position("c.rs");

    // Assert
    assert_eq!(position, Ok(2));
}

#[test]
fn position_of_an_unknown_node_fails_naming_it() {
    // Arrange
    let graph = three_files();

    // Act
    let failure = NodeIndex::new(&graph).position("z.rs");

    // Assert
    assert_eq!(
        failure,
        Err(EditFailure::UnknownNode {
            node: String::from("z.rs")
        })
    );
}
