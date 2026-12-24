// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::check::reports::finding_json::FindingJson;
use mudball4rust::ratchet::baseline::Baseline;
use serde_json::Value;
use serde_json::json;
use serde_json::to_string_pretty;

const VERSION: u64 = 1;

// A baseline as the text of mudball4rust-baseline.json.
pub struct BaselineWriting<'a> {
    baseline: &'a Baseline,
}

impl<'a> BaselineWriting<'a> {
    pub fn new(baseline: &'a Baseline) -> Self {
        Self { baseline }
    }

    pub fn text(&self) -> String {
        let value = json!({
            "version": VERSION,
            "findings": self
                .baseline
                .findings
                .iter()
                .map(|finding| FindingJson.value(finding))
                .collect::<Vec<Value>>(),
            "figures": self
                .baseline
                .figures
                .iter()
                .map(|figure| json!({ "scope": figure.scope, "nccd": figure.nccd }))
                .collect::<Vec<Value>>(),
        });
        format!("{}\n", to_string_pretty(&value).unwrap_or_default())
    }
}
