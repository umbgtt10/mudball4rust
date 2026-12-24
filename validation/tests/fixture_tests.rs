// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use std::path::Path;
use validation::fixture::Fixture;

const CASES: [&str; 1] = ["clean-tree"];

fn fixture() -> Fixture {
    let repository = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("validation lives one directory below the repository's root")
        .to_path_buf();
    Fixture::new(String::from(env!("CARGO")), repository)
}

#[test]
fn metadata_of_the_fixture_lists_every_case_member() {
    // Arrange
    let fixture = fixture();

    // Act
    let metadata = fixture.metadata().expect("cargo reads the fixture");

    // Assert
    let mut names: Vec<&str> = metadata["packages"]
        .as_array()
        .expect("cargo metadata lists the packages")
        .iter()
        .map(|package| package["name"].as_str().expect("every package has a name"))
        .collect();
    names.sort_unstable();
    assert_eq!(names, CASES);
}

#[test]
fn run_over_the_fixture_before_the_tool_exists_fails() {
    // Arrange
    let fixture = fixture();

    // Act
    let output = fixture.run().expect("cargo runs");

    // Assert
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains("checks nothing"));
}
