// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::check::what_if::crate_edit::CrateEdit;
use crate::check::what_if::file_names::FileNames;
use crate::check::what_if::proposed_edit::ProposedEdit;
use crate::check::what_if::split_plan::SplitPlan;
use crate::failures::run_failure::RunFailure;
use crate::workspace::workspace_read::WorkspaceRead;
use crate::workspace::workspace_reader::WorkspaceReader;
use mudball4rust::graph::graph_edit::GraphEdit;

const ROOT: &str = ".";
const SEPARATOR: char = '/';

// Each proposed move as the edits of the graph of the crate its files belong
// to, reading a file to split it.
pub struct EditResolution<'a> {
    workspace: &'a WorkspaceRead,
    reader: &'a WorkspaceReader,
}

impl<'a> EditResolution<'a> {
    pub fn new(workspace: &'a WorkspaceRead, reader: &'a WorkspaceReader) -> Self {
        Self { workspace, reader }
    }

    pub fn resolved(&self, edit: &ProposedEdit) -> Result<CrateEdit, RunFailure> {
        let names = FileNames::new(self.workspace);
        match edit {
            ProposedEdit::Without { from, to } => {
                self.paired(from, to, |from, to| GraphEdit::Without { from, to })
            }
            ProposedEdit::Move { file, folder } => {
                let name = names.resolved(file)?;
                let path = Self::moved(&name.node, folder);
                Ok(CrateEdit {
                    member: name.member,
                    edits: vec![GraphEdit::Move {
                        node: name.node,
                        path,
                    }],
                })
            }
            ProposedEdit::Merge { kept, gone } => {
                self.paired(kept, gone, |kept, gone| GraphEdit::Merge { kept, gone })
            }
            ProposedEdit::Split { file, functions } => {
                let name = names.resolved(file)?;
                let uses = self.reader.uses(self.workspace, name.member, &name.node)?;
                SplitPlan::new(
                    &self.workspace.files[name.member],
                    &name.node,
                    &uses,
                    functions,
                )
                .edits()
                .map(|edits| CrateEdit {
                    member: name.member,
                    edits,
                })
            }
        }
    }

    fn moved(node: &str, folder: &str) -> String {
        let file = node.rsplit(SEPARATOR).next().unwrap_or(node);
        match folder.trim_end_matches(SEPARATOR) {
            "" | ROOT => String::from(file),
            below => format!("{below}{SEPARATOR}{file}"),
        }
    }

    fn paired(
        &self,
        first: &str,
        second: &str,
        edit: fn(String, String) -> GraphEdit,
    ) -> Result<CrateEdit, RunFailure> {
        let names = FileNames::new(self.workspace);
        let one = names.resolved(first)?;
        let other = names.resolved(second)?;
        match one.member == other.member {
            true => Ok(CrateEdit {
                member: one.member,
                edits: vec![edit(one.node, other.node)],
            }),
            false => Err(RunFailure::Edit {
                reason: format!("{first} and {second} are files of two crates"),
            }),
        }
    }
}
