// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::check::reports::finding_json::FindingJson;
use mudball4rust::folders::finding::Finding;
use mudball4rust::ratchet::figure_change::FigureChange;
use mudball4rust::ratchet::verdict::Verdict;
use serde_json::Value;
use serde_json::json;

// A run's verdict as JSON, each part a list.
pub struct VerdictJson<'a> {
    verdict: &'a Verdict,
}

impl<'a> VerdictJson<'a> {
    pub fn new(verdict: &'a Verdict) -> Self {
        Self { verdict }
    }

    pub fn value(&self) -> Value {
        let findings = |findings: &[Finding]| -> Vec<Value> {
            findings
                .iter()
                .map(|finding| FindingJson.value(finding))
                .collect()
        };
        let changes = |changes: &[FigureChange]| -> Vec<Value> {
            changes
                .iter()
                .map(|change| {
                    json!({ "scope": change.scope, "recorded": change.recorded, "current": change.current })
                })
                .collect()
        };
        json!({
            "new": findings(&self.verdict.new),
            "grown": findings(&self.verdict.grown),
            "stale": findings(&self.verdict.stale),
            "raised": changes(&self.verdict.raised),
            "lowered": changes(&self.verdict.lowered),
            "unrecorded": self.verdict.unrecorded.iter().map(|figure| {
                json!({ "scope": figure.scope, "nccd": figure.nccd })
            }).collect::<Vec<Value>>(),
        })
    }
}
