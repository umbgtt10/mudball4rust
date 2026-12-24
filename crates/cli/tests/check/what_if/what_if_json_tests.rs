// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust::folders::finding::Finding;
use mudball4rust::folders::link::Link;
use mudball4rust::folders::offence::Offence;
use mudball4rust::graph::dependency_kind::DependencyKind;
use mudball4rust_cli::check::what_if::figure_move::FigureMove;
use mudball4rust_cli::check::what_if::what_if_json::WhatIfJson;
use mudball4rust_cli::check::what_if::what_if_result::WhatIfResult;
use serde_json::Value;
use serde_json::from_str;
use serde_json::json;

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
fn report_names_every_figure_at_both_weightings_then_the_offences_removed_and_added() {
    // Arrange
    let result = WhatIfResult {
        figures: vec![FigureMove {
            scope: String::from("one"),
            before: 1.75,
            after: 1.5,
            files_before: 1.25,
            files_after: 1.0,
        }],
        removed: vec![loop_of_a_and_b()],
        added: Vec::new(),
    };

    // Act
    let report: Value = from_str(&WhatIfJson::new(&result).report()).expect("the report is JSON");

    // Assert
    assert_eq!(
        report,
        json!({
            "figures": [{
                "scope": "one",
                "weighted": { "before": 1.75, "after": 1.5 },
                "files": { "before": 1.25, "after": 1.0 }
            }],
            "removed": [{
                "scope": "one",
                "offence": "folder-loop",
                "folder": "",
                "entries": ["a.rs", "b.rs"],
                "links": [
                    { "from": "a.rs", "to": "b.rs", "kind": "import" },
                    { "from": "b.rs", "to": "a.rs", "kind": "import" }
                ]
            }],
            "added": []
        })
    );
}
