// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust::folders::entry::Entry;
use mudball4rust::folders::entry_link::EntryLink;
use mudball4rust::folders::folder_entries::FolderEntries;
use mudball4rust::folders::scale::Scale;
use mudball4rust::graph::dependency::Dependency;
use mudball4rust::graph::dependency_graph::DependencyGraph;
use mudball4rust::graph::dependency_kind::DependencyKind;

fn entry(name: &str, own: bool) -> Entry {
    Entry {
        name: String::from(name),
        own,
    }
}

fn files(nodes: &[&str], links: &[(usize, usize)]) -> DependencyGraph {
    DependencyGraph {
        nodes: nodes.iter().map(|node| String::from(*node)).collect(),
        weights: vec![1; nodes.len()],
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
fn graphs_of_a_crate_s_files_hold_each_folder_s_entries_and_links() {
    // Arrange
    let graph = files(
        &["node/node.rs", "node/parts/part.rs", "traits/store.rs"],
        &[(0, 1), (1, 0)],
    );

    // Act
    let graphs = FolderEntries::new(&graph, Scale::Files).graphs();

    // Assert
    let folders: Vec<&str> = graphs.iter().map(|graph| graph.folder.as_str()).collect();
    assert_eq!(folders, vec!["", "node", "node/parts", "traits"]);
    assert_eq!(
        graphs[0].entries,
        vec![entry("node", false), entry("traits", false)]
    );
    assert!(graphs[0].links.is_empty());
    assert_eq!(
        graphs[1].entries,
        vec![entry("node.rs", true), entry("parts", false)]
    );
    assert_eq!(
        graphs[1].links,
        vec![
            EntryLink {
                from: 0,
                to: 1,
                dependency: 0,
                refused: false
            },
            EntryLink {
                from: 1,
                to: 0,
                dependency: 1,
                refused: true
            },
        ]
    );
}

#[test]
fn graphs_of_crates_hold_a_crate_s_folder_only_where_another_crate_lies_inside_it() {
    // Arrange
    let graph = files(&["tools/xtask", "tools/xtask/inner", "protocol/node"], &[]);

    // Act
    let graphs = FolderEntries::new(&graph, Scale::Crates).graphs();

    // Assert
    let folders: Vec<&str> = graphs.iter().map(|graph| graph.folder.as_str()).collect();
    assert_eq!(folders, vec!["", "protocol", "tools", "tools/xtask"]);
    assert_eq!(
        graphs[3].entries,
        vec![entry(".", true), entry("inner", false)]
    );
}
