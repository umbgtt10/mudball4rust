// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::failures::run_failure::RunFailure;
use std::path::Path;

// Where a crate's source comes from: the Rust files below a folder, by their
// paths below it, and each file's text.
pub trait SourceTree {
    fn files(&self, folder: &Path) -> Result<Vec<String>, RunFailure>;

    fn read(&self, file: &Path) -> Result<String, RunFailure>;
}
