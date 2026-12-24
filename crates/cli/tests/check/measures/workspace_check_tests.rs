// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust::figures::type_count::TypeCount;
use mudball4rust::folders::link::Link;
use mudball4rust::folders::offence::Offence;
use mudball4rust::graph::dependency::Dependency;
use mudball4rust::graph::dependency_graph::DependencyGraph;
use mudball4rust::graph::dependency_kind::DependencyKind;
use mudball4rust_cli::check::measures::workspace_check::WorkspaceCheck;
use mudball4rust_cli::workspace::workspace_read::WorkspaceRead;

fn graph(nodes: &[&str], dependencies: &[(usize, usize)], kind: DependencyKind) -> DependencyGraph {
    DependencyGraph {
        nodes: nodes.iter().map(|node| String::from(*node)).collect(),
        weights: vec![1; nodes.len()],
        dependencies: dependencies
            .iter()
            .map(|(from, to)| Dependency {
                from: *from,
                to: *to,
                kind,
            })
            .collect(),
    }
}

#[test]
fn findings_scope_the_crates_offences_to_the_workspace_and_each_file_offence_to_its_crate() {
    // Arrange
    let workspace = WorkspaceRead {
        root: String::from("/w"),
        names: vec![String::from("left"), String::from("right")],
        sources: vec![String::from("left/src"), String::from("right/src")],
        crates: graph(
            &["left", "right"],
            &[(0, 1), (1, 0)],
            DependencyKind::Normal,
        ),
        counts: vec![
            TypeCount {
                traits: 0,
                types: 0
            };
            2
        ],
        files: vec![
            graph(
                &["shared.rs", "parts/piece.rs"],
                &[(1, 0)],
                DependencyKind::Import,
            ),
            graph(&["a.rs"], &[], DependencyKind::Import),
        ],
    };

    // Act
    let findings = WorkspaceCheck::new(&workspace).findings();

    // Assert
    let scoped: Vec<(&str, bool)> = findings
        .iter()
        .map(|finding| {
            (
                finding.scope.as_str(),
                matches!(finding.offence, Offence::FolderLoop { .. }),
            )
        })
        .collect();
    assert_eq!(scoped, vec![("left", false), ("workspace", true)]);
    assert_eq!(
        findings[0].offence,
        Offence::ParentImport {
            folder: String::new(),
            link: Link {
                from: String::from("parts/piece.rs"),
                to: String::from("shared.rs"),
                kind: DependencyKind::Import
            }
        }
    );
}
