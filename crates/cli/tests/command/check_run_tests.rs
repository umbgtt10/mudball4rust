// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust_cli::command::check_run::CheckRun;
use mudball4rust_cli::command::invocation::Invocation;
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
use std::path::PathBuf;
use std::rc::Rc;

const BASELINE: &str = "/w/mudball4rust-baseline.json";
const CONFIG: &str = "/w/mudball4rust.toml";
const REFUSED: &str = "refused by the store";

fn baseline_with(findings: Value, nccd: f64) -> String {
    json!({
        "version": 1,
        "findings": findings,
        "figures": [{ "scope": "one", "nccd": nccd }, { "scope": "workspace", "nccd": nccd }]
    })
    .to_string()
}

fn check(
    files: &[(&str, String)],
    json: bool,
    write_baseline: bool,
) -> (u8, String, Rc<RefCell<BTreeMap<String, String>>>) {
    let stored = Rc::new(RefCell::new(
        files
            .iter()
            .map(|(path, text)| (String::from(*path), text.clone()))
            .collect(),
    ));
    let run = CheckRun::new(
        WorkspaceReader::new(
            Box::new(FixedMetadata {
                answer: Ok(metadata()),
            }),
            Box::new(MemoryTree),
        ),
        Box::new(MemorySettings {
            files: Rc::clone(&stored),
        }),
    );
    let outcome = run.check(&Invocation {
        manifest: PathBuf::from("/w/Cargo.toml"),
        json,
        write_baseline,
        edits: Vec::new(),
    });
    (outcome.code, outcome.text, stored)
}

struct FixedMetadata {
    answer: Result<String, RunFailure>,
}

impl MetadataSource for FixedMetadata {
    fn metadata(&self, _manifest: &Path) -> Result<String, RunFailure> {
        self.answer.clone()
    }
}

fn loop_finding(entries: &[&str]) -> Value {
    json!({ "scope": "one", "offence": "folder-loop", "folder": "",
            "entries": entries, "links": [] })
}

struct MemorySettings {
    files: Rc<RefCell<BTreeMap<String, String>>>,
}

impl SettingsStore for MemorySettings {
    fn text(&self, file: &Path) -> Result<Option<String>, RunFailure> {
        let path = ShownPath::new(file).text();
        match self.files.borrow().get(&path).cloned() {
            Some(text) if text == REFUSED => Err(RunFailure::Unreadable {
                path,
                reason: String::from(REFUSED),
            }),
            stored => Ok(stored),
        }
    }

    fn write(&self, file: &Path, text: &str) -> Result<(), RunFailure> {
        let path = ShownPath::new(file).text();
        let refused = self
            .files
            .borrow()
            .get(&path)
            .is_some_and(|kept| kept == REFUSED);
        match refused {
            true => Err(RunFailure::Unwritable {
                path,
                reason: String::from(REFUSED),
            }),
            false => {
                self.files.borrow_mut().insert(path, String::from(text));
                Ok(())
            }
        }
    }
}

struct MemoryTree;

impl SourceTree for MemoryTree {
    fn files(&self, _folder: &Path) -> Result<Vec<String>, RunFailure> {
        Ok([
            "lib.rs",
            "a.rs",
            "b.rs",
            "c.rs",
            "parts/mod.rs",
            "parts/d.rs",
        ]
        .iter()
        .map(|file| String::from(*file))
        .collect())
    }

    fn read(&self, file: &Path) -> Result<String, RunFailure> {
        let text = match file.file_name().and_then(|name| name.to_str()) {
            Some("lib.rs") => "pub mod a;\npub mod b;\npub mod c;\npub mod parts;",
            Some("a.rs") => "use crate::b::B;\npub struct A;\nfn one() {}\nfn two() {}",
            Some("b.rs") => "use crate::a::A;\npub struct B;",
            Some("c.rs") => "pub struct C;",
            Some("mod.rs") => "pub mod d;",
            _ => "use crate::c::C;",
        };
        Ok(String::from(text))
    }
}

fn metadata() -> String {
    json!({
        "workspace_root": "/w",
        "packages": [{
            "name": "one",
            "manifest_path": "/w/one/Cargo.toml",
            "targets": [{ "kind": ["lib"], "src_path": "/w/one/src/lib.rs" }],
            "dependencies": []
        }]
    })
    .to_string()
}

fn parent_import() -> Value {
    json!({ "scope": "one", "offence": "parent-import", "folder": "",
            "from": "parts/d.rs", "to": "c.rs", "kind": "import" })
}

#[test]
fn check_against_a_baseline_holding_every_offence_exits_zero() {
    // Arrange
    let (_, _, recorded) = check(&[], false, true);
    let baseline = recorded.borrow()[BASELINE].clone();

    // Act
    let (code, text, _) = check(&[(BASELINE, baseline)], false, false);

    // Assert
    assert_eq!(code, 0);
    assert_eq!(
        text,
        "mudball4rust: 0 new, 0 grown, 0 risen; 2 held, 0 stale, 0 fallen\n"
    );
}

#[test]
fn check_as_json_reports_the_verdict_and_every_crate() {
    // Arrange & Act
    let (code, text, _) = check(&[], true, false);

    // Assert
    assert_eq!(code, 2);
    let value: Value = from_str(&text).expect("the report is JSON");
    assert_eq!(value["verdict"]["new"].as_array().map(Vec::len), Some(2));
    assert_eq!(value["crates"][0]["name"], "one");
}

#[test]
fn check_of_a_workspace_that_does_not_build_its_metadata_exits_one() {
    // Arrange
    let run = CheckRun::new(
        WorkspaceReader::new(
            Box::new(FixedMetadata {
                answer: Err(RunFailure::Metadata {
                    reason: String::from("no manifest"),
                }),
            }),
            Box::new(MemoryTree),
        ),
        Box::new(MemorySettings {
            files: Rc::new(RefCell::new(BTreeMap::new())),
        }),
    );

    // Act
    let outcome = run.check(&Invocation {
        manifest: PathBuf::from("/w/Cargo.toml"),
        json: false,
        write_baseline: false,
        edits: Vec::new(),
    });

    // Assert
    assert_eq!(outcome.code, 1);
    assert_eq!(
        outcome.text,
        "mudball4rust: cargo metadata failed: no manifest\n"
    );
}

#[test]
fn check_when_the_baseline_cannot_be_read_exits_one_naming_it() {
    // Arrange
    let refused = String::from(REFUSED);

    // Act
    let (code, text, _) = check(&[(BASELINE, refused)], false, false);

    // Assert
    assert_eq!(code, 1);
    assert_eq!(
        text,
        "mudball4rust: /w/mudball4rust-baseline.json: refused by the store\n"
    );
}

#[test]
fn check_when_the_configuration_cannot_be_read_exits_one_naming_it() {
    // Arrange
    let refused = String::from(REFUSED);

    // Act
    let (code, text, _) = check(&[(CONFIG, refused)], false, false);

    // Assert
    assert_eq!(code, 1);
    assert_eq!(
        text,
        "mudball4rust: /w/mudball4rust.toml: refused by the store\n"
    );
}

#[test]
fn check_with_a_baseline_it_cannot_read_exits_one() {
    // Arrange & Act
    let (code, text, _) = check(&[(BASELINE, String::from("not json"))], false, false);

    // Assert
    assert_eq!(code, 1);
    assert!(text.contains("mudball4rust-baseline.json"));
}

#[test]
fn check_with_a_configuration_it_cannot_read_exits_one() {
    // Arrange & Act
    let (code, _, _) = check(&[(CONFIG, String::from("exclude = ["))], false, false);

    // Assert
    assert_eq!(code, 1);
}

#[test]
fn check_with_a_loop_grown_beyond_its_recorded_members_exits_two() {
    // Arrange
    let baseline = baseline_with(json!([parent_import(), loop_finding(&["a.rs"])]), 100.0);

    // Act
    let (code, text, _) = check(&[(BASELINE, baseline)], false, false);

    // Assert
    assert_eq!(code, 2);
    assert!(text.starts_with("grown: one: folder loop in ./ between a.rs, b.rs"));
}

#[test]
fn check_with_a_weighted_nccd_above_its_recorded_figure_exits_two() {
    // Arrange
    let baseline = baseline_with(
        json!([parent_import(), loop_finding(&["a.rs", "b.rs"])]),
        0.5,
    );

    // Act
    let (code, text, _) = check(&[(BASELINE, baseline)], false, false);

    // Assert
    assert_eq!(code, 2);
    assert!(text.starts_with("risen: one: weighted NCCD 0.5000 -> "));
}

#[test]
fn check_with_an_exclusion_leaves_out_the_files_it_names() {
    // Arrange
    let config = String::from("exclude = [\"/parts/\", \"one/src/b.rs\"]\n");

    // Act
    let (code, text, _) = check(&[(CONFIG, config)], false, false);

    // Assert
    assert_eq!(code, 0);
    assert_eq!(text, "mudball4rust: no offence\n");
}

#[test]
fn check_with_an_offence_gone_reports_it_stale_and_exits_zero() {
    // Arrange
    let gone = json!({ "scope": "one", "offence": "parent-import", "folder": "",
                       "from": "parts/e.rs", "to": "c.rs", "kind": "import" });
    let baseline = baseline_with(
        json!([parent_import(), loop_finding(&["a.rs", "b.rs"]), gone]),
        100.0,
    );

    // Act
    let (code, text, _) = check(&[(BASELINE, baseline)], false, false);

    // Assert
    assert_eq!(code, 0);
    assert!(text.starts_with("stale: one: parent import in ./: parts/e.rs -> c.rs\nfallen: one:"));
}

#[test]
fn check_with_an_offence_the_baseline_does_not_hold_exits_two_naming_it() {
    // Arrange
    let baseline = baseline_with(json!([loop_finding(&["a.rs", "b.rs"])]), 100.0);

    // Act
    let (code, text, _) = check(&[(BASELINE, baseline)], false, false);

    // Assert
    assert_eq!(code, 2);
    assert!(text.starts_with("one: parent import in ./: parts/d.rs -> c.rs\n"));
}

#[test]
fn check_with_write_baseline_records_every_offence_and_figure_and_exits_zero() {
    // Arrange & Act
    let (code, text, recorded) = check(&[], false, true);

    // Assert
    assert_eq!(code, 0);
    assert_eq!(
        text,
        "mudball4rust: baseline written, 2 offences and 2 figures\n"
    );
    let baseline: Value = from_str(&recorded.borrow()[BASELINE]).expect("the baseline is JSON");
    assert_eq!(baseline["findings"].as_array().map(Vec::len), Some(2));
    assert_eq!(baseline["figures"][1]["scope"], "workspace");
}

#[test]
fn check_with_write_baseline_when_the_baseline_cannot_be_written_exits_one_naming_it() {
    // Arrange
    let refused = String::from(REFUSED);

    // Act
    let (code, text, _) = check(&[(BASELINE, refused)], false, true);

    // Assert
    assert_eq!(code, 1);
    assert_eq!(
        text,
        "mudball4rust: /w/mudball4rust-baseline.json cannot be written: refused by the store\n"
    );
}
