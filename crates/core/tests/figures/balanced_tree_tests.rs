// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust::figures::balanced_tree::BalancedTree;

#[test]
fn ccd_of_a_million_nodes_follows_the_formula() {
    // Arrange & Act
    let ccd = BalancedTree::new(1_000_000).ccd();

    // Assert
    assert!((ccd - (1_000_001.0 * 1_000_001f64.log2() - 1_000_000.0)).abs() < 1e-3);
}

#[test]
fn ccd_of_no_nodes_is_zero() {
    // Arrange & Act
    let ccd = BalancedTree::new(0).ccd();

    // Assert
    assert_eq!(ccd, 0.0);
}

#[test]
fn ccd_of_seven_nodes_is_the_tree_s_seventeen() {
    // Arrange & Act
    let ccd = BalancedTree::new(7).ccd();

    // Assert
    assert!((ccd - 17.0).abs() < 1e-9);
}

#[test]
fn ccd_of_ten_nodes_follows_the_formula_between_trees() {
    // Arrange & Act
    let ccd = BalancedTree::new(10).ccd();

    // Assert
    assert!((ccd - (11.0 * 11f64.log2() - 10.0)).abs() < 1e-9);
}
