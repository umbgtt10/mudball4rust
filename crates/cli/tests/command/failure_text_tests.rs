// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust_cli::command::failure_text::FailureText;
use mudball4rust_cli::failures::run_failure::RunFailure;

#[test]
fn text_of_each_failure_says_what_could_not_run() {
    // Arrange
    let failures = [
        RunFailure::Arguments {
            reason: String::from("unknown --colour"),
        },
        RunFailure::Metadata {
            reason: String::from("no manifest"),
        },
        RunFailure::Unreadable {
            path: String::from("a.rs"),
            reason: String::from("gone"),
        },
        RunFailure::Unparsable {
            path: String::from("b.rs"),
            reason: String::from("expected fn"),
        },
        RunFailure::Unwritable {
            path: String::from("baseline.json"),
            reason: String::from("read-only"),
        },
        RunFailure::Config {
            reason: String::from("unknown key"),
        },
        RunFailure::Baseline {
            reason: String::from("version 2"),
        },
        RunFailure::Edit {
            reason: String::from("b.rs does not import a.rs"),
        },
    ];

    // Act
    let texts: Vec<String> = failures
        .iter()
        .map(|failure| FailureText::new(failure).text())
        .collect();

    // Assert
    assert_eq!(
        texts,
        vec![
            String::from("mudball4rust: unknown --colour\n"),
            String::from("mudball4rust: cargo metadata failed: no manifest\n"),
            String::from("mudball4rust: a.rs: gone\n"),
            String::from("mudball4rust: b.rs does not parse: expected fn\n"),
            String::from("mudball4rust: baseline.json cannot be written: read-only\n"),
            String::from("mudball4rust: mudball4rust.toml: unknown key\n"),
            String::from("mudball4rust: mudball4rust-baseline.json: version 2\n"),
            String::from("mudball4rust: what-if: b.rs does not import a.rs\n"),
        ]
    );
}
