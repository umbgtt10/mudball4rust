// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::failures::run_failure::RunFailure;
use std::path::Path;

// Where a workspace's metadata comes from: cargo's JSON for a manifest.
pub trait MetadataSource {
    fn metadata(&self, manifest: &Path) -> Result<String, RunFailure>;
}
