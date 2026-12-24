// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::check::findings_text::FindingsText;
use crate::check::workspace_check::WorkspaceCheck;
use crate::command::arguments::Arguments;
use crate::command::failure_text::FailureText;
use crate::command::outcome::Outcome;
use crate::failures::run_failure::RunFailure;
use crate::workspace::cargo_metadata::CargoMetadata;
use crate::workspace::disk_tree::DiskTree;
use crate::workspace::workspace_reader::WorkspaceReader;
use mudball4rust::folders::finding::Finding;

const FAILED: u8 = 1;
const OFFENCES: u8 = 2;
const PASSED: u8 = 0;

// One run of the subcommand over the command line it was given, reading the
// workspace with the cargo it was started by.
pub struct Cli {
    arguments: Vec<String>,
    cargo: String,
}

impl Cli {
    pub fn new(arguments: Vec<String>, cargo: String) -> Self {
        Self { arguments, cargo }
    }

    pub fn run(&self) -> Outcome {
        match self.findings() {
            Ok(findings) => Outcome {
                code: match findings.is_empty() {
                    true => PASSED,
                    false => OFFENCES,
                },
                text: FindingsText::new(&findings).text(),
            },
            Err(failure) => Outcome {
                code: FAILED,
                text: FailureText::new(&failure).text(),
            },
        }
    }

    fn findings(&self) -> Result<Vec<Finding>, RunFailure> {
        let invocation = Arguments::new(self.arguments.clone()).invocation()?;
        let reader = WorkspaceReader::new(
            Box::new(CargoMetadata::new(self.cargo.clone())),
            Box::new(DiskTree),
            Vec::new(),
        );
        let workspace = reader.read(&invocation.manifest)?;
        Ok(WorkspaceCheck::new(&workspace).findings())
    }
}
