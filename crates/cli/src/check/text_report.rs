// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::check::findings_text::FindingsText;
use mudball4rust::ratchet::figure_change::FigureChange;
use mudball4rust::ratchet::verdict::Verdict;

// A run's verdict as text: what fails it -- new offences, grown loops, risen
// figures -- then what is only reported -- stale offences, fallen figures --
// then how many of each, with the offences the baseline holds.
pub struct TextReport<'a> {
    verdict: &'a Verdict,
    held: usize,
}

impl<'a> TextReport<'a> {
    pub fn new(verdict: &'a Verdict, held: usize) -> Self {
        Self { verdict, held }
    }

    pub fn text(&self) -> String {
        let verdict = self.verdict;
        let changes = |prefix: &str, changes: &[FigureChange]| -> String {
            changes
                .iter()
                .map(|change| {
                    format!(
                        "{prefix}{}: weighted NCCD {:.4} -> {:.4}\n",
                        change.scope, change.recorded, change.current
                    )
                })
                .collect()
        };
        let counted = verdict.new.len() + verdict.grown.len() + verdict.stale.len() + self.held;
        let total = match counted + verdict.raised.len() {
            0 => String::from("no offence"),
            _ => format!(
                "{} new, {} grown, {} risen; {} held, {} stale, {} fallen",
                verdict.new.len(),
                verdict.grown.len(),
                verdict.raised.len(),
                self.held,
                verdict.stale.len(),
                verdict.lowered.len()
            ),
        };
        [
            FindingsText::new("", &verdict.new).text(),
            FindingsText::new("grown: ", &verdict.grown).text(),
            changes("risen: ", &verdict.raised),
            FindingsText::new("stale: ", &verdict.stale).text(),
            changes("fallen: ", &verdict.lowered),
            format!("mudball4rust: {total}\n"),
        ]
        .concat()
    }
}
