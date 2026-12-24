// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust::graph::dependency::Dependency;
use mudball4rust::graph::dependency_kind::DependencyKind;
use mudball4rust_cli::failures::run_failure::RunFailure;
use mudball4rust_cli::reading::named_import::NamedImport;
use mudball4rust_cli::workspace::metadata_source::MetadataSource;
use mudball4rust_cli::workspace::shown_path::ShownPath;
use mudball4rust_cli::workspace::source_tree::SourceTree;
use mudball4rust_cli::workspace::workspace_reader::WorkspaceReader;
use serde_json::Value;
use serde_json::json;
use std::collections::BTreeMap;
use std::path::Path;

fn dependency(from: usize, to: usize, kind: DependencyKind) -> Dependency {
    Dependency { from, to, kind }
}

struct FailingTree {
    listing: bool,
}

impl SourceTree for FailingTree {
    fn files(&self, folder: &Path) -> Result<Vec<String>, RunFailure> {
        match self.listing {
            true => Ok(vec![String::from("lib.rs")]),
            false => Err(RunFailure::Unreadable {
                path: ShownPath::new(folder).text(),
                reason: String::from("unlisted"),
            }),
        }
    }

    fn read(&self, file: &Path) -> Result<String, RunFailure> {
        Err(RunFailure::Unreadable {
            path: ShownPath::new(file).text(),
            reason: String::from("unread"),
        })
    }
}

struct FixedMetadata {
    answer: Result<String, RunFailure>,
}

impl MetadataSource for FixedMetadata {
    fn metadata(&self, _manifest: &Path) -> Result<String, RunFailure> {
        self.answer.clone()
    }
}

struct MemoryTree {
    files: BTreeMap<String, String>,
}

impl SourceTree for MemoryTree {
    fn files(&self, folder: &Path) -> Result<Vec<String>, RunFailure> {
        let prefix = format!("{}/", ShownPath::new(folder).text());
        Ok(self
            .files
            .keys()
            .filter_map(|path| path.strip_prefix(&prefix).map(String::from))
            .collect())
    }

    fn read(&self, file: &Path) -> Result<String, RunFailure> {
        let path = ShownPath::new(file).text();
        self.files
            .get(&path)
            .cloned()
            .ok_or(RunFailure::Unreadable {
                path,
                reason: String::from("absent"),
            })
    }
}

fn metadata() -> Value {
    json!({
        "workspace_root": "/w",
        "packages": [
            {
                "name": "one",
                "manifest_path": "/w/one/Cargo.toml",
                "targets": [{ "kind": ["lib"], "src_path": "/w/one/src/lib.rs" }],
                "dependencies": [
                    { "name": "two", "kind": null },
                    { "name": "three", "kind": "dev" },
                    { "name": "serde", "kind": null }
                ]
            },
            {
                "name": "two",
                "manifest_path": "/w/two/Cargo.toml",
                "targets": [{ "kind": ["lib"], "src_path": "/w/two/src/lib.rs" }],
                "dependencies": []
            },
            {
                "name": "three",
                "manifest_path": "/w/three/Cargo.toml",
                "targets": [{ "kind": ["test"], "src_path": "/w/three/tests/t.rs" }],
                "dependencies": [{ "name": "two", "kind": "build" }]
            }
        ]
    })
}

fn reader(answer: Result<String, RunFailure>) -> WorkspaceReader {
    let files = [
        ("/w/one/src/lib.rs", "pub mod a;\npub mod b;"),
        ("/w/one/src/a.rs", "use crate::b::B;\nfn f() {}\nfn g() {}"),
        ("/w/one/src/b.rs", "pub struct B;"),
        ("/w/one/src/generated/c.rs", "fn ("),
        ("/w/two/src/lib.rs", "pub mod t;"),
        ("/w/two/src/t.rs", "pub trait T {}"),
    ];
    WorkspaceReader::new(
        Box::new(FixedMetadata { answer }),
        Box::new(MemoryTree {
            files: files
                .iter()
                .map(|(path, text)| (String::from(*path), String::from(*text)))
                .collect(),
        }),
    )
}

#[test]
fn read_fails_when_a_file_does_not_parse() {
    // Arrange
    let workspace = reader(Ok(metadata().to_string()));

    // Act
    let failure = workspace.read(Path::new("/w/Cargo.toml"), &[]);

    // Assert
    assert!(
        matches!(failure, Err(RunFailure::Unparsable { path, .. }) if path == "one/src/generated/c.rs")
    );
}

#[test]
fn read_fails_when_a_listed_file_cannot_be_read() {
    // Arrange
    let workspace = WorkspaceReader::new(
        Box::new(FixedMetadata {
            answer: Ok(metadata().to_string()),
        }),
        Box::new(FailingTree { listing: true }),
    );

    // Act
    let failure = workspace.read(Path::new("/w/Cargo.toml"), &[]);

    // Assert
    assert!(matches!(failure, Err(RunFailure::Unreadable { reason, .. }) if reason == "unread"));
}

#[test]
fn read_fails_when_a_source_folder_cannot_be_listed() {
    // Arrange
    let workspace = WorkspaceReader::new(
        Box::new(FixedMetadata {
            answer: Ok(metadata().to_string()),
        }),
        Box::new(FailingTree { listing: false }),
    );

    // Act
    let failure = workspace.read(Path::new("/w/Cargo.toml"), &[]);

    // Assert
    assert!(matches!(failure, Err(RunFailure::Unreadable { reason, .. }) if reason == "unlisted"));
}

#[test]
fn read_fails_when_the_metadata_fails() {
    // Arrange
    let workspace = reader(Err(RunFailure::Metadata {
        reason: String::from("no manifest"),
    }));

    // Act
    let failure = workspace.read(Path::new("/w/Cargo.toml"), &[]);

    // Assert
    assert!(matches!(failure, Err(RunFailure::Metadata { reason }) if reason == "no manifest"));
}

#[test]
fn read_fails_when_the_metadata_is_not_json() {
    // Arrange
    let workspace = reader(Ok(String::from("not json")));

    // Act
    let failure = workspace.read(Path::new("/w/Cargo.toml"), &[]);

    // Assert
    assert!(matches!(failure, Err(RunFailure::Metadata { .. })));
}

#[test]
fn read_leaves_out_the_excluded_members_and_files() {
    // Arrange
    let workspace = reader(Ok(metadata().to_string()));
    let excluded = [String::from("/generated/"), String::from("three")];

    // Act
    let read = workspace
        .read(Path::new("/w/Cargo.toml"), &excluded)
        .expect("the rest parses");

    // Assert
    assert_eq!(read.names, vec![String::from("one"), String::from("two")]);
    assert_eq!(
        read.crates.dependencies,
        vec![dependency(0, 1, DependencyKind::Normal)]
    );
    assert_eq!(
        read.files[0].nodes,
        vec![String::from("a.rs"), String::from("b.rs")]
    );
}

#[test]
fn read_of_a_workspace_links_its_members_by_every_kind_of_dependency() {
    // Arrange
    let workspace = reader(Ok(metadata().to_string()));
    let excluded = [String::from("/generated/")];

    // Act
    let read = workspace
        .read(Path::new("/w/Cargo.toml"), &excluded)
        .expect("every kept file parses");

    // Assert
    assert_eq!(
        read.crates.nodes,
        vec![
            String::from("one"),
            String::from("two"),
            String::from("three")
        ]
    );
    assert_eq!(
        read.crates.dependencies,
        vec![
            dependency(0, 1, DependencyKind::Normal),
            dependency(0, 2, DependencyKind::Dev),
            dependency(2, 1, DependencyKind::Build),
        ]
    );
    assert_eq!(read.crates.weights, vec![3, 1, 0]);
    assert_eq!(read.files[2].nodes, Vec::<String>::new());
    assert_eq!(read.counts[1].traits, 1);
}

#[test]
fn read_of_a_workspace_names_its_root_and_each_crate_s_source_folder() {
    // Arrange
    let workspace = reader(Ok(metadata().to_string()));
    let excluded = [String::from("/generated/")];

    // Act
    let read = workspace
        .read(Path::new("/w/Cargo.toml"), &excluded)
        .expect("every kept file parses");

    // Assert
    assert_eq!(read.root, "/w");
    assert_eq!(
        read.sources,
        vec![
            String::from("one/src"),
            String::from("two/src"),
            String::new()
        ]
    );
}

#[test]
fn uses_of_a_file_read_it_from_its_crate_s_source_folder() {
    // Arrange
    let workspace = reader(Ok(metadata().to_string()));
    let read = workspace
        .read(Path::new("/w/Cargo.toml"), &[String::from("/generated/")])
        .expect("every kept file parses");

    // Act
    let uses = workspace.uses(&read, 0, "a.rs").expect("a.rs parses");

    // Assert
    assert_eq!(
        uses.imports,
        vec![NamedImport {
            name: String::from("B"),
            node: String::from("b.rs"),
        }]
    );
    assert_eq!(uses.functions.len(), 2);
}

#[test]
fn uses_of_a_file_that_cannot_be_read_fails_naming_it() {
    // Arrange
    let workspace = reader(Ok(metadata().to_string()));
    let read = workspace
        .read(Path::new("/w/Cargo.toml"), &[String::from("/generated/")])
        .expect("every kept file parses");

    // Act
    let failure = workspace.uses(&read, 0, "gone.rs");

    // Assert
    assert_eq!(
        failure,
        Err(RunFailure::Unreadable {
            path: String::from("/w/one/src/gone.rs"),
            reason: String::from("absent"),
        })
    );
}

#[test]
fn uses_of_a_file_that_does_not_parse_fails_naming_it() {
    // Arrange
    let workspace = reader(Ok(metadata().to_string()));
    let read = workspace
        .read(Path::new("/w/Cargo.toml"), &[String::from("/generated/")])
        .expect("every kept file parses");

    // Act
    let failure = workspace.uses(&read, 0, "generated/c.rs");

    // Assert
    assert!(matches!(
        failure,
        Err(RunFailure::Unparsable { path, .. }) if path == "one/src/generated/c.rs"
    ));
}
