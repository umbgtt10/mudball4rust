// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust_cli::check::what_if::proposed_edit::ProposedEdit;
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
            write_baseline: false,
            edits: Vec::new(),
        })
    );
}

#[test]
fn invocation_of_what_if_with_each_edit_lists_them_in_order() {
    // Arrange
    let words = arguments(&[
        "mudball4rust",
        "what-if",
        "--without",
        "one:a.rs",
        "one:b.rs",
        "--move",
        "one:c.rs",
        "parts",
        "--merge",
        "one:a.rs",
        "one:b.rs",
        "--split",
        "one:hub.rs",
        "start",
        "stop",
        "--json",
    ]);

    // Act
    let invocation = words.invocation();

    // Assert
    assert_eq!(
        invocation,
        Ok(Invocation {
            manifest: PathBuf::from("Cargo.toml"),
            json: true,
            write_baseline: false,
            edits: vec![
                ProposedEdit::Without {
                    from: String::from("one:a.rs"),
                    to: String::from("one:b.rs"),
                },
                ProposedEdit::Move {
                    file: String::from("one:c.rs"),
                    folder: String::from("parts"),
                },
                ProposedEdit::Merge {
                    kept: String::from("one:a.rs"),
                    gone: String::from("one:b.rs"),
                },
                ProposedEdit::Split {
                    file: String::from("one:hub.rs"),
                    functions: vec![String::from("start"), String::from("stop")],
                },
            ],
        })
    );
}

#[test]
fn invocation_of_what_if_with_no_edit_fails_saying_so() {
    // Arrange
    let words = arguments(&["mudball4rust", "what-if"]);

    // Act
    let failure = words.invocation();

    // Assert
    assert_eq!(
        failure,
        Err(RunFailure::Arguments {
            reason: String::from("what-if needs an edit: --without, --move, --merge or --split"),
        })
    );
}

#[test]
fn invocation_of_what_if_writing_the_baseline_fails_saying_so() {
    // Arrange
    let words = arguments(&[
        "what-if",
        "--write-baseline",
        "--merge",
        "one:a.rs",
        "one:b.rs",
    ]);

    // Act
    let failure = words.invocation();

    // Assert
    assert_eq!(
        failure,
        Err(RunFailure::Arguments {
            reason: String::from("what-if never writes the baseline"),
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
fn invocation_with_an_edit_missing_a_word_fails_naming_what_it_needs() {
    // Arrange
    let words = [
        arguments(&["what-if", "--without", "one:a.rs"]),
        arguments(&["what-if", "--move", "one:a.rs"]),
        arguments(&["what-if", "--merge"]),
        arguments(&["what-if", "--split", "one:a.rs"]),
        arguments(&["what-if", "--split", "one:a.rs", "--json"]),
    ];

    // Act
    let failures: Vec<Result<Invocation, RunFailure>> =
        words.iter().map(|word| word.invocation()).collect();

    // Assert
    let needs = |reason: &str| {
        Err(RunFailure::Arguments {
            reason: String::from(reason),
        })
    };
    assert_eq!(
        failures,
        vec![
            needs("--without needs two files"),
            needs("--move needs a file and a folder"),
            needs("--merge needs two files"),
            needs("--split needs a file and at least one function"),
            needs("--split needs a file and at least one function"),
        ]
    );
}

#[test]
fn invocation_with_an_edit_outside_what_if_fails_naming_it() {
    // Arrange
    let words = [
        arguments(&["mudball4rust", "--without", "one:a.rs", "one:b.rs"]),
        arguments(&["mudball4rust", "--move", "one:c.rs", "parts"]),
        arguments(&["mudball4rust", "--merge", "one:a.rs", "one:b.rs"]),
        arguments(&["mudball4rust", "--split", "one:hub.rs", "start"]),
    ];

    // Act
    let failures: Vec<Result<Invocation, RunFailure>> =
        words.iter().map(|word| word.invocation()).collect();

    // Assert
    let outside = |flag: &str| {
        Err(RunFailure::Arguments {
            reason: format!("{flag} belongs to what-if"),
        })
    };
    assert_eq!(
        failures,
        vec![
            outside("--without"),
            outside("--move"),
            outside("--merge"),
            outside("--split"),
        ]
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
            write_baseline: true,
            edits: Vec::new(),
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
            write_baseline: false,
            edits: Vec::new(),
        })
    );
}
