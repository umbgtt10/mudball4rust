// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

// One move the what-if scores, each file named as `<crate>:<path>`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProposedEdit {
    Without {
        from: String,
        to: String,
    },
    Move {
        file: String,
        folder: String,
    },
    Merge {
        kept: String,
        gone: String,
    },
    Split {
        file: String,
        functions: Vec<String>,
    },
}
