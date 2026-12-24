// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust::graph::dependency::Dependency;
use mudball4rust::graph::dependency_graph::DependencyGraph;
use mudball4rust::graph::dependency_kind::DependencyKind;
use mudball4rust::graph::graph_edit::GraphEdit;
use mudball4rust_cli::check::what_if::split_plan::SplitPlan;
use mudball4rust_cli::failures::run_failure::RunFailure;
use mudball4rust_cli::reading::file_uses::FileUses;
use mudball4rust_cli::reading::function_use::FunctionUse;
use mudball4rust_cli::reading::named_import::NamedImport;
use std::collections::BTreeSet;

fn function(name: &str, idents: &[&str]) -> FunctionUse {
    FunctionUse {
        name: String::from(name),
        idents: names(idents),
    }
}

fn graph(nodes: &[&str], weights: &[u64], links: &[(usize, usize)]) -> DependencyGraph {
    DependencyGraph {
        nodes: nodes.iter().map(|node| String::from(*node)).collect(),
        weights: weights.to_vec(),
        dependencies: links
            .iter()
            .map(|(from, to)| Dependency {
                from: *from,
                to: *to,
                kind: DependencyKind::Import,
            })
            .collect(),
    }
}

fn hub(functions: Vec<FunctionUse>, fields: &[&str]) -> FileUses {
    FileUses {
        functions,
        others: names(&["Hub"]),
        items: names(&["Hub"]),
        fields: names(fields),
        imports: vec![
            import("Bee", "bee.rs"),
            import("Cat", "cat.rs"),
            import("Dog", "dog.rs"),
        ],
    }
}

fn import(name: &str, node: &str) -> NamedImport {
    NamedImport {
        name: String::from(name),
        node: String::from(node),
    }
}

fn names(words: &[&str]) -> BTreeSet<String> {
    words.iter().map(|word| String::from(*word)).collect()
}

fn split(from: &str, to: &str) -> GraphEdit {
    GraphEdit::Link {
        from: String::from(from),
        to: String::from(to),
    }
}

fn start(functions: &[&str]) -> Vec<String> {
    functions
        .iter()
        .map(|function| String::from(*function))
        .collect()
}

fn town() -> DependencyGraph {
    graph(
        &["bee.rs", "cat.rs", "dog.rs", "hub.rs", "user.rs"],
        &[1, 1, 1, 4, 1],
        &[(3, 0), (3, 1), (3, 2), (4, 3)],
    )
}

#[test]
fn edits_of_a_split_move_the_named_functions_and_the_imports_only_they_use() {
    // Arrange
    let graph = town();
    let uses = hub(
        vec![
            function("start", &["Bee", "Cat", "start"]),
            function("stop", &["Cat", "stop"]),
            function("rest", &["Cat", "Dog", "rest"]),
            function("idle", &["idle"]),
        ],
        &[],
    );
    let functions = start(&["start", "stop"]);

    // Act
    let edits = SplitPlan::new(&graph, "hub.rs", &uses, &functions).edits();

    // Assert
    assert_eq!(
        edits,
        Ok(vec![
            GraphEdit::Add {
                node: String::from("hub_split.rs"),
                weight: 2,
            },
            GraphEdit::Weigh {
                node: String::from("hub.rs"),
                weight: 2,
            },
            split("hub_split.rs", "bee.rs"),
            split("hub_split.rs", "cat.rs"),
            GraphEdit::Without {
                from: String::from("hub.rs"),
                to: String::from("bee.rs"),
            },
        ])
    );
}

#[test]
fn edits_of_a_split_naming_a_function_the_file_does_not_have_fail_naming_it() {
    // Arrange
    let graph = town();
    let uses = hub(vec![function("start", &["start"])], &[]);
    let functions = start(&["start", "fly"]);

    // Act
    let failure = SplitPlan::new(&graph, "hub.rs", &uses, &functions).edits();

    // Assert
    assert_eq!(
        failure,
        Err(RunFailure::Edit {
            reason: String::from("hub.rs has no function named fly"),
        })
    );
}

#[test]
fn edits_of_a_split_sharing_a_field_with_the_rest_link_the_part_to_the_file() {
    // Arrange
    let graph = graph(&["x/hub.rs"], &[2], &[]);
    let uses = hub(
        vec![
            function("start", &["parts", "start"]),
            function("quiet", &["parts", "quiet"]),
        ],
        &["count", "parts"],
    );
    let functions = start(&["start"]);

    // Act
    let edits = SplitPlan::new(&graph, "x/hub.rs", &uses, &functions).edits();

    // Assert
    assert_eq!(
        edits,
        Ok(vec![
            GraphEdit::Add {
                node: String::from("x/hub_split.rs"),
                weight: 1,
            },
            GraphEdit::Weigh {
                node: String::from("x/hub.rs"),
                weight: 1,
            },
            split("x/hub_split.rs", "x/hub.rs"),
        ])
    );
}

#[test]
fn edits_of_a_split_whose_functions_call_the_rest_link_the_part_to_the_file() {
    // Arrange
    let graph = graph(&["hub.rs"], &[2], &[]);
    let uses = hub(
        vec![
            function("start", &["quiet", "start"]),
            function("quiet", &["quiet"]),
        ],
        &[],
    );
    let functions = start(&["start"]);

    // Act
    let edits = SplitPlan::new(&graph, "hub.rs", &uses, &functions).edits();

    // Assert
    assert_eq!(
        edits,
        Ok(vec![
            GraphEdit::Add {
                node: String::from("hub_split.rs"),
                weight: 1,
            },
            GraphEdit::Weigh {
                node: String::from("hub.rs"),
                weight: 1,
            },
            split("hub_split.rs", "hub.rs"),
        ])
    );
}

#[test]
fn edits_of_a_split_whose_rest_calls_its_functions_link_the_file_to_the_part() {
    // Arrange
    let graph = graph(&["hub.rs"], &[2], &[]);
    let uses = hub(
        vec![
            function("start", &["start"]),
            function("quiet", &["quiet", "start"]),
        ],
        &[],
    );
    let functions = start(&["start"]);

    // Act
    let edits = SplitPlan::new(&graph, "hub.rs", &uses, &functions).edits();

    // Assert
    assert_eq!(
        edits,
        Ok(vec![
            GraphEdit::Add {
                node: String::from("hub_split.rs"),
                weight: 1,
            },
            GraphEdit::Weigh {
                node: String::from("hub.rs"),
                weight: 1,
            },
            split("hub.rs", "hub_split.rs"),
        ])
    );
}
