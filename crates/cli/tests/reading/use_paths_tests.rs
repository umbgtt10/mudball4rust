// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust_cli::reading::use_paths::UsePaths;
use syn::parse_file;

#[test]
fn paths_of_a_file_resolve_each_import_from_the_crate_root() {
    // Arrange
    let syntax = parse_file("use super::b::B;\nuse crate::c::C;").expect("the text is Rust");

    // Act
    let paths = UsePaths::new(vec![String::from("parts"), String::from("a")]).paths(&syntax);

    // Assert
    assert_eq!(
        paths,
        vec![
            vec![String::from("parts"), String::from("b"), String::from("B")],
            vec![String::from("c"), String::from("C")],
        ]
    );
}
