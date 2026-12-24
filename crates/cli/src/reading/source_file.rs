// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::failures::run_failure::RunFailure;
use crate::reading::item_counter::ItemCounter;
use crate::reading::item_counts::ItemCounts;
use crate::reading::use_paths::UsePaths;
use syn::File;
use syn::parse_file;

// One file of a crate, parsed: its imports of its own crate and its counts.
pub struct SourceFile {
    syntax: File,
}

impl SourceFile {
    pub fn parse(path: &str, text: &str) -> Result<Self, RunFailure> {
        parse_file(text)
            .map(|syntax| Self { syntax })
            .map_err(|error| RunFailure::Unparsable {
                path: String::from(path),
                reason: error.to_string(),
            })
    }

    pub fn count(&self) -> ItemCounts {
        ItemCounter::default().counts(&self.syntax)
    }

    pub fn read(&self, module: &[String]) -> Vec<Vec<String>> {
        UsePaths::new(module.to_vec()).paths(&self.syntax)
    }
}
