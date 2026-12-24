// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust_cli::command::arguments::Arguments;
use mudball4rust_cli::command::check_run::CheckRun;
use mudball4rust_cli::command::what_if_run::WhatIfRun;
use mudball4rust_cli::failures::run_failure::RunFailure;
use mudball4rust_cli::workspace::metadata_source::MetadataSource;
use mudball4rust_cli::workspace::settings_store::SettingsStore;
use mudball4rust_cli::workspace::shown_path::ShownPath;
use mudball4rust_cli::workspace::source_tree::SourceTree;
use mudball4rust_cli::workspace::workspace_reader::WorkspaceReader;
use serde_json::Value;
use serde_json::from_str;
use serde_json::json;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::Path;
use std::rc::Rc;

const FILES: [(&str, &str); 9] = [
    (
        "lib.rs",
        "pub mod a;\npub mod b;\npub mod left;\npub mod right;",
    ),
    (
        "a.rs",
        "use crate::b::B;\npub struct A;\nfn one() {}\nfn two() {}",
    ),
    ("b.rs", "use crate::a::A;\npub struct B;"),
    ("left/mod.rs", "pub mod l;\npub mod l2;"),
    (
        "left/l.rs",
        "use crate::right::shared::Shared;\npub fn l() -> Shared { Shared }",
    ),
    ("left/l2.rs", "pub struct L2;"),
    ("right/mod.rs", "pub mod r;\npub mod shared;"),
    (
        "right/r.rs",
        "use crate::left::l2::L2;\nuse crate::right::shared::Shared;\npub fn r(_: L2) -> Shared { Shared }",
    ),
    ("right/shared.rs", "pub struct Shared;"),
];

struct FixedMetadata;

impl MetadataSource for FixedMetadata {
    fn metadata(&self, _manifest: &Path) -> Result<String, RunFailure> {
        Ok(json!({
            "workspace_root": "/w",
            "packages": [{
                "name": "one",
                "manifest_path": "/w/one/Cargo.toml",
                "targets": [{ "kind": ["lib"], "src_path": "/w/one/src/lib.rs" }],
                "dependencies": []
            }]
        })
        .to_string())
    }
}

struct MemorySettings {
    files: Rc<RefCell<BTreeMap<String, String>>>,
}

impl SettingsStore for MemorySettings {
    fn text(&self, file: &Path) -> Result<Option<String>, RunFailure> {
        Ok(self
            .files
            .borrow()
            .get(&ShownPath::new(file).text())
            .cloned())
    }

    fn write(&self, file: &Path, text: &str) -> Result<(), RunFailure> {
        self.files
            .borrow_mut()
            .insert(ShownPath::new(file).text(), String::from(text));
        Ok(())
    }
}

struct MemoryTree;

impl SourceTree for MemoryTree {
    fn files(&self, _folder: &Path) -> Result<Vec<String>, RunFailure> {
        Ok(FILES.iter().map(|(path, _)| String::from(*path)).collect())
    }

    fn read(&self, file: &Path) -> Result<String, RunFailure> {
        let path = ShownPath::new(file).text();
        FILES
            .iter()
            .find(|(name, _)| path == format!("/w/one/src/{name}"))
            .map(|(_, text)| String::from(*text))
            .ok_or(RunFailure::Unreadable {
                path,
                reason: String::from("absent"),
            })
    }
}

fn what_if(
    words: &[&str],
    stored: &[(&str, &str)],
) -> (u8, String, Rc<RefCell<BTreeMap<String, String>>>) {
    let files = Rc::new(RefCell::new(
        stored
            .iter()
            .map(|(path, text)| (String::from(*path), String::from(*text)))
            .collect(),
    ));
    let invocation = Arguments::new(
        ["what-if", "--manifest-path", "/w/Cargo.toml"]
            .iter()
            .chain(words)
            .map(|word| String::from(*word))
            .collect(),
    )
    .invocation()
    .expect("the words name a what-if");
    let run = CheckRun::new(
        WorkspaceReader::new(Box::new(FixedMetadata), Box::new(MemoryTree)),
        Box::new(MemorySettings {
            files: Rc::clone(&files),
        }),
    );
    let outcome = run.check(&invocation);
    (outcome.code, outcome.text, files)
}

#[test]
fn outcome_of_a_split_scores_the_part_beside_the_file() {
    // Arrange
    let reader = WorkspaceReader::new(Box::new(FixedMetadata), Box::new(MemoryTree));
    let workspace = reader
        .read(Path::new("/w/Cargo.toml"), &[])
        .expect("every file parses");
    let invocation = Arguments::new(
        ["what-if", "--split", "one:a.rs", "one"]
            .iter()
            .map(|word| String::from(*word))
            .collect(),
    )
    .invocation()
    .expect("the words name a what-if");

    // Act
    let outcome = WhatIfRun::new(&workspace, &reader)
        .outcome(&invocation)
        .expect("the split applies");

    // Assert
    assert_eq!(outcome.code, 0);
    assert!(outcome.text.starts_with("fallen: one: weighted NCCD "));
    assert!(
        outcome
            .text
            .ends_with("mudball4rust: what-if: 0 removed, 0 added; 1 fallen, 0 risen\n")
    );
}

#[test]
fn what_if_adding_an_offence_exits_two_naming_it() {
    // Arrange
    let words = ["--move", "one:a.rs", "parts"];

    // Act
    let (code, text, _) = what_if(&words, &[]);

    // Assert
    assert_eq!(code, 2);
    assert!(text.contains("added: one: parent import in ./: parts/a.rs -> b.rs\n"));
}

#[test]
fn what_if_merge_of_two_files_never_lowers_the_weighted_figure() {
    // Arrange
    let words = ["--json", "--merge", "one:a.rs", "one:b.rs"];

    // Act
    let (code, text, _) = what_if(&words, &[]);

    // Assert
    let report: Value = from_str(&text).expect("the report is JSON");
    let figures = report["figures"].as_array().cloned().unwrap_or_default();
    let weighted_never_lower = figures.iter().all(|figure| {
        figure["weighted"]["after"].as_f64() >= figure["weighted"]["before"].as_f64()
    });
    assert_eq!(code, 0);
    assert_eq!(figures.len(), 2);
    assert!(weighted_never_lower);
    assert!(figures[0]["files"]["after"].as_f64() < figures[0]["files"]["before"].as_f64());
}

#[test]
fn what_if_move_of_a_shared_file_below_both_users_clears_the_folder_loop() {
    // Arrange
    let words = ["--move", "one:right/shared.rs", "left/base"];

    // Act
    let (code, text, _) = what_if(&words, &[]);

    // Assert
    assert_eq!(code, 0);
    assert_eq!(
        text,
        concat!(
            "removed: one: folder loop in ./ between left, right: ",
            "left/l.rs -> right/shared.rs; right/r.rs -> left/l2.rs\n",
            "mudball4rust: what-if: 1 removed, 0 added; 0 fallen, 0 risen\n",
        )
    );
}

#[test]
fn what_if_naming_an_unknown_file_exits_one_naming_it() {
    // Arrange
    let words = ["--merge", "one:zz.rs", "one:a.rs"];

    // Act
    let (code, text, _) = what_if(&words, &[]);

    // Assert
    assert_eq!(code, 1);
    assert_eq!(text, "mudball4rust: what-if: one has no file zz.rs\n");
}

#[test]
fn what_if_touches_no_file_of_the_workspace() {
    // Arrange
    let stored = [
        ("/w/mudball4rust.toml", "exclude = []\n"),
        ("/w/mudball4rust-baseline.json", "{}"),
    ];
    let words = ["--merge", "one:a.rs", "one:b.rs"];

    // Act
    let (code, _, files) = what_if(&words, &stored);

    // Assert
    let kept: BTreeMap<String, String> = stored
        .iter()
        .map(|(path, text)| (String::from(*path), String::from(*text)))
        .collect();
    assert_eq!(code, 0);
    assert_eq!(*files.borrow(), kept);
}

#[test]
fn what_if_with_an_edit_the_graph_refuses_exits_one_saying_why() {
    // Arrange
    let words = [
        "--merge", "one:a.rs", "one:b.rs", "--move", "one:b.rs", "parts",
    ];

    // Act
    let (code, text, _) = what_if(&words, &[]);

    // Assert
    assert_eq!(code, 1);
    assert_eq!(
        text,
        "mudball4rust: what-if: b.rs is no file of its crate\n"
    );
}

#[test]
fn what_if_without_a_loop_s_closing_import_reports_the_loop_gone_and_the_lower_figure() {
    // Arrange
    let words = ["--without", "one:b.rs", "one:a.rs"];

    // Act
    let (code, text, _) = what_if(&words, &[]);

    // Assert
    assert_eq!(code, 0);
    assert!(text.starts_with("fallen: one: weighted NCCD "));
    assert!(text.ends_with(concat!(
        "removed: one: folder loop in ./ between a.rs, b.rs: a.rs -> b.rs; b.rs -> a.rs\n",
        "mudball4rust: what-if: 1 removed, 0 added; 1 fallen, 0 risen\n",
    )));
}
