// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust::figures::type_count::TypeCount;
use mudball4rust::graph::dependency::Dependency;
use mudball4rust::graph::dependency_graph::DependencyGraph;
use mudball4rust::graph::dependency_kind::DependencyKind;
use mudball4rust_cli::check::what_if::file_name::FileName;
use mudball4rust_cli::check::what_if::file_names::FileNames;
use mudball4rust_cli::failures::run_failure::RunFailure;
use mudball4rust_cli::workspace::workspace_read::WorkspaceRead;

fn graph(nodes: &[&str], weights: &[u64], links: &[(usize, usize)]) -> DependencyGraph {
    DependencyGraph {
        nodes: nodes.iter().map(|node| String::from(*node)).collect(),
        weights: weights.to_vec(),
        dependencies: links
            .iter()
            .map(|(from, to)| Dependency {
                from: *from,
                to: *to,
                kind: DependencyKind::Import,
            })
            .collect(),
    }
}

fn workspace() -> WorkspaceRead {
    WorkspaceRead {
        root: String::from("/w"),
        names: vec![String::from("one"), String::from("two")],
        sources: vec![String::from("one/src"), String::from("two/src")],
        crates: graph(&["one", "two"], &[3, 1], &[]),
        counts: vec![
            TypeCount {
                traits: 0,
                types: 0
            };
            2
        ],
        files: vec![
            graph(&["a.rs", "parts/b.rs"], &[2, 1], &[]),
            graph(&["t.rs"], &[1], &[]),
        ],
    }
}

#[test]
fn resolved_of_a_crate_and_a_path_gives_the_member_and_its_file() {
    // Arrange
    let read = workspace();

    // Act
    let name = FileNames::new(&read).resolved("one:parts/b.rs");

    // Assert
    assert_eq!(
        name,
        Ok(FileName {
            member: 0,
            node: String::from("parts/b.rs"),
        })
    );
}

#[test]
fn resolved_of_a_name_with_no_crate_fails_saying_how_to_write_it() {
    // Arrange
    let read = workspace();

    // Act
    let failure = FileNames::new(&read).resolved("parts/b.rs");

    // Assert
    assert_eq!(
        failure,
        Err(RunFailure::Edit {
            reason: String::from("parts/b.rs names no file: write it as <crate>:<path>"),
        })
    );
}

#[test]
fn resolved_of_an_unknown_crate_fails_naming_it() {
    // Arrange
    let read = workspace();

    // Act
    let failure = FileNames::new(&read).resolved("three:a.rs");

    // Assert
    assert_eq!(
        failure,
        Err(RunFailure::Edit {
            reason: String::from("three is no crate of the workspace"),
        })
    );
}

#[test]
fn resolved_of_an_unknown_file_fails_naming_it() {
    // Arrange
    let read = workspace();

    // Act
    let failure = FileNames::new(&read).resolved("two:a.rs");

    // Assert
    assert_eq!(
        failure,
        Err(RunFailure::Edit {
            reason: String::from("two has no file a.rs"),
        })
    );
}
