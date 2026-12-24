// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust::graph::dependency::Dependency;
use mudball4rust::graph::dependency_graph::DependencyGraph;
use mudball4rust::graph::dependency_kind::DependencyKind;
use mudball4rust::shares::link_shares::LinkShares;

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
fn shares_of_a_chain_s_first_link_carry_the_pairs_it_alone_gives() {
    // Arrange
    let chain = graph(&[2, 1, 1], &[(0, 1), (1, 2)]);

    // Act
    let shares = LinkShares::new(&chain).shares();

    // Assert
    let pairs: Vec<u64> = shares.iter().map(|share| share.pairs).collect();
    assert_eq!(pairs, vec![2 * 2, 2 + 1]);
}

#[test]
fn shares_of_a_dependency_of_a_node_on_itself_carry_no_pair() {
    // Arrange
    let selfish = graph(&[1, 1], &[(0, 0), (0, 1)]);

    // Act
    let shares = LinkShares::new(&selfish).shares();

    // Assert
    assert_eq!(shares[0].pairs, 0);
}

#[test]
fn shares_of_a_shortcut_carry_no_pair() {
    // Arrange
    let shortcut = graph(&[1, 1, 1], &[(0, 1), (1, 2), (0, 2)]);

    // Act
    let shares = LinkShares::new(&shortcut).shares();

    // Assert
    let pairs: Vec<u64> = shares.iter().map(|share| share.pairs).collect();
    assert_eq!(pairs, vec![1, 1, 0]);
}
