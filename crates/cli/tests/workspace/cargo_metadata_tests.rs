// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust_cli::failures::run_failure::RunFailure;
use mudball4rust_cli::workspace::cargo_metadata::CargoMetadata;
use mudball4rust_cli::workspace::metadata_source::MetadataSource;
use std::path::Path;
use std::path::PathBuf;

fn fixture_manifest() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("fixture")
        .join("Cargo.toml")
}

#[test]
fn metadata_of_a_missing_manifest_fails_saying_why() {
    // Arrange
    let cargo = CargoMetadata::new(String::from(env!("CARGO")));

    // Act
    let failure = cargo.metadata(Path::new("/nowhere/Cargo.toml"));

    // Assert
    assert!(matches!(failure, Err(RunFailure::Metadata { reason }) if !reason.is_empty()));
}

#[test]
fn metadata_of_the_fixture_names_its_members() {
    // Arrange
    let cargo = CargoMetadata::new(String::from(env!("CARGO")));

    // Act
    let metadata = cargo.metadata(&fixture_manifest());

    // Assert
    assert!(
        metadata
            .expect("cargo reads the fixture")
            .contains("\"clean-tree\"")
    );
}

#[test]
fn metadata_with_a_cargo_that_cannot_start_fails_saying_why() {
    // Arrange
    let cargo = CargoMetadata::new(String::from("/nowhere/cargo"));

    // Act
    let failure = cargo.metadata(&fixture_manifest());

    // Assert
    assert!(matches!(failure, Err(RunFailure::Metadata { .. })));
}
