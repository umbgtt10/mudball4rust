// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust::graph::dependency_kind::DependencyKind;
use mudball4rust_cli::failures::run_failure::RunFailure;
use mudball4rust_cli::workspace::layout_reading::LayoutReading;
use mudball4rust_cli::workspace::member::Member;
use mudball4rust_cli::workspace::member_dependency::MemberDependency;
use serde_json::json;
use std::path::PathBuf;

#[test]
fn layout_of_metadata_gives_each_member_its_folder_source_and_dependencies() {
    // Arrange
    let metadata = json!({
        "workspace_root": "/work",
        "packages": [
            {
                "name": "one",
                "manifest_path": "/work/crates/one/Cargo.toml",
                "targets": [
                    { "kind": ["test"], "src_path": "/work/crates/one/tests/all.rs" },
                    { "kind": ["lib"], "src_path": "/work/crates/one/src/lib.rs" }
                ],
                "dependencies": [
                    { "name": "two", "kind": null },
                    { "name": "two", "kind": "dev" },
                    { "name": "three", "kind": "build" }
                ]
            },
            {
                "name": "two",
                "manifest_path": "/work/Cargo.toml",
                "targets": [{ "kind": ["bin"], "src_path": "/work/src/main.rs" }],
                "dependencies": []
            },
            {
                "name": "three",
                "manifest_path": "/work/three/Cargo.toml",
                "targets": [{ "kind": ["test"], "src_path": "/work/three/tests/t.rs" }],
                "dependencies": []
            }
        ]
    });

    // Act
    let layout = LayoutReading::new(metadata.to_string())
        .layout()
        .expect("the metadata is JSON");

    // Assert
    assert_eq!(layout.root, PathBuf::from("/work"));
    assert_eq!(
        layout.members,
        vec![
            Member {
                name: String::from("one"),
                folder: String::from("crates/one"),
                source: Some(String::from("crates/one/src")),
                dependencies: vec![
                    MemberDependency {
                        name: String::from("two"),
                        kind: DependencyKind::Normal
                    },
                    MemberDependency {
                        name: String::from("two"),
                        kind: DependencyKind::Dev
                    },
                    MemberDependency {
                        name: String::from("three"),
                        kind: DependencyKind::Build
                    },
                ],
            },
            Member {
                name: String::from("two"),
                folder: String::new(),
                source: Some(String::from("src")),
                dependencies: Vec::new(),
            },
            Member {
                name: String::from("three"),
                folder: String::from("three"),
                source: None,
                dependencies: Vec::new(),
            },
        ]
    );
}

#[test]
fn layout_of_text_that_is_not_json_fails_saying_why() {
    // Arrange
    let reading = LayoutReading::new(String::from("not json"));

    // Act
    let failure = reading.layout();

    // Assert
    assert!(matches!(failure, Err(RunFailure::Metadata { .. })));
}
