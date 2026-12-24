// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust::folders::folder_entries::FolderEntries;
use mudball4rust::folders::folder_levels::FolderLevels;
use mudball4rust::folders::levelled_entry::LevelledEntry;
use mudball4rust::folders::scale::Scale;
use mudball4rust::graph::dependency::Dependency;
use mudball4rust::graph::dependency_graph::DependencyGraph;
use mudball4rust::graph::dependency_kind::DependencyKind;

fn levelled(name: &str, own: bool, level: usize) -> LevelledEntry {
    LevelledEntry {
        name: String::from(name),
        own,
        level,
    }
}

#[test]
fn levels_of_a_folder_put_its_own_files_first_and_each_entry_below_what_imports_it() {
    // Arrange
    let nodes = [
        "node/node.rs",
        "node/recovery/admission.rs",
        "node/dispatching/dispatch.rs",
        "node/parts/parts.rs",
        "node/helper.rs",
    ];
    let links = [(0, 1), (0, 2), (1, 2), (1, 3), (2, 3)];
    let graph = DependencyGraph {
        nodes: nodes.iter().map(|node| String::from(*node)).collect(),
        weights: vec![1; nodes.len()],
        dependencies: links
            .iter()
            .map(|link: &(usize, usize)| Dependency {
                from: link.0,
                to: link.1,
                kind: DependencyKind::Import,
            })
            .collect(),
    };
    let graphs = FolderEntries::new(&graph, Scale::Files).graphs();

    // Act
    let levels = FolderLevels::new(&graphs).levels();

    // Assert
    let node = levels
        .iter()
        .find(|level| level.folder == "node")
        .expect("the folder node/ is levelled");
    assert_eq!(
        node.entries,
        vec![
            levelled("helper.rs", true, 0),
            levelled("node.rs", true, 0),
            levelled("recovery", false, 1),
            levelled("dispatching", false, 2),
            levelled("parts", false, 3),
        ]
    );
}

#[test]
fn levels_of_entries_in_a_loop_share_one_level() {
    // Arrange
    let graph = DependencyGraph {
        nodes: vec![
            String::from("a/one.rs"),
            String::from("b/two.rs"),
            String::from("c/three.rs"),
        ],
        weights: vec![1, 1, 1],
        dependencies: vec![
            Dependency {
                from: 0,
                to: 1,
                kind: DependencyKind::Import,
            },
            Dependency {
                from: 1,
                to: 0,
                kind: DependencyKind::Import,
            },
            Dependency {
                from: 1,
                to: 2,
                kind: DependencyKind::Import,
            },
        ],
    };
    let graphs = FolderEntries::new(&graph, Scale::Files).graphs();

    // Act
    let levels = FolderLevels::new(&graphs).levels();

    // Assert
    assert_eq!(
        levels[0].entries,
        vec![
            levelled("a", false, 0),
            levelled("b", false, 0),
            levelled("c", false, 1)
        ]
    );
}
