// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust_cli::workspace::shown_path::ShownPath;
use std::path::Path;

#[test]
fn text_of_a_path_joined_from_parts_separates_them_with_forward_slashes() {
    // Arrange
    let path = Path::new("/w").join("one").join("src").join("a.rs");

    // Act
    let text = ShownPath::new(&path).text();

    // Assert
    assert_eq!(text, "/w/one/src/a.rs");
}

#[test]
fn text_of_a_path_written_with_forward_slashes_keeps_them() {
    // Arrange
    let path = Path::new("one/src/parts/d.rs");

    // Act
    let text = ShownPath::new(path).text();

    // Assert
    assert_eq!(text, "one/src/parts/d.rs");
}
