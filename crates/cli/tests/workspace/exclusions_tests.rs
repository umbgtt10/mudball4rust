// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust_cli::failures::run_failure::RunFailure;
use mudball4rust_cli::workspace::exclusions::Exclusions;

#[test]
fn patterns_of_a_configuration_are_its_excluded_paths() {
    // Arrange
    let exclusions = Exclusions::new(Some(String::from(
        "exclude = [\"/generated/\", \"xtask/\"]\n",
    )));

    // Act
    let patterns = exclusions.patterns();

    // Assert
    assert_eq!(
        patterns,
        Ok(vec![String::from("/generated/"), String::from("xtask/")])
    );
}

#[test]
fn patterns_of_a_configuration_naming_another_key_fail_naming_it() {
    // Arrange
    let exclusions = Exclusions::new(Some(String::from("excluded = []\n")));

    // Act
    let failure = exclusions.patterns();

    // Assert
    assert!(matches!(failure, Err(RunFailure::Config { reason }) if reason.contains("excluded")));
}

#[test]
fn patterns_of_no_configuration_are_none() {
    // Arrange
    let exclusions = Exclusions::new(None);

    // Act
    let patterns = exclusions.patterns();

    // Assert
    assert_eq!(patterns, Ok(Vec::new()));
}

#[test]
fn patterns_of_text_that_is_not_toml_fail_saying_why() {
    // Arrange
    let exclusions = Exclusions::new(Some(String::from("exclude = [")));

    // Act
    let failure = exclusions.patterns();

    // Assert
    assert!(matches!(failure, Err(RunFailure::Config { .. })));
}
