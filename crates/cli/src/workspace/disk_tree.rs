// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::failures::run_failure::RunFailure;
use crate::workspace::shown_path::ShownPath;
use crate::workspace::source_tree::SourceTree;
use std::fs::read_dir;
use std::fs::read_to_string;
use std::path::Path;

const EXTENSION: &str = "rs";

// A crate's source on disk, walked without following anything but folders.
pub struct DiskTree;

impl SourceTree for DiskTree {
    fn files(&self, folder: &Path) -> Result<Vec<String>, RunFailure> {
        let mut pending = vec![folder.to_path_buf()];
        let mut files = Vec::new();
        while let Some(current) = pending.pop() {
            let entries = read_dir(&current).map_err(|error| RunFailure::Unreadable {
                path: ShownPath::new(&current).text(),
                reason: error.to_string(),
            })?;
            for path in entries.flatten().map(|entry| entry.path()) {
                if path.is_dir() {
                    pending.push(path);
                } else if path
                    .extension()
                    .is_some_and(|extension| extension == EXTENSION)
                {
                    let relative = path.strip_prefix(folder).unwrap_or(&path);
                    let segments: Vec<String> = relative
                        .components()
                        .map(|component| component.as_os_str().to_string_lossy().into_owned())
                        .collect();
                    files.push(segments.join("/"));
                }
            }
        }
        files.sort();
        Ok(files)
    }

    fn read(&self, file: &Path) -> Result<String, RunFailure> {
        read_to_string(file).map_err(|error| RunFailure::Unreadable {
            path: ShownPath::new(file).text(),
            reason: error.to_string(),
        })
    }
}
