// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::check::reports::finding_json::FindingJson;
use crate::failures::run_failure::RunFailure;
use mudball4rust::folders::finding::Finding;
use mudball4rust::ratchet::baseline::Baseline;
use mudball4rust::ratchet::recorded_figure::RecordedFigure;
use serde_json::Value;
use serde_json::from_str;

const VERSION: u64 = 1;

// The baseline from mudball4rust-baseline.json; with no file, an empty one,
// against which every offence is new.
pub struct BaselineReading {
    text: Option<String>,
}

impl BaselineReading {
    pub fn new(text: Option<String>) -> Self {
        Self { text }
    }

    pub fn baseline(&self) -> Result<Baseline, RunFailure> {
        let Some(text) = &self.text else {
            return Ok(Baseline {
                findings: Vec::new(),
                figures: Vec::new(),
            });
        };
        let value: Value = from_str(text).map_err(|error| RunFailure::Baseline {
            reason: error.to_string(),
        })?;
        let version = value["version"].as_u64().unwrap_or_default();
        let findings = value["findings"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .iter()
            .map(|finding| FindingJson.finding(finding))
            .collect::<Option<Vec<Finding>>>();
        let figures = value["figures"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .iter()
            .map(|figure| {
                Some(RecordedFigure {
                    scope: String::from(figure["scope"].as_str()?),
                    nccd: figure["nccd"].as_f64()?,
                })
            })
            .collect::<Option<Vec<RecordedFigure>>>();
        match (version, findings, figures) {
            (VERSION, Some(findings), Some(figures)) => Ok(Baseline { findings, figures }),
            (VERSION, _, _) => Err(RunFailure::Baseline {
                reason: String::from("it holds an entry this release cannot read"),
            }),
            (other, _, _) => Err(RunFailure::Baseline {
                reason: format!("version {other}, this release reads version {VERSION}"),
            }),
        }
    }
}
