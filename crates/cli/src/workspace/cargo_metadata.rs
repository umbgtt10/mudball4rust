// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::failures::run_failure::RunFailure;
use crate::workspace::metadata_source::MetadataSource;
use std::path::Path;
use std::process::Command;

const ARGUMENTS: [&str; 6] = [
    "metadata",
    "--format-version",
    "1",
    "--no-deps",
    "--offline",
    "--manifest-path",
];

// The workspace's members from `cargo metadata`, which reads the manifests
// and writes nothing.
pub struct CargoMetadata {
    cargo: String,
}

impl CargoMetadata {
    pub fn new(cargo: String) -> Self {
        Self { cargo }
    }
}

impl MetadataSource for CargoMetadata {
    fn metadata(&self, manifest: &Path) -> Result<String, RunFailure> {
        let output = Command::new(&self.cargo)
            .args(ARGUMENTS)
            .arg(manifest)
            .output()
            .map_err(|error| RunFailure::Metadata {
                reason: error.to_string(),
            })?;
        match output.status.success() {
            true => Ok(String::from_utf8_lossy(&output.stdout).into_owned()),
            false => Err(RunFailure::Metadata {
                reason: String::from_utf8_lossy(&output.stderr).trim().to_string(),
            }),
        }
    }
}
