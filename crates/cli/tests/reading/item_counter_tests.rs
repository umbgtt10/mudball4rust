// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust_cli::reading::item_counter::ItemCounter;
use mudball4rust_cli::reading::item_counts::ItemCounts;
use syn::parse_file;

#[test]
fn counts_of_a_file_count_every_function_trait_and_type_however_deep() {
    // Arrange
    let syntax = parse_file(
        "mod inner { fn deep() {} pub union U { a: u8 } }\n         pub type Alias = u8;\n         pub trait Port { fn one(&self); }\n",
    )
    .expect("the text is Rust");

    // Act
    let counts = ItemCounter::default().counts(&syntax);

    // Assert
    assert_eq!(
        counts,
        ItemCounts {
            functions: 2,
            traits: 1,
            types: 2
        }
    );
}
