// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust::ratchet::figure_change::FigureChange;
use mudball4rust::ratchet::recorded_figure::RecordedFigure;
use mudball4rust::ratchet::verdict::Verdict;
use mudball4rust_cli::check::reports::verdict_json::VerdictJson;
use serde_json::json;

#[test]
fn value_of_a_verdict_lists_each_of_its_parts() {
    // Arrange
    let verdict = Verdict {
        new: Vec::new(),
        grown: Vec::new(),
        stale: Vec::new(),
        raised: vec![FigureChange {
            scope: String::from("node"),
            recorded: 1.5,
            current: 2.0,
        }],
        lowered: Vec::new(),
        unrecorded: vec![RecordedFigure {
            scope: String::from("types"),
            nccd: 1.25,
        }],
    };

    // Act
    let value = VerdictJson::new(&verdict).value();

    // Assert
    assert_eq!(
        value,
        json!({
            "new": [],
            "grown": [],
            "stale": [],
            "raised": [{ "scope": "node", "recorded": 1.5, "current": 2.0 }],
            "lowered": [],
            "unrecorded": [{ "scope": "types", "nccd": 1.25 }]
        })
    );
}
