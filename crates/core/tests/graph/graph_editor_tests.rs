// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust::graph::dependency::Dependency;
use mudball4rust::graph::dependency_graph::DependencyGraph;
use mudball4rust::graph::dependency_kind::DependencyKind;
use mudball4rust::graph::edit_failure::EditFailure;
use mudball4rust::graph::graph_edit::GraphEdit;
use mudball4rust::graph::graph_editor::GraphEditor;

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
fn applied_add_and_link_append_the_node_and_an_import() {
    // Arrange
    let graph = three_files();
    let edits = [
        GraphEdit::Add {
            node: String::from("d.rs"),
            weight: 4,
        },
        GraphEdit::Link {
            from: String::from("d.rs"),
            to: String::from("a.rs"),
        },
    ];

    // Act
    let edited = GraphEditor::new(&graph)
        .applied(&edits)
        .expect("both edits apply");

    // Assert
    assert_eq!(edited.nodes[3], "d.rs");
    assert_eq!(edited.weights[3], 4);
    assert_eq!(edited.dependencies[3], import(3, 0));
}

#[test]
fn applied_add_of_a_node_already_there_fails_naming_it() {
    // Arrange
    let graph = three_files();
    let edits = [GraphEdit::Add {
        node: String::from("a.rs"),
        weight: 1,
    }];

    // Act
    let failure = GraphEditor::new(&graph).applied(&edits);

    // Assert
    assert_eq!(
        failure,
        Err(EditFailure::NodeExists {
            node: String::from("a.rs")
        })
    );
}

#[test]
fn applied_leaves_the_graph_it_starts_from_untouched() {
    // Arrange
    let graph = three_files();
    let edits = [GraphEdit::Without {
        from: String::from("a.rs"),
        to: String::from("b.rs"),
    }];

    // Act
    let _ = GraphEditor::new(&graph).applied(&edits);

    // Assert
    assert_eq!(graph, three_files());
}

#[test]
fn applied_merge_sums_the_weights_and_drops_the_dependencies_between_the_two() {
    // Arrange
    let graph = three_files();
    let edits = [GraphEdit::Merge {
        kept: String::from("a.rs"),
        gone: String::from("b.rs"),
    }];

    // Act
    let edited = GraphEditor::new(&graph)
        .applied(&edits)
        .expect("the merge applies");

    // Assert
    assert_eq!(
        edited.nodes,
        vec![String::from("a.rs"), String::from("c.rs")]
    );
    assert_eq!(edited.weights, vec![3, 3]);
    assert_eq!(edited.dependencies, vec![import(0, 1)]);
}

#[test]
fn applied_move_renames_the_node_and_keeps_its_dependencies() {
    // Arrange
    let graph = three_files();
    let edits = [GraphEdit::Move {
        node: String::from("c.rs"),
        path: String::from("parts/c.rs"),
    }];

    // Act
    let edited = GraphEditor::new(&graph)
        .applied(&edits)
        .expect("the move applies");

    // Assert
    assert_eq!(edited.nodes[2], "parts/c.rs");
    assert_eq!(edited.dependencies, three_files().dependencies);
}

#[test]
fn applied_weigh_sets_the_node_s_weight() {
    // Arrange
    let graph = three_files();
    let edits = [GraphEdit::Weigh {
        node: String::from("b.rs"),
        weight: 9,
    }];

    // Act
    let edited = GraphEditor::new(&graph)
        .applied(&edits)
        .expect("the weight applies");

    // Assert
    assert_eq!(edited.weights, vec![1, 9, 3]);
}

#[test]
fn applied_without_a_dependency_removes_it() {
    // Arrange
    let graph = three_files();
    let edits = [GraphEdit::Without {
        from: String::from("a.rs"),
        to: String::from("c.rs"),
    }];

    // Act
    let edited = GraphEditor::new(&graph)
        .applied(&edits)
        .expect("the removal applies");

    // Assert
    assert_eq!(edited.dependencies, vec![import(0, 1), import(1, 2)]);
}
