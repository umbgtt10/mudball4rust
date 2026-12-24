// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust::folders::finding::Finding;
use mudball4rust::folders::link::Link;
use mudball4rust::folders::offence::Offence;
use mudball4rust::graph::dependency_kind::DependencyKind;
use mudball4rust::ratchet::baseline::Baseline;
use mudball4rust::ratchet::comparison::Comparison;
use mudball4rust::ratchet::figure_change::FigureChange;
use mudball4rust::ratchet::recorded_figure::RecordedFigure;

fn figure(scope: &str, nccd: f64) -> RecordedFigure {
    RecordedFigure {
        scope: String::from(scope),
        nccd,
    }
}

fn folder_loop(scope: &str, entries: &[&str]) -> Finding {
    Finding {
        scope: String::from(scope),
        offence: Offence::FolderLoop {
            folder: String::from("parts"),
            entries: entries.iter().map(|entry| String::from(*entry)).collect(),
            links: Vec::new(),
        },
    }
}

fn parent_import(scope: &str, from: &str) -> Finding {
    Finding {
        scope: String::from(scope),
        offence: Offence::ParentImport {
            folder: String::new(),
            link: Link {
                from: String::from(from),
                to: String::from("shared.rs"),
                kind: DependencyKind::Import,
            },
        },
    }
}

#[test]
fn verdict_of_a_figure_above_its_record_names_it_raised() {
    // Arrange
    let baseline = Baseline {
        findings: Vec::new(),
        figures: vec![figure("node", 1.5)],
    };
    let figures = [figure("node", 1.75)];

    // Act
    let verdict = Comparison::new(&baseline, &[], &figures).verdict();

    // Assert
    assert_eq!(
        verdict.raised,
        vec![FigureChange {
            scope: String::from("node"),
            recorded: 1.5,
            current: 1.75
        }]
    );
    assert!(verdict.lowered.is_empty());
}

#[test]
fn verdict_of_a_figure_below_its_record_names_it_lowered() {
    // Arrange
    let baseline = Baseline {
        findings: Vec::new(),
        figures: vec![figure("node", 1.5)],
    };
    let figures = [figure("node", 1.25)];

    // Act
    let verdict = Comparison::new(&baseline, &[], &figures).verdict();

    // Assert
    assert_eq!(verdict.lowered.len(), 1);
    assert!(verdict.raised.is_empty());
}

#[test]
fn verdict_of_a_figure_with_no_record_names_it_unrecorded() {
    // Arrange
    let baseline = Baseline {
        findings: Vec::new(),
        figures: Vec::new(),
    };
    let figures = [figure("node", 1.0)];

    // Act
    let verdict = Comparison::new(&baseline, &[], &figures).verdict();

    // Assert
    assert_eq!(verdict.unrecorded, vec![figure("node", 1.0)]);
}

#[test]
fn verdict_of_a_finding_the_baseline_does_not_hold_names_it_new() {
    // Arrange
    let baseline = Baseline {
        findings: vec![parent_import("node", "parts/a.rs")],
        figures: Vec::new(),
    };
    let findings = [
        parent_import("node", "parts/a.rs"),
        parent_import("node", "parts/b.rs"),
        folder_loop("node", &["x", "y"]),
    ];

    // Act
    let verdict = Comparison::new(&baseline, &findings, &[]).verdict();

    // Assert
    assert_eq!(
        verdict.new,
        vec![
            parent_import("node", "parts/b.rs"),
            folder_loop("node", &["x", "y"])
        ]
    );
    assert!(verdict.grown.is_empty());
}

#[test]
fn verdict_of_a_loop_grown_beyond_its_recorded_entries_names_it_grown() {
    // Arrange
    let baseline = Baseline {
        findings: vec![folder_loop("node", &["x", "y"])],
        figures: Vec::new(),
    };
    let findings = [folder_loop("node", &["x", "y", "z"])];

    // Act
    let verdict = Comparison::new(&baseline, &findings, &[]).verdict();

    // Assert
    assert_eq!(verdict.grown, vec![folder_loop("node", &["x", "y", "z"])]);
    assert!(verdict.new.is_empty());
}

#[test]
fn verdict_of_a_loop_in_another_crate_is_new_however_alike() {
    // Arrange
    let baseline = Baseline {
        findings: vec![folder_loop("node", &["x", "y"])],
        figures: Vec::new(),
    };
    let findings = [folder_loop("types", &["x", "y"])];

    // Act
    let verdict = Comparison::new(&baseline, &findings, &[]).verdict();

    // Assert
    assert_eq!(verdict.new.len(), 1);
}

#[test]
fn verdict_of_a_loop_shrunk_within_its_recorded_entries_holds_it() {
    // Arrange
    let baseline = Baseline {
        findings: vec![folder_loop("node", &["x", "y", "z"])],
        figures: Vec::new(),
    };
    let findings = [folder_loop("node", &["x", "z"])];

    // Act
    let verdict = Comparison::new(&baseline, &findings, &[]).verdict();

    // Assert
    assert!(verdict.new.is_empty());
    assert!(verdict.grown.is_empty());
    assert!(verdict.stale.is_empty());
}

#[test]
fn verdict_of_a_recorded_finding_gone_names_it_stale() {
    // Arrange
    let baseline = Baseline {
        findings: vec![
            parent_import("node", "parts/a.rs"),
            folder_loop("node", &["x", "y"]),
        ],
        figures: vec![figure("node", 1.0)],
    };
    let figures = [figure("node", 1.0)];

    // Act
    let verdict = Comparison::new(&baseline, &[], &figures).verdict();

    // Assert
    assert_eq!(
        verdict.stale,
        vec![
            parent_import("node", "parts/a.rs"),
            folder_loop("node", &["x", "y"])
        ]
    );
    assert!(verdict.raised.is_empty() && verdict.lowered.is_empty());
}
