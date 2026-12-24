// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust_cli::reading::use_tree_paths::UseTreePaths;
use syn::ItemUse;
use syn::parse_str;

#[test]
fn expanded_of_a_group_gives_one_path_each_from_the_prefix() {
    // Arrange
    let item: ItemUse = parse_str("use a::{b, c::*, d as e, self};").expect("the line is a use");

    // Act
    let paths = UseTreePaths::new(vec![String::from("root")]).expanded(&item.tree);

    // Assert
    let expected: Vec<Vec<String>> = [
        vec!["root", "a", "b"],
        vec!["root", "a", "c"],
        vec!["root", "a", "d"],
        vec!["root", "a"],
    ]
    .iter()
    .map(|path| path.iter().map(|segment| String::from(*segment)).collect())
    .collect();
    assert_eq!(paths, expected);
}
