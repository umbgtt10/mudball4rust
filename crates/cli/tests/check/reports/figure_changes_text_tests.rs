// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust::ratchet::figure_change::FigureChange;
use mudball4rust_cli::check::reports::figure_changes_text::FigureChangesText;

#[test]
fn text_puts_the_prefix_before_each_change_with_both_figures() {
    // Arrange
    let changes = [
        FigureChange {
            scope: String::from("one"),
            recorded: 0.5,
            current: 1.25,
        },
        FigureChange {
            scope: String::from("workspace"),
            recorded: 2.0,
            current: 1.0,
        },
    ];

    // Act
    let text = FigureChangesText::new("risen: ", &changes).text();

    // Assert
    assert_eq!(
        text,
        concat!(
            "risen: one: weighted NCCD 0.5000 -> 1.2500\n",
            "risen: workspace: weighted NCCD 2.0000 -> 1.0000\n",
        )
    );
}
