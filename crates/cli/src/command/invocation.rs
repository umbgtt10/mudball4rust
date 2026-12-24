// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use std::path::PathBuf;

// What a run was asked to do: the manifest of the workspace to check, whether
// to report as JSON, and whether to record the baseline instead of judging.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Invocation {
    pub manifest: PathBuf,
    pub json: bool,
    pub write_baseline: bool,
}
