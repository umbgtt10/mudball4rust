// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust::graph::dependency::Dependency;
use mudball4rust::graph::dependency_graph::DependencyGraph;
use mudball4rust::graph::dependency_kind::DependencyKind;
use mudball4rust_cli::check::reports::folder_json::FolderJson;
use serde_json::json;

#[test]
fn value_of_a_crate_s_files_gives_each_folder_its_figure_and_levels() {
    // Arrange
    let files = DependencyGraph {
        nodes: vec![String::from("lib_part.rs"), String::from("parts/b.rs")],
        weights: vec![1, 1],
        dependencies: vec![Dependency {
            from: 0,
            to: 1,
            kind: DependencyKind::Import,
        }],
    };

    // Act
    let value = FolderJson::new(&files).value();

    // Assert
    assert_eq!(value[0]["folder"], json!(""));
    assert_eq!(
        value[0]["levels"],
        json!([
            { "entry": "lib_part.rs", "own": true, "level": 0 },
            { "entry": "parts", "own": false, "level": 1 }
        ])
    );
    assert_eq!(value[1]["folder"], json!("parts"));
    assert_eq!(value[1]["nccd"], json!(1.0));
}
