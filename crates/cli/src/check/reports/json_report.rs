// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::check::reports::finding_json::FindingJson;
use crate::check::reports::folder_json::FolderJson;
use crate::check::reports::graph_json::GraphJson;
use crate::check::reports::verdict_json::VerdictJson;
use crate::workspace::workspace_read::WorkspaceRead;
use mudball4rust::figures::martin_figures::MartinFigures;
use mudball4rust::folders::finding::Finding;
use mudball4rust::ratchet::verdict::Verdict;
use serde_json::Value;
use serde_json::json;
use serde_json::to_string_pretty;

// A run as JSON: its verdict, every finding, the workspace's crates with their
// figures and breakdown, and each crate's files and folders (section 13).
pub struct JsonReport<'a> {
    workspace: &'a WorkspaceRead,
    findings: &'a [Finding],
    verdict: &'a Verdict,
}

impl<'a> JsonReport<'a> {
    pub fn new(
        workspace: &'a WorkspaceRead,
        findings: &'a [Finding],
        verdict: &'a Verdict,
    ) -> Self {
        Self {
            workspace,
            findings,
            verdict,
        }
    }

    pub fn report(&self) -> String {
        let martin = MartinFigures::new(&self.workspace.crates, &self.workspace.counts).figures();
        let crates: Vec<Value> = self
            .workspace
            .names
            .iter()
            .enumerate()
            .map(|(index, name)| {
                let files = &self.workspace.files[index];
                json!({
                    "name": name,
                    "folder": self.workspace.crates.nodes[index],
                    "martin": {
                        "instability": martin[index].instability,
                        "abstractness": martin[index].abstractness,
                        "distance": martin[index].distance,
                    },
                    "files": GraphJson::new(files).value(),
                    "folders": FolderJson::new(files).value(),
                })
            })
            .collect();
        let value = json!({
            "verdict": VerdictJson::new(self.verdict).value(),
            "findings": self.findings.iter().map(|finding| FindingJson.value(finding)).collect::<Vec<Value>>(),
            "workspace": GraphJson::new(&self.workspace.crates).value(),
            "crates": crates,
        });
        format!("{}\n", to_string_pretty(&value).unwrap_or_default())
    }
}
