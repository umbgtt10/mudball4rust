// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust::folders::finding::Finding;
use mudball4rust::folders::link::Link;
use mudball4rust::folders::offence::Offence;
use mudball4rust::graph::dependency_kind::DependencyKind;
use serde_json::Value;
use serde_json::json;

const ENCLOSING_CRATE: &str = "enclosing-crate";
const FOLDER_LOOP: &str = "folder-loop";
const KINDS: [(DependencyKind, &str); 4] = [
    (DependencyKind::Import, "import"),
    (DependencyKind::Normal, "normal"),
    (DependencyKind::Build, "build"),
    (DependencyKind::Dev, "dev"),
];
const PARENT_IMPORT: &str = "parent-import";

// One finding as JSON and back, for the baseline and the report: each offence
// by its kind, folder and links, each file by its path.
pub struct FindingJson;

impl FindingJson {
    pub fn finding(&self, value: &Value) -> Option<Finding> {
        let text = |key: &str| value[key].as_str().map(String::from);
        let folder = text("folder")?;
        let offence = match value["offence"].as_str()? {
            PARENT_IMPORT => Offence::ParentImport {
                folder,
                link: Self::link(value)?,
            },
            ENCLOSING_CRATE => Offence::EnclosingCrate {
                folder,
                link: Self::link(value)?,
            },
            FOLDER_LOOP => Offence::FolderLoop {
                folder,
                entries: value["entries"]
                    .as_array()?
                    .iter()
                    .map(|entry| entry.as_str().map(String::from))
                    .collect::<Option<Vec<String>>>()?,
                links: value["links"]
                    .as_array()?
                    .iter()
                    .map(Self::link)
                    .collect::<Option<Vec<Link>>>()?,
            },
            _ => return None,
        };
        Some(Finding {
            scope: text("scope")?,
            offence,
        })
    }

    pub fn value(&self, finding: &Finding) -> Value {
        let (offence, folder, mut value) = match &finding.offence {
            Offence::ParentImport { folder, link } => (PARENT_IMPORT, folder, Self::linked(link)),
            Offence::EnclosingCrate { folder, link } => {
                (ENCLOSING_CRATE, folder, Self::linked(link))
            }
            Offence::FolderLoop {
                folder,
                entries,
                links,
            } => (
                FOLDER_LOOP,
                folder,
                json!({
                    "entries": entries,
                    "links": links.iter().map(Self::linked).collect::<Vec<Value>>(),
                }),
            ),
        };
        value["scope"] = json!(finding.scope);
        value["offence"] = json!(offence);
        value["folder"] = json!(folder);
        value
    }

    fn link(value: &Value) -> Option<Link> {
        let kind = value["kind"].as_str()?;
        Some(Link {
            from: String::from(value["from"].as_str()?),
            to: String::from(value["to"].as_str()?),
            kind: KINDS.iter().find(|(_, name)| *name == kind)?.0,
        })
    }

    fn linked(link: &Link) -> Value {
        let kind = KINDS
            .iter()
            .find(|(kind, _)| *kind == link.kind)
            .map_or("", |(_, name)| name);
        json!({ "from": link.from, "to": link.to, "kind": kind })
    }
}
