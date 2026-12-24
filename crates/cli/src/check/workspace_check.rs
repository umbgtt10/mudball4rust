// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::workspace::workspace_read::WorkspaceRead;
use mudball4rust::folders::finding::Finding;
use mudball4rust::folders::folder_rule::FolderRule;
use mudball4rust::folders::scale::Scale;

const WORKSPACE: &str = "workspace";

// The offences of a workspace: section 5's between its crates, scoped to the
// workspace, and section 4's inside each crate, scoped to the crate's name.
pub struct WorkspaceCheck<'a> {
    workspace: &'a WorkspaceRead,
}

impl<'a> WorkspaceCheck<'a> {
    pub fn new(workspace: &'a WorkspaceRead) -> Self {
        Self { workspace }
    }

    pub fn findings(&self) -> Vec<Finding> {
        let crates = FolderRule::new(&self.workspace.crates, Scale::Crates)
            .offences()
            .into_iter()
            .map(|offence| Finding {
                scope: String::from(WORKSPACE),
                offence,
            });
        let files = self
            .workspace
            .names
            .iter()
            .zip(&self.workspace.files)
            .flat_map(|(name, graph)| {
                FolderRule::new(graph, Scale::Files)
                    .offences()
                    .into_iter()
                    .map(move |offence| Finding {
                        scope: name.clone(),
                        offence,
                    })
            });
        let mut findings: Vec<Finding> = files.chain(crates).collect();
        findings.sort();
        findings
    }
}
