// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::failures::run_failure::RunFailure;

// Why a run could not judge the workspace, as one line.
pub struct FailureText<'a> {
    failure: &'a RunFailure,
}

impl<'a> FailureText<'a> {
    pub fn new(failure: &'a RunFailure) -> Self {
        Self { failure }
    }

    pub fn text(&self) -> String {
        let reason = match self.failure {
            RunFailure::Arguments { reason } => reason.clone(),
            RunFailure::Metadata { reason } => format!("cargo metadata failed: {reason}"),
            RunFailure::Unreadable { path, reason } => format!("{path}: {reason}"),
            RunFailure::Unparsable { path, reason } => format!("{path} does not parse: {reason}"),
            RunFailure::Unwritable { path, reason } => {
                format!("{path} cannot be written: {reason}")
            }
            RunFailure::Config { reason } => format!("mudball4rust.toml: {reason}"),
            RunFailure::Baseline { reason } => format!("mudball4rust-baseline.json: {reason}"),
            RunFailure::Edit { reason } => format!("what-if: {reason}"),
        };
        format!("mudball4rust: {reason}\n")
    }
}
