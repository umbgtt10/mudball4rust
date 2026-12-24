// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::check::reports::finding_json::FindingJson;
use crate::check::what_if::what_if_result::WhatIfResult;
use mudball4rust::folders::finding::Finding;
use serde_json::Value;
use serde_json::json;
use serde_json::to_string_pretty;

// A move's result as JSON: every figure at both weightings, before and after,
// and the offences it removes and adds.
pub struct WhatIfJson<'a> {
    result: &'a WhatIfResult,
}

impl<'a> WhatIfJson<'a> {
    pub fn new(result: &'a WhatIfResult) -> Self {
        Self { result }
    }

    pub fn report(&self) -> String {
        let findings = |findings: &[Finding]| -> Vec<Value> {
            findings
                .iter()
                .map(|finding| FindingJson.value(finding))
                .collect()
        };
        let figures: Vec<Value> = self
            .result
            .figures
            .iter()
            .map(|figure| {
                json!({
                    "scope": figure.scope,
                    "weighted": { "before": figure.before, "after": figure.after },
                    "files": { "before": figure.files_before, "after": figure.files_after },
                })
            })
            .collect();
        let value = json!({
            "figures": figures,
            "removed": findings(&self.result.removed),
            "added": findings(&self.result.added),
        });
        format!("{}\n", to_string_pretty(&value).unwrap_or_default())
    }
}
