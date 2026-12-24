// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust::figures::type_count::TypeCount;
use mudball4rust::folders::finding::Finding;
use mudball4rust::folders::link::Link;
use mudball4rust::folders::offence::Offence;
use mudball4rust::graph::dependency::Dependency;
use mudball4rust::graph::dependency_graph::DependencyGraph;
use mudball4rust::graph::dependency_kind::DependencyKind;
use mudball4rust::graph::graph_edit::GraphEdit;
use mudball4rust_cli::check::what_if::crate_edit::CrateEdit;
use mudball4rust_cli::check::what_if::move_score::MoveScore;
use mudball4rust_cli::failures::run_failure::RunFailure;
use mudball4rust_cli::workspace::workspace_read::WorkspaceRead;

fn edits(edits: Vec<GraphEdit>) -> Vec<CrateEdit> {
    vec![CrateEdit { member: 0, edits }]
}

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

fn link(from: &str, to: &str) -> Link {
    Link {
        from: String::from(from),
        to: String::from(to),
        kind: DependencyKind::Import,
    }
}

fn loop_of_a_and_b() -> Finding {
    Finding {
        scope: String::from("one"),
        offence: Offence::FolderLoop {
            folder: String::new(),
            entries: vec![String::from("a.rs"), String::from("b.rs")],
            links: vec![link("a.rs", "b.rs"), link("b.rs", "a.rs")],
        },
    }
}

fn rounded(figure: f64) -> i64 {
    (figure * 1e6).round() as i64
}

fn workspace(links: &[(usize, usize)]) -> WorkspaceRead {
    WorkspaceRead {
        root: String::from("/w"),
        names: vec![String::from("one")],
        sources: vec![String::from("one/src")],
        crates: graph(&["one"], &[3], &[]),
        counts: vec![TypeCount {
            traits: 0,
            types: 0,
        }],
        files: vec![graph(&["a.rs", "b.rs"], &[2, 1], links)],
    }
}

#[test]
fn result_of_a_file_moved_below_its_importer_reports_the_offence_it_adds() {
    // Arrange
    let read = workspace(&[(0, 1)]);
    let moved = edits(vec![GraphEdit::Move {
        node: String::from("a.rs"),
        path: String::from("parts/a.rs"),
    }]);

    // Act
    let result = MoveScore::new(&read)
        .result(&moved)
        .expect("the move applies");

    // Assert
    assert_eq!(
        result.added,
        vec![Finding {
            scope: String::from("one"),
            offence: Offence::ParentImport {
                folder: String::new(),
                link: link("parts/a.rs", "b.rs"),
            },
        }]
    );
    assert_eq!(result.removed, Vec::new());
}

#[test]
fn result_of_an_edit_the_graph_refuses_fails_saying_why() {
    // Arrange
    let read = workspace(&[(0, 1), (1, 0)]);
    let refused = [
        GraphEdit::Without {
            from: String::from("a.rs"),
            to: String::from("a.rs"),
        },
        GraphEdit::Move {
            node: String::from("a.rs"),
            path: String::from("b.rs"),
        },
        GraphEdit::Merge {
            kept: String::from("a.rs"),
            gone: String::from("zz.rs"),
        },
    ];

    // Act
    let failures: Vec<RunFailure> = refused
        .iter()
        .filter_map(|edit| {
            MoveScore::new(&read)
                .result(&edits(vec![edit.clone()]))
                .err()
        })
        .collect();

    // Assert
    assert_eq!(
        failures,
        vec![
            RunFailure::Edit {
                reason: String::from("a.rs does not import a.rs"),
            },
            RunFailure::Edit {
                reason: String::from("b.rs is already a file of its crate"),
            },
            RunFailure::Edit {
                reason: String::from("zz.rs is no file of its crate"),
            },
        ]
    );
}

#[test]
fn result_of_an_import_dropped_reports_the_loop_gone_and_the_figures_at_both_weightings() {
    // Arrange
    let read = workspace(&[(0, 1), (1, 0)]);
    let dropped = edits(vec![GraphEdit::Without {
        from: String::from("b.rs"),
        to: String::from("a.rs"),
    }]);
    let balanced_two = 3.0 * 3f64.log2() - 2.0;

    // Act
    let result = MoveScore::new(&read)
        .result(&dropped)
        .expect("the import exists");

    // Assert
    assert_eq!(result.removed, vec![loop_of_a_and_b()]);
    assert_eq!(result.added, Vec::new());
    let figures: Vec<(String, [i64; 4])> = result
        .figures
        .iter()
        .map(|figure| {
            (
                figure.scope.clone(),
                [
                    rounded(figure.before),
                    rounded(figure.after),
                    rounded(figure.files_before),
                    rounded(figure.files_after),
                ],
            )
        })
        .collect();
    assert_eq!(
        figures,
        vec![
            (
                String::from("one"),
                [
                    rounded(9.0 / 5.0),
                    rounded(7.0 / 5.0),
                    rounded(4.0 / balanced_two),
                    rounded(3.0 / balanced_two),
                ]
            ),
            (
                String::from("workspace"),
                [
                    rounded(9.0 / 5.0),
                    rounded(9.0 / 5.0),
                    rounded(1.0),
                    rounded(1.0)
                ]
            ),
        ]
    );
}
