// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust_cli::command::arguments::Arguments;
use mudball4rust_cli::command::invocation::Invocation;
use mudball4rust_cli::failures::run_failure::RunFailure;
use std::path::PathBuf;

fn arguments(words: &[&str]) -> Arguments {
    Arguments::new(words.iter().map(|word| String::from(*word)).collect())
}

#[test]
fn invocation_as_a_cargo_subcommand_skips_the_subcommand_s_name() {
    // Arrange
    let words = arguments(&["mudball4rust", "--manifest-path", "w/Cargo.toml"]);

    // Act
    let invocation = words.invocation();

    // Assert
    assert_eq!(
        invocation,
        Ok(Invocation {
            manifest: PathBuf::from("w/Cargo.toml"),
            json: false,
            write_baseline: false
        })
    );
}

#[test]
fn invocation_with_a_manifest_path_and_no_value_fails_saying_so() {
    // Arrange
    let words = arguments(&["--manifest-path"]);

    // Act
    let invocation = words.invocation();

    // Assert
    assert!(
        matches!(invocation, Err(RunFailure::Arguments { reason }) if reason.contains("--manifest-path"))
    );
}

#[test]
fn invocation_with_an_unknown_argument_fails_naming_it() {
    // Arrange
    let words = arguments(&["check", "--colour"]);

    // Act
    let invocation = words.invocation();

    // Assert
    assert!(
        matches!(invocation, Err(RunFailure::Arguments { reason }) if reason.contains("--colour"))
    );
}

#[test]
fn invocation_with_json_and_write_baseline_asks_for_both() {
    // Arrange
    let words = arguments(&["--json", "--write-baseline"]);

    // Act
    let invocation = words.invocation();

    // Assert
    assert_eq!(
        invocation,
        Ok(Invocation {
            manifest: PathBuf::from("Cargo.toml"),
            json: true,
            write_baseline: true
        })
    );
}

#[test]
fn invocation_with_no_argument_checks_the_manifest_of_the_current_directory() {
    // Arrange
    let words = arguments(&[]);

    // Act
    let invocation = words.invocation();

    // Assert
    assert_eq!(
        invocation,
        Ok(Invocation {
            manifest: PathBuf::from("Cargo.toml"),
            json: false,
            write_baseline: false
        })
    );
}
