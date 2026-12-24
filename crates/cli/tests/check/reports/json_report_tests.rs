// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust::figures::type_count::TypeCount;
use mudball4rust::graph::dependency::Dependency;
use mudball4rust::graph::dependency_graph::DependencyGraph;
use mudball4rust::graph::dependency_kind::DependencyKind;
use mudball4rust::ratchet::verdict::Verdict;
use mudball4rust_cli::check::reports::json_report::JsonReport;
use mudball4rust_cli::workspace::workspace_read::WorkspaceRead;
use serde_json::Value;
use serde_json::from_str;

#[test]
fn report_as_json_names_every_file_by_its_path() {
    // Arrange
    let workspace = WorkspaceRead {
        root: String::from("/w"),
        names: vec![String::from("node")],
        sources: vec![String::from("protocol/node/src")],
        crates: DependencyGraph {
            nodes: vec![String::from("protocol/node")],
            weights: vec![3],
            dependencies: Vec::new(),
        },
        counts: vec![TypeCount {
            traits: 1,
            types: 1,
        }],
        files: vec![DependencyGraph {
            nodes: vec![String::from("hub.rs"), String::from("parts/piece.rs")],
            weights: vec![2, 1],
            dependencies: vec![Dependency {
                from: 0,
                to: 1,
                kind: DependencyKind::Import,
            }],
        }],
    };
    let verdict = Verdict {
        new: Vec::new(),
        grown: Vec::new(),
        stale: Vec::new(),
        raised: Vec::new(),
        lowered: Vec::new(),
        unrecorded: Vec::new(),
    };

    // Act
    let report = JsonReport::new(&workspace, &[], &verdict).report();

    // Assert
    let value: Value = from_str(&report).expect("the report is JSON");
    let crate_value = &value["crates"][0];
    assert_eq!(crate_value["name"], "node");
    assert_eq!(crate_value["folder"], "protocol/node");
    assert_eq!(crate_value["martin"]["abstractness"], 0.5);
    assert_eq!(crate_value["files"]["nodes"][0]["path"], "hub.rs");
    assert_eq!(crate_value["files"]["nodes"][1]["path"], "parts/piece.rs");
    assert_eq!(value["workspace"]["nodes"][0]["path"], "protocol/node");
    assert!(value["findings"].as_array().expect("a list").is_empty());
    assert!(
        value["verdict"]["new"]
            .as_array()
            .expect("a list")
            .is_empty()
    );
}
