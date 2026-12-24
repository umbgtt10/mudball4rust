// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust::figures::type_count::TypeCount;
use mudball4rust::graph::dependency::Dependency;
use mudball4rust::graph::dependency_graph::DependencyGraph;
use mudball4rust::graph::dependency_kind::DependencyKind;
use mudball4rust::graph::graph_edit::GraphEdit;
use mudball4rust_cli::check::what_if::crate_edit::CrateEdit;
use mudball4rust_cli::check::what_if::edit_resolution::EditResolution;
use mudball4rust_cli::check::what_if::proposed_edit::ProposedEdit;
use mudball4rust_cli::failures::run_failure::RunFailure;
use mudball4rust_cli::workspace::metadata_source::MetadataSource;
use mudball4rust_cli::workspace::shown_path::ShownPath;
use mudball4rust_cli::workspace::source_tree::SourceTree;
use mudball4rust_cli::workspace::workspace_read::WorkspaceRead;
use mudball4rust_cli::workspace::workspace_reader::WorkspaceReader;
use std::path::Path;

fn edit(member: usize, edit: GraphEdit) -> CrateEdit {
    CrateEdit {
        member,
        edits: vec![edit],
    }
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

struct NoMetadata;

impl MetadataSource for NoMetadata {
    fn metadata(&self, _manifest: &Path) -> Result<String, RunFailure> {
        Err(RunFailure::Metadata {
            reason: String::from("unused"),
        })
    }
}

struct OneFileTree;

impl SourceTree for OneFileTree {
    fn files(&self, _folder: &Path) -> Result<Vec<String>, RunFailure> {
        Ok(Vec::new())
    }

    fn read(&self, file: &Path) -> Result<String, RunFailure> {
        match ShownPath::new(file).text().as_str() {
            "/w/one/src/a.rs" => Ok(String::from(
                "use crate::b::B;\npub fn f() -> B { B }\npub fn g() {}\n",
            )),
            _ => Err(RunFailure::Unreadable {
                path: ShownPath::new(file).text(),
                reason: String::from("absent"),
            }),
        }
    }
}

fn reader() -> WorkspaceReader {
    WorkspaceReader::new(Box::new(NoMetadata), Box::new(OneFileTree))
}

fn text(words: &str) -> String {
    String::from(words)
}

fn workspace() -> WorkspaceRead {
    WorkspaceRead {
        root: text("/w"),
        names: vec![text("one"), text("two")],
        sources: vec![text("one/src"), text("two/src")],
        crates: graph(&["one", "two"], &[4, 1], &[]),
        counts: vec![
            TypeCount {
                traits: 0,
                types: 0
            };
            2
        ],
        files: vec![
            graph(&["a.rs", "b.rs", "parts/c.rs"], &[2, 1, 1], &[(0, 1)]),
            graph(&["t.rs"], &[1], &[]),
        ],
    }
}

#[test]
fn resolved_of_a_split_of_a_file_that_cannot_be_read_fails_naming_it() {
    // Arrange
    let (read, files) = (workspace(), reader());
    let split = ProposedEdit::Split {
        file: text("one:b.rs"),
        functions: vec![text("f")],
    };

    // Act
    let failure = EditResolution::new(&read, &files).resolved(&split);

    // Assert
    assert_eq!(
        failure,
        Err(RunFailure::Unreadable {
            path: text("/w/one/src/b.rs"),
            reason: text("absent"),
        })
    );
}

#[test]
fn resolved_of_a_split_reads_the_file_and_plans_it() {
    // Arrange
    let (read, files) = (workspace(), reader());
    let split = ProposedEdit::Split {
        file: text("one:a.rs"),
        functions: vec![text("f")],
    };

    // Act
    let resolved = EditResolution::new(&read, &files).resolved(&split);

    // Assert
    assert_eq!(
        resolved,
        Ok(CrateEdit {
            member: 0,
            edits: vec![
                GraphEdit::Add {
                    node: text("a_split.rs"),
                    weight: 1,
                },
                GraphEdit::Weigh {
                    node: text("a.rs"),
                    weight: 1,
                },
                GraphEdit::Link {
                    from: text("a_split.rs"),
                    to: text("b.rs"),
                },
                GraphEdit::Without {
                    from: text("a.rs"),
                    to: text("b.rs"),
                },
            ],
        })
    );
}

#[test]
fn resolved_of_an_edit_naming_an_unknown_file_fails_naming_it() {
    // Arrange
    let (read, files) = (workspace(), reader());
    let resolution = EditResolution::new(&read, &files);
    let edits = [
        ProposedEdit::Without {
            from: text("one:zz.rs"),
            to: text("one:a.rs"),
        },
        ProposedEdit::Without {
            from: text("one:a.rs"),
            to: text("one:zz.rs"),
        },
        ProposedEdit::Move {
            file: text("one:zz.rs"),
            folder: text("."),
        },
        ProposedEdit::Merge {
            kept: text("one:zz.rs"),
            gone: text("one:a.rs"),
        },
        ProposedEdit::Merge {
            kept: text("one:a.rs"),
            gone: text("one:zz.rs"),
        },
        ProposedEdit::Split {
            file: text("one:zz.rs"),
            functions: vec![text("f")],
        },
    ];

    // Act
    let failures: Vec<Result<CrateEdit, RunFailure>> =
        edits.iter().map(|edit| resolution.resolved(edit)).collect();

    // Assert
    let unknown = Err(RunFailure::Edit {
        reason: text("one has no file zz.rs"),
    });
    assert_eq!(failures, vec![unknown; 6]);
}

#[test]
fn resolved_of_each_edit_gives_the_graph_edits_of_its_crate() {
    // Arrange
    let (read, files) = (workspace(), reader());
    let resolution = EditResolution::new(&read, &files);
    let edits = [
        ProposedEdit::Without {
            from: text("one:a.rs"),
            to: text("one:b.rs"),
        },
        ProposedEdit::Move {
            file: text("one:parts/c.rs"),
            folder: text("."),
        },
        ProposedEdit::Move {
            file: text("one:a.rs"),
            folder: text("parts/"),
        },
        ProposedEdit::Merge {
            kept: text("two:t.rs"),
            gone: text("two:t.rs"),
        },
    ];

    // Act
    let resolved: Vec<Result<CrateEdit, RunFailure>> =
        edits.iter().map(|edit| resolution.resolved(edit)).collect();

    // Assert
    assert_eq!(
        resolved,
        vec![
            Ok(edit(
                0,
                GraphEdit::Without {
                    from: text("a.rs"),
                    to: text("b.rs"),
                }
            )),
            Ok(edit(
                0,
                GraphEdit::Move {
                    node: text("parts/c.rs"),
                    path: text("c.rs"),
                }
            )),
            Ok(edit(
                0,
                GraphEdit::Move {
                    node: text("a.rs"),
                    path: text("parts/a.rs"),
                }
            )),
            Ok(edit(
                1,
                GraphEdit::Merge {
                    kept: text("t.rs"),
                    gone: text("t.rs"),
                }
            )),
        ]
    );
}

#[test]
fn resolved_of_two_files_of_different_crates_fails_naming_both() {
    // Arrange
    let (read, files) = (workspace(), reader());
    let merge = ProposedEdit::Merge {
        kept: text("one:a.rs"),
        gone: text("two:t.rs"),
    };

    // Act
    let failure = EditResolution::new(&read, &files).resolved(&merge);

    // Assert
    assert_eq!(
        failure,
        Err(RunFailure::Edit {
            reason: text("one:a.rs and two:t.rs are files of two crates"),
        })
    );
}
