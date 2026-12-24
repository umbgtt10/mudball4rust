// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

// Why a run could not judge the workspace: exit code 1.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunFailure {
    Arguments { reason: String },
    Metadata { reason: String },
    Unreadable { path: String, reason: String },
    Unparsable { path: String, reason: String },
    Unwritable { path: String, reason: String },
    Config { reason: String },
    Baseline { reason: String },
    Edit { reason: String },
}
