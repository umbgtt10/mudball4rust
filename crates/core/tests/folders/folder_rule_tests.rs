// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust::folders::folder_rule::FolderRule;
use mudball4rust::folders::link::Link;
use mudball4rust::folders::offence::Offence;
use mudball4rust::folders::scale::Scale;
use mudball4rust::graph::dependency::Dependency;
use mudball4rust::graph::dependency_graph::DependencyGraph;
use mudball4rust::graph::dependency_kind::DependencyKind;

fn graph(nodes: &[&str], links: &[(usize, usize, DependencyKind)]) -> DependencyGraph {
    DependencyGraph {
        nodes: nodes.iter().map(|node| String::from(*node)).collect(),
        weights: vec![1; nodes.len()],
        dependencies: links
            .iter()
            .map(|link| Dependency {
                from: link.0,
                to: link.1,
                kind: link.2,
            })
            .collect(),
    }
}

fn link(from: &str, to: &str, kind: DependencyKind) -> Link {
    Link {
        from: String::from(from),
        to: String::from(to),
        kind,
    }
}

#[test]
fn offences_of_a_crate_depending_on_the_crate_enclosing_its_folder_are_an_enclosing_crate() {
    // Arrange
    let graph = graph(
        &["tools/xtask", "tools/xtask/inner"],
        &[(1, 0, DependencyKind::Normal)],
    );

    // Act
    let offences = FolderRule::new(&graph, Scale::Crates).offences();

    // Assert
    assert_eq!(
        offences,
        vec![Offence::EnclosingCrate {
            folder: String::from("tools/xtask"),
            link: link("tools/xtask/inner", "tools/xtask", DependencyKind::Normal),
        }]
    );
}

#[test]
fn offences_of_a_crate_in_a_subfolder_depending_on_a_crate_beside_the_subfolder_are_none() {
    // Arrange
    let graph = graph(
        &[
            "protocol/core/types",
            "protocol/core/subprotocols/consensus",
        ],
        &[(1, 0, DependencyKind::Normal)],
    );

    // Act
    let offences = FolderRule::new(&graph, Scale::Crates).offences();

    // Assert
    assert!(offences.is_empty());
}

#[test]
fn offences_of_a_dev_dependency_closing_a_loop_between_crate_folders_are_a_folder_loop() {
    // Arrange
    let graph = graph(
        &["protocol/kernel", "protocol/fixtures"],
        &[(1, 0, DependencyKind::Normal), (0, 1, DependencyKind::Dev)],
    );

    // Act
    let offences = FolderRule::new(&graph, Scale::Crates).offences();

    // Assert
    assert_eq!(
        offences,
        vec![Offence::FolderLoop {
            folder: String::from("protocol"),
            entries: vec![String::from("fixtures"), String::from("kernel")],
            links: vec![
                link(
                    "protocol/fixtures",
                    "protocol/kernel",
                    DependencyKind::Normal
                ),
                link("protocol/kernel", "protocol/fixtures", DependencyKind::Dev),
            ],
        }]
    );
}

#[test]
fn offences_of_a_subfolder_importing_its_parent_s_own_file_are_a_parent_import() {
    // Arrange
    let graph = graph(
        &["node/node.rs", "node/parts/part.rs"],
        &[(1, 0, DependencyKind::Import)],
    );

    // Act
    let offences = FolderRule::new(&graph, Scale::Files).offences();

    // Assert
    assert_eq!(
        offences,
        vec![Offence::ParentImport {
            folder: String::from("node"),
            link: link("node/parts/part.rs", "node/node.rs", DependencyKind::Import),
        }]
    );
}

#[test]
fn offences_of_an_own_file_importing_a_subfolder_are_none() {
    // Arrange
    let graph = graph(
        &["node/node.rs", "node/parts/part.rs"],
        &[(0, 1, DependencyKind::Import)],
    );

    // Act
    let offences = FolderRule::new(&graph, Scale::Files).offences();

    // Assert
    assert!(offences.is_empty());
}

#[test]
fn offences_of_two_files_of_one_folder_both_ways_are_a_folder_loop() {
    // Arrange
    let graph = graph(
        &["model/key.rs", "model/record.rs"],
        &[
            (0, 1, DependencyKind::Import),
            (1, 0, DependencyKind::Import),
        ],
    );

    // Act
    let offences = FolderRule::new(&graph, Scale::Files).offences();

    // Assert
    assert_eq!(
        offences,
        vec![Offence::FolderLoop {
            folder: String::from("model"),
            entries: vec![String::from("key.rs"), String::from("record.rs")],
            links: vec![
                link("model/key.rs", "model/record.rs", DependencyKind::Import),
                link("model/record.rs", "model/key.rs", DependencyKind::Import),
            ],
        }]
    );
}

#[test]
fn offences_of_two_folders_looping_with_no_two_files_looping_are_a_folder_loop() {
    // Arrange
    let graph = graph(
        &["a/one.rs", "a/two.rs", "b/three.rs", "b/four.rs"],
        &[
            (0, 2, DependencyKind::Import),
            (3, 1, DependencyKind::Import),
        ],
    );

    // Act
    let offences = FolderRule::new(&graph, Scale::Files).offences();

    // Assert
    assert_eq!(
        offences,
        vec![Offence::FolderLoop {
            folder: String::new(),
            entries: vec![String::from("a"), String::from("b")],
            links: vec![
                link("a/one.rs", "b/three.rs", DependencyKind::Import),
                link("b/four.rs", "a/two.rs", DependencyKind::Import),
            ],
        }]
    );
}

#[test]
fn offences_of_two_subfolders_one_way_are_none() {
    // Arrange
    let graph = graph(
        &["node/recovery/admission.rs", "traits/storage.rs"],
        &[(0, 1, DependencyKind::Import)],
    );

    // Act
    let offences = FolderRule::new(&graph, Scale::Files).offences();

    // Assert
    assert!(offences.is_empty());
}
