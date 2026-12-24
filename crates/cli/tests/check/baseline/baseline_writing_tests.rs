// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust::folders::finding::Finding;
use mudball4rust::folders::offence::Offence;
use mudball4rust::ratchet::baseline::Baseline;
use mudball4rust::ratchet::recorded_figure::RecordedFigure;
use mudball4rust_cli::check::baseline::baseline_reading::BaselineReading;
use mudball4rust_cli::check::baseline::baseline_writing::BaselineWriting;

#[test]
fn text_of_a_baseline_reads_back_as_the_same_baseline() {
    // Arrange
    let baseline = Baseline {
        findings: vec![Finding {
            scope: String::from("node"),
            offence: Offence::FolderLoop {
                folder: String::from("ibft"),
                entries: vec![String::from("hub.rs"), String::from("parts")],
                links: Vec::new(),
            },
        }],
        figures: vec![RecordedFigure {
            scope: String::from("workspace"),
            nccd: 2.123456789,
        }],
    };

    // Act
    let text = BaselineWriting::new(&baseline).text();

    // Assert
    assert!(text.ends_with('\n'));
    assert_eq!(BaselineReading::new(Some(text)).baseline(), Ok(baseline));
}
