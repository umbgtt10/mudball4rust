// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::command::arguments::Arguments;
use crate::command::check_run::CheckRun;
use crate::command::failure_text::FailureText;
use crate::command::outcome::Outcome;
use crate::workspace::cargo_metadata::CargoMetadata;
use crate::workspace::disk_settings::DiskSettings;
use crate::workspace::disk_tree::DiskTree;
use crate::workspace::workspace_reader::WorkspaceReader;

const FAILED: u8 = 1;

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
        match Arguments::new(self.arguments.clone()).invocation() {
            Ok(invocation) => CheckRun::new(
                WorkspaceReader::new(
                    Box::new(CargoMetadata::new(self.cargo.clone())),
                    Box::new(DiskTree),
                ),
                Box::new(DiskSettings),
            )
            .check(&invocation),
            Err(failure) => Outcome {
                code: FAILED,
                text: FailureText::new(&failure).text(),
            },
        }
    }
}
