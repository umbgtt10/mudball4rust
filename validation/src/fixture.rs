// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::fixture_failure::FixtureFailure;
use serde_json::Value;
use serde_json::from_slice;
use std::path::PathBuf;
use std::process::Command;
use std::process::Output;

// The fixture workspace beside the repository's, and the built subcommand run
// over it, each through the cargo that runs the validation.
pub struct Fixture {
    cargo: String,
    repository: PathBuf,
}

impl Fixture {
    pub fn new(cargo: String, repository: PathBuf) -> Self {
        Self { cargo, repository }
    }

    pub fn metadata(&self) -> Result<Value, FixtureFailure> {
        let output = Command::new(&self.cargo)
            .args([
                "metadata",
                "--format-version",
                "1",
                "--no-deps",
                "--offline",
            ])
            .arg("--manifest-path")
            .arg(self.manifest())
            .output()
            .map_err(|error| FixtureFailure::Launch {
                reason: error.to_string(),
            })?;
        if !output.status.success() {
            return Err(FixtureFailure::Refused {
                stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
            });
        }
        from_slice(&output.stdout).map_err(|error| FixtureFailure::Unreadable {
            reason: error.to_string(),
        })
    }

    pub fn run(&self, arguments: &[&str]) -> Result<Output, FixtureFailure> {
        Command::new(&self.cargo)
            .args([
                "run",
                "--quiet",
                "--offline",
                "--package",
                "cargo-mudball4rust",
            ])
            .arg("--manifest-path")
            .arg(self.repository.join("Cargo.toml"))
            .env(
                "CARGO_TARGET_DIR",
                self.repository.join("target").join("validation"),
            )
            .args(["--", "mudball4rust", "--manifest-path"])
            .arg(self.manifest())
            .args(arguments)
            .output()
            .map_err(|error| FixtureFailure::Launch {
                reason: error.to_string(),
            })
    }

    fn manifest(&self) -> PathBuf {
        self.repository.join("fixture").join("Cargo.toml")
    }
}
