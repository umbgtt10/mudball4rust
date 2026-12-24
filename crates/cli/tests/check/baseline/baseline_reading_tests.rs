// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust::folders::finding::Finding;
use mudball4rust::folders::link::Link;
use mudball4rust::folders::offence::Offence;
use mudball4rust::graph::dependency_kind::DependencyKind;
use mudball4rust::ratchet::baseline::Baseline;
use mudball4rust::ratchet::recorded_figure::RecordedFigure;
use mudball4rust_cli::check::baseline::baseline_reading::BaselineReading;
use mudball4rust_cli::failures::run_failure::RunFailure;

#[test]
fn baseline_of_a_file_gives_its_offences_and_figures() {
    // Arrange
    let reading = BaselineReading::new(Some(String::from(
        r#"{
            "version": 1,
            "findings": [{ "scope": "node", "offence": "parent-import", "folder": "",
                           "from": "parts/a.rs", "to": "hub.rs", "kind": "import" }],
            "figures": [{ "scope": "node", "nccd": 13.5 }]
        }"#,
    )));

    // Act
    let baseline = reading.baseline();

    // Assert
    assert_eq!(
        baseline,
        Ok(Baseline {
            findings: vec![Finding {
                scope: String::from("node"),
                offence: Offence::ParentImport {
                    folder: String::new(),
                    link: Link {
                        from: String::from("parts/a.rs"),
                        to: String::from("hub.rs"),
                        kind: DependencyKind::Import
                    }
                }
            }],
            figures: vec![RecordedFigure {
                scope: String::from("node"),
                nccd: 13.5
            }]
        })
    );
}

#[test]
fn baseline_of_a_file_holding_a_figure_it_cannot_read_fails() {
    // Arrange
    let readings = [
        r#"{ "version": 1, "findings": [], "figures": [{ "nccd": 1.0 }] }"#,
        r#"{ "version": 1, "findings": [], "figures": [{ "scope": "a" }] }"#,
    ]
    .map(|text| BaselineReading::new(Some(String::from(text))));

    // Act
    let failures: Vec<bool> = readings
        .iter()
        .map(|reading| matches!(reading.baseline(), Err(RunFailure::Baseline { .. })))
        .collect();

    // Assert
    assert_eq!(failures, vec![true, true]);
}

#[test]
fn baseline_of_a_file_holding_an_offence_it_cannot_read_fails() {
    // Arrange
    let reading = BaselineReading::new(Some(String::from(
        r#"{ "version": 1, "findings": [{ "scope": "node" }], "figures": [] }"#,
    )));

    // Act
    let failure = reading.baseline();

    // Assert
    assert!(matches!(failure, Err(RunFailure::Baseline { .. })));
}

#[test]
fn baseline_of_a_file_of_another_version_fails_naming_it() {
    // Arrange
    let reading = BaselineReading::new(Some(String::from(
        r#"{ "version": 2, "findings": [], "figures": [] }"#,
    )));

    // Act
    let failure = reading.baseline();

    // Assert
    assert!(matches!(failure, Err(RunFailure::Baseline { reason }) if reason.contains('2')));
}

#[test]
fn baseline_of_no_file_is_empty() {
    // Arrange
    let reading = BaselineReading::new(None);

    // Act
    let baseline = reading.baseline();

    // Assert
    assert_eq!(
        baseline,
        Ok(Baseline {
            findings: Vec::new(),
            figures: Vec::new()
        })
    );
}

#[test]
fn baseline_of_text_that_is_not_json_fails() {
    // Arrange
    let reading = BaselineReading::new(Some(String::from("not json")));

    // Act
    let failure = reading.baseline();

    // Assert
    assert!(matches!(failure, Err(RunFailure::Baseline { .. })));
}
