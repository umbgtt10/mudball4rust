// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::folders::finding::Finding;
use crate::folders::offence::Offence;
use crate::ratchet::baseline::Baseline;
use crate::ratchet::figure_change::FigureChange;
use crate::ratchet::recorded_figure::RecordedFigure;
use crate::ratchet::verdict::Verdict;
use alloc::vec::Vec;

const TOLERANCE: f64 = 1e-9;

// A run's findings and figures against the baseline. A loop is held while a
// recorded loop of its scope and folder holds all its entries, and has grown
// when one holds only some; any other offence is held only as recorded. A
// recorded offence that holds nothing found now is stale.
pub struct Comparison<'a> {
    baseline: &'a Baseline,
    findings: &'a [Finding],
    figures: &'a [RecordedFigure],
}

impl<'a> Comparison<'a> {
    pub fn new(
        baseline: &'a Baseline,
        findings: &'a [Finding],
        figures: &'a [RecordedFigure],
    ) -> Self {
        Self {
            baseline,
            findings,
            figures,
        }
    }

    pub fn verdict(&self) -> Verdict {
        let recorded = &self.baseline.findings;
        let unheld = self
            .findings
            .iter()
            .filter(|found| !recorded.iter().any(|kept| Self::holds(kept, found)));
        let (grown, new): (Vec<Finding>, Vec<Finding>) = unheld
            .cloned()
            .partition(|found| recorded.iter().any(|kept| Self::shares(kept, found)));
        let changes = self.figures.iter().filter_map(|current| {
            self.baseline
                .figures
                .iter()
                .find(|kept| kept.scope == current.scope)
                .map(|kept| FigureChange {
                    scope: current.scope.clone(),
                    recorded: kept.nccd,
                    current: current.nccd,
                })
        });
        let (raised, lowered): (Vec<FigureChange>, Vec<FigureChange>) = changes
            .filter(|change| (change.current - change.recorded).abs() > TOLERANCE)
            .partition(|change| change.current > change.recorded);
        Verdict {
            new,
            grown,
            stale: recorded
                .iter()
                .filter(|kept| !self.findings.iter().any(|found| Self::holds(kept, found)))
                .cloned()
                .collect(),
            raised,
            lowered,
            unrecorded: self
                .figures
                .iter()
                .filter(|current| {
                    !self
                        .baseline
                        .figures
                        .iter()
                        .any(|kept| kept.scope == current.scope)
                })
                .cloned()
                .collect(),
        }
    }

    fn held_entries(kept: &Finding, found: &Finding) -> Option<Vec<bool>> {
        match (&kept.offence, &found.offence) {
            (
                Offence::FolderLoop {
                    folder: kept_folder,
                    entries: kept_entries,
                    ..
                },
                Offence::FolderLoop {
                    folder, entries, ..
                },
            ) if kept.scope == found.scope && kept_folder == folder => Some(
                entries
                    .iter()
                    .map(|entry| kept_entries.contains(entry))
                    .collect(),
            ),
            _ => None,
        }
    }

    fn holds(kept: &Finding, found: &Finding) -> bool {
        Self::held_entries(kept, found)
            .map(|held| held.iter().all(|entry| *entry))
            .unwrap_or(kept == found)
    }

    fn shares(kept: &Finding, found: &Finding) -> bool {
        Self::held_entries(kept, found).is_some_and(|held| held.contains(&true))
    }
}
