// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::workspace::workspace_read::WorkspaceRead;
use mudball4rust::figures::graph_figures::GraphFigures;
use mudball4rust::ratchet::recorded_figure::RecordedFigure;

const WORKSPACE: &str = "workspace";

// The gated figures of a workspace: each crate's NCCD over its files weighted
// by functions, then the workspace's over its crates (M10).
pub struct WorkspaceMeasure<'a> {
    workspace: &'a WorkspaceRead,
}

impl<'a> WorkspaceMeasure<'a> {
    pub fn new(workspace: &'a WorkspaceRead) -> Self {
        Self { workspace }
    }

    pub fn figures(&self) -> Vec<RecordedFigure> {
        self.workspace
            .names
            .iter()
            .zip(&self.workspace.files)
            .map(|(name, files)| RecordedFigure {
                scope: name.clone(),
                nccd: GraphFigures::new(files).weighted_nccd(),
            })
            .chain([RecordedFigure {
                scope: String::from(WORKSPACE),
                nccd: GraphFigures::new(&self.workspace.crates).weighted_nccd(),
            }])
            .collect()
    }
}
