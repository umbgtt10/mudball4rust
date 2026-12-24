// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::check::baseline::baseline_reading::BaselineReading;
use crate::check::baseline::baseline_writing::BaselineWriting;
use crate::check::measures::workspace_check::WorkspaceCheck;
use crate::check::measures::workspace_measure::WorkspaceMeasure;
use crate::check::reports::json_report::JsonReport;
use crate::check::reports::text_report::TextReport;
use crate::command::failure_text::FailureText;
use crate::command::invocation::Invocation;
use crate::command::outcome::Outcome;
use crate::command::what_if_run::WhatIfRun;
use crate::failures::run_failure::RunFailure;
use crate::workspace::exclusions::Exclusions;
use crate::workspace::settings_store::SettingsStore;
use crate::workspace::workspace_reader::WorkspaceReader;
use mudball4rust::ratchet::baseline::Baseline;
use mudball4rust::ratchet::comparison::Comparison;
use std::path::Path;

const BASELINE: &str = "mudball4rust-baseline.json";
const CONFIG: &str = "mudball4rust.toml";
const FAILED: u8 = 1;
const OFFENCES: u8 = 2;
const PASSED: u8 = 0;

// One check of a workspace: its configuration and baseline beside its
// manifest, its offences and figures against the baseline, or the baseline
// recorded from them.
pub struct CheckRun {
    reader: WorkspaceReader,
    settings: Box<dyn SettingsStore>,
}

impl CheckRun {
    pub fn new(reader: WorkspaceReader, settings: Box<dyn SettingsStore>) -> Self {
        Self { reader, settings }
    }

    pub fn check(&self, invocation: &Invocation) -> Outcome {
        self.judged(invocation).unwrap_or_else(|failure| Outcome {
            code: FAILED,
            text: FailureText::new(&failure).text(),
        })
    }

    fn judged(&self, invocation: &Invocation) -> Result<Outcome, RunFailure> {
        let folder = invocation.manifest.parent().unwrap_or(Path::new(""));
        let excluded = Exclusions::new(self.settings.text(&folder.join(CONFIG))?).patterns()?;
        let workspace = self.reader.read(&invocation.manifest, &excluded)?;
        if !invocation.edits.is_empty() {
            return WhatIfRun::new(&workspace, &self.reader).outcome(invocation);
        }
        let findings = WorkspaceCheck::new(&workspace).findings();
        let figures = WorkspaceMeasure::new(&workspace).figures();
        if invocation.write_baseline {
            let text = format!(
                "mudball4rust: baseline written, {} offences and {} figures\n",
                findings.len(),
                figures.len()
            );
            let baseline = Baseline { findings, figures };
            self.settings.write(
                &folder.join(BASELINE),
                &BaselineWriting::new(&baseline).text(),
            )?;
            return Ok(Outcome { code: PASSED, text });
        }
        let baseline =
            BaselineReading::new(self.settings.text(&folder.join(BASELINE))?).baseline()?;
        let verdict = Comparison::new(&baseline, &findings, &figures).verdict();
        let failing = verdict.new.len() + verdict.grown.len() + verdict.raised.len();
        Ok(Outcome {
            code: match failing {
                0 => PASSED,
                _ => OFFENCES,
            },
            text: match invocation.json {
                true => JsonReport::new(&workspace, &findings, &verdict).report(),
                false => {
                    let held = findings.len() - verdict.new.len() - verdict.grown.len();
                    TextReport::new(&verdict, held).text()
                }
            },
        })
    }
}
