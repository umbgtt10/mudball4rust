// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust::figures::graph_figures::GraphFigures;
use mudball4rust::graph::dependency::Dependency;
use mudball4rust::graph::dependency_graph::DependencyGraph;
use mudball4rust::graph::dependency_kind::DependencyKind;
use mudball4rust::shares::graph_breakdown::GraphBreakdown;
use mudball4rust::shares::link_share::LinkShare;
use mudball4rust::shares::loop_share::LoopShare;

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
fn breakdown_of_a_dag_has_no_loop() {
    // Arrange
    let chain = graph(&[1, 1], &[(0, 1)]);

    // Act
    let breakdown = GraphBreakdown::new(&chain).breakdown();

    // Assert
    assert!(breakdown.loops.is_empty());
}

#[test]
fn breakdown_of_a_dependency_another_path_repeats_carries_no_pair() {
    // Arrange
    let shortcut = graph(&[1, 1, 1], &[(0, 1), (1, 2), (0, 2)]);

    // Act
    let breakdown = GraphBreakdown::new(&shortcut).breakdown();

    // Assert
    assert_eq!(
        breakdown.links[2],
        LinkShare {
            dependency: 2,
            pairs: 0
        }
    );
}

#[test]
fn breakdown_of_a_loop_ranks_the_dependency_carrying_most_pairs_first() {
    // Arrange
    let looped = graph(&[1, 1, 1], &[(1, 0), (0, 1), (2, 0)]);

    // Act
    let breakdown = GraphBreakdown::new(&looped).breakdown();

    // Assert
    assert_eq!(
        breakdown.loops,
        vec![LoopShare {
            members: vec![0, 1],
            closing: vec![
                LinkShare {
                    dependency: 1,
                    pairs: 2
                },
                LinkShare {
                    dependency: 0,
                    pairs: 1
                },
            ],
        }]
    );
}

#[test]
fn breakdown_shares_of_every_node_add_up_to_the_ccd() {
    // Arrange
    let tangled = graph(&[2, 3, 1, 4], &[(0, 1), (1, 2), (2, 1), (3, 0), (3, 2)]);

    // Act
    let breakdown = GraphBreakdown::new(&tangled).breakdown();

    // Assert
    let shares: u64 = breakdown.nodes.iter().map(|share| share.pairs).sum();
    assert_eq!(shares, GraphFigures::new(&tangled).weighted_ccd());
}
