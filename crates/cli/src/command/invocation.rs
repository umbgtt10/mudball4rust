// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::check::what_if::proposed_edit::ProposedEdit;
use std::path::PathBuf;

// What a run was asked to do: the manifest of the workspace to check, whether
// to report as JSON, whether to record the baseline instead of judging, and
// the moves a what-if scores.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Invocation {
    pub manifest: PathBuf,
    pub json: bool,
    pub write_baseline: bool,
    pub edits: Vec<ProposedEdit>,
}
