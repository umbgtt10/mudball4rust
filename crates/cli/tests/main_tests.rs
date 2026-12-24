// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use std::process::Command;

#[test]
fn main_before_the_tool_exists_fails_saying_it_checks_nothing() {
    // Arrange
    let mut subcommand = Command::new(env!("CARGO_BIN_EXE_cargo-mudball4rust"));

    // Act
    let output = subcommand.output().expect("the subcommand runs");

    // Assert
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains("checks nothing"));
}
