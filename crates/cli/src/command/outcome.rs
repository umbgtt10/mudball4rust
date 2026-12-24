// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

// What a run ends with: its exit code -- 0 nothing beyond the baseline, 2
// offences found, 1 could not run -- and its text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome {
    pub code: u8,
    pub text: String,
}
