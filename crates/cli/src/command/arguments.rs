// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::command::invocation::Invocation;
use crate::failures::run_failure::RunFailure;
use std::path::PathBuf;

const CHECK: &str = "check";
const DEFAULT_MANIFEST: &str = "Cargo.toml";
const MANIFEST_PATH: &str = "--manifest-path";
const SUBCOMMAND: &str = "mudball4rust";

// The command line, as cargo hands it to a subcommand: its own name first,
// then the words given.
pub struct Arguments {
    words: Vec<String>,
}

impl Arguments {
    pub fn new(words: Vec<String>) -> Self {
        Self { words }
    }

    pub fn invocation(&self) -> Result<Invocation, RunFailure> {
        let mut manifest = PathBuf::from(DEFAULT_MANIFEST);
        let mut words = self.words.iter();
        while let Some(word) = words.next() {
            match word.as_str() {
                SUBCOMMAND | CHECK => {}
                MANIFEST_PATH => {
                    let path = words.next().ok_or_else(|| RunFailure::Arguments {
                        reason: format!("{MANIFEST_PATH} needs the path of a manifest"),
                    })?;
                    manifest = PathBuf::from(path);
                }
                other => {
                    return Err(RunFailure::Arguments {
                        reason: format!("unknown argument {other}"),
                    });
                }
            }
        }
        Ok(Invocation { manifest })
    }
}
