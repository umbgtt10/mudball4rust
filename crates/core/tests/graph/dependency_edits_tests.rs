// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust::graph::dependency::Dependency;
use mudball4rust::graph::dependency_edits::DependencyEdits;
use mudball4rust::graph::dependency_graph::DependencyGraph;
use mudball4rust::graph::dependency_kind::DependencyKind;
use mudball4rust::graph::edit_failure::EditFailure;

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
fn linked_from_an_unknown_node_fails_naming_it() {
    // Arrange
    let graph = three_files();

    // Act
    let failure = DependencyEdits::new(graph).linked("z.rs", "a.rs");

    // Assert
    assert_eq!(
        failure,
        Err(EditFailure::UnknownNode {
            node: String::from("z.rs")
        })
    );
}

#[test]
fn linked_in_a_graph_with_no_dependency_adds_an_import() {
    // Arrange
    let graph = DependencyGraph {
        nodes: vec![String::from("a.rs"), String::from("b.rs")],
        weights: vec![1, 1],
        dependencies: Vec::new(),
    };

    // Act
    let edited = DependencyEdits::new(graph).linked("a.rs", "b.rs");

    // Assert
    let edited = edited.expect("both nodes exist");
    assert_eq!(edited.dependencies, vec![import(0, 1)]);
}

#[test]
fn linked_takes_the_kind_of_the_graph_s_first_dependency() {
    // Arrange
    let graph = DependencyGraph {
        nodes: vec![String::from("a"), String::from("b")],
        weights: vec![1, 1],
        dependencies: vec![Dependency {
            from: 0,
            to: 1,
            kind: DependencyKind::Dev,
        }],
    };

    // Act
    let edited = DependencyEdits::new(graph).linked("b", "a");

    // Assert
    let edited = edited.expect("both nodes exist");
    assert_eq!(edited.dependencies[1].kind, DependencyKind::Dev);
}

#[test]
fn linked_to_an_unknown_node_fails_naming_it() {
    // Arrange
    let graph = three_files();

    // Act
    let failure = DependencyEdits::new(graph).linked("a.rs", "z.rs");

    // Assert
    assert_eq!(
        failure,
        Err(EditFailure::UnknownNode {
            node: String::from("z.rs")
        })
    );
}

#[test]
fn without_a_dependency_not_there_fails_naming_both_ends() {
    // Arrange
    let graph = three_files();

    // Act
    let failure = DependencyEdits::new(graph).without("c.rs", "a.rs");

    // Assert
    assert_eq!(
        failure,
        Err(EditFailure::UnknownDependency {
            from: String::from("c.rs"),
            to: String::from("a.rs")
        })
    );
}

#[test]
fn without_a_dependency_removes_it() {
    // Arrange
    let graph = three_files();

    // Act
    let edited = DependencyEdits::new(graph).without("a.rs", "c.rs");

    // Assert
    let edited = edited.expect("the dependency exists");
    assert_eq!(edited.dependencies, vec![import(0, 1), import(1, 2)]);
}

#[test]
fn without_naming_an_unknown_source_fails_naming_it() {
    // Arrange
    let graph = three_files();

    // Act
    let failure = DependencyEdits::new(graph).without("z.rs", "a.rs");

    // Assert
    assert_eq!(
        failure,
        Err(EditFailure::UnknownNode {
            node: String::from("z.rs")
        })
    );
}

#[test]
fn without_naming_an_unknown_target_fails_naming_it() {
    // Arrange
    let graph = three_files();

    // Act
    let failure = DependencyEdits::new(graph).without("a.rs", "z.rs");

    // Assert
    assert_eq!(
        failure,
        Err(EditFailure::UnknownNode {
            node: String::from("z.rs")
        })
    );
}
