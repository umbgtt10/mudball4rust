// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use serde_json::Value;
use serde_json::from_slice;
use std::path::Path;
use validation::fixture::Fixture;

const CASES: [&str; 13] = [
    "cfg-loop",
    "clean-tree",
    "crate-folders-left-down",
    "crate-folders-left-up",
    "crate-folders-right-down",
    "crate-folders-right-up",
    "dev-loop-high",
    "dev-loop-low",
    "file-loop",
    "folder-loop",
    "glob-import",
    "merge-hides",
    "parent-import",
];

fn fixture() -> Fixture {
    let repository = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("validation lives one directory below the repository's root")
        .to_path_buf();
    Fixture::new(String::from(env!("CARGO")), repository)
}

fn report() -> String {
    let output = fixture().run(&[]).expect("cargo runs");
    assert_eq!(output.status.code(), Some(2), "the fixture holds offences");
    String::from_utf8_lossy(&output.stdout).into_owned()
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
fn run_of_what_if_merging_two_files_of_a_chain_lowers_the_figure_over_files_but_raises_the_weighted_one()
 {
    // Arrange
    let fixture = fixture();
    let words = [
        "what-if",
        "--json",
        "--merge",
        "merge-hides:y.rs",
        "merge-hides:z.rs",
    ];

    // Act
    let output = fixture.run(&words).expect("cargo runs");

    // Assert
    let report: Value = from_slice(&output.stdout).expect("the report is JSON");
    let figures = report["figures"].as_array().cloned().unwrap_or_default();
    let chain = figures
        .iter()
        .find(|figure| figure["scope"] == "merge-hides")
        .cloned()
        .unwrap_or_default();
    assert_eq!(output.status.code(), Some(2));
    assert!(chain["files"]["after"].as_f64() < chain["files"]["before"].as_f64());
    assert!(chain["weighted"]["after"].as_f64() > chain["weighted"]["before"].as_f64());
}

#[test]
fn run_over_the_fixture_passes_the_clean_tree() {
    // Arrange & Act
    let report = report();

    // Assert
    assert!(!report.contains("clean-tree:"));
}

#[test]
fn run_over_the_fixture_refuses_a_dev_loop_between_two_crates() {
    // Arrange & Act
    let report = report();

    // Assert
    assert!(report.contains("workspace: folder loop in dev-loop/ between high, low: dev-loop/high -> dev-loop/low (normal); dev-loop/low -> dev-loop/high (dev)"));
}

#[test]
fn run_over_the_fixture_refuses_a_loop_behind_a_cfg() {
    // Arrange & Act
    let report = report();

    // Assert
    assert!(report.contains("cfg-loop: folder loop in ./ between a.rs, b.rs"));
}

#[test]
fn run_over_the_fixture_refuses_a_loop_between_two_files() {
    // Arrange & Act
    let report = report();

    // Assert
    assert!(
        report.contains(
            "file-loop: folder loop in ./ between a.rs, b.rs: a.rs -> b.rs; b.rs -> a.rs"
        )
    );
}

#[test]
fn run_over_the_fixture_refuses_a_loop_between_two_folders_with_no_loop_between_files() {
    // Arrange & Act
    let report = report();

    // Assert
    assert!(report.contains(
        "folder-loop: folder loop in ./ between x, y: x/one.rs -> y/two.rs; y/three.rs -> x/four.rs"
    ));
}

#[test]
fn run_over_the_fixture_refuses_a_loop_closed_by_a_glob_import() {
    // Arrange & Act
    let report = report();

    // Assert
    assert!(report.contains("glob-import: folder loop in ./ between a.rs, b.rs"));
}

#[test]
fn run_over_the_fixture_refuses_a_subfolder_importing_its_parent_s_file() {
    // Arrange & Act
    let report = report();

    // Assert
    assert!(report.contains("parent-import: parent import in ./: parts/piece.rs -> shared.rs"));
}

#[test]
fn run_over_the_fixture_refuses_two_crate_folders_depending_on_each_other() {
    // Arrange & Act
    let report = report();

    // Assert
    assert!(report.contains("workspace: folder loop in crate-folders/ between left, right"));
}
