// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust::folders::finding::Finding;
use mudball4rust::folders::link::Link;
use mudball4rust::folders::offence::Offence;
use mudball4rust::graph::dependency_kind::DependencyKind;
use mudball4rust_cli::check::reports::finding_json::FindingJson;
use serde_json::json;

fn link(from: &str, to: &str, kind: DependencyKind) -> Link {
    Link {
        from: String::from(from),
        to: String::from(to),
        kind,
    }
}

#[test]
fn finding_of_a_loop_with_an_entry_or_a_link_it_cannot_read_is_none() {
    // Arrange
    let values = [
        json!({ "scope": "a", "offence": "folder-loop", "folder": "",
                "entries": [3], "links": [] }),
        json!({ "scope": "a", "offence": "folder-loop", "folder": "",
                "entries": ["x.rs"], "links": [{ "from": "x.rs" }] }),
    ];

    // Act
    let findings: Vec<Option<Finding>> = values
        .iter()
        .map(|value| FindingJson.finding(value))
        .collect();

    // Assert
    assert_eq!(findings, vec![None, None]);
}

#[test]
fn finding_of_a_value_missing_any_field_is_none() {
    // Arrange
    let values = [
        json!({ "scope": "node", "offence": "parent-import", "folder": "" }),
        json!({ "scope": "node", "offence": "parent-import", "folder": "",
                "from": "x", "kind": "import" }),
        json!({ "scope": "node", "offence": "parent-import", "folder": "",
                "to": "y", "kind": "import" }),
        json!({ "scope": "node", "offence": "enclosing-crate", "folder": "" }),
        json!({ "scope": "node", "offence": "folder-loop", "folder": "", "links": [] }),
        json!({ "scope": "node", "offence": "folder-loop", "folder": "", "entries": [] }),
        json!({ "scope": "node", "folder": "" }),
        json!({ "offence": "folder-loop", "folder": "", "entries": [], "links": [] }),
    ];

    // Act
    let findings: Vec<Option<Finding>> = values
        .iter()
        .map(|value| FindingJson.finding(value))
        .collect();

    // Assert
    assert_eq!(findings, vec![None; 8]);
}

#[test]
fn finding_of_an_unknown_offence_or_kind_is_none() {
    // Arrange
    let values = [
        json!({ "scope": "a", "offence": "tangle", "folder": "" }),
        json!({ "scope": "a", "offence": "parent-import", "folder": "",
                "from": "x", "to": "y", "kind": "optional" }),
    ];

    // Act
    let findings: Vec<Option<Finding>> = values
        .iter()
        .map(|value| FindingJson.finding(value))
        .collect();

    // Assert
    assert_eq!(findings, vec![None, None]);
}

#[test]
fn value_then_finding_of_each_kind_of_offence_gives_it_back() {
    // Arrange
    let findings = [
        Finding {
            scope: String::from("node"),
            offence: Offence::ParentImport {
                folder: String::from("ibft"),
                link: link("ibft/parts/a.rs", "ibft/hub.rs", DependencyKind::Import),
            },
        },
        Finding {
            scope: String::from("workspace"),
            offence: Offence::EnclosingCrate {
                folder: String::from("tools"),
                link: link("tools/gen", "tools", DependencyKind::Build),
            },
        },
        Finding {
            scope: String::from("workspace"),
            offence: Offence::FolderLoop {
                folder: String::new(),
                entries: vec![String::from("left"), String::from("right")],
                links: vec![
                    link("left/a", "right/b", DependencyKind::Normal),
                    link("right/c", "left/d", DependencyKind::Dev),
                ],
            },
        },
    ];

    // Act
    let round_trip: Vec<Option<Finding>> = findings
        .iter()
        .map(|finding| FindingJson.finding(&FindingJson.value(finding)))
        .collect();

    // Assert
    assert_eq!(
        round_trip,
        findings
            .iter()
            .cloned()
            .map(Some)
            .collect::<Vec<Option<Finding>>>()
    );
}
