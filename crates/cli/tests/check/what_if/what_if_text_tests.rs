// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust::folders::finding::Finding;
use mudball4rust::folders::link::Link;
use mudball4rust::folders::offence::Offence;
use mudball4rust::graph::dependency_kind::DependencyKind;
use mudball4rust_cli::check::what_if::figure_move::FigureMove;
use mudball4rust_cli::check::what_if::what_if_result::WhatIfResult;
use mudball4rust_cli::check::what_if::what_if_text::WhatIfText;

fn figure(scope: &str, before: f64, after: f64) -> FigureMove {
    FigureMove {
        scope: String::from(scope),
        before,
        after,
        files_before: 1.0,
        files_after: 0.5,
    }
}

fn link(from: &str, to: &str) -> Link {
    Link {
        from: String::from(from),
        to: String::from(to),
        kind: DependencyKind::Import,
    }
}

fn loop_of_a_and_b() -> Finding {
    Finding {
        scope: String::from("one"),
        offence: Offence::FolderLoop {
            folder: String::new(),
            entries: vec![String::from("a.rs"), String::from("b.rs")],
            links: vec![link("a.rs", "b.rs"), link("b.rs", "a.rs")],
        },
    }
}

#[test]
fn text_lists_the_figures_that_move_then_the_offences_removed_and_added_then_counts_each() {
    // Arrange
    let result = WhatIfResult {
        figures: vec![
            figure("one", 1.8, 1.4),
            figure("two", 0.5, 0.5),
            figure("workspace", 1.0, 1.25),
        ],
        removed: vec![loop_of_a_and_b()],
        added: vec![Finding {
            scope: String::from("one"),
            offence: Offence::ParentImport {
                folder: String::new(),
                link: link("parts/a.rs", "b.rs"),
            },
        }],
    };

    // Act
    let text = WhatIfText::new(&result).text();

    // Assert
    assert_eq!(
        text,
        concat!(
            "fallen: one: weighted NCCD 1.8000 -> 1.4000\n",
            "risen: workspace: weighted NCCD 1.0000 -> 1.2500\n",
            "removed: one: folder loop in ./ between a.rs, b.rs: a.rs -> b.rs; b.rs -> a.rs\n",
            "added: one: parent import in ./: parts/a.rs -> b.rs\n",
            "mudball4rust: what-if: 1 removed, 1 added; 1 fallen, 1 risen\n",
        )
    );
}

#[test]
fn text_of_a_move_changing_nothing_says_so() {
    // Arrange
    let result = WhatIfResult {
        figures: vec![figure("one", 1.8, 1.8)],
        removed: Vec::new(),
        added: Vec::new(),
    };

    // Act
    let text = WhatIfText::new(&result).text();

    // Assert
    assert_eq!(text, "mudball4rust: what-if: nothing changes\n");
}
