// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust::graph::dependency::Dependency;
use mudball4rust::graph::dependency_graph::DependencyGraph;
use mudball4rust::graph::dependency_kind::DependencyKind;
use mudball4rust_cli::check::reports::graph_json::GraphJson;
use serde_json::json;

fn graph(dependencies: &[(usize, usize)]) -> DependencyGraph {
    DependencyGraph {
        nodes: vec![String::from("a.rs"), String::from("parts/b.rs")],
        weights: vec![2, 1],
        dependencies: dependencies
            .iter()
            .map(|(from, to)| Dependency {
                from: *from,
                to: *to,
                kind: DependencyKind::Import,
            })
            .collect(),
    }
}

#[test]
fn value_of_a_graph_names_each_node_and_link_by_its_path_with_its_share() {
    // Arrange
    let chain = graph(&[(0, 1)]);

    // Act
    let value = GraphJson::new(&chain).value();

    // Assert
    assert_eq!(
        value["nodes"],
        json!([
            { "path": "a.rs", "functions": 2, "reaches": 2, "reached_by": 1, "pairs": 6 },
            { "path": "parts/b.rs", "functions": 1, "reaches": 1, "reached_by": 2, "pairs": 1 }
        ])
    );
    assert_eq!(
        value["links"],
        json!([{ "from": "a.rs", "to": "parts/b.rs", "pairs": 2 }])
    );
    assert_eq!(value["weighted_ccd"], json!(7));
    assert!(value["loops"].as_array().expect("a list").is_empty());
}

#[test]
fn value_of_a_loop_lists_its_members_and_the_links_closing_it() {
    // Arrange
    let looped = graph(&[(0, 1), (1, 0)]);

    // Act
    let value = GraphJson::new(&looped).value();

    // Assert
    assert_eq!(
        value["loops"],
        json!([{
            "members": ["a.rs", "parts/b.rs"],
            "closing": [
                { "from": "a.rs", "to": "parts/b.rs", "pairs": 2 },
                { "from": "parts/b.rs", "to": "a.rs", "pairs": 2 }
            ]
        }])
    );
}
