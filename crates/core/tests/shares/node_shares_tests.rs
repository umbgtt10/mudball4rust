// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust::graph::dependency::Dependency;
use mudball4rust::graph::dependency_graph::DependencyGraph;
use mudball4rust::graph::dependency_kind::DependencyKind;
use mudball4rust::shares::node_share::NodeShare;
use mudball4rust::shares::node_shares::NodeShares;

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
fn reached_weight_of_a_reach_sums_the_weights_of_the_nodes_it_hits() {
    // Arrange
    let three = graph(&[2, 3, 5], &[]);

    // Act
    let weight = NodeShares::new(&three).reached_weight(&[true, false, true]);

    // Assert
    assert_eq!(weight, 7);
}

#[test]
fn shares_of_a_chain_count_what_each_node_reaches_and_is_reached_by() {
    // Arrange
    let chain = graph(&[1, 1, 1], &[(0, 1), (1, 2)]);

    // Act
    let shares = NodeShares::new(&chain).shares();

    // Assert
    let counted: Vec<(usize, usize)> = shares
        .iter()
        .map(|share| (share.reaches, share.reached_by))
        .collect();
    assert_eq!(counted, vec![(3, 1), (2, 2), (1, 3)]);
}

#[test]
fn shares_weigh_each_node_s_pairs_by_its_functions_and_theirs() {
    // Arrange
    let pair = graph(&[2, 3], &[(0, 1)]);

    // Act
    let shares = NodeShares::new(&pair).shares();

    // Assert
    assert_eq!(
        shares,
        vec![
            NodeShare {
                node: 0,
                reaches: 2,
                reached_by: 1,
                weight: 2,
                pairs: 10
            },
            NodeShare {
                node: 1,
                reaches: 1,
                reached_by: 2,
                weight: 3,
                pairs: 9
            },
        ]
    );
}
