// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::check::what_if::file_name::FileName;
use crate::failures::run_failure::RunFailure;
use crate::workspace::workspace_read::WorkspaceRead;

const SEPARATOR: char = ':';

// Each file a move names, as `<crate>:<path>`, found in its crate's graph.
pub struct FileNames<'a> {
    workspace: &'a WorkspaceRead,
}

impl<'a> FileNames<'a> {
    pub fn new(workspace: &'a WorkspaceRead) -> Self {
        Self { workspace }
    }

    pub fn resolved(&self, name: &str) -> Result<FileName, RunFailure> {
        let (named, path) = name.split_once(SEPARATOR).ok_or_else(|| RunFailure::Edit {
            reason: format!("{name} names no file: write it as <crate>:<path>"),
        })?;
        let member = self
            .workspace
            .names
            .iter()
            .position(|crate_name| crate_name == named)
            .ok_or_else(|| RunFailure::Edit {
                reason: format!("{named} is no crate of the workspace"),
            })?;
        match self.workspace.files[member]
            .nodes
            .iter()
            .any(|node| node == path)
        {
            true => Ok(FileName {
                member,
                node: String::from(path),
            }),
            false => Err(RunFailure::Edit {
                reason: format!("{named} has no file {path}"),
            }),
        }
    }
}
