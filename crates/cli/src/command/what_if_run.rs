// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::check::what_if::crate_edit::CrateEdit;
use crate::check::what_if::edit_resolution::EditResolution;
use crate::check::what_if::move_score::MoveScore;
use crate::check::what_if::what_if_json::WhatIfJson;
use crate::check::what_if::what_if_text::WhatIfText;
use crate::command::invocation::Invocation;
use crate::command::outcome::Outcome;
use crate::failures::run_failure::RunFailure;
use crate::workspace::workspace_read::WorkspaceRead;
use crate::workspace::workspace_reader::WorkspaceReader;

const PASSED: u8 = 0;
const TOLERANCE: f64 = 1e-9;
const WORSE: u8 = 2;

// The moves of a what-if scored over the workspace read, touching no file:
// exit 2 when they add an offence or raise a figure.
pub struct WhatIfRun<'a> {
    workspace: &'a WorkspaceRead,
    reader: &'a WorkspaceReader,
}

impl<'a> WhatIfRun<'a> {
    pub fn new(workspace: &'a WorkspaceRead, reader: &'a WorkspaceReader) -> Self {
        Self { workspace, reader }
    }

    pub fn outcome(&self, invocation: &Invocation) -> Result<Outcome, RunFailure> {
        let resolution = EditResolution::new(self.workspace, self.reader);
        let edits = invocation
            .edits
            .iter()
            .map(|edit| resolution.resolved(edit))
            .collect::<Result<Vec<CrateEdit>, RunFailure>>()?;
        let result = MoveScore::new(self.workspace).result(&edits)?;
        let worse = !result.added.is_empty()
            || result
                .figures
                .iter()
                .any(|figure| figure.after - figure.before > TOLERANCE);
        Ok(Outcome {
            code: match worse {
                true => WORSE,
                false => PASSED,
            },
            text: match invocation.json {
                true => WhatIfJson::new(&result).report(),
                false => WhatIfText::new(&result).text(),
            },
        })
    }
}
