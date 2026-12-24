// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::check::measures::workspace_check::WorkspaceCheck;
use crate::check::measures::workspace_measure::WorkspaceMeasure;
use crate::check::what_if::crate_edit::CrateEdit;
use crate::check::what_if::figure_move::FigureMove;
use crate::check::what_if::what_if_result::WhatIfResult;
use crate::failures::run_failure::RunFailure;
use crate::workspace::workspace_read::WorkspaceRead;
use mudball4rust::figures::graph_figures::GraphFigures;
use mudball4rust::graph::dependency_graph::DependencyGraph;
use mudball4rust::graph::edit_failure::EditFailure;
use mudball4rust::graph::graph_editor::GraphEditor;

// A move scored over the workspace's graphs edited in memory: every figure
// before and after it, and the offences it removes and adds.
pub struct MoveScore<'a> {
    workspace: &'a WorkspaceRead,
}

impl<'a> MoveScore<'a> {
    pub fn new(workspace: &'a WorkspaceRead) -> Self {
        Self { workspace }
    }

    pub fn result(&self, edits: &[CrateEdit]) -> Result<WhatIfResult, RunFailure> {
        let after = edits
            .iter()
            .try_fold(self.workspace.clone(), Self::applied)?;
        let before_findings = WorkspaceCheck::new(self.workspace).findings();
        let after_findings = WorkspaceCheck::new(&after).findings();
        Ok(WhatIfResult {
            figures: Self::figures(self.workspace, &after),
            removed: before_findings
                .iter()
                .filter(|finding| !after_findings.contains(finding))
                .cloned()
                .collect(),
            added: after_findings
                .iter()
                .filter(|finding| !before_findings.contains(finding))
                .cloned()
                .collect(),
        })
    }

    fn applied(workspace: WorkspaceRead, edit: &CrateEdit) -> Result<WorkspaceRead, RunFailure> {
        let graph = GraphEditor::new(&workspace.files[edit.member])
            .applied(&edit.edits)
            .map_err(Self::refused)?;
        let mut files = workspace.files;
        files[edit.member] = graph;
        let weights = files
            .iter()
            .map(|files| files.weights.iter().sum())
            .collect();
        Ok(WorkspaceRead {
            crates: DependencyGraph {
                weights,
                ..workspace.crates
            },
            files,
            ..workspace
        })
    }

    fn figures(before: &WorkspaceRead, after: &WorkspaceRead) -> Vec<FigureMove> {
        let plain = |read: &WorkspaceRead| -> Vec<f64> {
            read.files
                .iter()
                .chain([&read.crates])
                .map(|graph| GraphFigures::new(graph).nccd())
                .collect()
        };
        let (files_before, files_after) = (plain(before), plain(after));
        WorkspaceMeasure::new(before)
            .figures()
            .into_iter()
            .zip(WorkspaceMeasure::new(after).figures())
            .enumerate()
            .map(|(index, (was, now))| FigureMove {
                scope: was.scope,
                before: was.nccd,
                after: now.nccd,
                files_before: files_before[index],
                files_after: files_after[index],
            })
            .collect()
    }

    fn refused(failure: EditFailure) -> RunFailure {
        let reason = match failure {
            EditFailure::UnknownNode { node } => format!("{node} is no file of its crate"),
            EditFailure::UnknownDependency { from, to } => format!("{from} does not import {to}"),
            EditFailure::NodeExists { node } => format!("{node} is already a file of its crate"),
        };
        RunFailure::Edit { reason }
    }
}
