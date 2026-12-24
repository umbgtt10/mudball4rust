// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust_cli::command::cli::Cli;
use std::path::Path;

fn fixture_manifest() -> String {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("fixture")
        .join("Cargo.toml")
        .display()
        .to_string()
}

#[test]
fn run_over_a_manifest_cargo_cannot_read_exits_one() {
    // Arrange
    let cli = Cli::new(
        vec![
            String::from("--manifest-path"),
            String::from("/nowhere/Cargo.toml"),
        ],
        String::from(env!("CARGO")),
    );

    // Act
    let outcome = cli.run();

    // Assert
    assert_eq!(outcome.code, 1);
}

#[test]
fn run_over_the_fixture_reports_its_offences_and_exits_two() {
    // Arrange
    let cli = Cli::new(
        vec![
            String::from("mudball4rust"),
            String::from("--manifest-path"),
            fixture_manifest(),
        ],
        String::from(env!("CARGO")),
    );

    // Act
    let outcome = cli.run();

    // Assert
    assert_eq!(outcome.code, 2);
    assert!(outcome.text.contains("parent-import: parent import in "));
}

#[test]
fn run_over_this_repository_finds_no_offence_and_exits_zero() {
    // Arrange
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("Cargo.toml");
    let cli = Cli::new(
        vec![
            String::from("--manifest-path"),
            manifest.display().to_string(),
        ],
        String::from(env!("CARGO")),
    );

    // Act
    let outcome = cli.run();

    // Assert
    assert_eq!(outcome.code, 0);
    assert_eq!(outcome.text, "mudball4rust: no offence\n");
}

#[test]
fn run_with_arguments_it_does_not_know_exits_one_saying_why() {
    // Arrange
    let cli = Cli::new(vec![String::from("--colour")], String::from(env!("CARGO")));

    // Act
    let outcome = cli.run();

    // Assert
    assert_eq!(outcome.code, 1);
    assert!(outcome.text.contains("--colour"));
}
