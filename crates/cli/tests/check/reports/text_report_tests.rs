// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust::folders::finding::Finding;
use mudball4rust::folders::link::Link;
use mudball4rust::folders::offence::Offence;
use mudball4rust::graph::dependency_kind::DependencyKind;
use mudball4rust::ratchet::figure_change::FigureChange;
use mudball4rust::ratchet::verdict::Verdict;
use mudball4rust_cli::check::reports::text_report::TextReport;

fn change(scope: &str, recorded: f64, current: f64) -> FigureChange {
    FigureChange {
        scope: String::from(scope),
        recorded,
        current,
    }
}

fn import(scope: &str, from: &str) -> Finding {
    Finding {
        scope: String::from(scope),
        offence: Offence::ParentImport {
            folder: String::new(),
            link: Link {
                from: String::from(from),
                to: String::from("hub.rs"),
                kind: DependencyKind::Import,
            },
        },
    }
}

fn verdict() -> Verdict {
    Verdict {
        new: Vec::new(),
        grown: Vec::new(),
        stale: Vec::new(),
        raised: Vec::new(),
        lowered: Vec::new(),
        unrecorded: Vec::new(),
    }
}

#[test]
fn text_of_a_run_lists_what_fails_then_what_is_reported_then_counts_each() {
    // Arrange
    let verdict = Verdict {
        new: vec![import("node", "parts/a.rs")],
        grown: vec![import("node", "parts/b.rs")],
        stale: vec![import("types", "parts/c.rs")],
        raised: vec![change("node", 13.5, 13.75)],
        lowered: vec![change("types", 2.0, 1.5)],
        unrecorded: Vec::new(),
    };
    let report = TextReport::new(&verdict, 268);

    // Act
    let text = report.text();

    // Assert
    assert_eq!(
        text,
        concat!(
            "node: parent import in ./: parts/a.rs -> hub.rs\n",
            "grown: node: parent import in ./: parts/b.rs -> hub.rs\n",
            "risen: node: weighted NCCD 13.5000 -> 13.7500\n",
            "stale: types: parent import in ./: parts/c.rs -> hub.rs\n",
            "fallen: types: weighted NCCD 2.0000 -> 1.5000\n",
            "mudball4rust: 1 new, 1 grown, 1 risen; 268 held, 1 stale, 1 fallen\n",
        )
    );
}

#[test]
fn text_of_a_run_with_nothing_found_says_no_offence() {
    // Arrange
    let nothing = verdict();
    let report = TextReport::new(&nothing, 0);

    // Act
    let text = report.text();

    // Assert
    assert_eq!(text, "mudball4rust: no offence\n");
}
