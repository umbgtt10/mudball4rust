// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust_cli::failures::run_failure::RunFailure;
use mudball4rust_cli::workspace::disk_tree::DiskTree;
use mudball4rust_cli::workspace::source_tree::SourceTree;
use std::path::Path;
use std::path::PathBuf;

fn clean_tree() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("fixture")
        .join("clean-tree")
        .join("src")
}

#[test]
fn files_of_a_crate_folder_leave_out_what_is_not_rust() {
    // Arrange
    let crate_folder = clean_tree().join("..");

    // Act
    let files = DiskTree.files(&crate_folder).expect("the fixture is there");

    // Assert
    assert_eq!(files.first(), Some(&String::from("src/lib.rs")));
    assert!(!files.iter().any(|file| file.ends_with("Cargo.toml")));
}

#[test]
fn files_of_a_missing_folder_fail_naming_it() {
    // Arrange
    let tree = DiskTree;

    // Act
    let failure = tree.files(Path::new("/nowhere"));

    // Assert
    assert!(matches!(failure, Err(RunFailure::Unreadable { path, .. }) if path == "/nowhere"));
}

#[test]
fn files_of_a_source_folder_list_every_rust_file_sorted() {
    // Arrange
    let tree = DiskTree;

    // Act
    let files = tree.files(&clean_tree()).expect("the fixture is there");

    // Assert
    assert_eq!(
        files,
        vec![
            String::from("lib.rs"),
            String::from("model/mod.rs"),
            String::from("model/record.rs"),
            String::from("traits/mod.rs"),
            String::from("traits/store.rs"),
        ]
    );
}

#[test]
fn read_of_a_file_gives_its_text() {
    // Arrange
    let tree = DiskTree;

    // Act
    let text = tree.read(&clean_tree().join("lib.rs"));

    // Assert
    assert!(
        text.expect("the fixture is there")
            .contains("pub mod model;")
    );
}

#[test]
fn read_of_a_missing_file_fails_naming_it() {
    // Arrange
    let tree = DiskTree;

    // Act
    let failure = tree.read(Path::new("/nowhere.rs"));

    // Assert
    assert!(matches!(failure, Err(RunFailure::Unreadable { path, .. }) if path == "/nowhere.rs"));
}
