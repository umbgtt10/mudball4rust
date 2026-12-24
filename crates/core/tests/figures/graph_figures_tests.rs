// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust::figures::graph_figures::GraphFigures;
use mudball4rust::graph::dependency::Dependency;
use mudball4rust::graph::dependency_graph::DependencyGraph;
use mudball4rust::graph::dependency_kind::DependencyKind;
use mudball4rust::graph::graph_edit::GraphEdit;
use mudball4rust::graph::graph_editor::GraphEditor;

fn graph(weights: &[u64], dependencies: &[(usize, usize)]) -> DependencyGraph {
    DependencyGraph {
        nodes: (0..weights.len()).map(|node| node.to_string()).collect(),
        weights: weights.to_vec(),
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

fn hundredths(figure: f64) -> f64 {
    (figure * 100.0).round() / 100.0
}

#[test]
fn ccd_of_a_chain_of_three_is_six() {
    // Arrange
    let chain = graph(&[1, 1, 1], &[(0, 1), (1, 2)]);

    // Act
    let ccd = GraphFigures::new(&chain).ccd();

    // Assert
    assert_eq!(ccd, 6);
}

#[test]
fn nccd_of_a_graph_with_one_more_dependency_is_never_lower() {
    // Arrange
    let chain = graph(&[1; 4], &[(0, 1), (1, 2), (2, 3)]);
    let more = graph(&[1; 4], &[(0, 1), (1, 2), (2, 3), (3, 0)]);
    let shortcut = graph(&[1; 4], &[(0, 1), (1, 2), (2, 3), (0, 3)]);

    // Act
    let (before, looped, shortcut) = (
        GraphFigures::new(&chain).nccd(),
        GraphFigures::new(&more).nccd(),
        GraphFigures::new(&shortcut).nccd(),
    );

    // Assert
    assert!(looped > before);
    assert_eq!(shortcut, before);
}

#[test]
fn nccd_of_an_empty_graph_is_zero() {
    // Arrange
    let empty = graph(&[], &[]);

    // Act
    let nccd = GraphFigures::new(&empty).nccd();

    // Assert
    assert_eq!(nccd, 0.0);
}

#[test]
fn nccd_of_the_seven_node_shapes_orders_them_as_the_design_s_table() {
    // Arrange
    let shapes = [
        graph(&[1; 7], &[]),
        graph(&[1; 7], &[(0, 1), (0, 2), (0, 3), (0, 4), (0, 5), (0, 6)]),
        graph(&[1; 7], &[(0, 1), (0, 2), (1, 3), (1, 4), (2, 5), (2, 6)]),
        graph(
            &[1; 7],
            &[
                (0, 3),
                (0, 4),
                (0, 5),
                (0, 6),
                (1, 3),
                (1, 4),
                (1, 5),
                (1, 6),
                (2, 3),
                (2, 4),
                (2, 5),
                (2, 6),
            ],
        ),
        graph(&[1; 7], &[(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (5, 6)]),
        graph(
            &[1; 7],
            &(0..7)
                .flat_map(|from| (from + 1..7).map(move |to| (from, to)))
                .collect::<Vec<_>>(),
        ),
    ];

    // Act
    let figures: Vec<f64> = shapes
        .iter()
        .map(|shape| hundredths(GraphFigures::new(shape).nccd()))
        .collect();

    // Assert
    assert_eq!(figures, vec![0.41, 0.76, 1.00, 1.12, 1.65, 1.65]);
}

#[test]
fn propagation_cost_of_an_empty_graph_is_zero() {
    // Arrange
    let empty = graph(&[], &[]);

    // Act
    let cost = GraphFigures::new(&empty).propagation_cost();

    // Assert
    assert_eq!(cost, 0.0);
}

#[test]
fn propagation_cost_of_two_modules_one_on_the_other_is_three_quarters() {
    // Arrange
    let pair = graph(&[1, 1], &[(0, 1)]);

    // Act
    let cost = GraphFigures::new(&pair).propagation_cost();

    // Assert
    assert_eq!(cost, 0.75);
}

#[test]
fn weighted_ccd_of_two_files_counts_each_file_s_functions_times_what_they_reach() {
    // Arrange
    let pair = graph(&[2, 3], &[(0, 1)]);

    // Act
    let ccd = GraphFigures::new(&pair).weighted_ccd();

    // Assert
    assert_eq!(ccd, 2 * (2 + 3) + 3 * 3);
}

#[test]
fn weighted_nccd_of_a_file_split_into_two_independent_halves_is_lower() {
    // Arrange
    let whole = graph(&[4, 1], &[(0, 1)]);
    let halves = graph(&[2, 1, 2], &[(0, 1), (2, 1)]);

    // Act
    let (before, after) = (
        GraphFigures::new(&whole).weighted_nccd(),
        GraphFigures::new(&halves).weighted_nccd(),
    );

    // Assert
    assert!(after < before);
}

#[test]
fn weighted_nccd_of_an_empty_graph_is_zero() {
    // Arrange
    let empty = graph(&[], &[]);

    // Act
    let nccd = GraphFigures::new(&empty).weighted_nccd();

    // Assert
    assert_eq!(nccd, 0.0);
}

#[test]
fn weighted_nccd_of_two_files_merged_is_never_lower_than_before() {
    // Arrange
    let apart = graph(&[2, 3, 1], &[(0, 1)]);
    let merged = GraphEditor::new(&apart)
        .applied(&[GraphEdit::Merge {
            kept: String::from("0"),
            gone: String::from("1"),
        }])
        .expect("both files exist");

    // Act
    let (before, after) = (
        GraphFigures::new(&apart).weighted_nccd(),
        GraphFigures::new(&merged).weighted_nccd(),
    );

    // Assert
    assert!(after >= before);
}
