// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use std::path::Path;
use std::process::Command;

#[test]
fn main_over_the_fixture_prints_its_offences_and_exits_two() {
    // Arrange
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("fixture")
        .join("Cargo.toml");
    let mut subcommand = Command::new(env!("CARGO_BIN_EXE_cargo-mudball4rust"));
    subcommand
        .args(["mudball4rust", "--manifest-path"])
        .arg(manifest);

    // Act
    let output = subcommand.output().expect("the subcommand runs");

    // Assert
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stdout).contains("file-loop: folder loop in ./"));
}

#[test]
fn main_with_an_unknown_argument_exits_one_saying_why_on_stderr() {
    // Arrange
    let mut subcommand = Command::new(env!("CARGO_BIN_EXE_cargo-mudball4rust"));
    subcommand.arg("--colour");

    // Act
    let output = subcommand.output().expect("the subcommand runs");

    // Assert
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains("--colour"));
}
