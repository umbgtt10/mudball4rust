// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust::figures::martin::Martin;
use mudball4rust::figures::martin_figures::MartinFigures;
use mudball4rust::figures::type_count::TypeCount;
use mudball4rust::graph::dependency::Dependency;
use mudball4rust::graph::dependency_graph::DependencyGraph;
use mudball4rust::graph::dependency_kind::DependencyKind;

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

#[test]
fn figures_count_each_crate_depended_on_once() {
    // Arrange
    let twice = graph(&[1, 1, 1], &[(0, 1), (0, 1), (2, 1)]);
    let counts = [TypeCount {
        traits: 1,
        types: 1,
    }; 3];

    // Act
    let figures = MartinFigures::new(&twice, &counts).figures();

    // Assert
    assert_eq!(figures[0].instability, 1.0);
    assert_eq!(figures[0].abstractness, 0.5);
    assert_eq!(figures[1].instability, 0.0);
}

#[test]
fn figures_of_a_crate_nothing_depends_on_are_fully_unstable() {
    // Arrange
    let pair = graph(&[1, 1], &[(0, 1)]);
    let counts = [TypeCount {
        traits: 0,
        types: 1,
    }; 2];

    // Act
    let figures = MartinFigures::new(&pair, &counts).figures();

    // Assert
    assert_eq!(figures[0].instability, 1.0);
    assert_eq!(figures[1].instability, 0.0);
}

#[test]
fn figures_of_a_crate_of_traits_only_are_fully_abstract() {
    // Arrange
    let single = graph(&[1], &[]);
    let counts = [TypeCount {
        traits: 3,
        types: 0,
    }];

    // Act
    let figures = MartinFigures::new(&single, &counts).figures();

    // Assert
    assert_eq!(figures[0].abstractness, 1.0);
}

#[test]
fn figures_of_a_crate_with_no_type_and_no_dependency_are_zero_but_the_distance() {
    // Arrange
    let single = graph(&[1], &[]);
    let counts = [TypeCount {
        traits: 0,
        types: 0,
    }];

    // Act
    let figures = MartinFigures::new(&single, &counts).figures();

    // Assert
    assert_eq!(
        figures,
        vec![Martin {
            instability: 0.0,
            abstractness: 0.0,
            distance: 1.0
        }]
    );
}

#[test]
fn figures_put_a_concrete_crate_everything_depends_on_furthest_from_the_main_sequence() {
    // Arrange
    let pair = graph(&[1, 1], &[(0, 1)]);
    let counts = [TypeCount {
        traits: 0,
        types: 2,
    }; 2];

    // Act
    let figures = MartinFigures::new(&pair, &counts).figures();

    // Assert
    assert_eq!(figures[0].distance, 0.0);
    assert_eq!(figures[1].distance, 1.0);
}
