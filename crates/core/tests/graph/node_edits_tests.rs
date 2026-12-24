// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust::graph::dependency::Dependency;
use mudball4rust::graph::dependency_graph::DependencyGraph;
use mudball4rust::graph::dependency_kind::DependencyKind;
use mudball4rust::graph::edit_failure::EditFailure;
use mudball4rust::graph::node_edits::NodeEdits;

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
fn added_appends_the_node_with_its_weight() {
    // Arrange
    let graph = three_files();

    // Act
    let edited = NodeEdits::new(graph).added("d.rs", 4);

    // Assert
    let edited = edited.expect("the node is new");
    assert_eq!(edited.nodes[3], "d.rs");
    assert_eq!(edited.weights[3], 4);
}

#[test]
fn added_of_a_node_already_there_fails_naming_it() {
    // Arrange
    let graph = three_files();

    // Act
    let failure = NodeEdits::new(graph).added("a.rs", 1);

    // Assert
    assert_eq!(
        failure,
        Err(EditFailure::NodeExists {
            node: String::from("a.rs")
        })
    );
}

#[test]
fn merged_into_a_later_node_renumbers_the_dependencies() {
    // Arrange
    let graph = three_files();

    // Act
    let edited = NodeEdits::new(graph).merged("c.rs", "a.rs");

    // Assert
    let edited = edited.expect("both nodes exist");
    assert_eq!(
        edited.nodes,
        vec![String::from("b.rs"), String::from("c.rs")]
    );
    assert_eq!(edited.weights, vec![2, 4]);
    assert_eq!(edited.dependencies, vec![import(0, 1), import(1, 0)]);
}

#[test]
fn merged_into_an_unknown_node_fails_naming_it() {
    // Arrange
    let graph = three_files();

    // Act
    let failure = NodeEdits::new(graph).merged("z.rs", "a.rs");

    // Assert
    assert_eq!(
        failure,
        Err(EditFailure::UnknownNode {
            node: String::from("z.rs")
        })
    );
}

#[test]
fn merged_of_an_unknown_node_fails_naming_it() {
    // Arrange
    let graph = three_files();

    // Act
    let failure = NodeEdits::new(graph).merged("a.rs", "z.rs");

    // Assert
    assert_eq!(
        failure,
        Err(EditFailure::UnknownNode {
            node: String::from("z.rs")
        })
    );
}

#[test]
fn merged_sums_the_weights_and_drops_the_dependencies_between_the_two() {
    // Arrange
    let graph = three_files();

    // Act
    let edited = NodeEdits::new(graph).merged("b.rs", "c.rs");

    // Assert
    let edited = edited.expect("both nodes exist");
    assert_eq!(edited.weights, vec![1, 5]);
    assert_eq!(edited.dependencies, vec![import(0, 1)]);
}

#[test]
fn moved_of_an_unknown_node_fails_naming_it() {
    // Arrange
    let graph = three_files();

    // Act
    let failure = NodeEdits::new(graph).moved("z.rs", "y.rs");

    // Assert
    assert_eq!(
        failure,
        Err(EditFailure::UnknownNode {
            node: String::from("z.rs")
        })
    );
}

#[test]
fn moved_onto_a_node_already_there_fails_naming_it() {
    // Arrange
    let graph = three_files();

    // Act
    let failure = NodeEdits::new(graph).moved("c.rs", "a.rs");

    // Assert
    assert_eq!(
        failure,
        Err(EditFailure::NodeExists {
            node: String::from("a.rs")
        })
    );
}

#[test]
fn moved_renames_the_node_and_keeps_its_dependencies() {
    // Arrange
    let graph = three_files();

    // Act
    let edited = NodeEdits::new(graph).moved("c.rs", "parts/c.rs");

    // Assert
    let edited = edited.expect("the path is free");
    assert_eq!(edited.nodes[2], "parts/c.rs");
    assert_eq!(edited.dependencies, three_files().dependencies);
}

#[test]
fn weighed_of_an_unknown_node_fails_naming_it() {
    // Arrange
    let graph = three_files();

    // Act
    let failure = NodeEdits::new(graph).weighed("z.rs", 9);

    // Assert
    assert_eq!(
        failure,
        Err(EditFailure::UnknownNode {
            node: String::from("z.rs")
        })
    );
}

#[test]
fn weighed_sets_the_node_s_weight() {
    // Arrange
    let graph = three_files();

    // Act
    let edited = NodeEdits::new(graph).weighed("b.rs", 9);

    // Assert
    let edited = edited.expect("the node exists");
    assert_eq!(edited.weights, vec![1, 9, 3]);
}
